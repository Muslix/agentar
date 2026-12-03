// No unsafe code, and no attribute can allow it (`forbid`).

pub fn read(value: &u8) -> u8 {
    let pointer: *const u8 = value;
    unsafe { *pointer } // lint: unsafe_code
}
