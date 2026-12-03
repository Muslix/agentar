//! Read by `scripts/ci.sh static`, never compiled: an inner attribute that expects a lint for a
//! whole module is counted too, also inside `cfg_attr` over several lines (the line-based check
//! for `#![allow]` and `#![expect]` does not see this one).
#![cfg_attr(
    not(test),
    expect(
        clippy::missing_errors_doc,
        reason = "counted: an inner attribute, written over several lines because this is long"
    )
)]

pub fn nothing() {}
