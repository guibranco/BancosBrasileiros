// Dependencies: serde (with the "derive" feature) and serde_json.
//
// bancos.json starts with a UTF-8 BOM, which serde_json rejects:
//
// let json = std::fs::read_to_string("bancos.json").unwrap();
// let banks: Bank = serde_json::from_str(json.trim_start_matches('\u{feff}')).unwrap();

use serde::{Deserialize, Serialize};
//
// use generated_module::[object Object];
//
// fn main() {
//     let json = r#"{"answer": 42}"#;
//     let model: [object Object] = serde_json::from_str(&json).unwrap();
// }

extern crate serde_json;

pub type Bank = Vec<BankElement>;

#[derive(Serialize, Deserialize)]
pub struct BankElement {
    #[serde(rename = "COMPE")]
    pub compe: String,
    #[serde(rename = "ISPB")]
    pub ispb: String,
    #[serde(rename = "Document")]
    pub document: String,
    #[serde(rename = "LongName")]
    pub long_name: String,
    #[serde(rename = "ShortName")]
    pub short_name: String,
    #[serde(rename = "Network")]
    pub network: Option<String>,
    #[serde(rename = "Type")]
    pub bank_type: Option<String>,
    #[serde(rename = "PixType")]
    pub pix_type: Option<String>,
    #[serde(rename = "Charge")]
    pub charge: Option<bool>,
    #[serde(rename = "CreditDocument")]
    pub credit_document: Option<bool>,
    #[serde(rename = "LegalCheque")]
    pub legal_cheque: bool,
    #[serde(rename = "DetectaFlow")]
    pub detecta_flow: bool,
    #[serde(rename = "PCR")]
    pub pcr: Option<bool>,
    #[serde(rename = "PCRP")]
    pub pcrp: Option<bool>,
    #[serde(rename = "SalaryPortability")]
    pub salary_portability: Option<String>,
    #[serde(rename = "Products")]
    pub products: Option<Vec<String>>,
    #[serde(rename = "Url")]
    pub url: Option<String>,
    #[serde(rename = "LogoUrl")]
    pub logo_url: Option<String>,
    #[serde(rename = "DateOperationStarted")]
    pub date_operation_started: Option<String>,
    #[serde(rename = "DatePixStarted")]
    pub date_pix_started: Option<String>,
    #[serde(rename = "DateRegistered")]
    pub date_registered: String,
    #[serde(rename = "DateUpdated")]
    pub date_updated: String,
}
