# bancos_brasileiros

Brazilian banks and payment institutions: COMPE, ISPB, CNPJ, PIX participation, products and more.

The list comes from [BancosBrasileiros](https://github.com/guibranco/BancosBrasileiros), which is updated daily from official sources. It is embedded in the crate, so no file or network access is needed.

## Install

```bash
cargo add bancos_brasileiros
```

Requires Rust 1.71 or later.

## Use

```rust
use bancos_brasileiros::{find_bank_by_compe, find_banks_by_pix_type, search};

let bank = find_bank_by_compe(341).expect("COMPE 341 is in the list");
assert_eq!(bank.long_name, "ITAÚ UNIBANCO S.A.");
assert_eq!(bank.ispb, "60701190");

// Case and Portuguese accents do not matter.
assert!(search("itau unibanco").contains(&bank));

// Banks that take part in PIX directly.
assert!(find_banks_by_pix_type("DRCT").contains(&bank));
```

| Function | Finds |
|:---------|:------|
| `all_banks()` | Every bank |
| `find_bank_by_compe(341)` | By bank code, with or without leading zeros |
| `find_bank_by_ispb("60701190")` | By ISPB, with or without leading zeros |
| `find_bank_by_document("60.701.190/0001-04")` | By CNPJ, with or without punctuation |
| `find_banks_by_network("RSFN")` | By network |
| `find_banks_by_type("Banco Múltiplo")` | By institution type |
| `find_banks_by_pix_type("DRCT")` | By PIX participation |
| `search("itau")` | By part of the long or short name |

`Bank` implements serde's `Serialize` and `Deserialize`, using the same keys as `bancos.json`.

## Good to know

- The data is as recent as the crate version you use. Update the crate to update the list.
- Fields that the sources do not provide are `None`. For example, `charge: None` means unknown, not "no".

## License

Released into the public domain under the [Unlicense](https://github.com/guibranco/BancosBrasileiros/blob/main/LICENSE).
