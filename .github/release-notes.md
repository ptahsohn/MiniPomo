MiniPomo is a small Pomodoro timer that lives in your Mac's menu bar. It is built on [Pomatez](https://github.com/zidoro/pomatez) by Roldan Montilla Jr (MIT).

## What's new in 1.13.0

- **Updates inside the app**: MiniPomo looks for a new version once a day and tells you in the menu bar panel. You choose when to download it and when to restart. You can also check, skip a version or turn this off in Settings › Updates.
- **What's new**: after an update, MiniPomo shows which version you're on, with a link to these notes.
- **Fixed**: the menu bar no longer keeps showing an old time while the timer is paused. It shows only the icon, and the right time when you continue.

Coming from 1.12.0 or older? Install this version from the `.dmg` once. After that, updates come through the app.

## What's in it

- **Menu bar panel**: click the icon for the timer and your tasks. A progress ring shows on the icon while a session runs.
- **Time extender**: add a few minutes to finish what you're doing before a break starts.
- **Task history** saved to a local database, and a **productivity report** of your focus time and finished tasks.
- **Customizable keyboard shortcuts**.
- **Focus helpers**: distraction shield, drift nudges, away-from-desk pause, session intention and rating, smart session length, calendar warnings, an on-device coach (Apple Intelligence) and soundscapes.
- **Double-click install**: open the `.dmg` and double-click MiniPomo. It copies itself to Applications and opens, and updates an older copy the same way.
- **Focus time that adds up**: focus pauses when the Mac sleeps instead of counting it as done, and an unfinished focus comes back paused after quitting or a crash. A daily special break now starts every day.
- **Paper look**: a new icon, palette and type.

## Install

This build is for Apple silicon Macs. It is ad-hoc signed but **not notarized** by Apple, so macOS asks you to confirm the first time.

1. Open the `.dmg` and double-click **MiniPomo**. macOS says Apple could not verify it. Click **Done**.
2. Go to System Settings › Privacy & Security, scroll down and click **Open Anyway** next to MiniPomo, then confirm.
3. MiniPomo copies itself to Applications and opens. You can eject the disk image.

If you can't write to Applications (a non-administrator account), it goes in the Applications folder in your home folder instead.

If macOS says MiniPomo "is damaged and can't be opened" (version 1.11.0 had this problem), run this once in Terminal and open it again:

```
xattr -cr /Applications/MiniPomo.app
```

If you used Pomodoro Lovers before, your session history is copied over on first launch.
