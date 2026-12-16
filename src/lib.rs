pub mod cli;
pub mod control;
#[cfg(any(windows, test))]
mod discovery;
pub mod hotkey;
#[cfg(windows)]
pub mod output;
pub mod scan;
#[cfg(windows)]
pub mod windows;
