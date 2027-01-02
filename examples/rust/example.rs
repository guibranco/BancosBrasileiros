// Run from the repository root:
//   cargo run --example example

use bancos_brasileiros::{
    all_banks, find_bank_by_compe, find_bank_by_document, find_banks_by_pix_type, search,
};

fn main() {
    println!("Total banks: {}", all_banks().len());

    match find_bank_by_compe(341) {
        Some(bank) => println!(
            "COMPE 341: {} (ISPB {}, CNPJ {})",
            bank.long_name, bank.ispb, bank.document
        ),
        None => println!("COMPE 341: not found"),
    }

    match find_bank_by_document("00.000.000/0001-91") {
        Some(bank) => println!("CNPJ 00.000.000/0001-91: {}", bank.short_name),
        None => println!("CNPJ 00.000.000/0001-91: not found"),
    }

    println!(
        "Direct PIX participants: {}",
        find_banks_by_pix_type("DRCT").len()
    );

    println!("Search 'caixa':");
    for bank in search("caixa") {
        println!("  {} {}", bank.compe, bank.long_name);
    }
}
