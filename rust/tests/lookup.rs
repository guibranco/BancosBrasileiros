use bancos_brasileiros::{find_bank_by_compe, find_bank_by_document, find_bank_by_ispb, Bank};

fn ispb(bank: Option<&Bank>) -> Option<&str> {
    bank.map(|bank| bank.ispb.as_str())
}

#[test]
fn finds_by_compe_with_or_without_leading_zeros() {
    for code in ["001", "1", " 1 "] {
        assert_eq!(ispb(find_bank_by_compe(code)), Some("00000000"), "{code:?}");
    }
    assert_eq!(ispb(find_bank_by_compe(1)), Some("00000000"));
    assert_eq!(ispb(find_bank_by_compe(341)), Some("60701190"));
}

#[test]
fn finds_by_ispb_with_or_without_leading_zeros() {
    for code in ["00000000", "0", "60701190"] {
        assert!(find_bank_by_ispb(code).is_some(), "{code:?}");
    }
    assert_eq!(find_bank_by_ispb(0).unwrap().compe, "001");
    assert_eq!(find_bank_by_ispb(60701190).unwrap().compe, "341");
}

#[test]
fn invalid_codes_find_nothing() {
    for code in ["", "   ", "abc", "0001", "-1", "000000000"] {
        assert_eq!(find_bank_by_compe(code), None, "{code:?}");
        assert_eq!(find_bank_by_ispb(format!("{code}x")), None, "{code:?}");
    }
    assert_eq!(find_bank_by_ispb(""), None);
    assert_eq!(find_bank_by_ispb("   "), None);
    assert_eq!(find_bank_by_compe(-1), None);
}

#[test]
fn finds_by_document_with_or_without_punctuation() {
    for cnpj in ["60.701.190/0001-04", "60701190000104", " 60701190/0001-04 "] {
        assert_eq!(
            ispb(find_bank_by_document(cnpj)),
            Some("60701190"),
            "{cnpj:?}"
        );
    }
}

#[test]
fn invalid_documents_find_nothing() {
    for cnpj in ["", "   ", "abc", "123", "60701190", "60701190000104A"] {
        assert_eq!(find_bank_by_document(cnpj), None, "{cnpj:?}");
    }
}
