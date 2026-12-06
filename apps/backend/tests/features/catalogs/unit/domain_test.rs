use spendly_backend::features::catalogs::domain::{
    AssetClass, AssetKind, CatalogError, CatalogKind, CustodianType, MAX_NAME_CHARS,
    MAX_SYMBOL_CHARS, normalize_name, normalize_symbol, validate_decimals, validate_kind,
};

fn is_validation(result: Result<impl std::fmt::Debug, CatalogError>) -> bool {
    matches!(result, Err(CatalogError::Validation(_)))
}

#[test]
fn given_padded_name_when_normalized_then_it_is_trimmed() {
    assert_eq!(normalize_name("  Hogar  ").unwrap(), "Hogar");
}

#[test]
fn given_blank_name_when_normalized_then_validation_error() {
    assert!(is_validation(normalize_name("   ")));
}

#[test]
fn given_name_over_the_limit_when_normalized_then_validation_error() {
    let name = "a".repeat(MAX_NAME_CHARS + 1);
    assert!(is_validation(normalize_name(&name)));
}

#[test]
fn given_max_length_name_when_normalized_then_accepted() {
    let name = "a".repeat(MAX_NAME_CHARS);
    assert_eq!(normalize_name(&name).unwrap(), name);
}

#[test]
fn given_padded_symbol_when_normalized_then_it_is_trimmed_and_uppercased() {
    assert_eq!(normalize_symbol("  sol  ").unwrap(), "SOL");
}

#[test]
fn given_locked_symbol_charset_when_normalized_then_accepted() {
    for symbol in ["BTC", "USDT.TRC20", "BTC-USD", "WBTC_ETH"] {
        assert_eq!(normalize_symbol(symbol).unwrap(), symbol);
    }
}

#[test]
fn given_symbol_with_invalid_character_when_normalized_then_validation_error() {
    for symbol in ["BTC/USD", "BTC USD", "BTC$", "ÁRB"] {
        assert!(is_validation(normalize_symbol(symbol)), "{symbol}");
    }
}

#[test]
fn given_empty_symbol_when_normalized_then_validation_error() {
    assert!(is_validation(normalize_symbol("  ")));
}

#[test]
fn given_symbol_over_the_limit_when_normalized_then_validation_error() {
    let symbol = "A".repeat(MAX_SYMBOL_CHARS + 1);
    assert!(is_validation(normalize_symbol(&symbol)));
}

#[test]
fn given_fiat_asset_when_decimals_are_not_two_then_validation_error() {
    assert!(is_validation(validate_decimals(AssetClass::Fiat, 8)));
    assert!(is_validation(validate_decimals(AssetClass::Fiat, 0)));
    assert_eq!(validate_decimals(AssetClass::Fiat, 2).unwrap(), 2);
}

#[test]
fn given_non_fiat_asset_when_decimals_are_out_of_range_then_validation_error() {
    assert!(is_validation(validate_decimals(AssetClass::Crypto, 9)));
    assert!(is_validation(validate_decimals(AssetClass::Crypto, -1)));
    assert!(is_validation(validate_decimals(AssetClass::Crypto, 300)));
}

#[test]
fn given_non_fiat_asset_when_decimals_are_zero_to_eight_then_accepted() {
    for decimals in 0..=8 {
        assert_eq!(
            validate_decimals(AssetClass::Crypto, decimals).unwrap(),
            decimals as u8
        );
    }
}

#[test]
fn given_fiat_class_when_kind_is_present_then_validation_error() {
    assert!(is_validation(validate_kind(
        AssetClass::Fiat,
        Some(AssetKind::Coin)
    )));
    assert!(validate_kind(AssetClass::Fiat, None).is_ok());
}

#[test]
fn given_crypto_class_when_kind_is_not_coin_or_stablecoin_then_validation_error() {
    assert!(validate_kind(AssetClass::Crypto, Some(AssetKind::Coin)).is_ok());
    assert!(validate_kind(AssetClass::Crypto, Some(AssetKind::Stablecoin)).is_ok());
    assert!(is_validation(validate_kind(
        AssetClass::Crypto,
        Some(AssetKind::Metal)
    )));
    assert!(is_validation(validate_kind(AssetClass::Crypto, None)));
}

#[test]
fn given_commodity_class_when_kind_is_not_metal_then_validation_error() {
    assert!(validate_kind(AssetClass::Commodity, Some(AssetKind::Metal)).is_ok());
    assert!(is_validation(validate_kind(
        AssetClass::Commodity,
        Some(AssetKind::Coin)
    )));
}

#[test]
fn given_security_class_when_kind_is_stock_etf_or_bond_then_accepted() {
    for kind in [AssetKind::Stock, AssetKind::Etf, AssetKind::Bond] {
        assert!(validate_kind(AssetClass::Security, Some(kind)).is_ok());
    }
    assert!(is_validation(validate_kind(
        AssetClass::Security,
        Some(AssetKind::Metal)
    )));
}

#[test]
fn given_unknown_enum_strings_when_parsed_then_none() {
    assert_eq!(CustodianType::parse("vault"), None);
    assert_eq!(AssetClass::parse("stablecoin"), None);
    assert_eq!(AssetKind::parse("gold"), None);
    assert_eq!(CatalogKind::parse("users"), None);
}

#[test]
fn given_enum_values_when_round_tripped_then_match() {
    for value in [
        CustodianType::Bank,
        CustodianType::Exchange,
        CustodianType::Wallet,
        CustodianType::Cash,
    ] {
        assert_eq!(CustodianType::parse(value.as_str()), Some(value));
    }
    for value in [
        AssetClass::Fiat,
        AssetClass::Crypto,
        AssetClass::Commodity,
        AssetClass::Security,
    ] {
        assert_eq!(AssetClass::parse(value.as_str()), Some(value));
    }
    for value in [
        AssetKind::Coin,
        AssetKind::Stablecoin,
        AssetKind::Metal,
        AssetKind::Stock,
        AssetKind::Etf,
        AssetKind::Bond,
    ] {
        assert_eq!(AssetKind::parse(value.as_str()), Some(value));
    }
    for value in [
        CatalogKind::Categories,
        CatalogKind::Custodians,
        CatalogKind::Assets,
    ] {
        assert_eq!(CatalogKind::parse(value.as_str()), Some(value));
    }
}
