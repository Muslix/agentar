//! Read by `scripts/ci.sh static`, never compiled: a file marked `#![cfg(test)]` is test code
//! as a whole, so the lint exception count finds nothing here.
#![cfg(test)]

#[expect(clippy::too_many_arguments, reason = "test code")]
pub fn helper() {}
