# MiniPomo roadmap

Where MiniPomo could go next: 5 foundations and 24 ideas, ranked. Nothing here is a promise or has a date.

Most timers count minutes. The aim here is a timer that understands your attention, learns what works for you, and keeps all of it on your Mac.

## How ideas are judged

An idea belongs in MiniPomo if it passes all four:

1. **It protects attention.** A feature that needs watching has failed.
2. **It stays on the Mac.** Anything that uses the network is off until you turn it on, and says what it sends.
3. **It shows its working.** A suggestion comes with the reason and how sure it is.
4. **It can be switched off**, and the plain timer still works without it.

The ranking weighs usefulness, how few other timers do it, how much of it the code already supports, and size. It is a judgement, not a measurement. Sizes are relative: **S** is one contained change, **M** touches several parts of the app, **L** needs a prototype first.

## The first eight

| Order | Item                                                          | Size | Why now                                                                     |
| ----- | ------------------------------------------------------------- | ---- | --------------------------------------------------------------------------- |
| 1     | [F1 Survive quit and sleep](#f1-survive-quit-and-sleep)       | M    | Every smart feature learns from the session log, so the log has to be right |
| 2     | [1 Resume card](#1-resume-card)                               | S    | Best evidence for the least work                                            |
| 3     | [2 Thought parking](#2-thought-parking)                       | S    | Useful many times a day                                                     |
| 4     | [F2 Link sessions to tasks](#f2-link-sessions-to-tasks)       | M    | Unlocks 6, 10 and 13                                                        |
| 5     | [3 Flow guard](#3-flow-guard)                                 | M    | Stops the bell from breaking your flow                                      |
| 6     | [4 Rhythm lab](#4-rhythm-lab)                                 | M    | The most original idea here                                                 |
| 7     | [F3 One way in for other apps](#f3-one-way-in-for-other-apps) | M    | Unlocks 17, 18 and 19                                                       |
| 8     | [5 Live Activity](#5-live-activity)                           | M    | New in macOS 27.3, so few Mac timers will have it yet                       |

## Foundations

Not futuristic, but the ideas below stand on them.

### F1 Survive quit and sleep

**Size M.** The running timer lives only in memory, so quitting loses it and the unfinished phase is never logged. There is a second gap: the timer goes by the clock, so if the Mac sleeps two minutes into a 25-minute focus and wakes an hour later, the phase is saved as a completed pomodoro with 25 minutes of focus.

- Save the timer state on every change, and offer to resume on launch.
- Notice sleep, and don't count it as focus.
- **Done when** quitting, a crash and closing the lid each leave a correct log, with tests that use the engine's fake clock.

### F2 Link sessions to tasks

**Size M.** A focus session stores the intention you typed, but not which task it was for. Open tasks live in the web view's local storage, while sessions and finished tasks are in SQLite.

- Move open tasks into SQLite, and add a task reference to each session.
- **Done when** a task can show the focus time spent on it.

### F3 One way in for other apps

**Size M.** Add a `minipomo://` link and a small command line tool to start, pause, extend, set an intention and read the current state. Links can come from any web page, so a link may start or pause the timer but never read or delete history.

- **Done when** a Shortcut can start a 50-minute focus with an intention.

### F4 Usable by everyone

**Size M.** The interface has few VoiceOver labels and doesn't follow the system's Reduce Motion setting. The focus helpers' settings and notifications are in English only, though the app offers four languages.

- **Done when** a full focus and break cycle works with VoiceOver and keyboard alone.

### F5 Your data, portable

**Size S.** Export sessions and finished tasks as CSV and JSON, plus a calendar file of focus blocks. Add a "delete everything" button.

### The signing question

MiniPomo is ad-hoc signed, without a paid Apple Developer account. That adds friction to the first launch, and it limits what can be built:

- Sharing data with a widget through an App Group is reported to need a team ID. Ideas 5 and 16 need a workaround or an account.
- Apple's larger Private Cloud Compute model needs an entitlement that Apple grants to developer accounts. Nothing here depends on it.
- iCloud sync and an iPhone app (idea 21) need an account.

## Attention

### 1 Resume card

**Size S.** When a focus session ends or is interrupted, MiniPomo asks one question: "Where did you stop, and what's next?" The answer greets you when the next session starts.

- **Why:** in four studies, people who wrote a quick plan for returning to an interrupted task carried less of it into the next one. It can take about a minute. The studies didn't test whether it speeds up the original task. [1]
- **Builds on:** the intention line and the end-of-session rating.
- **First version:** one optional text field, saved with the session.

### 2 Thought parking

**Size S.** Press a shortcut mid-focus, type "reply to Sam", press Return, and carry on. The thought is out of your head and you never left your work. At the break, the parked thoughts wait to become tasks or be thrown away.

- **Builds on:** global shortcuts and the panel.
- **First version:** capture and a list at the break. Later, the on-device model can suggest which list each one belongs in.

### 3 Flow guard

**Size M.** If you are typing steadily when the bell is due, MiniPomo waits for a natural pause of a few seconds, then tells you quietly. Overtime is counted and shown, with a limit you choose.

- **Why:** a field study of 15 developers found that prompts at natural boundaries got more engagement than prompts in the middle of work. [2] That study was about coding suggestions, not timers.
- **Builds on:** idle detection and the time extender.
- **Risk:** it could excuse skipped breaks. After two overtime sessions in a row, it should stop waiting.

### 4 Rhythm lab

**Size M.** Is 25/5 right for you? MiniPomo runs a fair test. For a few weeks it alternates classic Pomodoro, Flowtime (stop when you're ready, and the break scales with the work) and breaks you choose yourself. Then it shows which rhythm you finished more in, rated higher and drifted less in, or says plainly that there is no clear winner.

- **Why:** a study of 94 students compared exactly these three and concluded that none should be recommended over the others. Fatigue rose faster with Pomodoro. [3] If there is no best rhythm for everyone, finding yours is worth more than another preset.
- **Builds on:** ratings, drift time and extensions, all already logged.
- **First version:** Flowtime as a mode. The comparison comes second.

### 5 Live Activity

**Size M.** The running session appears as a Live Activity in the menu bar, and in the Dynamic Island on Macs that have one, with pause and extend built in.

- **Why now:** Apple's ActivityKit supports the Mac from macOS 27.3. [4]
- **Needs:** a Swift widget extension beside the Tauri app. Test it with ad-hoc signing first. The current ring stays for older versions of macOS.

### 6 Honest estimates

**Size M.** "Tasks like this usually take you 4 pomodoros, not 2." The estimate comes from your own similar tasks and gives a range.

- **Needs:** F2, and enough finished tasks to compare with. Until then it says nothing.

### 7 Breaks that adapt

**Size S.** When drift climbs, sessions end early and ratings fall, MiniPomo suggests a longer break and says why.

- **Why:** a meta-analysis found that breaks of up to 10 minutes give a small lift in energy and less fatigue. It found no clear overall effect on performance, though longer breaks helped more. [5]

### 8 Did you really rest?

**Size S.** If you spend the break at the keyboard, MiniPomo notices and says so in the report, without scolding. Over time it shows whether real breaks lead to better-rated sessions for you.

- **Builds on:** idle detection, which currently runs for focus only.

### 9 Focus forecast

**Size M.** A small "weather forecast" for your day: the two best windows for deep work, based on when you have focused well before and the gaps in your calendar.

- **Needs:** about a month of history. It should show how sure it is, and stay quiet when it isn't.
- **Builds on:** best hours and calendar access.

## On-device intelligence

These use the models built into macOS and need a Mac with Apple Intelligence. The timer never depends on them.

### 10 Ask your history

**Size M.** "When did I last work on the thesis?" "What usually derails my Mondays?" The model turns the question into a query on your local database. Every answer lists the sessions behind it, so you can check it.

- **Needs:** F2 for questions about tasks.

### 11 Drift check that understands

**Size L.** Today an app is either distracting or not. But a lecture on YouTube is work, and a video of cats is not. With your permission, MiniPomo compares the title of the window in front with your intention, on the Mac.

- **Others do this:** Focusd reads the screen on the Mac. [6] Fomi is reported to send redacted screenshots to a cloud model. [7] MiniPomo would use window titles only, never screenshots, and never store them.
- **Risk:** a wrong nudge costs more trust than a missed one. Run it silently first and measure how often it's right.

### 12 Say it, start it

**Size M.** Hold a shortcut and say "forty minutes on the budget, then a long break." MiniPomo sets the length and the intention, and starts.

- **Needs:** Apple's on-device speech framework, SpeechAnalyzer (macOS 26 or later). [8]
- **First version:** the same sentence, typed.

### 13 Morning plan

**Size L.** The coach drafts a day from your tasks, estimates, calendar gaps and forecast. You edit it and accept it. Nothing reaches your calendar without a click.

- **Needs:** F2, and ideas 6 and 9.

### 14 A coach that checks its own advice

**Size S.** The weekly reflection already ends with a suggestion. Next week, it should look back: did you try it, and did it help?

- **Builds on:** the weekly reflection. It only needs to remember the last suggestion.

## Ambient

### 15 Sound that tells the time

**Size M.** The soundscape changes slowly as the session runs: rain thins out, and light comes in near the end. You sense how much is left without looking.

- **Builds on:** the soundscape is already generated in the app, so this needs no audio files.
- **Unproven:** This comes from no study. Treat it as an experiment.

### 16 Desktop widget

**Size M.** Start a session, see today's focus and read your resume card from the desktop.

- **Needs:** the same Swift extension as idea 5, so build that first.

### 17 Siri, Spotlight and Shortcuts

**Size M.** "Start a focus session on the report" from Spotlight or Siri, using Apple's App Intents.

- **Needs:** F3, and a prototype to see how App Intents work inside a Tauri app.

## People and agents

### 18 Focus for the age of AI agents

**Size M.** Your coding agent works for 20 minutes, then pulls you out of your thoughts to say it's done. Run it through MiniPomo (`minipomo run -- <command>`) and good news waits for your next break. A failure can come through straight away if you want it to.

- **Why:** the same interruption finding as idea 3. [2] A quick search found no Mac timer built around this.
- **Needs:** F3.

### 19 A door for your assistant

**Size M.** A local MCP server, so an assistant such as Claude can start a session, park a thought or read your week, with a separate permission for each.

- **Not unique:** several Pomodoro MCP servers exist. The difference would be real history from an app you already use.
- **Risk:** history shared with a cloud assistant leaves the Mac. The permission has to say so.
- **Needs:** F3.

### 20 Quiet company

**Size L.** Work alongside a friend on the same network, with no account. You each see the other's ring and, if shared, their intention. No chat, video or leaderboard.

- **Evidence is thin:** most support for virtual coworking comes from the companies that sell it and from personal stories. [9]

### 21 iPhone and Watch companion

**Size L.** Start on the Mac, get the tap on your wrist. Your data would sync through your own iCloud.

- **Needs:** a paid developer account. It is also a second app to look after.

## Moonshots

Worth a prototype to find out if they work at all.

### 22 Workspace time travel

**Size L.** Each task remembers its workspace: apps, documents and browser tabs. Start a session on the thesis, and the thesis desk comes back.

- **Pairs with:** the resume card. One restores your thoughts, the other your windows.
- **Risk:** each app exposes this differently. Start with files and links you pin by hand.

### 23 What-if simulator

**Size L.** "What if I did deep work at 9 instead of 2?" A small model of your own patterns answers with a range.

- **Needs:** months of history, and evidence from ideas 4 and 9 that the patterns are real.

### 24 Helpers made by anyone

**Size L.** A small, sandboxed plug-in format, so others can build focus helpers without changing the app. Each declares what it can see.

- **Wait for:** people asking for it.

## Not doing

- **Sending screenshots to a cloud model.** It breaks the privacy promise.
- **Watching you through the webcam.** Too invasive for a timer.
- **Leaderboards and streaks that punish.** They reward hours logged, not work done.
- **Locks you can't escape.** An emergency always needs a way out.
- **Medical claims.** MiniPomo doesn't treat ADHD or anything else.
- **A general AI chat window.** It's one more place to drift to.

## Sources

Checked in December 2026.

1. [Leroy and Glomb on ready-to-resume plans](https://www.washington.edu/news/2018/01/16/task-interrupted-a-plan-for-returning-helps-you-move-on/), University of Washington, 2018
2. [Field study of proactive AI suggestions for developers](https://arxiv.org/html/2601.10253v1), arXiv, 2026
3. [Self-regulated, Pomodoro and Flowtime breaks compared](https://pmc.ncbi.nlm.nih.gov/articles/PMC12292963/), 2025
4. [ActivityKit documentation](https://developer.apple.com/documentation/activitykit), Apple
5. [Micro-breaks meta-analysis](https://pubmed.ncbi.nlm.nih.gov/36044424/), PLOS ONE, 2022
6. [Focusd](https://focusd.cc/)
7. [Article on Fomi](https://ubos.tech/news/fomi-ai-the-new-productivity-coach-balancing-focus-and-privacy/), a third-party write-up, not checked against Fomi itself
8. [SpeechAnalyzer](https://developer.apple.com/videos/play/wwdc2025/277/), Apple, WWDC25
9. [Virtual coworking](https://www.smithsonianmag.com/innovation/can-virtual-coworking-platforms-make-us-more-productive-180984439/), Smithsonian Magazine

Have an idea, or want to argue with the order? [Open an issue](https://github.com/ptahsohn/MiniPomo/issues/new/choose).
