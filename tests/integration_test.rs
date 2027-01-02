use serde_json::Value;
use sort_package_json::{Indent, SortOptions, sort_package_json_with_options};
use std::fs;

fn sort(s: &str) -> String {
    let options = SortOptions::new().with_sort_scripts(true);
    sort_package_json_with_options(s, &options).expect("Failed to parse package.json")
}

#[test]
fn test_sort_package_json() {
    let input = fs::read_to_string("tests/fixtures/package.json").expect("Failed to read fixture");
    let result = sort(&input);
    insta::assert_snapshot!(result);
}

#[test]
fn test_idempotency() {
    let input = fs::read_to_string("tests/fixtures/package.json").expect("Failed to read fixture");
    let first_sort = sort(&input);
    let second_sort = sort(&first_sort);
    assert_eq!(first_sort, second_sort, "Sorting should be idempotent");
}

#[test]
fn test_size_limit_preservation() {
    let input = r#"{
  "$schema": "https://json.schemastore.org/package.json",
  "name": "test",
  "version": "1.0.0",
  "size-limit": [
    {
      "name": "useQuery only from source",
      "path": "src/index.ts",
      "import": "{ useQuery, PiniaColada }",
      "ignore": ["vue", "pinia", "@vue/devtools-api"]
    }
  ]
}"#;

    let result = sort(input);
    let parsed: Value = serde_json::from_str(&result).expect("Failed to parse result");

    // Check that size-limit field exists
    assert!(parsed.get("size-limit").is_some(), "size-limit field should exist");

    // Check that it's an array
    let size_limit = parsed.get("size-limit").unwrap();
    assert!(size_limit.is_array(), "size-limit should be an array");

    // Check that the array has one element
    let size_limit_array = size_limit.as_array().unwrap();
    assert_eq!(size_limit_array.len(), 1, "size-limit should have 1 element");

    // Check that the element is an object with expected properties
    let first_entry = &size_limit_array[0];
    assert!(first_entry.is_object(), "size-limit entry should be an object");
    assert_eq!(first_entry.get("name").and_then(|v| v.as_str()), Some("useQuery only from source"));
    assert_eq!(first_entry.get("path").and_then(|v| v.as_str()), Some("src/index.ts"));
    assert_eq!(
        first_entry.get("import").and_then(|v| v.as_str()),
        Some("{ useQuery, PiniaColada }")
    );

    // Check that the ignore array is preserved
    let ignore = first_entry.get("ignore").unwrap();
    assert!(ignore.is_array(), "ignore should be an array");
    let ignore_array = ignore.as_array().unwrap();
    assert_eq!(ignore_array.len(), 3, "ignore should have 3 elements");
}

#[test]
fn test_utf8_bom_preservation() {
    // Test case based on https://github.com/vitejs/vite/blob/main/playground/resolve/utf8-bom-package/package.json
    const BOM: char = '\u{FEFF}';

    // Test 1: Files with BOM preserve it
    let input =
        fs::read_to_string("tests/fixtures/package-bom.json").expect("Failed to read BOM fixture");
    assert!(input.starts_with(BOM), "Fixture should have BOM");

    let result = sort(&input);
    assert!(result.starts_with(BOM), "BOM should be preserved in output");

    let json_without_bom = &result[BOM.len_utf8()..];
    let parsed: Value =
        serde_json::from_str(json_without_bom).expect("Output should be valid JSON after BOM");
    assert_eq!(parsed.get("name").and_then(|v| v.as_str()), Some("@vitejs/test-utf8-bom-package"));

    // Test 2: Files without BOM don't get BOM added
    let input_no_bom = r#"{"version": "1.0.0", "name": "test"}"#;
    let result_no_bom = sort(input_no_bom);
    assert!(!result_no_bom.starts_with(BOM), "BOM should not be added if not present");

    // Test 3: Idempotency - sorting twice produces same result
    let second_sort = sort(&result);
    assert_eq!(result, second_sort, "Sorting BOM files should be idempotent");
}

#[test]
fn test_json_representation_edge_cases() {
    let input = r#"{
  "version": "first",
  "description": "line\n\u0061",
  "name": "pkg",
  "version": "last",
  "nested": { "duplicate": 1, "duplicate": 2 },
  "number": 1e+01
}"#;

    let pretty = sort_package_json_with_options(input, &SortOptions::new()).unwrap();
    assert_eq!(
        pretty,
        "{\n  \"name\": \"pkg\",\n  \"version\": \"last\",\n  \"description\": \"line\\na\",\n  \"nested\": {\n    \"duplicate\": 2\n  },\n  \"number\": 10.0\n}\n"
    );

    let compact =
        sort_package_json_with_options(input, &SortOptions::new().with_pretty(false)).unwrap();
    assert_eq!(
        compact,
        r#"{"name":"pkg","version":"last","description":"line\na","nested":{"duplicate":2},"number":10.0}"#
    );
}

#[test]
fn test_custom_indent_tab() {
    let input = r#"{"version":"1.0.0","name":"example"}"#;
    let result =
        sort_package_json_with_options(input, &SortOptions::new().with_indent(Indent::Tab))
            .unwrap();
    assert_eq!(result, "{\n\t\"name\": \"example\",\n\t\"version\": \"1.0.0\"\n}\n");
}

#[test]
fn test_custom_indent_four_spaces() {
    let input = r#"{"version":"1.0.0","name":"example"}"#;
    let result =
        sort_package_json_with_options(input, &SortOptions::new().with_indent(Indent::Spaces(4)))
            .unwrap();
    assert_eq!(result, "{\n    \"name\": \"example\",\n    \"version\": \"1.0.0\"\n}\n");
}

#[test]
fn test_custom_indent_nested() {
    let input = r#"{"dependencies":{"b":"2","a":"1"},"name":"pkg"}"#;
    let result =
        sort_package_json_with_options(input, &SortOptions::new().with_indent(Indent::Tab))
            .unwrap();
    assert_eq!(
        result,
        "{\n\t\"name\": \"pkg\",\n\t\"dependencies\": {\n\t\t\"a\": \"1\",\n\t\t\"b\": \"2\"\n\t}\n}\n"
    );
}

#[test]
fn test_custom_indent_default_unchanged() {
    let input = r#"{"version":"1.0.0","name":"example"}"#;
    let with_default = sort_package_json_with_options(input, &SortOptions::new()).unwrap();
    let with_explicit =
        sort_package_json_with_options(input, &SortOptions::new().with_indent(Indent::Spaces(2)))
            .unwrap();
    assert_eq!(with_default, with_explicit);
}

#[test]
fn test_custom_indent_ignored_when_not_pretty() {
    let input = r#"{"version":"1.0.0","name":"example"}"#;
    let result = sort_package_json_with_options(
        input,
        &SortOptions::new().with_pretty(false).with_indent(Indent::Tab),
    )
    .unwrap();
    assert_eq!(result, r#"{"name":"example","version":"1.0.0"}"#);
}

#[test]
fn test_custom_indent_space_width_bounds() {
    let input = r#"{"name":"example"}"#;
    for width in [0, 1, u8::MAX] {
        let options = SortOptions::new().with_indent(Indent::Spaces(width));
        let result = sort_package_json_with_options(input, &options).unwrap();
        let indent = " ".repeat(usize::from(width));
        assert_eq!(result, format!("{{\n{indent}\"name\": \"example\"\n}}\n"));
    }
}

#[test]
fn test_options_are_const_and_copy() {
    const OPTIONS: SortOptions =
        SortOptions::new().with_pretty(true).with_sort_scripts(true).with_indent(Indent::Tab);

    let input = r#"{"scripts":{"test":"vitest","build":"tsup"}}"#;
    let expected =
        "{\n\t\"scripts\": {\n\t\t\"build\": \"tsup\",\n\t\t\"test\": \"vitest\"\n\t}\n}\n";

    let original = OPTIONS;
    let copy = original;
    let compact = original.with_pretty(false);

    // `original` stays usable after being copied and after a by-value builder call.
    assert_eq!(original, copy);
    assert_eq!(sort_package_json_with_options(input, &original).unwrap(), expected);
    assert_eq!(sort_package_json_with_options(input, &copy).unwrap(), expected);
    assert_eq!(
        sort_package_json_with_options(input, &compact).unwrap(),
        r#"{"scripts":{"build":"tsup","test":"vitest"}}"#
    );
}
