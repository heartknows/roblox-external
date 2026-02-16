use log::{trace, debug};
use std::thread;

use crate::modules::aimlock;

pub mod memory;
pub mod globals;
pub mod sdk;
pub mod offsets;
pub mod overlay;
pub mod ui;
pub mod modules;

pub fn init_threads() {
    thread::spawn(aimlock::run);
}

#[macro_export]
macro_rules! dtrace {
    ($($arg:tt)*) => {
        log::trace!(target: "debug", "[{}:{}] {}", file!(), line!(), format_args!($($arg)*));
    };
}

#[macro_export]
macro_rules! ddebug {
    ($($arg:tt)*) => {
        log::debug!(target: "debug", "[{}:{}] {}", file!(), line!(), format_args!($($arg)*));
    };
}
