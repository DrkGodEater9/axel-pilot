# Contributing

- Branch from `main`: `feat/...`, `fix/...`, `docs/...`, `chore/...`.
- Use [Conventional Commits](https://www.conventionalcommits.org/): `feat: add neon overlay`.
- Keep commits small and focused.
- Open a pull request into `main`; merge only when CI passes.
- Never commit API keys or personal data.

Before pushing:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
