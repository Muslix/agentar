use proptest::prelude::*;

use super::*;

/// The decimal numbers below 125, each padded to eight digits: 1000 bytes, almost every 8-byte
/// window distinct.
fn digits() -> String {
    let numbers: Vec<String> = (0..125).map(|number| format!("{number:08}")).collect();
    numbers.concat()
}

/// `text` with the bytes from `at` replaced by as many letters, which no digit shingle has.
fn edited(text: &str, at: usize, count: usize) -> String {
    let mut bytes = text.as_bytes().to_vec();
    bytes
        .iter_mut()
        .skip(at)
        .take(count)
        .for_each(|byte| *byte = b'x');
    String::from_utf8(bytes).unwrap()
}

/// The counts of the files of one source.
fn counts(files: &[&str]) -> Counts {
    let mut finder = Finder::default();
    for file in files {
        finder
            .add_file(&mut file.as_bytes())
            .expect("a byte slice reads without error");
    }
    finder.counts
}

#[test]
fn tiers_follow_the_difference() {
    assert_eq!(Tier::near(0, 0), Tier::New);
    assert_eq!(Tier::near(10, 10), Tier::Under10);
    assert_eq!(Tier::near(91, 100), Tier::Under10);
    assert_eq!(Tier::near(90, 100), Tier::Under30);
    assert_eq!(Tier::near(71, 100), Tier::Under30);
    assert_eq!(Tier::near(70, 100), Tier::New);
    assert_eq!(Tier::near(usize::MAX, usize::MAX), Tier::New);
}

#[test]
fn every_long_string_lands_in_one_tier() {
    const SHORT: usize = LONG - 1;
    let text = digits();
    let small = edited(&text, 400, 8);
    let big = edited(&text, 100, 150);
    let short = "s".repeat(SHORT);
    let file = format!(
        "{{\"a\":\"{text}\",\"n\":[1,true,\"{short}\"]}}\nnot JSON \"{text}\"\n\
         {{\"b\":\"{text}\"}}\n[\"{small}\",\"{big}\"]"
    );
    let counts = counts(&[&file, "", "{\"c\":\"xyz\"}\n"]);
    assert_eq!(counts.files, 3);
    assert_eq!(counts.bytes, (file.len() as u64).saturating_add(12));

    let exact = counts.tier(Tier::Exact);
    assert_eq!((exact.strings, exact.bytes), (1, 1000));
    assert_eq!((exact.zstd_alone, exact.zstd_delta), (0, 0));
    let new = counts.tier(Tier::New);
    assert_eq!((new.strings, new.bytes), (1, 1000));
    assert_eq!(new.zstd_delta, new.zstd_alone);
    assert_eq!(new.zstd_alone, compressed(text.as_bytes(), &[]).unwrap());
    for (tier, string) in [(Tier::Under10, &small), (Tier::Under30, &big)] {
        let near = counts.tier(tier);
        assert_eq!((near.strings, near.bytes), (1, 1000), "{tier:?}");
        assert_eq!(near.zstd_alone, compressed(string.as_bytes(), &[]).unwrap());
        assert!(
            near.zstd_delta.saturating_mul(2) < near.zstd_alone,
            "{tier:?}: {near:?}"
        );
    }
    let all = counts.long_strings();
    assert_eq!((all.strings, all.bytes), (4, 4000));
}

#[test]
fn a_string_is_compared_within_its_source_only() {
    let line = format!("{{\"a\":\"{}\"}}\n", digits());
    assert_eq!(counts(&[&line]).tier(Tier::New).strings, 1);
    let mut total = counts(&[&line]);
    total.merge(&counts(&[&line, &line]));
    assert_eq!(total.files, 3);
    assert_eq!(total.bytes, (line.len() as u64).saturating_mul(3));
    assert_eq!(total.tier(Tier::New).strings, 2);
    assert_eq!(total.tier(Tier::Exact).strings, 1);
}

#[test]
fn a_prefix_shrinks_what_it_holds() {
    let text = digits();
    let alone = compressed(text.as_bytes(), &[]).unwrap();
    let plain = zstd::bulk::compress(text.as_bytes(), LEVEL).unwrap();
    assert_eq!(alone, plain.len() as u64);
    // A copy: zstd drops the part of a prefix that overlaps the input in memory.
    let earlier = text.clone();
    let with_itself = compressed(text.as_bytes(), earlier.as_bytes()).unwrap();
    assert!(with_itself < 20, "{with_itself}");
}

/// A JSON line of strings from a pool of four, so that strings repeat.
fn lines() -> impl Strategy<Value = Vec<Vec<usize>>> {
    proptest::collection::vec(proptest::collection::vec(0_usize..4, 0..4), 0..6)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn tiers_add_up_to_the_long_strings(
        pool in proptest::collection::vec("[a-z ]{0,150}", 4),
        lines in lines(),
    ) {
        let mut file = String::new();
        let (mut strings, mut bytes) = (0_u64, 0_u64);
        for line in &lines {
            let picked: Vec<&String> = line.iter().map(|&index| &pool[index]).collect();
            for text in picked.iter().filter(|text| text.len() >= LONG) {
                strings = strings.saturating_add(1);
                bytes = bytes.saturating_add(text.len() as u64);
            }
            file.push_str(&serde_json::to_string(&picked).unwrap());
            file.push('\n');
        }
        let counts = counts(&[&file]);
        let all = counts.long_strings();
        prop_assert_eq!((all.strings, all.bytes), (strings, bytes));
        prop_assert!(all.zstd_delta <= all.zstd_alone);
        prop_assert_eq!(counts.bytes, file.len() as u64);
    }
}
