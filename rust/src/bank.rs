use serde::{Deserialize, Serialize};

/// A bank or payment institution.
///
/// `None` means that the sources do not provide the information.
///
/// Fields may be added in minor versions, so this struct cannot be built or fully
/// destructured outside the crate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Bank {
    /// Bank code (COMPE), 3 digits.
    #[serde(rename = "COMPE")]
    pub compe: String,
    /// Brazilian Payment System code (ISPB), 8 digits.
    #[serde(rename = "ISPB")]
    pub ispb: String,
    /// CNPJ with punctuation, such as `00.000.000/0001-91`.
    #[serde(rename = "Document")]
    pub document: String,
    /// Full name.
    #[serde(rename = "LongName")]
    pub long_name: String,
    /// Abbreviated name.
    #[serde(rename = "ShortName")]
    pub short_name: String,
    /// Network used to connect: `RSFN` or `Internet`.
    #[serde(rename = "Network")]
    pub network: Option<String>,
    /// Institution type, such as `Banco Múltiplo`. Named `Type` in the JSON.
    #[serde(rename = "Type")]
    pub bank_type: Option<String>,
    /// PIX participation: `DRCT` (direct) or `IDRT` (indirect).
    #[serde(rename = "PixType")]
    pub pix_type: Option<String>,
    /// Whether it issues bank slips (cobrança).
    #[serde(rename = "Charge")]
    pub charge: Option<bool>,
    /// Whether it supports TED transfers.
    #[serde(rename = "CreditDocument")]
    pub credit_document: Option<bool>,
    /// Whether it takes part in Cheque Legal.
    #[serde(rename = "LegalCheque")]
    pub legal_cheque: bool,
    /// Whether it takes part in Detecta Flow.
    #[serde(rename = "DetectaFlow")]
    pub detecta_flow: bool,
    /// Whether it takes part in PCR, the centralized receivables platform.
    #[serde(rename = "PCR")]
    pub pcr: Option<bool>,
    /// Whether it takes part in PCRP.
    #[serde(rename = "PCRP")]
    pub pcrp: Option<bool>,
    /// Role in salary portability, such as `Destinatário` (receives only).
    #[serde(rename = "SalaryPortability")]
    pub salary_portability: Option<String>,
    /// Financial products offered, in Portuguese.
    #[serde(rename = "Products")]
    pub products: Option<Vec<String>>,
    /// Website.
    #[serde(rename = "Url")]
    pub url: Option<String>,
    /// Logo image address.
    #[serde(rename = "LogoUrl")]
    pub logo_url: Option<String>,
    /// Date it started operating, such as `2002-04-22`.
    #[serde(rename = "DateOperationStarted")]
    pub date_operation_started: Option<String>,
    /// Date and time it joined PIX, such as `2020-11-03 06:30:00`.
    #[serde(rename = "DatePixStarted")]
    pub date_pix_started: Option<String>,
    /// When it was added to the list, in ISO 8601 format.
    #[serde(rename = "DateRegistered")]
    pub date_registered: String,
    /// When its data last changed, in ISO 8601 format.
    #[serde(rename = "DateUpdated")]
    pub date_updated: String,
}
