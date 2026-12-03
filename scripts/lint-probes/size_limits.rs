// Size limits from clippy.toml: each function at the limit passes, one step over it is red.

pub fn five_arguments(one: u8, two: u8, three: u8, four: u8, five: u8) -> [u8; 5] {
    [one, two, three, four, five]
}

// lint: clippy::too_many_arguments
pub fn six_arguments(one: u8, two: u8, three: u8, four: u8, five: u8, six: u8) -> [u8; 6] {
    [one, two, three, four, five, six]
}

// Complexity 15: 1 for the function, 1 for the match, 1 for each of the 13 guards.
pub fn complexity_15(value: u8, flag: bool) -> u8 {
    match value {
        1 if flag => 1,
        2 if flag => 2,
        3 if flag => 3,
        4 if flag => 4,
        5 if flag => 5,
        6 if flag => 6,
        7 if flag => 7,
        8 if flag => 8,
        9 if flag => 9,
        10 if flag => 10,
        11 if flag => 11,
        12 if flag => 12,
        13 if flag => 13,
        _ => 0,
    }
}

// lint: clippy::cognitive_complexity
pub fn complexity_16(value: u8, flag: bool) -> u8 {
    match value {
        1 if flag => 1,
        2 if flag => 2,
        3 if flag => 3,
        4 if flag => 4,
        5 if flag => 5,
        6 if flag => 6,
        7 if flag => 7,
        8 if flag => 8,
        9 if flag => 9,
        10 if flag => 10,
        11 if flag => 11,
        12 if flag => 12,
        13 if flag => 13,
        14 if flag => 14,
        _ => 0,
    }
}

// The limit counts the lines between the braces of the body.
pub fn lines_60() -> u32 {
    let mut sum = 0_u32;
    sum = sum.wrapping_add(1);
    sum = sum.wrapping_add(2);
    sum = sum.wrapping_add(3);
    sum = sum.wrapping_add(4);
    sum = sum.wrapping_add(5);
    sum = sum.wrapping_add(6);
    sum = sum.wrapping_add(7);
    sum = sum.wrapping_add(8);
    sum = sum.wrapping_add(9);
    sum = sum.wrapping_add(10);
    sum = sum.wrapping_add(11);
    sum = sum.wrapping_add(12);
    sum = sum.wrapping_add(13);
    sum = sum.wrapping_add(14);
    sum = sum.wrapping_add(15);
    sum = sum.wrapping_add(16);
    sum = sum.wrapping_add(17);
    sum = sum.wrapping_add(18);
    sum = sum.wrapping_add(19);
    sum = sum.wrapping_add(20);
    sum = sum.wrapping_add(21);
    sum = sum.wrapping_add(22);
    sum = sum.wrapping_add(23);
    sum = sum.wrapping_add(24);
    sum = sum.wrapping_add(25);
    sum = sum.wrapping_add(26);
    sum = sum.wrapping_add(27);
    sum = sum.wrapping_add(28);
    sum = sum.wrapping_add(29);
    sum = sum.wrapping_add(30);
    sum = sum.wrapping_add(31);
    sum = sum.wrapping_add(32);
    sum = sum.wrapping_add(33);
    sum = sum.wrapping_add(34);
    sum = sum.wrapping_add(35);
    sum = sum.wrapping_add(36);
    sum = sum.wrapping_add(37);
    sum = sum.wrapping_add(38);
    sum = sum.wrapping_add(39);
    sum = sum.wrapping_add(40);
    sum = sum.wrapping_add(41);
    sum = sum.wrapping_add(42);
    sum = sum.wrapping_add(43);
    sum = sum.wrapping_add(44);
    sum = sum.wrapping_add(45);
    sum = sum.wrapping_add(46);
    sum = sum.wrapping_add(47);
    sum = sum.wrapping_add(48);
    sum = sum.wrapping_add(49);
    sum = sum.wrapping_add(50);
    sum = sum.wrapping_add(51);
    sum = sum.wrapping_add(52);
    sum = sum.wrapping_add(53);
    sum = sum.wrapping_add(54);
    sum = sum.wrapping_add(55);
    sum = sum.wrapping_add(56);
    sum = sum.wrapping_add(57);
    sum = sum.wrapping_add(58);
    sum
}

// lint: clippy::too_many_lines
pub fn lines_61() -> u32 {
    let mut sum = 0_u32;
    sum = sum.wrapping_add(1);
    sum = sum.wrapping_add(2);
    sum = sum.wrapping_add(3);
    sum = sum.wrapping_add(4);
    sum = sum.wrapping_add(5);
    sum = sum.wrapping_add(6);
    sum = sum.wrapping_add(7);
    sum = sum.wrapping_add(8);
    sum = sum.wrapping_add(9);
    sum = sum.wrapping_add(10);
    sum = sum.wrapping_add(11);
    sum = sum.wrapping_add(12);
    sum = sum.wrapping_add(13);
    sum = sum.wrapping_add(14);
    sum = sum.wrapping_add(15);
    sum = sum.wrapping_add(16);
    sum = sum.wrapping_add(17);
    sum = sum.wrapping_add(18);
    sum = sum.wrapping_add(19);
    sum = sum.wrapping_add(20);
    sum = sum.wrapping_add(21);
    sum = sum.wrapping_add(22);
    sum = sum.wrapping_add(23);
    sum = sum.wrapping_add(24);
    sum = sum.wrapping_add(25);
    sum = sum.wrapping_add(26);
    sum = sum.wrapping_add(27);
    sum = sum.wrapping_add(28);
    sum = sum.wrapping_add(29);
    sum = sum.wrapping_add(30);
    sum = sum.wrapping_add(31);
    sum = sum.wrapping_add(32);
    sum = sum.wrapping_add(33);
    sum = sum.wrapping_add(34);
    sum = sum.wrapping_add(35);
    sum = sum.wrapping_add(36);
    sum = sum.wrapping_add(37);
    sum = sum.wrapping_add(38);
    sum = sum.wrapping_add(39);
    sum = sum.wrapping_add(40);
    sum = sum.wrapping_add(41);
    sum = sum.wrapping_add(42);
    sum = sum.wrapping_add(43);
    sum = sum.wrapping_add(44);
    sum = sum.wrapping_add(45);
    sum = sum.wrapping_add(46);
    sum = sum.wrapping_add(47);
    sum = sum.wrapping_add(48);
    sum = sum.wrapping_add(49);
    sum = sum.wrapping_add(50);
    sum = sum.wrapping_add(51);
    sum = sum.wrapping_add(52);
    sum = sum.wrapping_add(53);
    sum = sum.wrapping_add(54);
    sum = sum.wrapping_add(55);
    sum = sum.wrapping_add(56);
    sum = sum.wrapping_add(57);
    sum = sum.wrapping_add(58);
    sum = sum.wrapping_add(59);
    sum
}
