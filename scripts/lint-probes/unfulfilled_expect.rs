// An `#[expect]` that no longer fires is red: exceptions cannot outlive their reason.

#[expect(clippy::unwrap_used, reason = "nothing here unwraps")] // lint: unfulfilled_lint_expectations
pub fn nothing_to_expect(value: Option<u8>) -> u8 {
    value.unwrap_or_default()
}
