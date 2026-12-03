// Clock and environment are inputs from outside: outside the edge module of a binary they
// are passed in, never read.

use std::ffi::OsString;
use std::time::{Instant, SystemTime};

pub fn wall_clock() -> SystemTime {
    SystemTime::now() // lint: clippy::disallowed_methods
}

pub fn monotonic_clock() -> Instant {
    Instant::now() // lint: clippy::disallowed_methods
}

pub fn variable() -> Option<String> {
    std::env::var("HOME").ok() // lint: clippy::disallowed_methods
}

pub fn variable_os() -> Option<OsString> {
    std::env::var_os("HOME") // lint: clippy::disallowed_methods
}
