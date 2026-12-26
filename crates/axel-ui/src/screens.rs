//! The three things Axel draws: the start card, the floating ball and the frame.

use fontdue::Font;

use crate::canvas::{Area, Canvas, Rgb};

pub const SURFACE: Rgb = (236, 240, 247);
pub const INK: Rgb = (30, 41, 66);
pub const SOFT_INK: Rgb = (92, 105, 133);
pub const ACCENT: Rgb = (56, 103, 245);
pub const LIVE: Rgb = (22, 163, 96);

pub const CARD: (f32, f32) = (440.0, 560.0);
pub const FLOATING: (f32, f32) = (480.0, 250.0);

/// Where the person can click on the card.
pub fn card_close() -> Area {
    Area::new(360.0, 42.0, 40.0, 40.0)
}

pub fn card_input() -> Area {
    Area::new(56.0, 452.0, 328.0, 56.0)
}

/// Where the person can click on the floating shape.
pub fn floating_close() -> Area {
    Area::new(372.0, 170.0, 92.0, 40.0)
}

fn microphone(c: &mut Canvas, cx: f32, cy: f32, s: f32, color: Rgb, hole: Rgb) {
    c.fill(
        Area::new(cx - 0.62 * s, cy - 0.3 * s, 1.24 * s, 0.92 * s),
        s,
        color,
        255,
    );
    c.fill(
        Area::new(cx - 0.47 * s, cy - 0.45 * s, 0.94 * s, 0.92 * s),
        s,
        hole,
        255,
    );
    c.fill(
        Area::new(cx - 0.32 * s, cy - 0.85 * s, 0.64 * s, 1.15 * s),
        s,
        color,
        255,
    );
    c.fill(
        Area::new(cx - 0.07 * s, cy + 0.6 * s, 0.14 * s, 0.28 * s),
        0.05 * s,
        color,
        255,
    );
    c.fill(
        Area::new(cx - 0.34 * s, cy + 0.82 * s, 0.68 * s, 0.13 * s),
        s,
        color,
        255,
    );
}

/// Raised disc with a blue button inside and the microphone on it.
fn orb(c: &mut Canvas, cx: f32, cy: f32, r: f32) {
    let disc = |r: f32| Area::new(cx - r, cy - r, 2.0 * r, 2.0 * r);
    c.raised(disc(r), r, r * 0.13, SURFACE);
    c.shadow(disc(r * 0.7), r, (0.0, r * 0.08), r * 0.22, ACCENT, 120);
    c.fill(disc(r * 0.7), r, ACCENT, 255);
    microphone(c, cx, cy, r * 0.42, (255, 255, 255), ACCENT);
}

pub struct CardView<'a> {
    pub said: &'a str,
    pub heard: &'a str,
    pub listening: bool,
    pub typed: &'a str,
}

pub fn card(c: &mut Canvas, font: &Font, view: &CardView) {
    let panel = Area::new(24.0, 24.0, 392.0, 512.0);
    c.shadow(panel, 36.0, (0.0, 10.0), 26.0, (40, 55, 90), 90);
    c.fill(panel, 36.0, SURFACE, 255);

    c.text(
        font,
        "AxelPilot",
        Area::new(56.0, 42.0, 120.0, 40.0),
        19.0,
        INK,
    );
    c.raised(card_close(), 20.0, 4.0, SURFACE);
    c.text(font, "×", card_close(), 26.0, SOFT_INK);

    orb(c, 220.0, 190.0, 82.0);
    let (word, color) = if view.listening {
        ("Le escucho", LIVE)
    } else {
        ("Sin voz: escriba abajo", SOFT_INK)
    };
    c.text(font, word, Area::new(56.0, 284.0, 328.0, 28.0), 19.0, color);
    c.text(
        font,
        view.said,
        Area::new(48.0, 318.0, 344.0, 80.0),
        21.0,
        INK,
    );
    c.text(
        font,
        view.heard,
        Area::new(56.0, 406.0, 328.0, 30.0),
        16.0,
        SOFT_INK,
    );

    c.sunken(card_input(), 28.0, SURFACE);
    let (text, color) = if view.typed.is_empty() {
        ("Escriba aquí y pulse Enter", SOFT_INK)
    } else {
        (view.typed, INK)
    };
    c.text(font, text, card_input(), 17.0, color);
}

/// The ball, its labels and, when there is something to say, the bubble.
pub fn floating(c: &mut Canvas, font: &Font, bubble: Option<&str>, listening: bool) {
    orb(c, 418.0, 62.0, 46.0);

    let status = Area::new(372.0, 122.0, 92.0, 36.0);
    c.raised(status, 18.0, 4.0, SURFACE);
    let (word, color) = if listening {
        ("Escucho", LIVE)
    } else {
        ("Sin voz", SOFT_INK)
    };
    c.text(font, word, status, 16.0, color);
    c.raised(floating_close(), 20.0, 4.0, SURFACE);
    c.text(font, "Cerrar", floating_close(), 17.0, INK);

    if let Some(said) = bubble {
        let balloon = Area::new(16.0, 18.0, 330.0, 150.0);
        c.shadow(balloon, 26.0, (0.0, 8.0), 20.0, (40, 55, 90), 85);
        c.fill(balloon, 26.0, SURFACE, 255);
        // Tail towards the ball.
        c.fill(Area::new(338.0, 54.0, 18.0, 18.0), 9.0, SURFACE, 255);
        c.fill(Area::new(353.0, 58.0, 9.0, 9.0), 5.0, SURFACE, 255);
        c.text(font, said, Area::new(36.0, 32.0, 290.0, 122.0), 21.0, INK);
    }
}
