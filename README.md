# AxelPilot

Voice-guided Windows assistant that teaches older and less tech-savvy people to use their PC, step by step.

**[⬇ Download the installer for Windows](https://github.com/DrkGodEater9/axel-pilot/releases/latest/download/AxelPilot-Instalar.exe)** · Double-click it and press **Instalar**. [More details](#try-it-without-programming).

```text
Usted: abre power point
Axel: Abriendo PowerPoint.
```

Axel speaks Spanish. With your own AI key it hears much better, answers questions and guides tasks it has no lesson for. Without one it still works for the basics, recognizing speech on the PC.

**Status:** first prototype. It builds and passes its tests on Windows, but has not been tried on a real PC. See the [roadmap](docs/roadmap.md).

## Contents

- [Try it without programming](#try-it-without-programming)
- [What you can say](#what-you-can-say)
- [Connect an AI](#connect-an-ai)
- [Privacy](#privacy)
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

A window opens in the middle of the screen, says hello and waits for its name or the **Hablar** button. After the first command it becomes a ball in the top right corner, with a speech bubble for each answer. Under the ball are the **Hablar** button and a **Cerrar** button that closes Axel. Click the ball to get the window back.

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

It opens any program in the Windows Start menu, Store apps included: `abre Spotify`.

### Lessons

Open the program first, then ask. Axel highlights each button and waits for your click.

| Program | Phrases |
| --- | --- |
| Word | `poner negrita`, `centrar el texto`, `agrandar la letra`, `insertar una imagen`, `insertar una tabla`, `imprimir` |
| Excel | `sumar en Excel`, `ordenar una lista`, `poner bordes` |
| PowerPoint | `nueva diapositiva`, `empezar la presentación` |
| Notepad | `enséñame a guardar un documento` |

Button names have not all been checked against real Office installations. If Axel cannot find one, it says so.

## Connect an AI

Recommended, and asked for on the first start. It costs whatever your AI service charges; Groq has a free plan with limits.

1. On the first start the screen opens by itself. Later, press **IA** on the Axel window.
2. Choose the service with the arrows: OpenAI, Anthropic, Google Gemini, Groq, OpenRouter, Ollama on the same PC, or any OpenAI-compatible address.
3. Click the key box and paste your API key with Ctrl+V.
4. Press **Probar y guardar**. Axel picks a small model; the arrows next to **Modelo** change it.

Better hearing needs a service with speech recognition, such as Groq or OpenAI. With the others Axel keeps using the recognizer on the PC.

To talk to Axel say his name ("Axel, abre Word") or press **Hablar**, so the television does not set him off. You can do it while he is speaking: he stops once he understands you. "Pare", "cállese" or "silencio" work without the name.

The AI can open an installed program, search the web, answer, or highlight one button at a time for you to click. It cannot click, type or run anything by itself.

## Privacy

- With a service that has speech recognition, every sentence the microphone picks up, the television included, is sent to it as audio to look for the name, and counts against your quota. Choose **Oír: solo botón** in the **IA** screen to send nothing until **Hablar** is pressed. Without one, speech is recognized on the PC and no audio leaves it. Audio is never saved.
- The AI service receives what you asked, the last few sentences of the conversation, the names of installed programs and the names of the buttons and menus on screen. Not document contents, lists or screenshots.
- The key is encrypted with your Windows account and stored in `%APPDATA%\AxelPilot`.
- **Historial** shows what was said, stored in the same folder. You can delete it, or turn it off in the **IA** screen.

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
| `Sin voz (no hay micrófono)` | Connect a microphone (Axel finds it within a few seconds), or type in the box |
| Axel does not react to your voice | Say "Axel" or press **Hablar**. Check that Windows lets desktop apps use the microphone |
| `No encontré ese botón en la pantalla.` | Open the program, keep its window in front and ask again |
| `Para eso necesito la inteligencia artificial` | [Connect an AI](#connect-an-ai) |
| `No pude hablar con la inteligencia artificial` | Check the internet, then open **IA** and press **Probar y guardar** to see the reason |
| `quiero abrir` does not highlight inside the Start menu | Windows draws the Start menu above other programs. Axel says what to click and checks that it opened |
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
