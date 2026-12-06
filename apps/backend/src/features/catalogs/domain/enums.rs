#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustodianType {
    Bank,
    Exchange,
    Wallet,
    Cash,
}

impl CustodianType {
    pub const fn as_str(self) -> &'static str {
        match self {
            CustodianType::Bank => "bank",
            CustodianType::Exchange => "exchange",
            CustodianType::Wallet => "wallet",
            CustodianType::Cash => "cash",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "bank" => Some(CustodianType::Bank),
            "exchange" => Some(CustodianType::Exchange),
            "wallet" => Some(CustodianType::Wallet),
            "cash" => Some(CustodianType::Cash),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetClass {
    Fiat,
    Crypto,
    Commodity,
    Security,
}

impl AssetClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetClass::Fiat => "fiat",
            AssetClass::Crypto => "crypto",
            AssetClass::Commodity => "commodity",
            AssetClass::Security => "security",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "fiat" => Some(AssetClass::Fiat),
            "crypto" => Some(AssetClass::Crypto),
            "commodity" => Some(AssetClass::Commodity),
            "security" => Some(AssetClass::Security),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetKind {
    Coin,
    Stablecoin,
    Metal,
    Stock,
    Etf,
    Bond,
}

impl AssetKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            AssetKind::Coin => "coin",
            AssetKind::Stablecoin => "stablecoin",
            AssetKind::Metal => "metal",
            AssetKind::Stock => "stock",
            AssetKind::Etf => "etf",
            AssetKind::Bond => "bond",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "coin" => Some(AssetKind::Coin),
            "stablecoin" => Some(AssetKind::Stablecoin),
            "metal" => Some(AssetKind::Metal),
            "stock" => Some(AssetKind::Stock),
            "etf" => Some(AssetKind::Etf),
            "bond" => Some(AssetKind::Bond),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogKind {
    Categories,
    Custodians,
    Assets,
}

impl CatalogKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            CatalogKind::Categories => "categories",
            CatalogKind::Custodians => "custodians",
            CatalogKind::Assets => "assets",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "categories" => Some(CatalogKind::Categories),
            "custodians" => Some(CatalogKind::Custodians),
            "assets" => Some(CatalogKind::Assets),
            _ => None,
        }
    }
}
