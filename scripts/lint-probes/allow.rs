// An exception is `#[expect(clippy::…, reason = "…")]` on the item. `#[allow]` is red even
// with a reason (an allow that is no longer needed would go unnoticed); `#[expect]` without a
// reason is red too.

#[allow(clippy::unwrap_used, reason = "an allow is red")] // lint: clippy::allow_attributes
pub fn allowed(value: Option<u8>) -> u8 {
    value.unwrap()
}

#[expect(clippy::unwrap_used)] // lint: clippy::allow_attributes_without_reason
pub fn expected_without_reason(value: Option<u8>) -> u8 {
    value.unwrap()
}
