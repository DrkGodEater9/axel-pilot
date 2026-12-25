# Architecture

AxelPilot targets older and less tech-savvy people on slow Windows PCs.

## Principles

- Common requests are solved on the PC, without AI.
- The AI is called only when no command or written lesson applies.
- Controls are located with Windows UI Automation, not screenshots, when possible.
- Nothing is sent, deleted, installed or bought without confirmation.
- The app never types passwords or banking data.

## Planned flow

1. Speech to text on the PC.
2. Known command or lesson: run it locally.
3. Otherwise: ask a model through our own server, which holds the API key.
4. Act, or highlight the control with a neon frame and wait for the click.
5. Answer on a side panel and out loud.

## Crates

| Crate | Contents |
| --- | --- |
| `axel-core` | Platform-independent logic, testable anywhere |
| `axel-app` | Windows application |
