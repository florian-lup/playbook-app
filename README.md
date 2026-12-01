# Playbook

Playbook is a Windows desktop overlay for looking up information while you play. After sign-in it sits above the game as a frameless, always-on-top window: click-through by default, interactive when you need it, with search and detection of the running game.

## Features

- **Sign-in.** Email one-time code through Supabase. The session is stored in the Windows credential store. A saved session opens the overlay directly; otherwise the app shows the auth window.
- **Overlay.** Transparent, borderless window. Clicks pass through to the game until interactive mode is on. Drag the header grip to move it, and pick which display it lives on.
- **Search.** Ask from the overlay input or start a new conversation. Answers stream from the Playbook API.
- **Game detection.** Matches running processes against a bundled catalogue of Windows game executables and shows the title, plus the patch for games whose exe carries it. On by default; can be turned off in Settings.
- **Shortcuts.** Global hotkeys for show/hide, interactive mode, and new chat. Defaults are Ctrl+Space, Ctrl+Shift+Z, and Ctrl+Shift+X. Each can be remapped in Settings.
- **System.** Tray icon, single instance, launch at startup, start hidden, always on top, sound, and appearance (mode, theme, overlay opacity).

## Stack

- [Tauri 2](https://v2.tauri.app) and Rust for the desktop shell, tray, shortcuts, and game detection
- [SvelteKit](https://svelte.dev/docs/kit) and Svelte 5 for the UI, built as a static SPA
- TypeScript, Tailwind CSS 4, and [shadcn-svelte](https://shadcn-svelte.com)
- [Supabase](https://supabase.com) Auth
- Biome for lint and format; Husky and lint-staged on commit

The frontend lives at the repo root. Native code is in `src-tauri/`.

## Prerequisites

Windows 10 or later with [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) (already present on current Windows 11).

- [Node.js](https://nodejs.org) (current LTS)
- [pnpm](https://pnpm.io)
- [Rust](https://www.rust-lang.org/tools/install) via rustup (stable)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the “Desktop development with C++” workload

## Development

```bash
pnpm install
pnpm tauri dev
```

`tauri dev` starts the Vite dev server on port 1420, then launches the desktop app against it.

Frontend only (no native window):

```bash
pnpm dev
```

## Scripts

| Command | What it does |
| --- | --- |
| `pnpm tauri dev` | Run the desktop app |
| `pnpm tauri build` | Production NSIS installer |
| `pnpm dev` | Vite dev server |
| `pnpm build` | Static frontend build (`build/`) |
| `pnpm check` | Svelte and TypeScript check |
| `pnpm lint` | Biome lint |
| `pnpm format` | Biome format |
| `pnpm clippy` | Rust clippy (`-D warnings`) |
| `pnpm fmt:rust` | Rustfmt |
| `pnpm catalogue:update` | Rebuild the bundled game catalogue |

This repo uses pnpm. Do not use npm or yarn.

## Build

```bash
pnpm tauri build
```

Tauri runs `pnpm build` first, then bundles `build/` into an NSIS installer under `src-tauri/target/release/bundle/`.

## Layout

```
src/                  SvelteKit UI
  lib/auth/           Session and credential storage
  lib/settings/       Appearance, system, shortcuts, monitors
  routes/auth/        Sign-in window
  routes/overlay/     Overlay, chat, settings, help
src-tauri/            Rust / Tauri
  src/auth/           Session keychain
  src/overlay/        Window, focus, click-through, placement
  src/game/           Game detection (process scan + game catalogue)
  src/shortcuts/      Global shortcut registration
  capabilities/       Per-window permissions
```

## Recommended editor setup

[VS Code](https://code.visualstudio.com/) or Cursor with the [Svelte](https://marketplace.visualstudio.com/items?itemName=svelte.svelte-vscode), [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode), and [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer) extensions. The repo recommends these in `.vscode/extensions.json`.

## License

Copyright (c) 2026 Playbook. All rights reserved. See [LICENSE](LICENSE).
