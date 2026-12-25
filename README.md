# AxelPilot

Voice-guided PC assistant that teaches older and less tech-savvy people step by step.

**Status:** first prototype, not yet tried with real users. See the [roadmap](docs/roadmap.md).

## Try it without programming

1. Open the latest green run in the repository's **Actions** tab and download `axel-pilot-windows`.
2. Extract the whole zip to a folder.
3. Double-click `axel-pilot.exe`. To get a desktop shortcut: right-click it, **Send to > Desktop**.

The program is not signed, so Windows may warn you the first time.

## What it does

A small window opens in the middle of the screen and listens right away. You can also type in the box at the bottom. After the first command it becomes a ball in the top right corner, with a speech bubble for each answer. Click the ball to get the window back.

| Say or type | What happens |
| --- | --- |
| `abre Word` | Opens the program |
| `quiero abrir Word` | Highlights each button to click |
| `busca recetas de natilla` | Searches the web in your browser |
| `señala Archivo` | Highlights that button |
| `enséñame a guardar un documento` | Step-by-step lesson in Notepad |
| `poner negrita`, `insertar una imagen`, `imprimir` | Word lessons |
| `sumar en Excel`, `ordenar una lista` | Excel lessons |
| `nueva diapositiva`, `empezar la presentación` | PowerPoint lessons |
| `repite`, `ayuda`, `salir` | What they say |
| `pare` or the Esc key | Stops the current step |

Speech is recognized on your PC; no audio leaves it.

## Build it yourself

Requirements: Windows 10 or 11, [Rust](https://rustup.rs) stable with the Visual Studio C++ Build Tools, and [Git](https://git-scm.com/download/win).

```sh
git clone https://github.com/DrkGodEater9/axel-pilot.git
cd axel-pilot
powershell -ExecutionPolicy Bypass -File scripts/setup.ps1
cargo run -p axel-app
```

On Linux or macOS, `cargo run -p axel-app` starts a text rehearsal that only prints the actions.

## Development

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Every push to `main` and every pull request runs these on Windows. The run's page offers the built program as a download.

## Documentation

- [Architecture](docs/architecture.md)
- [Roadmap](docs/roadmap.md)
- [Contributing](CONTRIBUTING.md)
