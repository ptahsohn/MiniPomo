//! Installs the app when it is double-clicked inside its disk image.
//!
//! `run_if_needed` is called before anything else starts. If the app is running
//! from a read-only volume (the .dmg, or the temporary place macOS runs
//! downloaded apps from), it copies itself to Applications, opens that copy and
//! quits. Otherwise it does nothing and the app starts as usual.

// Only the Mac build uses all of this; the tests run everywhere.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::cmp::Ordering;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const APP_NAME: &str = "MiniPomo.app";

/// The `.app` that holds this executable, or None for a bare dev binary.
fn enclosing_bundle(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let in_bundle = macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension()? == "app";
    in_bundle.then(|| bundle.to_path_buf())
}

/// Compares dotted versions number by number, so 1.10.0 is newer than 1.9.0.
fn compare_versions(a: &str, b: &str) -> Ordering {
    let parse = |v: &str| -> Vec<u64> {
        v.split('.')
            .map(|part| part.parse().unwrap_or(0))
            .collect()
    };
    let (mut a, mut b) = (parse(a), parse(b));
    let len = a.len().max(b.len());
    a.resize(len, 0);
    b.resize(len, 0);
    a.cmp(&b)
}

/// Whether to copy this version over what is installed. An installed copy whose
/// version can't be read is treated as broken and replaced.
fn should_copy(this_version: &str, installed: bool, installed_version: Option<&str>) -> bool {
    match installed_version {
        Some(version) if installed => compare_versions(this_version, version) == Ordering::Greater,
        _ => true,
    }
}

/// Whether this version saves a running timer when it quits, so that it can be
/// picked up again. Versions before 1.12.0 lose it.
fn keeps_timer_on_quit(version: Option<&str>) -> bool {
    version.is_some_and(|version| compare_versions(version, "1.12.0") != Ordering::Less)
}

/// Puts `source` in `dir` as MiniPomo.app. The new copy is completed next to the
/// old one before they are swapped, so a failed copy leaves the old app alone.
fn place(
    source: &Path,
    dir: &Path,
    copy: impl Fn(&Path, &Path) -> io::Result<()>,
) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let dest = dir.join(APP_NAME);
    let pid = std::process::id();
    let staged = dir.join(format!(".MiniPomo-{pid}-new.app"));
    let previous = dir.join(format!(".MiniPomo-{pid}-old.app"));

    let result = copy(source, &staged).and_then(|()| {
        let had_previous = dest.exists();
        if had_previous {
            fs::rename(&dest, &previous)?;
        }
        fs::rename(&staged, &dest).inspect_err(|_| {
            if had_previous {
                let _ = fs::rename(&previous, &dest);
            }
        })
    });

    if result.is_err() {
        let _ = fs::remove_dir_all(&staged);
    } else {
        let _ = fs::remove_dir_all(&previous);
    }
    result.map(|()| dest)
}

#[cfg(target_os = "macos")]
pub use mac::run_if_needed;

#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::process::Command;
    use std::ptr::NonNull;
    use std::time::{Duration, Instant};

    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{
        NSAlert, NSAlertFirstButtonReturn, NSApplication, NSRunningApplication,
    };
    use objc2_foundation::{ns_string, NSBundle, NSString, NSTimer};

    const BUNDLE_ID: &str = "com.ptahsohn.minipomo";
    const THIS_VERSION: &str = env!("CARGO_PKG_VERSION");

    pub fn run_if_needed() {
        let Some(source) = std::env::current_exe()
            .ok()
            .and_then(|exe| enclosing_bundle(&exe))
        else {
            return;
        };
        if !is_on_read_only_volume(&source) {
            return;
        }

        // The work runs inside a started app. Without that, dialogs can't be
        // seen by VoiceOver and other accessibility tools.
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let app = NSApplication::sharedApplication(mtm);
        let work = RcBlock::new(move |_: NonNull<NSTimer>| {
            std::process::exit(install_and_report(&source));
        });
        // SAFETY: the timer runs the block on this thread, the main one.
        unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(0.0, false, &work) };
        app.run();
    }

    /// Returns the exit code.
    fn install_and_report(source: &Path) -> i32 {
        match install(source) {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("MiniPomo could not install itself: {error}");
                alert(
                    "MiniPomo couldn't be installed",
                    &format!(
                        "{error}\n\nYou can still install it by hand: drag MiniPomo from this \
                         window to your Applications folder. If an older MiniPomo is there, \
                         move it to the Trash first."
                    ),
                    &["OK"],
                );
                1
            }
        }
    }

    fn install(source: &Path) -> io::Result<()> {
        let system = PathBuf::from("/Applications");
        let personal = std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Applications"));
        let dirs: Vec<PathBuf> = std::iter::once(system).chain(personal).collect();

        let installed_dir = dirs.iter().find(|dir| dir.join(APP_NAME).exists());
        let running = other_instances();

        if let Some(dir) = installed_dir {
            let dest = dir.join(APP_NAME);
            let version = bundle_version(&dest);
            if !should_copy(THIS_VERSION, true, version.as_deref()) {
                return open(&dest, running.is_empty());
            }
            if !running.is_empty() {
                if !confirm_update(version.as_deref()) {
                    return Ok(());
                }
                quit(&running)?;
            }
            // Update in place, so there is never a second copy elsewhere.
            return open(&place(source, dir, ditto)?, true);
        }

        // Accounts that aren't administrators can't write to /Applications, so
        // they get the Applications folder in their home folder.
        let mut result = Err(io::Error::other("No Applications folder was found."));
        for dir in &dirs {
            result = place(source, dir, ditto);
            if result.is_ok() {
                break;
            }
        }
        open(&result?, true)
    }

    /// True inside a .dmg, and also when macOS runs a downloaded app from a
    /// temporary read-only location ("app translocation").
    fn is_on_read_only_volume(path: &Path) -> bool {
        let Ok(path) = CString::new(path.as_os_str().as_bytes()) else {
            return false;
        };
        let mut info = std::mem::MaybeUninit::<libc::statfs>::uninit();
        // SAFETY: `path` is a valid C string, and `info` is only read once
        // statfs reports that it filled it in.
        unsafe {
            libc::statfs(path.as_ptr(), info.as_mut_ptr()) == 0
                && info.assume_init().f_flags & libc::MNT_RDONLY as u32 != 0
        }
    }

    /// Copies the bundle with its signature intact. The download's quarantine
    /// flag is left behind: this code only runs once the person has approved the
    /// app in macOS, and keeping the flag would make them approve it twice.
    fn ditto(from: &Path, to: &Path) -> io::Result<()> {
        let output = Command::new("/usr/bin/ditto")
            .arg("--noqtn")
            .args([from, to])
            .output()?;
        check(output)
    }

    /// `new_instance` is false when the installed app is already running, so
    /// that opening it brings its window forward.
    fn open(app: &Path, new_instance: bool) -> io::Result<()> {
        let mut command = Command::new("/usr/bin/open");
        if new_instance {
            command.arg("-n");
        }
        check(command.arg(app).output()?)
    }

    fn check(output: std::process::Output) -> io::Result<()> {
        if output.status.success() {
            return Ok(());
        }
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(io::Error::other(message))
    }

    fn bundle_version(app: &Path) -> Option<String> {
        let path = NSString::from_str(app.to_str()?);
        let bundle = NSBundle::bundleWithPath(&path)?;
        let value =
            bundle.objectForInfoDictionaryKey(ns_string!("CFBundleShortVersionString"))?;
        Some(value.downcast_ref::<NSString>()?.to_string())
    }

    fn other_instances() -> Vec<Retained<NSRunningApplication>> {
        let own_pid = std::process::id() as i32;
        let id = NSString::from_str(BUNDLE_ID);
        NSRunningApplication::runningApplicationsWithBundleIdentifier(&id)
            .iter()
            .filter(|app| app.processIdentifier() != own_pid)
            .collect()
    }

    fn quit(apps: &[Retained<NSRunningApplication>]) -> io::Result<()> {
        for app in apps {
            app.terminate();
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        // Signal 0 only asks whether the process still exists.
        while apps
            .iter()
            .any(|app| unsafe { libc::kill(app.processIdentifier(), 0) } == 0)
        {
            if Instant::now() > deadline {
                return Err(io::Error::other(
                    "MiniPomo is still running. Quit it from the menu bar and try again.",
                ));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }

    fn confirm_update(running_version: Option<&str>) -> bool {
        let timer = if keeps_timer_on_quit(running_version) {
            "A focus that is running now will be paused, ready to continue."
        } else {
            "A timer that is running now will be lost."
        };
        alert(
            &format!("Update MiniPomo to {THIS_VERSION}?"),
            &format!("MiniPomo is open and will quit to update. {timer}"),
            &["Update", "Cancel"],
        )
    }

    /// Shows a dialog and returns whether the first button was chosen.
    fn alert(title: &str, text: &str, buttons: &[&str]) -> bool {
        let Some(mtm) = MainThreadMarker::new() else {
            return false;
        };
        let app = NSApplication::sharedApplication(mtm);
        #[allow(deprecated)]
        app.activateIgnoringOtherApps(true);

        let alert = NSAlert::new(mtm);
        alert.setMessageText(&NSString::from_str(title));
        alert.setInformativeText(&NSString::from_str(text));
        for button in buttons {
            alert.addButtonWithTitle(&NSString::from_str(button));
        }
        alert.runModal() == NSAlertFirstButtonReturn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder with a "new" app to install and an empty Applications.
    fn sandbox(name: &str) -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("minipomo-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let source = root.join("dmg").join(APP_NAME);
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("version"), "new").unwrap();
        (source, root.join("Applications"))
    }

    fn copy(from: &Path, to: &Path) -> io::Result<()> {
        fs::create_dir_all(to)?;
        fs::copy(from.join("version"), to.join("version")).map(|_| ())
    }

    fn add_old_app(dir: &Path) {
        fs::create_dir_all(dir.join(APP_NAME)).unwrap();
        fs::write(dir.join(APP_NAME).join("version"), "old").unwrap();
    }

    fn installed(dir: &Path) -> String {
        fs::read_to_string(dir.join(APP_NAME).join("version")).unwrap()
    }

    fn entries(dir: &Path) -> usize {
        fs::read_dir(dir).unwrap().count()
    }

    #[test]
    fn finds_the_bundle_around_the_executable() {
        assert_eq!(
            enclosing_bundle(Path::new(
                "/Volumes/MiniPomo/MiniPomo.app/Contents/MacOS/minipomo"
            )),
            Some(PathBuf::from("/Volumes/MiniPomo/MiniPomo.app"))
        );
        assert_eq!(
            enclosing_bundle(Path::new("/src/target/debug/minipomo")),
            None
        );
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert_eq!(compare_versions("1.10.0", "1.9.9"), Ordering::Greater);
        assert_eq!(compare_versions("1.12", "1.12.0"), Ordering::Equal);
        assert_eq!(compare_versions("1.11.1", "1.12.0"), Ordering::Less);
    }

    #[test]
    fn copies_only_when_missing_older_or_unreadable() {
        assert!(should_copy("1.12.0", false, None));
        assert!(should_copy("1.12.0", true, Some("1.11.1")));
        assert!(should_copy("1.12.0", true, None));
        assert!(!should_copy("1.12.0", true, Some("1.12.0")));
        assert!(!should_copy("1.12.0", true, Some("1.13.0")));
    }

    #[test]
    fn only_old_versions_lose_a_running_timer() {
        assert!(!keeps_timer_on_quit(None));
        assert!(!keeps_timer_on_quit(Some("1.11.1")));
        assert!(keeps_timer_on_quit(Some("1.12.0")));
        assert!(keeps_timer_on_quit(Some("1.13.0")));
    }

    #[test]
    fn installs_into_a_folder_that_does_not_exist_yet() {
        let (source, dir) = sandbox("fresh");
        assert_eq!(place(&source, &dir, copy).unwrap(), dir.join(APP_NAME));
        assert_eq!(installed(&dir), "new");
        assert_eq!(entries(&dir), 1);
    }

    #[test]
    fn replaces_an_older_copy_and_leaves_nothing_behind() {
        let (source, dir) = sandbox("replace");
        add_old_app(&dir);
        place(&source, &dir, copy).unwrap();
        assert_eq!(installed(&dir), "new");
        assert_eq!(entries(&dir), 1);
    }

    #[test]
    fn a_failed_copy_keeps_the_old_app() {
        let (source, dir) = sandbox("failed");
        add_old_app(&dir);
        let half_copy = |from: &Path, to: &Path| {
            copy(from, to)?;
            Err(io::Error::other("disk full"))
        };
        assert!(place(&source, &dir, half_copy).is_err());
        assert_eq!(installed(&dir), "old");
        assert_eq!(entries(&dir), 1);
    }
}
