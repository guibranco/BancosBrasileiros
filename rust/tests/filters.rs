use bancos_brasileiros::*;
use serde_json::Value;

/// COMPE codes of the banks whose `field` equals `value`, read straight from the JSON.
fn expected(field: &str, value: &str) -> Vec<String> {
    let json = include_str!("../../data/bancos.json").trim_start_matches('\u{feff}');
    let banks: Vec<Value> = serde_json::from_str(json).unwrap();
    let codes: Vec<_> = banks
        .iter()
        .filter(|bank| bank[field] == value)
        .map(|bank| bank["COMPE"].as_str().unwrap().to_string())
        .collect();
    assert!(!codes.is_empty(), "no bank has {field} = {value}");
    codes
}

fn compes(banks: Vec<&Bank>) -> Vec<String> {
    banks.iter().map(|bank| bank.compe.clone()).collect()
}

#[test]
fn filters_by_network() {
    assert_eq!(
        compes(find_banks_by_network("RSFN")),
        expected("Network", "RSFN")
    );
}

#[test]
fn filters_by_type() {
    let banks = find_banks_by_type("Banco Múltiplo");
    assert_eq!(compes(banks), expected("Type", "Banco Múltiplo"));
}

#[test]
fn filters_by_pix_type() {
    for pix_type in ["DRCT", "IDRT"] {
        assert_eq!(
            compes(find_banks_by_pix_type(pix_type)),
            expected("PixType", pix_type)
        );
    }
}

#[test]
fn unknown_filter_values_find_nothing() {
    assert!(find_banks_by_network("nope").is_empty());
    assert!(find_banks_by_type("").is_empty());
    assert!(find_banks_by_pix_type("drct").is_empty());
}

#[test]
fn search_ignores_case_and_accents() {
    for term in ["itau unibanco", "ITAÚ UNIBANCO", " Itaú Unibanco "] {
        assert!(compes(search(term)).contains(&"341".into()), "{term:?}");
    }
    // 104 is "Caixa Econômica Federal".
    for term in ["economica", "ECONÔMICA"] {
        assert!(compes(search(term)).contains(&"104".into()), "{term:?}");
    }
    assert_eq!(search("economica"), search("ECONÔMICA"));
}

/// Some macOS text writes "ú" as "u" followed by a combining accent.
#[test]
fn search_ignores_decomposed_accents() {
    assert!(compes(search("itau\u{301} unibanco")).contains(&"341".into()));
}

/// The data has names with repeated spaces, such as "AWX BRASIL  INSTITUICAO DE PAGAMENTO LTDA".
#[test]
fn search_ignores_repeated_spaces() {
    for term in ["awx brasil instituicao", "awx  brasil   instituicao"] {
        assert!(compes(search(term)).contains(&"786".into()), "{term:?}");
    }
}

#[test]
fn search_looks_at_long_and_short_names() {
    assert!(compes(search("Banco do Brasil S.A.")).contains(&"001".into()));
    assert!(compes(search("BCO DO BRASIL")).contains(&"001".into()));
}

#[test]
fn blank_search_finds_nothing() {
    assert!(search("").is_empty());
    assert!(search("   ").is_empty());
}
