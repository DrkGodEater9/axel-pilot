# AxelPilot

Voice-guided PC assistant that teaches older and less tech-savvy people step by step.

**Status:** early setup. There is no usable app yet; see the [roadmap](docs/roadmap.md).

## Requirements

- Windows 10 or 11
- [Rust](https://rustup.rs), stable toolchain (the installer also asks for the Visual Studio C++ Build Tools)
- [Git](https://git-scm.com/download/win)

## Quick start

```sh
git clone https://github.com/DrkGodEater9/axel-pilot.git
cd axel-pilot
cargo run -p axel-app
```

It prints the version and a pointer to the roadmap.

## Development

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

Every push to `main` and every pull request runs these on Windows. The run's page offers the built `axel-pilot.exe` as a download.

## Documentation

- [Architecture](docs/architecture.md)
- [Roadmap](docs/roadmap.md)
- [Contributing](CONTRIBUTING.md)
