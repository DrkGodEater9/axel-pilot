//! Microphone through the echo canceller built into Windows (Voice Capture DSP):
//! it subtracts what the speakers are playing, so Axel does not hear himself.

use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use windows::core::{Error, Interface, Result, GUID};
use windows::Win32::Foundation::{E_POINTER, PROPERTYKEY};
use windows::Win32::Media::Audio::WAVEFORMATEX;
use windows::Win32::Media::DxMediaObjects::{
    IMediaBuffer, IMediaBuffer_Impl, IMediaObject, DMO_MEDIA_TYPE, DMO_OUTPUT_DATA_BUFFER,
    DMO_OUTPUT_DATA_BUFFERF_INCOMPLETE,
};
use windows::Win32::Media::MediaFoundation::{
    CWMAudioAEC, FORMAT_WaveFormatEx, MEDIATYPE_Audio, MEDIASUBTYPE_PCM,
};
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;

pub(crate) const RATE: u32 = 16_000;
const BUFFER_BYTES: usize = RATE as usize * 2;

/// Properties of the canceller, from `wmcodecdsp.h`.
const AEC_PROPERTIES: GUID = GUID::from_u128(0x6f52c567_0360_4bd2_9617_ccbf1421c939);
const SYSTEM_MODE: PROPERTYKEY = PROPERTYKEY {
    fmtid: AEC_PROPERTIES,
    pid: 2,
};
const SOURCE_MODE: PROPERTYKEY = PROPERTYKEY {
    fmtid: AEC_PROPERTIES,
    pid: 3,
};
/// One microphone, echo cancellation only.
const ECHO_CANCELLATION: i32 = 0;

/// The memory the canceller writes into. COM objects must be shareable
/// between threads, though this one stays on the capture thread.
#[windows_core::implement(IMediaBuffer)]
struct Buffer {
    bytes: Mutex<Box<[u8]>>,
    length: AtomicU32,
}

impl IMediaBuffer_Impl for Buffer_Impl {
    fn SetLength(&self, length: u32) -> Result<()> {
        self.length.store(length, Ordering::Relaxed);
        Ok(())
    }

    fn GetMaxLength(&self) -> Result<u32> {
        Ok(BUFFER_BYTES as u32)
    }

    fn GetBufferAndLength(&self, buffer: *mut *mut u8, length: *mut u32) -> Result<()> {
        if buffer.is_null() && length.is_null() {
            return Err(E_POINTER.into());
        }
        // The slice never moves, so its address outlives the lock.
        let start = self
            .bytes
            .lock()
            .map_err(|_| Error::from(E_POINTER))?
            .as_mut_ptr();
        // SAFETY: the pointers that are not null are valid for writing.
        unsafe {
            if !buffer.is_null() {
                *buffer = start;
            }
            if !length.is_null() {
                *length = self.length.load(Ordering::Relaxed);
            }
        }
        Ok(())
    }
}

/// Sends 16 kHz mono audio until the program ends. Fails quickly on computers
/// where the canceller does not work, so the caller can use the plain microphone.
pub(crate) fn start(audio: Sender<Vec<i16>>) -> Option<()> {
    let (started, answer) = channel();
    thread::spawn(move || {
        if capture(&audio, &started).is_err() {
            let _ = started.send(false);
        }
    });
    answer
        .recv_timeout(Duration::from_secs(5))
        .ok()
        .filter(|&works| works)
        .map(|_| ())
}

fn capture(audio: &Sender<Vec<i16>>, started: &Sender<bool>) -> Result<()> {
    // SAFETY: the interfaces are used as documented for source mode; the format
    // and the buffer outlive the calls that read them.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let dsp: IMediaObject = CoCreateInstance(&CWMAudioAEC, None, CLSCTX_INPROC_SERVER)?;
        let properties: IPropertyStore = dsp.cast()?;
        properties.SetValue(&SYSTEM_MODE, &PROPVARIANT::from(ECHO_CANCELLATION))?;
        properties.SetValue(&SOURCE_MODE, &PROPVARIANT::from(true))?;

        let mut format = WAVEFORMATEX {
            wFormatTag: 1,
            nChannels: 1,
            nSamplesPerSec: RATE,
            nAvgBytesPerSec: RATE * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let media = DMO_MEDIA_TYPE {
            majortype: MEDIATYPE_Audio,
            subtype: MEDIASUBTYPE_PCM,
            bFixedSizeSamples: true.into(),
            lSampleSize: 2,
            formattype: FORMAT_WaveFormatEx,
            cbFormat: std::mem::size_of::<WAVEFORMATEX>() as u32,
            pbFormat: std::ptr::addr_of_mut!(format).cast(),
            ..Default::default()
        };
        dsp.SetOutputType(0, Some(&media), 0)?;
        dsp.AllocateStreamingResources()?;

        let buffer: IMediaBuffer = Buffer {
            bytes: Mutex::new(vec![0; BUFFER_BYTES].into_boxed_slice()),
            length: AtomicU32::new(0),
        }
        .into();
        let mut output = [DMO_OUTPUT_DATA_BUFFER {
            pBuffer: ManuallyDrop::new(Some(buffer.clone())),
            ..Default::default()
        }];
        let began = Instant::now();
        let mut working = false;
        loop {
            thread::sleep(Duration::from_millis(20));
            loop {
                buffer.SetLength(0)?;
                output[0].dwStatus = 0;
                let mut status = 0;
                dsp.ProcessOutput(0, &mut output, &mut status)?;
                let mut start = std::ptr::null_mut();
                let mut length = 0;
                buffer.GetBufferAndLength(Some(&mut start), Some(&mut length))?;
                if length > 1 {
                    let bytes = std::slice::from_raw_parts(start, length as usize);
                    let samples = bytes
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|&pair| i16::from_le_bytes(pair))
                        .collect();
                    if !working {
                        working = true;
                        let _ = started.send(true);
                    }
                    if audio.send(samples).is_err() {
                        return Ok(());
                    }
                }
                if output[0].dwStatus & DMO_OUTPUT_DATA_BUFFERF_INCOMPLETE.0 as u32 == 0 {
                    break;
                }
            }
            if !working && began.elapsed() > Duration::from_secs(3) {
                return Err(E_POINTER.into());
            }
        }
    }
}
