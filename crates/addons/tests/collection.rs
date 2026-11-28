//! Listele de add-on-uri: oficială (o listă) și a comunității (`{"addons": …}`).

use noctura_addons::parse_collection;

const LIST: &str = include_str!("fixtures/collection.json");

#[test]
fn keeps_only_web_addons_with_a_name() {
    let listed = parse_collection(LIST).unwrap();
    let names: Vec<&str> = listed.iter().map(|l| l.manifest.name.as_str()).collect();
    assert_eq!(names, ["Streams", "Keys"]);
    assert!(listed[0].manifest.has("stream"));
    assert!(listed[0].manifest.behavior_hints.configurable);
    assert!(listed[1].manifest.behavior_hints.configuration_required);
    assert_eq!(listed[1].configure_page(), "https://keys.example/configure");
}

#[test]
fn reads_a_plain_list_too() {
    let body = r#"[{"transportUrl": "https://a.example/manifest.json", "manifest": {"id": "a", "name": "A"}}]"#;
    assert_eq!(parse_collection(body).unwrap().len(), 1);
    assert!(parse_collection("{}").is_err());
    assert!(parse_collection("nu e json").is_err());
}
