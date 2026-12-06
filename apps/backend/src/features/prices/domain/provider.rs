use std::fmt;
use std::str::FromStr;

/// Known `price_snapshots.provider` values (mirrors the DB `CHECK`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProviderId {
    Manual,
    Cmc,
    CoinGecko,
    Frankfurter,
}

impl ProviderId {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Cmc => "cmc",
            Self::CoinGecko => "coingecko",
            Self::Frankfurter => "frankfurter",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "manual" => Some(Self::Manual),
            "cmc" => Some(Self::Cmc),
            "coingecko" => Some(Self::CoinGecko),
            "frankfurter" => Some(Self::Frankfurter),
            _ => None,
        }
    }
}

impl fmt::Display for ProviderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ProviderId {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s).ok_or(())
    }
}
