#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

mod bank;
mod normalize;

pub use bank::Bank;

use std::fmt::Display;
use std::sync::OnceLock;

/// Returns every bank, in the order of `bancos.json`.
///
/// The list is parsed on the first call to any function of this crate and then reused.
///
/// ```
/// use bancos_brasileiros::all_banks;
///
/// let with_pix = all_banks().iter().filter(|bank| bank.pix_type.is_some());
/// assert!(with_pix.count() > 0);
/// ```
pub fn all_banks() -> &'static [Bank] {
    static BANKS: OnceLock<Vec<Bank>> = OnceLock::new();
    BANKS.get_or_init(|| {
        parse(include_str!("../../data/bancos.json"))
            .expect("the embedded data/bancos.json matches the Bank struct")
    })
}

/// Finds a bank by its COMPE code, given as text or number, with or without leading zeros.
///
/// ```
/// use bancos_brasileiros::find_bank_by_compe;
///
/// let bank = find_bank_by_compe("001").unwrap();
/// assert_eq!(bank.short_name, "BCO DO BRASIL S.A.");
/// assert_eq!(find_bank_by_compe(1), Some(bank));
/// assert_eq!(find_bank_by_compe("abc"), None);
/// ```
pub fn find_bank_by_compe(compe: impl Display) -> Option<&'static Bank> {
    let code = normalize::code(compe, 3)?;
    all_banks().iter().find(|bank| bank.compe == code)
}

/// Finds a bank by its ISPB code, given as text or number, with or without leading zeros.
///
/// ```
/// use bancos_brasileiros::find_bank_by_ispb;
///
/// assert_eq!(find_bank_by_ispb("60701190").unwrap().compe, "341");
/// assert_eq!(find_bank_by_ispb(0).unwrap().compe, "001");
/// ```
pub fn find_bank_by_ispb(ispb: impl Display) -> Option<&'static Bank> {
    let code = normalize::code(ispb, 8)?;
    all_banks().iter().find(|bank| bank.ispb == code)
}

/// Finds a bank by its full CNPJ, with or without punctuation.
///
/// ```
/// use bancos_brasileiros::find_bank_by_document;
///
/// let bank = find_bank_by_document("60.701.190/0001-04").unwrap();
/// assert_eq!(bank.compe, "341");
/// assert_eq!(find_bank_by_document("60701190000104"), Some(bank));
/// ```
pub fn find_bank_by_document(document: &str) -> Option<&'static Bank> {
    let wanted = normalize::document(document);
    all_banks()
        .iter()
        .find(|bank| normalize::document(&bank.document) == wanted)
}

/// Finds the banks on a network. The value must match exactly: `"RSFN"` or `"Internet"`.
///
/// ```
/// use bancos_brasileiros::find_banks_by_network;
///
/// assert!(!find_banks_by_network("RSFN").is_empty());
/// ```
pub fn find_banks_by_network(network: &str) -> Vec<&'static Bank> {
    filter(|bank| bank.network.as_deref() == Some(network))
}

/// Finds the banks of a type. The value must match exactly, such as `"Banco Múltiplo"`.
///
/// ```
/// use bancos_brasileiros::find_banks_by_type;
///
/// assert!(!find_banks_by_type("Banco Múltiplo").is_empty());
/// ```
pub fn find_banks_by_type(bank_type: &str) -> Vec<&'static Bank> {
    filter(|bank| bank.bank_type.as_deref() == Some(bank_type))
}

/// Finds the banks by PIX participation: `"DRCT"` (direct) or `"IDRT"` (indirect).
///
/// ```
/// use bancos_brasileiros::find_banks_by_pix_type;
///
/// assert!(!find_banks_by_pix_type("DRCT").is_empty());
/// assert!(!find_banks_by_pix_type("IDRT").is_empty());
/// ```
pub fn find_banks_by_pix_type(pix_type: &str) -> Vec<&'static Bank> {
    filter(|bank| bank.pix_type.as_deref() == Some(pix_type))
}

/// Finds the banks whose long or short name contains `term`, ignoring case, Portuguese accents
/// and repeated spaces.
///
/// A blank `term` finds nothing.
///
/// ```
/// use bancos_brasileiros::search;
///
/// assert!(search("itau unibanco").iter().any(|bank| bank.compe == "341"));
/// assert!(search("  ").is_empty());
/// ```
pub fn search(term: &str) -> Vec<&'static Bank> {
    let term = normalize::text(term);
    if term.is_empty() {
        return Vec::new();
    }
    filter(|bank| {
        [&bank.long_name, &bank.short_name]
            .into_iter()
            .any(|name| normalize::text(name).contains(&term))
    })
}

fn filter(matches: impl Fn(&Bank) -> bool) -> Vec<&'static Bank> {
    all_banks().iter().filter(|bank| matches(bank)).collect()
}

fn parse(json: &str) -> serde_json::Result<Vec<Bank>> {
    // The file starts with a UTF-8 BOM, which serde_json rejects.
    serde_json::from_str(json.trim_start_matches('\u{feff}'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_BANK: &str = r#"[{
        "COMPE": "001", "ISPB": "00000000", "Document": "00.000.000/0001-91",
        "LongName": "Banco", "ShortName": "BCO", "Network": null, "Type": null,
        "PixType": null, "Charge": null, "CreditDocument": null, "LegalCheque": true,
        "DetectaFlow": false, "PCR": null, "PCRP": null, "SalaryPortability": null,
        "Products": null, "Url": null, "LogoUrl": null, "DateOperationStarted": null,
        "DatePixStarted": null, "DateRegistered": "2021-05-05", "DateUpdated": "2021-05-05"
    }]"#;

    #[test]
    fn parses_with_or_without_bom() {
        for json in [ONE_BANK.to_string(), format!("\u{feff}{ONE_BANK}")] {
            assert_eq!(parse(&json).unwrap()[0].compe, "001");
        }
    }

    #[test]
    fn ignores_unknown_fields() {
        let json = ONE_BANK.replace("\"COMPE\"", "\"NewField\": 1, \"COMPE\"");
        assert_eq!(parse(&json).unwrap().len(), 1);
    }
}
