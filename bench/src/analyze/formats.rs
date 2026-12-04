//! Which fields hold tool outputs, per log format: read from JSON, pure.
//!
//! The built-in list is `bench/formats.json`; `bench analyze --formats <FILE>` reads another
//! file with the same layout.

use serde::Deserialize;

use super::json::Value;

/// The built-in formats, `bench/formats.json`.
pub const BUILT_IN: &str = include_str!("../../formats.json");

/// The known log formats, tried in order; the first that matches a line decides its tool
/// outputs.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Formats {
    formats: Vec<Format>,
}

/// One log format.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Format {
    /// Shown in errors about the format.
    name: String,
    /// The format matches a line that is an object with all these keys at its top level.
    detect: Vec<String>,
    /// Where in a line of the format tool outputs are.
    tool_output: Vec<Rule>,
}

/// A member of an object, at any depth, whose value is a tool output: its key is `field`,
/// and when `sibling` is given, the same object has a member `sibling`, whose value is the
/// JSON string `equals` when that is given. Keys and strings are compared as written in the
/// line, escapes included.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    field: String,
    #[serde(default)]
    sibling: Option<String>,
    #[serde(default)]
    equals: Option<String>,
}

impl Formats {
    /// Reads and checks a list of formats: every format detects at least one key, and a rule
    /// with `equals` names its `sibling`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let formats: Self = serde_json::from_str(text).map_err(|err| err.to_string())?;
        for format in &formats.formats {
            if format.detect.is_empty() {
                return Err(format!("format '{}': detect names no key", format.name));
            }
            let lonely = |rule: &Rule| rule.equals.is_some() && rule.sibling.is_none();
            if format.tool_output.iter().any(lonely) {
                return Err(format!(
                    "format '{}': a rule with equals needs a sibling",
                    format.name
                ));
            }
        }
        Ok(formats)
    }

    /// The tool output rules of the first format that matches `line`, `None` when no format
    /// matches.
    pub fn rules_for(&self, line: &Value) -> Option<&[Rule]> {
        let Value::Object(members) = line else {
            return None;
        };
        let has = |key: &String| members.iter().any(|(name, _)| *name == key.as_bytes());
        self.formats
            .iter()
            .find(|format| format.detect.iter().all(has))
            .map(|format| format.tool_output.as_slice())
    }
}

impl Rule {
    /// Whether the member `key` of `object` holds a tool output; never for a value that is
    /// not an object.
    pub fn applies(&self, key: &[u8], object: &Value) -> bool {
        let Value::Object(members) = object else {
            return false;
        };
        key == self.field.as_bytes()
            && self.sibling.as_ref().is_none_or(|sibling| {
                members.iter().any(|(name, value)| {
                    *name == sibling.as_bytes()
                    && self.equals.as_ref().is_none_or(
                        |equals| matches!(value, Value::String(text) if *text == equals.as_bytes()),
                    )
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::super::json::parse;
    use super::*;

    fn formats(text: &str) -> Formats {
        Formats::parse(text).expect("a valid list")
    }

    /// The `field` of the rules for `line`, `None` when no format matches.
    fn fields(formats: &Formats, line: &str) -> Option<Vec<String>> {
        let value = parse(line.as_bytes()).expect("valid JSON");
        let rules = formats.rules_for(&value)?;
        Some(rules.iter().map(|rule| rule.field.clone()).collect())
    }

    #[test]
    fn the_built_in_list_is_valid() {
        let built_in = formats(BUILT_IN);
        assert_eq!(built_in.formats.len(), 4);
        let claude = r#"{"type":"user","sessionId":"s"}"#;
        assert_eq!(
            fields(&built_in, claude),
            Some(vec!["toolUseResult".to_owned(), "content".to_owned()])
        );
    }

    #[test]
    fn the_first_format_with_all_keys_matches() {
        let list = formats(
            r#"{"formats": [
                {"name": "a", "detect": ["x", "y"], "tool_output": [{"field": "a"}]},
                {"name": "b", "detect": ["y"], "tool_output": [{"field": "b"}]},
                {"name": "c", "detect": ["x"], "tool_output": []}
            ]}"#,
        );
        assert_eq!(
            fields(&list, r#"{"y":1,"x":2}"#),
            Some(vec!["a".to_owned()])
        );
        assert_eq!(fields(&list, r#"{"y":1}"#), Some(vec!["b".to_owned()]));
        assert_eq!(fields(&list, r#"{"x":1}"#), Some(vec![]));
        assert_eq!(fields(&list, r#"{"z":{"x":1,"y":2}}"#), None);
        assert_eq!(fields(&list, r#"["x","y"]"#), None);
    }

    #[test]
    fn rules_look_at_the_key_and_its_siblings() {
        let list = formats(
            r#"{"formats": [{"name": "f", "detect": ["k"], "tool_output": [
                {"field": "any"},
                {"field": "present", "sibling": "marker"},
                {"field": "equal", "sibling": "type", "equals": "tool_result"}
            ]}]}"#,
        );
        let rules = list
            .rules_for(&parse(b"{\"k\":1}").expect("JSON"))
            .expect("rules");
        let applies = |key: &str, object: &str| {
            let object = parse(object.as_bytes()).expect("JSON");
            rules
                .iter()
                .any(|rule| rule.applies(key.as_bytes(), &object))
        };
        assert!(applies("any", "{}"));
        assert!(!applies("any", "[]"));
        assert!(!applies("other", "{}"));
        assert!(applies("present", r#"{"marker":null}"#));
        assert!(!applies("present", r#"{"other":null}"#));
        assert!(applies("equal", r#"{"type":"tool_result"}"#));
        assert!(!applies("equal", r#"{"type":"text"}"#));
        assert!(!applies("equal", r#"{"type":["tool_result"]}"#));
        assert!(!applies("equal", r#"{"kind":"tool_result"}"#));
    }

    #[test]
    fn invalid_lists_are_errors() {
        let error = |text: &str| Formats::parse(text).expect_err("an invalid list");
        assert!(error("{").contains("EOF"));
        assert!(error(r#"{"formats": [], "extra": 1}"#).contains("unknown field"));
        assert_eq!(
            error(r#"{"formats": [{"name": "n", "detect": [], "tool_output": []}]}"#),
            "format 'n': detect names no key"
        );
        assert_eq!(
            error(
                r#"{"formats": [{"name": "n", "detect": ["k"],
                    "tool_output": [{"field": "f", "equals": "v"}]}]}"#
            ),
            "format 'n': a rule with equals needs a sibling"
        );
    }
}
