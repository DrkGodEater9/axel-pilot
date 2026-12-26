# AxelPilot

Voice-guided Windows assistant that teaches older and less tech-savvy people to use their PC, step by step.

```text
Usted: abre power point
Axel: Abriendo PowerPoint.
```

Axel speaks Spanish. It recognizes speech on the PC itself and uses no AI model yet.

**Status:** first prototype. It builds and passes its tests on Windows, but has not been tried on a real PC. See the [roadmap](docs/roadmap.md).

## Contents

- [Try it without programming](#try-it-without-programming)
- [What you can say](#what-you-can-say)
- [Build it yourself](#build-it-yourself)
- [If something fails](#if-something-fails)
- [Development](#development)

## Try it without programming

You need Windows 10 or 11 and a microphone (optional, you can type).

1. Download [AxelPilot-Instalar.exe](https://github.com/DrkGodEater9/axel-pilot/releases/latest/download/AxelPilot-Instalar.exe).
2. Double-click it and press **Instalar**. No administrator password is needed.
3. Open AxelPilot from the icon on the desktop.

The installer is not signed, so Windows may show "Windows protegió su PC". Press **Más información**, then **Ejecutar de todas formas**.

To remove it, use **Configuración > Aplicaciones** in Windows.

A window opens in the middle of the screen, says hello and starts listening. After the first command it becomes a ball in the top right corner, with a speech bubble for each answer. Under the ball, a label shows that the microphone is on and a **Cerrar** button closes Axel. Click the ball to get the window back.

## What you can say

Say it or type it. Courtesies and common variants work too: "me puedes abrir Word, por favor" or "no veo las letras". Highlighting means a glowing frame around the button you have to click.

| Phrase | What happens |
| --- | --- |
| `abre Word` | Opens the program |
| `quiero abrir Word` | Highlights each button to open it yourself |
| `busca recetas de natilla` | Searches Google in your browser |
| `señala Archivo` | Highlights that button |
| `repite` | Says the last answer again |
| `ayuda` | Gives examples |
| `salir` | Closes Axel |
| `pare` or the Esc key | Stops the current step |

It can open Word, Excel, PowerPoint, Notepad, Calculator, Paint, Chrome and Edge.

### Lessons

Open the program first, then ask. Axel highlights each button and waits for your click.

| Program | Phrases |
| --- | --- |
| Word | `poner negrita`, `centrar el texto`, `agrandar la letra`, `insertar una imagen`, `insertar una tabla`, `imprimir` |
| Excel | `sumar en Excel`, `ordenar una lista`, `poner bordes` |
| PowerPoint | `nueva diapositiva`, `empezar la presentación` |
| Notepad | `enséñame a guardar un documento` |

Button names have not all been checked against real Office installations. If Axel cannot find one, it says so.

## Build it yourself

Requirements:

- Windows 10 or 11
- [Rust](https://rustup.rs), stable toolchain, with the Visual Studio C++ Build Tools its installer asks for
- [Git](https://git-scm.com/download/win)
- An internet connection for the setup step

```sh
git clone https://github.com/DrkGodEater9/axel-pilot.git
cd axel-pilot
powershell -ExecutionPolicy Bypass -File scripts/setup.ps1
cargo run -p axel-app
```

`setup.ps1` downloads the [Vosk](https://alphacephei.com/vosk/) speech library and its small Spanish model into `vendor/`, and copies them next to the program. Set `VOSK_LIB_DIR` only if you keep the library somewhere else.

For a release build, run `cargo build --release`. The result is `target/release/axel-pilot.exe`.

On Linux or macOS, `cargo run -p axel-app` starts a text rehearsal that only prints what it would do. It needs no setup step.

## If something fails

| What you see | What to do |
| --- | --- |
| `Sin voz (falta la carpeta del modelo de voz)` | Keep the `model` folder next to the program. When building, run `setup.ps1` |
| `Sin voz (no hay micrófono)` | Connect a microphone and reopen Axel, or type in the box |
| Axel does not react to your voice | Check that Windows lets desktop apps use the microphone |
| `No encontré ese botón en la pantalla.` | Open the program, keep its window in front and ask again |
| `Para eso necesito la inteligencia artificial` | Formulas need AI, which is not connected yet |
| The build cannot find `libvosk` | Run `setup.ps1` from the repository root |

## Development

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Pull requests and pushes to `main` run these on Windows and offer the built program as a download.

Lessons are plain text files in [`lessons/es/`](lessons/es), so adding one needs no new logic. A new file also has to be listed in [`lesson.rs`](crates/axel-core/src/lesson.rs).

- [Architecture](docs/architecture.md)
- [Roadmap](docs/roadmap.md)
- [Contributing](CONTRIBUTING.md)

To publish a new version, set it in `Cargo.toml` and push a tag such as `v0.1.0`. CI builds the installer and creates the release.

## License

No license yet, so all rights are reserved by the author.
