//! Full screen break: while a break runs, the main window covers the screen.
//!
//! The timer thread drives this, not the page. The app usually lives in the
//! menu bar with its window hidden, and macOS may suspend a hidden page, so the
//! page can't be relied on to notice that a break started.
//!
//! On macOS the window is resized over the whole screen instead of using the
//! system's own full screen mode. That mode does nothing for a hidden window
//! and can't cover another app that is in full screen.

use std::sync::Mutex;

use tauri::{AppHandle, Manager, Runtime, WebviewWindow};

use crate::popover;
use crate::timer::engine::{Phase, Snapshot};

static ENABLED: Mutex<bool> = Mutex::new(false);

#[tauri::command]
pub fn set_fullscreen_break(enabled: bool) {
    *ENABLED.lock().unwrap() = enabled;
}

/// A paused break gives the screen back, so the person is never stuck behind a
/// countdown that isn't moving.
fn wanted(enabled: bool, snapshot: &Snapshot) -> bool {
    enabled && snapshot.playing && snapshot.phase != Phase::StayFocus
}

/// Lives on the timer thread and covers or uncovers the screen as breaks come
/// and go.
#[derive(Default)]
pub struct BreakScreen {
    covering: bool,
}

impl BreakScreen {
    pub fn tick<R: Runtime>(&mut self, app: &AppHandle<R>, snapshot: &Snapshot) {
        let want = wanted(*ENABLED.lock().unwrap(), snapshot);
        if want == self.covering {
            return;
        }
        let handle = app.clone();
        let sent = app.run_on_main_thread(move || {
            let Some(window) = handle.get_webview_window(popover::MAIN_LABEL) else {
                return;
            };
            if want {
                enter(&handle, &window);
            } else {
                leave(&handle, &window);
            }
        });
        match sent {
            Ok(()) => self.covering = want,
            Err(e) => eprintln!("Could not change the full screen break: {e}"),
        }
    }
}

/// Where the window was when the break started, to put it back there.
#[derive(Clone, Copy, PartialEq)]
enum Before {
    Hidden,
    Minimized,
    Open,
}

struct Saved {
    before: Before,
    /// None when the window already filled the screen.
    look: Option<cover::Look>,
}

static SAVED: Mutex<Option<Saved>> = Mutex::new(None);

fn enter<R: Runtime>(app: &AppHandle<R>, window: &WebviewWindow<R>) {
    let before = if window.is_minimized().unwrap_or(false) {
        let _ = window.unminimize();
        Before::Minimized
    } else if window.is_visible().unwrap_or(false) {
        Before::Open
    } else {
        Before::Hidden
    };

    popover::hide(app);
    // The person may have put the window in full screen themselves.
    let look = if window.is_fullscreen().unwrap_or(false) {
        None
    } else {
        // Only an app without a Dock icon may draw over another app's full screen.
        popover::set_in_dock(app, false);
        cover::cover(window)
    };
    *SAVED.lock().unwrap() = Some(Saved { before, look });

    let _ = window.show();
    let _ = window.set_focus();
}

fn leave<R: Runtime>(app: &AppHandle<R>, window: &WebviewWindow<R>) {
    let Some(saved) = SAVED.lock().unwrap().take() else {
        return;
    };
    // Someone may have hidden the window during the break: leave it hidden.
    let visible = window.is_visible().unwrap_or(false);
    let put_away = saved.before == Before::Hidden || !visible;
    if put_away {
        popover::hide_main(app);
    }
    if let Some(look) = saved.look {
        cover::uncover(window, look);
    }
    if !put_away {
        popover::set_in_dock(app, true);
        if saved.before == Before::Minimized {
            let _ = window.minimize();
        }
    }
}

#[cfg(target_os = "macos")]
mod cover {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSApplication, NSApplicationPresentationOptions, NSEvent, NSFloatingWindowLevel, NSScreen,
        NSWindow, NSWindowCollectionBehavior, NSWindowLevel, NSWindowStyleMask,
    };
    use objc2_foundation::NSRect;
    use tauri::{Runtime, WebviewWindow};

    pub struct Look {
        frame: NSRect,
        style: NSWindowStyleMask,
        level: NSWindowLevel,
        spaces: NSWindowCollectionBehavior,
        presentation: NSApplicationPresentationOptions,
        movable: bool,
    }

    fn with_window<R: Runtime, T>(
        window: &WebviewWindow<R>,
        f: impl FnOnce(&NSWindow, MainThreadMarker) -> T,
    ) -> Option<T> {
        let mtm = MainThreadMarker::new()?;
        let ptr = window.ns_window().ok()? as *const NSWindow;
        // SAFETY: Tauri owns the window and keeps it alive while `window` exists,
        // and we are on the main thread.
        let ns_window = unsafe { ptr.as_ref() }?;
        Some(f(ns_window, mtm))
    }

    /// Changing the style drops keyboard focus from the page; keep it there.
    fn set_style(window: &NSWindow, style: NSWindowStyleMask) {
        let responder = window.firstResponder();
        window.setStyleMask(style);
        window.makeFirstResponder(responder.as_deref());
    }

    /// The screen the person is using: the one with the pointer on it.
    fn active_screen(mtm: MainThreadMarker) -> Option<NSRect> {
        let p = NSEvent::mouseLocation();
        NSScreen::screens(mtm)
            .iter()
            .map(|s| s.frame())
            .find(|f| {
                (f.origin.x..=f.origin.x + f.size.width).contains(&p.x)
                    && (f.origin.y..=f.origin.y + f.size.height).contains(&p.y)
            })
            .or_else(|| NSScreen::mainScreen(mtm).map(|s| s.frame()))
    }

    pub fn cover<R: Runtime>(window: &WebviewWindow<R>) -> Option<Look> {
        with_window(window, |w, mtm| {
            let screen = active_screen(mtm)?;
            let app = NSApplication::sharedApplication(mtm);
            let look = Look {
                frame: w.frame(),
                style: w.styleMask(),
                level: w.level(),
                spaces: w.collectionBehavior(),
                presentation: app.presentationOptions(),
                movable: w.isMovable(),
            };
            // The menu bar still appears when the pointer touches the top edge,
            // which keeps the MiniPomo panel within reach.
            app.setPresentationOptions(
                NSApplicationPresentationOptions::AutoHideDock
                    | NSApplicationPresentationOptions::AutoHideMenuBar,
            );
            w.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::FullScreenAuxiliary,
            );
            set_style(w, NSWindowStyleMask::Borderless);
            w.setMovable(false);
            w.setLevel(NSFloatingWindowLevel);
            w.setFrame_display(screen, true);
            Some(look)
        })
        .flatten()
    }

    pub fn uncover<R: Runtime>(window: &WebviewWindow<R>, look: Look) {
        with_window(window, |w, mtm| {
            NSApplication::sharedApplication(mtm).setPresentationOptions(look.presentation);
            set_style(w, look.style);
            w.setMovable(look.movable);
            w.setLevel(look.level);
            w.setCollectionBehavior(look.spaces);
            w.setFrame_display(look.frame, true);
        });
    }
}

#[cfg(not(target_os = "macos"))]
mod cover {
    use tauri::{Runtime, WebviewWindow};

    pub struct Look;

    pub fn cover<R: Runtime>(window: &WebviewWindow<R>) -> Option<Look> {
        window.set_fullscreen(true).ok().map(|_| Look)
    }

    pub fn uncover<R: Runtime>(window: &WebviewWindow<R>, _look: Look) {
        let _ = window.set_fullscreen(false);
    }
}

#[cfg(test)]
mod tests {
    use super::wanted;
    use crate::timer::engine::{Engine, Phase, TimerConfig};

    const T0: i64 = 1_700_000_000_000;

    #[test]
    fn covers_the_screen_only_while_a_break_runs() {
        let mut e = Engine::new(TimerConfig::default());
        e.play(T0);
        assert!(!wanted(true, &e.snapshot(T0)), "focus");

        e.skip(T0);
        let on_break = e.snapshot(T0);
        assert_eq!((on_break.phase, on_break.playing), (Phase::ShortBreak, true));
        assert!(wanted(true, &on_break), "break");
        assert!(!wanted(false, &on_break), "setting off");

        e.toggle(T0);
        assert!(!wanted(true, &e.snapshot(T0)), "paused break");
    }
}
