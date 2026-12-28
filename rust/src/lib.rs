mod bank;

pub use bank::Bank;

use std::sync::OnceLock;

pub fn all_banks() -> &'static [Bank] {
    static BANKS: OnceLock<Vec<Bank>> = OnceLock::new();
    BANKS.get_or_init(|| {
        parse(include_str!("../../data/bancos.json"))
            .expect("the embedded data/bancos.json matches the Bank struct")
    })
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
