//! Runs the timer engine on a background thread, independent of any window.
//!
//! The thread checks the engine four times a second, writes finished phases to
//! the database and tells every window about changes:
//! - `timer://state` carries a [`Snapshot`] whenever the shown second, the phase
//!   or the play state changes;
//! - `timer://event` carries an [`EngineEvent`] when a phase ends on its own or
//!   a special break starts.

pub mod engine;

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tauri::{AppHandle, Emitter, Manager, Runtime, State};

use crate::db::{CompletedTask, Db, NewCompletedTask, StoredSession};
use engine::{Engine, SessionRecord, Snapshot, TimerConfig};

pub const STATE_EVENT: &str = "timer://state";
pub const ENGINE_EVENT: &str = "timer://event";
/// Sent after a phase is saved, with its database id, so it can be rated.
pub const RECORDED_EVENT: &str = "timer://recorded";

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Recorded {
    id: i64,
    phase: engine::Phase,
    outcome: engine::Outcome,
    intention: String,
    actual_secs: i64,
}

const TICK: Duration = Duration::from_millis(250);

/// How often a running timer is saved. A crash loses at most this much focus.
const SAVE_EVERY_MS: i64 = 10_000;

pub struct TimerService {
    engine: Mutex<Engine>,
    db: Option<Mutex<Db>>,
}

pub type SharedTimer = Arc<TimerService>;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn local_hhmm() -> String {
    chrono::Local::now().format("%H:%M").to_string()
}

impl TimerService {
    /// Starts from the timer saved in `db`, if there is one.
    pub fn new(db: Option<Db>, now: i64) -> Self {
        let engine = db
            .as_ref()
            .and_then(|db| restore(db, now))
            .unwrap_or_else(|| Engine::new(TimerConfig::default()));
        let service = Self {
            engine: Mutex::new(engine),
            db: db.map(Mutex::new),
        };
        service.save(now);
        service
    }

    /// Saves the timer so it can be restored after quitting or a crash.
    pub fn save(&self, now: i64) {
        // The database is locked first, so an older state can't be written
        // over a newer one from another thread.
        let result = self.with_db(|db| {
            let json = self.with_engine(|e| serde_json::to_string(e));
            match json {
                Ok(json) => db.save_timer(&json, now),
                Err(e) => Err(rusqlite::Error::ToSqlConversionFailure(Box::new(e))),
            }
        });
        if let (Err(e), true) = (result, self.db.is_some()) {
            eprintln!("Failed to save the timer: {e}");
        }
    }

    fn record<R: Runtime>(&self, app: &AppHandle<R>, record: Option<SessionRecord>) {
        let (Some(record), Some(db)) = (record, &self.db) else {
            return;
        };
        let id = match db.lock() {
            Ok(db) => db.insert_session(&record),
            Err(_) => return,
        };
        match id {
            Ok(id) => {
                let _ = app.emit(
                    RECORDED_EVENT,
                    Recorded {
                        id,
                        phase: record.phase,
                        outcome: record.outcome,
                        intention: record.intention,
                        actual_secs: record.actual_secs,
                    },
                );
            }
            Err(e) => eprintln!("Failed to save session: {e}"),
        }
    }

    fn with_db<T>(&self, f: impl FnOnce(&Db) -> rusqlite::Result<T>) -> Result<T, String> {
        let db = self.db.as_ref().ok_or("The database is not available")?;
        let db = db.lock().map_err(|e| e.to_string())?;
        f(&db).map_err(|e| e.to_string())
    }

    /// Runs `f` on the engine, saves any record it returns and sends the new state.
    /// Runs `f` on the engine without saving or sending anything.
    pub(crate) fn with_engine<T>(&self, f: impl FnOnce(&mut Engine) -> T) -> T {
        f(&mut self.engine.lock().expect("timer engine lock poisoned"))
    }

    pub(crate) fn apply<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        f: impl FnOnce(&mut Engine, i64) -> Option<SessionRecord>,
    ) -> Snapshot {
        let now = now_ms();
        let (slept, record, snapshot) = {
            let mut engine = self.engine.lock().expect("timer engine lock poisoned");
            let slept = engine.catch_up(now);
            let record = f(&mut engine, now);
            (slept, record, engine.snapshot(now))
        };
        welcome_back(app, slept);
        self.record(app, record);
        self.save(now);
        let _ = app.emit(STATE_EVENT, &snapshot);
        snapshot
    }
}

/// The app was called Pomodoro Lovers (bundle id `com.ptahsohn.pomodorolovers`)
/// before it became MiniPomo. macOS keys the data folder on the bundle id, so on
/// the first run under the new name copy the old history across once.
fn migrate_legacy_db(dir: &std::path::Path, path: &std::path::Path) {
    if path.exists() {
        return;
    }
    let Some(parent) = dir.parent() else { return };
    let legacy = parent
        .join("com.ptahsohn.pomodorolovers")
        .join("pomodoro-lovers.db");
    if !legacy.exists() {
        return;
    }
    // The database runs in WAL mode, so bring the journal files along too.
    for suffix in ["", "-wal", "-shm"] {
        let from = std::path::PathBuf::from(format!("{}{suffix}", legacy.display()));
        let to = std::path::PathBuf::from(format!("{}{suffix}", path.display()));
        if from.exists() {
            if let Err(e) = std::fs::copy(&from, &to) {
                eprintln!("Could not copy history from {}: {e}", from.display());
            }
        }
    }
}

/// Opens the database (if possible), registers the service and starts the clock thread.
pub fn setup<R: Runtime>(app: &AppHandle<R>) {
    let db = app
        .path()
        .app_data_dir()
        .ok()
        .and_then(|dir| {
            std::fs::create_dir_all(&dir).ok()?;
            let path = dir.join("minipomo.db");
            migrate_legacy_db(&dir, &path);
            Some(path)
        })
        .and_then(|path| match Db::open(&path) {
            Ok(db) => Some(db),
            Err(e) => {
                eprintln!("Could not open database at {}: {e}", path.display());
                None
            }
        });

    let service: SharedTimer = Arc::new(TimerService::new(db, now_ms()));
    app.manage(service.clone());

    let app = app.clone();
    thread::Builder::new()
        .name("timer".into())
        .spawn(move || run_clock(app, service))
        .expect("failed to start timer thread");
}

/// The timer from the last time the app ran, or None to start fresh.
fn restore(db: &Db, now: i64) -> Option<Engine> {
    let (json, saved_at) = db
        .load_timer()
        .unwrap_or_else(|e| {
            eprintln!("Could not read the saved timer: {e}");
            None
        })?;
    let saved: Engine = serde_json::from_str(&json)
        .map_err(|e| eprintln!("Could not restore the saved timer: {e}"))
        .ok()?;
    let (engine, record) = saved.restore(saved_at, now);
    if let Some(record) = record {
        if let Err(e) = db.insert_session(&record) {
            eprintln!("Failed to save session: {e}");
        }
    }
    Some(engine)
}

/// Saves the timer one last time as the app quits.
pub fn save_on_exit<R: Runtime>(app: &AppHandle<R>) {
    if let Some(timer) = app.try_state::<SharedTimer>() {
        timer.save(now_ms());
    }
}

/// Tells the person their focus was paused while the Mac slept.
fn welcome_back<R: Runtime>(app: &AppHandle<R>, slept_ms: Option<i64>) {
    if let Some(ms) = slept_ms {
        let minutes = ms / 60_000;
        let _ = app.emit(crate::focus::BACK_EVENT, crate::focus::Away { minutes });
    }
}

fn run_clock<R: Runtime>(app: AppHandle<R>, service: SharedTimer) {
    let mut last_sent: Option<(i64, bool, engine::Phase)> = None;
    let mut keep_awake = app_nap::Guard::default();
    let mut watch = crate::focus::Watch::default();
    let mut break_screen = crate::break_screen::BreakScreen::default();
    let mut saved_at = now_ms();

    loop {
        let now = now_ms();
        let (slept, result, snapshot) = {
            let mut engine = service.engine.lock().expect("timer engine lock poisoned");
            let slept = engine.catch_up(now);
            let result = engine.tick(now, &local_hhmm());
            (slept, result, engine.snapshot(now))
        };
        welcome_back(&app, slept);
        let changed = slept.is_some() || !result.records.is_empty();

        for record in result.records {
            service.record(&app, Some(record));
        }
        if changed || (snapshot.playing && now - saved_at >= SAVE_EVERY_MS) {
            service.save(now);
            saved_at = now;
        }

        // Shield, drift check, away detection, meeting warnings and the ring.
        watch.tick(&app, &service, &snapshot, now);
        break_screen.tick(&app, &snapshot);

        // Keep macOS from napping the app while a phase is running, so the
        // end of a phase is noticed on time even with every window hidden.
        keep_awake.set(snapshot.playing);

        let shown_second = (snapshot.remaining_ms + 999) / 1000;
        let key = (shown_second, snapshot.playing, snapshot.phase);
        if last_sent != Some(key) || !result.events.is_empty() {
            let _ = app.emit(STATE_EVENT, &snapshot);
            crate::system_tray::set_tray_title(&app, &menu_bar_title(&snapshot));
            last_sent = Some(key);
        }
        for event in &result.events {
            let _ = app.emit(ENGINE_EVENT, event);
        }

        thread::sleep(TICK);
    }
}

/// The time left while a phase runs, or "" (no text) while it is paused.
fn menu_bar_title(snapshot: &Snapshot) -> String {
    if snapshot.playing {
        menu_bar_time((snapshot.remaining_ms + 999) / 1000)
    } else {
        String::new()
    }
}

/// "mm:ss", or "h:mm:ss" from an hour up.
pub fn menu_bar_time(seconds: i64) -> String {
    let s = seconds.max(0);
    let (h, m, sec) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m:02}:{sec:02}")
    }
}

#[tauri::command]
pub fn timer_get_state(timer: State<'_, SharedTimer>) -> Snapshot {
    timer.engine.lock().expect("timer engine lock poisoned").snapshot(now_ms())
}

#[tauri::command]
pub fn timer_toggle<R: Runtime>(app: AppHandle<R>, timer: State<'_, SharedTimer>) -> Snapshot {
    timer.apply(&app, |e, now| {
        e.toggle(now);
        None
    })
}

#[tauri::command]
pub fn timer_skip<R: Runtime>(app: AppHandle<R>, timer: State<'_, SharedTimer>) -> Snapshot {
    timer.apply(&app, |e, now| e.skip(now))
}

#[tauri::command]
pub fn timer_reset<R: Runtime>(app: AppHandle<R>, timer: State<'_, SharedTimer>) -> Snapshot {
    timer.apply(&app, |e, now| e.reset(now))
}

#[tauri::command]
pub fn timer_reset_rounds<R: Runtime>(
    app: AppHandle<R>,
    timer: State<'_, SharedTimer>,
) -> Snapshot {
    timer.apply(&app, |e, now| e.reset_rounds(now))
}

#[tauri::command]
pub fn timer_set_config<R: Runtime>(
    config: TimerConfig,
    app: AppHandle<R>,
    timer: State<'_, SharedTimer>,
) -> Snapshot {
    timer.apply(&app, |e, now| {
        if e.config() == &config {
            None
        } else {
            e.set_config(config, now)
        }
    })
}

/// Adds minutes to the current phase. Refused past the extension limit.
#[tauri::command]
pub fn timer_extend<R: Runtime>(
    minutes: u32,
    app: AppHandle<R>,
    timer: State<'_, SharedTimer>,
) -> Snapshot {
    timer.apply(&app, |e, now| {
        e.extend(minutes, now);
        None
    })
}

#[tauri::command]
pub fn timer_set_intention<R: Runtime>(
    text: String,
    app: AppHandle<R>,
    timer: State<'_, SharedTimer>,
) -> Snapshot {
    timer.apply(&app, |e, _| {
        e.set_intention(&text);
        None
    })
}

#[tauri::command]
pub fn session_rate(id: i64, rating: i64, timer: State<'_, SharedTimer>) -> Result<(), String> {
    timer.with_db(|db| db.rate_session(id, rating).map(|_| ()))
}

#[tauri::command]
pub fn sessions_since(
    since_ms: i64,
    timer: State<'_, SharedTimer>,
) -> Result<Vec<StoredSession>, String> {
    timer.with_db(|db| db.sessions_since(since_ms))
}

#[tauri::command]
pub fn tasks_record_done(
    task: NewCompletedTask,
    timer: State<'_, SharedTimer>,
) -> Result<i64, String> {
    timer.with_db(|db| db.insert_completed_task(&task, now_ms()))
}

#[tauri::command]
pub fn tasks_record_undone(card_id: String, timer: State<'_, SharedTimer>) -> Result<(), String> {
    timer.with_db(|db| db.undo_completed_task(&card_id).map(|_| ()))
}

#[tauri::command]
pub fn tasks_delete_done(id: i64, timer: State<'_, SharedTimer>) -> Result<(), String> {
    timer.with_db(|db| db.delete_completed_task(id).map(|_| ()))
}

#[tauri::command]
pub fn tasks_done_since(
    since_ms: i64,
    timer: State<'_, SharedTimer>,
) -> Result<Vec<CompletedTask>, String> {
    timer.with_db(|db| db.completed_tasks_since(since_ms))
}

#[cfg(target_os = "macos")]
mod app_nap {
    use objc2::rc::Retained;
    use objc2::runtime::ProtocolObject;
    use objc2_foundation::{NSActivityOptions, NSObjectProtocol, NSProcessInfo, NSString};

    /// Holds a macOS "user initiated" activity while the timer runs. Lives on the
    /// timer thread only.
    #[derive(Default)]
    pub struct Guard(Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>);

    impl Guard {
        pub fn set(&mut self, active: bool) {
            match (active, self.0.is_some()) {
                (true, false) => {
                    let info = NSProcessInfo::processInfo();
                    let reason = NSString::from_str("Pomodoro timer is running");
                    let token = info.beginActivityWithOptions_reason(
                        NSActivityOptions::UserInitiatedAllowingIdleSystemSleep,
                        &reason,
                    );
                    self.0 = Some(token);
                }
                (false, true) => {
                    if let Some(token) = self.0.take() {
                        unsafe { NSProcessInfo::processInfo().endActivity(&token) };
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod app_nap {
    #[derive(Default)]
    pub struct Guard;
    impl Guard {
        pub fn set(&mut self, _active: bool) {}
    }
}

#[cfg(test)]
mod tests {
    use super::engine::Phase;
    use super::{menu_bar_time, menu_bar_title, TimerService};
    use crate::db::Db;

    const T0: i64 = 1_700_000_000_000;

    #[test]
    fn a_focus_phase_survives_a_restart() {
        let dir = std::env::temp_dir().join(format!("mp-restore-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.db");
        let _ = std::fs::remove_file(&path);
        let open = |now| TimerService::new(Some(Db::open(&path).unwrap()), now);

        let first = open(T0);
        first.with_engine(|e| e.play(T0));
        first.save(T0 + 10 * 60_000);
        drop(first);

        let second = open(T0 + 60 * 60_000);
        let s = second.with_engine(|e| e.snapshot(T0));
        assert_eq!((s.phase, s.playing), (Phase::StayFocus, false));
        assert_eq!(s.remaining_ms, 15 * 60_000);
        drop(second);

        // Left overnight: logged once, however often the app is opened.
        for _ in 0..2 {
            let late = open(T0 + 20 * 60 * 60_000);
            assert_eq!(late.with_engine(|e| e.snapshot(T0)).remaining_ms, 25 * 60_000);
            let rows = late.with_db(|db| db.sessions_since(0)).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!((rows[0].outcome.as_str(), rows[0].actual_secs), ("reset", 600));
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    /// The away pause gives five minutes back, so the time last shown in the
    /// menu bar is wrong from then on and has to go.
    #[test]
    fn menu_bar_time_goes_away_when_paused() {
        let mut e = super::Engine::new(super::TimerConfig::default());
        e.play(T0);
        let now = T0 + (9 * 60 + 47) * 1000;
        assert_eq!(menu_bar_title(&e.snapshot(now)), "15:13");

        e.pause_away(5 * 60_000, now);
        let paused = e.snapshot(now);
        assert_eq!(paused.remaining_ms, (20 * 60 + 13) * 1000);
        assert_eq!(menu_bar_title(&paused), "");

        e.play(now);
        assert_eq!(menu_bar_title(&e.snapshot(now)), "20:13");
    }

    #[test]
    fn formats_menu_bar_time() {
        assert_eq!(menu_bar_time(1500), "25:00");
        assert_eq!(menu_bar_time(59), "00:59");
        assert_eq!(menu_bar_time(3725), "1:02:05");
        assert_eq!(menu_bar_time(-3), "00:00");
    }
}
