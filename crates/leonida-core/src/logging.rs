//! One tracing setup for every binary.
//!
//! Filter with `LEONIDA_LOG` (falls back to `RUST_LOG`), e.g.
//! `LEONIDA_LOG=leonida_loader=trace,info`. Debug and trace output exist
//! only in builds with the `diagnostics` feature; a plain release build
//! logs info and above whatever the filter asks for.

use std::io::IsTerminal;

use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// The most verbose level this build can log.
const CAP: LevelFilter = if cfg!(feature = "diagnostics") {
    LevelFilter::TRACE
} else {
    LevelFilter::INFO
};

pub fn init(default_level: &str) {
    let filter = std::env::var("LEONIDA_LOG")
        .or_else(|_| std::env::var("RUST_LOG"))
        .ok()
        .and_then(|v| EnvFilter::try_new(v).ok())
        .unwrap_or_else(|| EnvFilter::new(default_level));
    let _ = tracing_subscriber::registry()
        .with(CAP)
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(true)
                .with_ansi(colours())
                .with_writer(std::io::stderr),
        )
        .try_init();
}

/// Whether stderr shows colour codes as colours. Not with `NO_COLOR` set, nor
/// into a file or a pipe, where they would be junk in the log. A console that
/// cannot read them (the legacy console, Windows before 10) prints them as
/// text, so on Windows the console is asked to read them first.
fn colours() -> bool {
    if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
        return false;
    }
    let stderr = std::io::stderr();
    stderr.is_terminal() && reads_escapes(&stderr)
}

#[cfg(windows)]
fn reads_escapes(stderr: &std::io::Stderr) -> bool {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Console::{
        ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, SetConsoleMode,
    };

    let handle = stderr.as_raw_handle();
    let mut mode = 0;
    // SAFETY: `handle` is this process's stderr and `mode` outlives the call.
    if unsafe { GetConsoleMode(handle, &mut mode) } == 0 {
        return false;
    }
    // Terminals such as mintty are pipes to Windows: GetConsoleMode fails
    // above and they get no colours.
    mode & ENABLE_VIRTUAL_TERMINAL_PROCESSING != 0
        // SAFETY: SetConsoleMode takes no pointers and fails on a console that
        // has no such mode.
        || unsafe { SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) } != 0
}

#[cfg(not(windows))]
fn reads_escapes(_: &std::io::Stderr) -> bool {
    true
}
