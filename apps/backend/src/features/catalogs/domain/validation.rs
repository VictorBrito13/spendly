use super::enums::{AssetClass, AssetKind};
use super::error::CatalogError;

pub const MAX_NAME_CHARS: usize = 100;
pub const MAX_SYMBOL_CHARS: usize = 20;

pub fn normalize_name(raw: &str) -> Result<String, CatalogError> {
    let name = raw.trim();
    if name.is_empty() {
        return Err(CatalogError::Validation("name is required".into()));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(CatalogError::Validation(format!(
            "name must be at most {MAX_NAME_CHARS} characters"
        )));
    }
    Ok(name.to_string())
}

pub fn normalize_symbol(raw: &str) -> Result<String, CatalogError> {
    let symbol = raw.trim().to_ascii_uppercase();
    if symbol.is_empty() {
        return Err(CatalogError::Validation("symbol is required".into()));
    }
    if symbol.chars().count() > MAX_SYMBOL_CHARS {
        return Err(CatalogError::Validation(format!(
            "symbol must be at most {MAX_SYMBOL_CHARS} characters"
        )));
    }
    if !symbol
        .chars()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-'))
    {
        return Err(CatalogError::Validation(
            "symbol may only contain A-Z, 0-9, '.', '_' and '-'".into(),
        ));
    }
    Ok(symbol)
}

pub const fn default_decimals(class: AssetClass) -> i32 {
    match class {
        AssetClass::Fiat => 2,
        _ => 8,
    }
}

pub fn validate_decimals(class: AssetClass, decimals: i32) -> Result<u8, CatalogError> {
    let decimals = u8::try_from(decimals)
        .map_err(|_| CatalogError::Validation("decimals must be between 0 and 8".into()))?;
    if decimals > 8 {
        return Err(CatalogError::Validation(
            "decimals must be between 0 and 8".into(),
        ));
    }
    if class == AssetClass::Fiat && decimals != 2 {
        return Err(CatalogError::Validation(
            "fiat assets must have exactly 2 decimals".into(),
        ));
    }
    Ok(decimals)
}

pub fn validate_kind(class: AssetClass, kind: Option<AssetKind>) -> Result<(), CatalogError> {
    let valid = match class {
        AssetClass::Fiat => kind.is_none(),
        AssetClass::Crypto => matches!(kind, Some(AssetKind::Coin | AssetKind::Stablecoin)),
        AssetClass::Commodity => kind == Some(AssetKind::Metal),
        AssetClass::Security => matches!(
            kind,
            Some(AssetKind::Stock | AssetKind::Etf | AssetKind::Bond)
        ),
    };
    if !valid {
        return Err(CatalogError::Validation(
            "kind does not match the asset class".into(),
        ));
    }
    Ok(())
}
