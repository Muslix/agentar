//! Test sets by name: what `fetch` and `run` share.

/// A test set name has only lowercase letters, digits and `-`, so `testdata/<name>/`,
/// `bench/testsets/<name>.csv` and `results/<date>-<name>/` stay inside their directories.
pub fn check_name(name: &str) -> Result<(), String> {
    let safe = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    if name.is_empty() || !name.bytes().all(safe) {
        return Err(format!(
            "test set name '{name}' must be lowercase letters, digits and '-'"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_stay_inside_their_directories() {
        for good in ["public-agents", "fixtures", "set-2"] {
            assert_eq!(check_name(good), Ok(()), "{good}");
        }
        for bad in ["", "Upper", "a_b", "../x", "a/b", "a.b", "a b"] {
            assert!(check_name(bad).is_err(), "{bad:?}");
        }
    }
}
