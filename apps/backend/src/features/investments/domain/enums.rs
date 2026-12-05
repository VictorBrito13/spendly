#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InvestmentOpType {
    Buy,
    Sell,
    Transfer,
    Bonus,
    Yield,
    Adjustment,
    ConversionIn,
    ConversionOut,
}

impl InvestmentOpType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Buy => "buy",
            Self::Sell => "sell",
            Self::Transfer => "transfer",
            Self::Bonus => "bonus",
            Self::Yield => "yield",
            Self::Adjustment => "adjustment",
            Self::ConversionIn => "conversion_in",
            Self::ConversionOut => "conversion_out",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "buy" => Some(Self::Buy),
            "sell" => Some(Self::Sell),
            "transfer" => Some(Self::Transfer),
            "bonus" => Some(Self::Bonus),
            "yield" => Some(Self::Yield),
            "adjustment" => Some(Self::Adjustment),
            "conversion_in" => Some(Self::ConversionIn),
            "conversion_out" => Some(Self::ConversionOut),
            _ => None,
        }
    }

    pub const fn is_buy_or_sell(self) -> bool {
        matches!(self, Self::Buy | Self::Sell)
    }

    pub const fn is_conversion(self) -> bool {
        matches!(self, Self::ConversionIn | Self::ConversionOut)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OpSource {
    Manual,
    MercadoPago,
    Bitso,
    Onchain,
    Import,
}

impl OpSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::MercadoPago => "mercadopago",
            Self::Bitso => "bitso",
            Self::Onchain => "onchain",
            Self::Import => "import",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "manual" => Some(Self::Manual),
            "mercadopago" => Some(Self::MercadoPago),
            "bitso" => Some(Self::Bitso),
            "onchain" => Some(Self::Onchain),
            "import" => Some(Self::Import),
            _ => None,
        }
    }

    pub const fn is_manual(self) -> bool {
        matches!(self, Self::Manual)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SnapshotSource {
    Api,
    Manual,
}

impl SnapshotSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Api => "api",
            Self::Manual => "manual",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "api" => Some(Self::Api),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }
}
