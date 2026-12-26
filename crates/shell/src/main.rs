#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod acts;
mod app;
mod clips;
mod drop;
mod guard;
mod icons;
mod input;
mod install;
mod jobs;
mod layout;
mod overlay;
mod pick;
mod render;
mod search;
mod state;
mod surface;
mod take;
mod ui;
mod uia;
mod update;
mod views;
mod win;

use smooth_platform::{keys, taskbar, tray, util, wins};
use std::time::{Duration, Instant};
use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows::Win32::UI::HiDpi::*;

const HELP: &str = "smoother-ui [option]
  (nothing)     start, automatically replacing any active running version
  --try         start beside the Windows taskbar: nothing is hidden, no keys are taken
  --quit        end all running copies
  --restore     bring the Windows taskbar back
  --install     copy to your programs, with a shortcut
  --uninstall   remove that copy
  --version";

/// How long to wait for Explorer where there is nothing else to do.
const PATIENCE: Duration = Duration::from_secs(2);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map_or("", |s| s.as_str());
    let first = arg(0);
    if matches!(first, "--render" | "--help" | "-h" | "/?" | "--version") {
        // A program without a console can still write to the one it was started from.
        let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
    let end = |r: windows::core::Result<()>| {
        if let Err(e) = r {
            install::failed(&e);
            std::process::exit(1);
        }
    };
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    smooth_core::i18n::set_polish(util::system_look().polish);
    match first {
        "" | "--try" => run(first == "--try"),
        "--render" => {
            if let Err(e) = render::run(&args[1..]) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        "--guard" => guard::detach(arg(1).parse().unwrap_or(0)),
        "--watch" => guard::watch(arg(1).parse().unwrap_or(0)),
        "--handover" => update::hand_over(arg(1).parse().unwrap_or(0), arg(2), &args[3.min(args.len())..]),
        "--restore" => taskbar::restore(),
        "--quit" => {
            // Come back only when every running copy is gone, so whatever follows starts cleanly.
            for pid in win::call_all(win::Call::Quit, true) {
                guard::ended(pid, Duration::from_secs(10));
            }
        }
        "--install" => end(install::install()),
        "--uninstall" => end(install::uninstall()),
        "--claude-statusline" => install::claude_line(),
        "--version" => println!("{} {}", smooth_core::APP, env!("CARGO_PKG_VERSION")),
        "--help" | "-h" | "/?" => println!("{HELP}"),
        other => {
            eprintln!("unknown option: {other}\n{HELP}");
            std::process::exit(2);
        }
    }
}

/// Gracefully close any already-running Smooth / Smoother UI instances and acquire the
/// single-instance mutex so launching a new executable always replaces active copies cleanly
/// without doubling up.
fn replace_existing(hands_off: bool) -> bool {
    let stop_all = |wait: Duration| {
        for pid in win::call_all(win::Call::Quit, !hands_off) {
            if !guard::ended(pid, wait) {
                wins::end(pid);
                let _ = guard::ended(pid, Duration::from_secs(2));
            }
        }
    };
    stop_all(Duration::from_secs(5));
    let since = Instant::now();
    while !guard::alone() {
        stop_all(Duration::from_secs(3));
        if since.elapsed() > Duration::from_secs(10) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    true
}

fn run(trial: bool) {
    let var = |k: &str| std::env::var(k).ok();
    let hands_off = var("SMOOTH_TEST").is_some();
    if !replace_existing(hands_off) {
        return;
    }
    let screens = var("SMOOTH_SCREEN").map_or(0, |s| s.split(',').filter_map(|n| n.trim().parse::<u32>().ok()).filter(|n| *n < 32).fold(0, |bits, n| bits | 1 << n));
    let how = app::Run { trial, hands_off, screens };
    if !trial {
        // A copy that did not end properly may have left the taskbar hidden.
        taskbar::give_back(PATIENCE);
        guard::start();
    }
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        let text = format!("{} {}\n{p}\n{}\n", smooth_core::APP, env!("CARGO_PKG_VERSION"), std::backtrace::Backtrace::force_capture());
        let _ = std::fs::write(util::data_dir().join("crash.txt"), text);
        before(p);
    }));
    let cleanup = || {
        keys::stop();
        tray::stop();
        wins::stop();
        pick::stop();
    };
    match std::panic::catch_unwind(|| app::start(how)) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            cleanup();
            taskbar::give_back(PATIENCE);
            install::failed(&e);
            std::process::exit(1);
        }
        Err(_) => {
            cleanup();
            taskbar::give_back(PATIENCE);
            std::process::exit(guard::PANIC as i32);
        }
    }
}
