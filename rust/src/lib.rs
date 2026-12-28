mod bank;
mod normalize;

pub use bank::Bank;

use std::fmt::Display;
use std::sync::OnceLock;

pub fn all_banks() -> &'static [Bank] {
    static BANKS: OnceLock<Vec<Bank>> = OnceLock::new();
    BANKS.get_or_init(|| {
        parse(include_str!("../../data/bancos.json"))
            .expect("the embedded data/bancos.json matches the Bank struct")
    })
}

pub fn find_bank_by_compe(compe: impl Display) -> Option<&'static Bank> {
    let code = normalize::code(compe, 3)?;
    all_banks().iter().find(|bank| bank.compe == code)
}

pub fn find_bank_by_ispb(ispb: impl Display) -> Option<&'static Bank> {
    let code = normalize::code(ispb, 8)?;
    all_banks().iter().find(|bank| bank.ispb == code)
}

pub fn find_bank_by_document(document: &str) -> Option<&'static Bank> {
    let wanted = normalize::document(document);
    all_banks()
        .iter()
        .find(|bank| normalize::document(&bank.document) == wanted)
}

pub fn find_banks_by_network(network: &str) -> Vec<&'static Bank> {
    filter(|bank| bank.network.as_deref() == Some(network))
}

pub fn find_banks_by_type(bank_type: &str) -> Vec<&'static Bank> {
    filter(|bank| bank.bank_type.as_deref() == Some(bank_type))
}

pub fn find_banks_by_pix_type(pix_type: &str) -> Vec<&'static Bank> {
    filter(|bank| bank.pix_type.as_deref() == Some(pix_type))
}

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
