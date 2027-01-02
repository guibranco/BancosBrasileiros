use bancos_brasileiros::all_banks;
use serde_json::Value;
use std::collections::HashSet;

fn source() -> Vec<Value> {
    let json = include_str!("../../data/bancos.json");
    serde_json::from_str(json.trim_start_matches('\u{feff}')).unwrap()
}

#[test]
fn loads_every_bank_once() {
    assert_eq!(all_banks().len(), source().len());
    assert!(std::ptr::eq(all_banks(), all_banks()));
}

/// Fails when the daily update adds a field or changes a type `Bank` does not know.
#[test]
fn round_trip_preserves_every_field() {
    let banks = serde_json::to_value(all_banks()).unwrap();
    let banks = banks.as_array().unwrap();
    assert_eq!(banks.len(), source().len());
    for (bank, original) in banks.iter().zip(source()) {
        assert_eq!(*bank, original);
    }
}

#[test]
fn codes_are_well_formed_and_unique() {
    let is_code = |s: &str, len| s.len() == len && s.bytes().all(|b| b.is_ascii_digit());
    let (mut compes, mut ispbs) = (HashSet::new(), HashSet::new());
    assert!(!all_banks().is_empty());
    for bank in all_banks() {
        assert!(
            is_code(&bank.compe, 3) && is_code(&bank.ispb, 8),
            "{bank:?}"
        );
        assert!(compes.insert(&bank.compe), "repeated COMPE {}", bank.compe);
        assert!(ispbs.insert(&bank.ispb), "repeated ISPB {}", bank.ispb);
    }
}
