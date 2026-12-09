#[test]
fn semver_inline_and_heap_identifiers() {
    for input in ["1.2.3-a.1+short", "1.2.3-abcdefghijk.1+metadata-long"] {
        let v = semver::Version::parse(input).unwrap();
        assert_eq!(v.to_string(), input);
        assert_eq!(v.clone(), v);
    }
    let input = format!("1.2.3-{}+meta", "a".repeat(150));
    let v = semver::Version::parse(&input).unwrap();
    assert_eq!(v.clone().to_string(), input);
    assert!(semver::Version::parse("1.2.3-a").unwrap() < semver::Version::parse("1.2.3-b").unwrap());
}
#[test]
fn relative_path_borrowed_iterators() {
    let buf = relative_path::RelativePathBuf::from("one/two/three");
    let path = buf.as_relative_path();
    assert_eq!(path.iter().collect::<Vec<_>>(), vec!["one", "two", "three"]);
    assert_eq!(path.components().count(), 3);
    assert_eq!(path.to_string(), "one/two/three");
}
#[test]
fn toml_parse_only() {
    let doc: toml_edit::DocumentMut = "[package]\nname = 'probe'\nversion = '1.2.3'\ncount = 42\n".parse().unwrap();
    assert_eq!(doc["package"]["name"].as_str(), Some("probe"));
    assert_eq!(doc["package"]["count"].as_integer(), Some(42));
    assert!("a = [".parse::<toml_edit::DocumentMut>().is_err());
}
