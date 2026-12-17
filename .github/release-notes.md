MiniPomo is a small Pomodoro timer that lives in your Mac's menu bar. It is built on [Pomatez](https://github.com/zidoro/pomatez) by Roldan Montilla Jr (MIT).

## What's in it

- **Menu bar panel**: click the icon for the timer and your tasks. A progress ring shows on the icon while a session runs.
- **Time extender**: add a few minutes to finish what you're doing before a break starts.
- **Task history** saved to a local database, and a **productivity report** of your focus time and finished tasks.
- **Customizable keyboard shortcuts**.
- **Focus helpers**: distraction shield, drift nudges, away-from-desk pause, session intention and rating, smart session length, calendar warnings, an on-device coach (Apple Intelligence) and soundscapes.
- **Paper look**: a new icon, palette and type.

## Install

This build is for Apple silicon Macs. It is ad-hoc signed but **not notarized** by Apple, so macOS asks you to confirm the first time.

1. Open the `.dmg` and drag MiniPomo to Applications.
2. Open MiniPomo. macOS says Apple could not verify it. Click **Done**.
3. Go to System Settings › Privacy & Security, scroll down and click **Open Anyway** next to MiniPomo, then confirm.

If macOS says MiniPomo "is damaged and can't be opened" (version 1.11.0 had this problem), run this once in Terminal and open it again:

```
xattr -cr /Applications/MiniPomo.app
```

If you used Pomodoro Lovers before, your session history is copied over on first launch.
