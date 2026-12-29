//! A lightweight watchdog process that waits for the main shell to exit and guarantees
//! the native Windows taskbar is restored cleanly.
use smooth_core::config::Config;
use smooth_platform::{taskbar, util};
use std::process::Command;
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::time::Duration;
use windows::core::HSTRING;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;

/// Exit code used when the shell unwinds from a panic.
pub const PANIC: u32 = 101;

/// Manual-reset Win32 event signaled by the main process during a clean shutdown.
static CLEAN_EXIT: AtomicIsize = AtomicIsize::new(0);

/// Spawn the taskbar recovery watchdog directly for the current process.
/// Avoids double-fork orphan spawning and detached console flags that trigger AV heuristics.
pub fn start() {
    prepare_clean_exit();
    if let Ok(exe) = std::env::current_exe() {
        let _ = Command::new(exe).args(["--watch", &std::process::id().to_string()]).spawn();
    }
}

/// Backwards-compatible entrypoint for `--guard <pid>`; watches directly without re-spawning.
pub fn detach(pid: u32) {
    watch(pid);
}

/// Signal to the watchdog that the main process is exiting intentionally.
pub fn mark_clean_exit() {
    let raw = CLEAN_EXIT.load(Relaxed);
    if raw != 0 {
        unsafe {
            let _ = SetEvent(HANDLE(raw as _));
        }
    }
}

/// Wait for the main process to end and restore the Windows taskbar if needed.
pub fn watch(pid: u32) {
    if pid == 0 {
        return taskbar::restore();
    }
    let clean_event = unsafe { OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, false, &exit_event_name()).ok() };
    let code = unsafe {
        let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            if let Some(ev) = clean_event {
                let _ = CloseHandle(ev);
            }
            return taskbar::restore();
        };
        let started = util::now();
        WaitForSingleObject(p, INFINITE);
        let mut code = 0;
        let _ = GetExitCodeProcess(p, &mut code);
        let _ = CloseHandle(p);
        (code, util::now() - started)
    };
    let clean = clean_event.is_some_and(|ev| unsafe {
        let signaled = WaitForSingleObject(ev, 0) == WAIT_OBJECT_0;
        let _ = CloseHandle(ev);
        signaled
    });
    // Another copy may already be running and managing the taskbar.
    if !running() {
        taskbar::restore();
    }
    let second = Duration::from_secs(1);
    std::thread::sleep(second * 2);
    taskbar::settle();

    // Automatically relaunch after any unexpected crash or termination (unless it failed within
    // the first 10s, which prevents a crash loop, or another copy is already running).
    // Intentional exits (Quit, update handover, Windows shutdown/logoff) signal `clean` and never restart.
    let (_code, lived) = code;
    let crashed = !clean && !running() && lived > 10;
    if crashed && Config::load(&util::data_dir().join("config.toml")).general.auto_restart {
        if let Ok(exe) = std::env::current_exe() {
            let _ = Command::new(exe).spawn();
        }
        return;
    }

    // Explorer itself may be restarting. Keep trying to restore the taskbar until it succeeds
    // or another instance takes over.
    for _ in 0..600 {
        if !taskbar::hidden() || running() {
            break;
        }
        std::thread::sleep(second);
        taskbar::restore();
        if !taskbar::hidden() {
            std::thread::sleep(second * 2);
            taskbar::settle();
        }
    }
}

fn hash_dir() -> u64 {
    util::data_dir().to_string_lossy().to_lowercase().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}

/// Each data folder has its own instance mutex.
fn name() -> HSTRING {
    HSTRING::from(format!("Local\\SmoothShell-{:016x}", hash_dir()))
}

fn exit_event_name() -> HSTRING {
    HSTRING::from(format!("Local\\SmoothShell-Exit-{:016x}", hash_dir()))
}

fn prepare_clean_exit() {
    unsafe {
        if let Ok(ev) = CreateEventW(None, true, false, &exit_event_name()) {
            let _ = ResetEvent(ev);
            let old = CLEAN_EXIT.swap(ev.0 as isize, Relaxed);
            if old != 0 {
                let _ = CloseHandle(HANDLE(old as _));
            }
        }
    }
}

fn running() -> bool {
    unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &name()).map(|m| CloseHandle(m)).is_ok() }
}

/// `true` when this is the only instance using this data folder.
pub fn alone() -> bool {
    unsafe {
        let Ok(m) = CreateMutexW(None, false, &name()) else { return false };
        // Kept open until the process ends, but not if it belongs to somebody else: it would outlive them.
        let ours = GetLastError() != ERROR_ALREADY_EXISTS;
        if !ours {
            let _ = CloseHandle(m);
        }
        ours
    }
}

/// Wait for a process to end, but not for longer than `time`.
pub fn ended(pid: u32, time: Duration) -> bool {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return true };
        let gone = WaitForSingleObject(p, time.as_millis() as u32) == WAIT_OBJECT_0;
        let _ = CloseHandle(p);
        gone
    }
}
