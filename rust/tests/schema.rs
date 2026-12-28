//! `schemas/rust.rs` is meant to be copied into other projects, so it has to compile and fit the data.

#[path = "../../schemas/rust.rs"]
mod schema;

#[test]
fn round_trip_preserves_every_field() {
    let json = include_str!("../../data/bancos.json").trim_start_matches('\u{feff}');
    let original: serde_json::Value = serde_json::from_str(json).unwrap();
    let banks: schema::Bank = serde_json::from_str(json).unwrap();
    assert_eq!(serde_json::to_value(banks).unwrap(), original);
}
