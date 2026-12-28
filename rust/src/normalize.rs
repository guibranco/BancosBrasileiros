//! Brings user input to the form used in the data.

use std::fmt::Display;

/// Trims `value` and pads it with zeros up to `width`; `None` when blank.
pub fn code(value: impl Display, width: usize) -> Option<String> {
    let value = value.to_string();
    let value = value.trim();
    (!value.is_empty()).then(|| format!("{value:0>width$}"))
}

/// Drops CNPJ punctuation. Letters stay: CNPJs may be alphanumeric since July 2026.
pub fn document(value: &str) -> String {
    value
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Lowercases, strips Portuguese accents and collapses spaces, so "ITAÚ" and "itau" match.
pub fn text(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .chars()
        // Combining accents, as in "u\u{301}".
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alphanumeric_cnpj_keeps_its_letters() {
        assert_eq!(document("12.abc.345/01de-35"), "12ABC34501DE35");
    }
}
