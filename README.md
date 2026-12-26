<h1 align="center">MiniPomo</h1>

<h3 align="center">A small Pomodoro timer that lives in your Mac's menu bar.</h3>

MiniPomo is a Mac-only Pomodoro timer. Click the menu bar icon for a small panel with the timer and your tasks, or open the full window when you want more.

> **Credit.** MiniPomo is built on [Pomatez](https://github.com/zidoro/pomatez) by [Roldan Montilla Jr](https://github.com/roldanjr) and the Pomatez contributors, released under the MIT License. The timer settings, task list, break screens, sounds and much of the interface come from Pomatez. Thank you to everyone who built it. MiniPomo started as a capstone project and is not affiliated with or endorsed by the Pomatez team.

## Features

From Pomatez:

- Customizable focus, short break and long break lengths
- Built-in task list
- Full-screen breaks, special breaks (lunch, coffee) and strict mode
- Desktop notifications and voice prompts
- Dark theme, compact mode and always-on-top

Added in MiniPomo:

- **Menu bar panel** with the timer and tasks, plus a progress ring on the icon
- **Time extender** to finish what you're doing before a break starts
- **Task history** saved to a local database
- **Productivity report** of your focus time and finished tasks
- **Customizable keyboard shortcuts**
- **Focus helpers**: distraction shield, drift nudges, away-from-desk pause, session intention and rating, smart session length, calendar warnings, an on-device coach and soundscapes

## Install

Download the `.dmg` from the [latest release](https://github.com/ptahsohn/MiniPomo/releases/latest), open it and double-click MiniPomo. It copies itself to Applications and opens. The app isn't notarized, so the first time macOS blocks it: click **Done**, then **Open Anyway** in System Settings › Privacy & Security.

From 1.13.0 on, MiniPomo updates itself: it checks GitHub once a day and asks before it downloads or restarts.

## Roadmap

What could come next, ranked, with the reasoning and sources: [ROADMAP.md](ROADMAP.md).

## How it differs from Pomatez

- Only the Tauri app is kept. The Electron app and the Windows and Linux builds are removed.
- The timer runs in the app's Rust side (`app/tauri/src/timer`), so it keeps exact time while every window is hidden.
- The timer survives quitting, crashes and sleep. An unfinished focus comes back paused with the time it had left, and time asleep isn't counted as focus.
- Every focus and break phase is saved to a local SQLite database (`minipomo.db` in the app's data folder). On first launch, MiniPomo copies over history from the older Pomodoro Lovers build if it finds one.
- The app id is `com.ptahsohn.minipomo`. It updates itself from this repository's releases, not from Pomatez's.

## Develop on a Mac

You need Node 24, Yarn 1, Rust stable and Python 3.10 or later (`brew install node@24 rustup python`, then `rustup default stable` and `corepack enable`).

```bash
yarn install
yarn tauri:dev      # run the app with live reload
yarn test           # Rust and UI tests
yarn build:mac      # build the .app and .dmg in app/tauri/target/release/bundle
```

## Release

1. Set the new version in `package.json`, `app/renderer/package.json` and `app/tauri/tauri.conf.json`, and describe it under "What's new in" in `.github/release-notes.md`.
2. Push a tag such as `v1.13.0`. The release workflow builds the app, signs the in-app update and publishes both.

In-app updates are signed with a private key kept in the repository's `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets. Keep a backup: without it, installed copies can't be updated from inside the app.

## Privacy

Your sessions, tasks and calendar events stay on your Mac. The only thing MiniPomo contacts by itself is GitHub, once a day, to look for a new version; you can turn that off in Settings. There is no account and no analytics, and the coach uses the language model built into macOS.

## License

MIT. See [LICENSE](LICENSE). Original work © 2024 Roldan Montilla Jr (Pomatez); changes © 2026 MiniPomo contributors.
