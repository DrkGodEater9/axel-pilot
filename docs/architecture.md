# Architecture

AxelPilot targets older and less tech-savvy people on slow Windows PCs.

## Principles

- Common requests are solved on the PC, without AI.
- The AI is called only when no command or written lesson applies.
- Controls are located with Windows UI Automation, not screenshots, when possible.
- Nothing is sent, deleted, installed or bought without confirmation.
- The app never types passwords or banking data.

## Flow

1. Speech to text: the configured service, or on the PC without one or without internet. Windows echo cancellation removes Axel's own voice.
2. Known command or lesson: run it locally.
3. Otherwise: ask the service the person configured, with their own key. The model picks one action from a closed list.
4. Act, or highlight the control with a neon frame and wait for the click.
5. Answer on a side panel and out loud.

## Crates

| Crate | Contents |
| --- | --- |
| `axel-core` | Platform-independent logic, testable anywhere |
| `axel-ai` | HTTP connection to the AI service |
| `axel-ui` | Screens and how they react, drawn without platform code |
| `axel-windows` | Window, microphone, voice, UI Automation and neon overlay |
| `axel-app` | Entry point |
