use rust_decimal::Decimal;

/// Feature-local quantity value object.
///
/// DELIBERATE DEVIATION: the plan's task list mentions a *shared* `Quantity`.
/// m1.4 must not edit `src/shared/**` in this wave, so the newtype lives here
/// until the merge agent promotes it. It wraps `Decimal` (never floats) and
/// keeps the sign for `adjustment` rows only; all other op types carry a
/// positive magnitude and their direction in `InvestmentOpType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Quantity(Decimal);

impl Quantity {
    pub const fn new(value: Decimal) -> Self {
        Self(value)
    }

    pub const fn zero() -> Self {
        Self(Decimal::ZERO)
    }

    pub const fn decimal(self) -> Decimal {
        self.0
    }

    pub fn is_zero(self) -> bool {
        self.0.is_zero()
    }

    pub fn is_positive(self) -> bool {
        self.0 > Decimal::ZERO
    }

    pub fn is_negative(self) -> bool {
        self.0 < Decimal::ZERO
    }

    pub fn abs(self) -> Self {
        Self(self.0.abs())
    }

    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }

    pub fn checked_mul(self, factor: Decimal) -> Option<Self> {
        self.0.checked_mul(factor).map(Self)
    }

    /// Normalized decimal string for the wire (no exponent, no trailing zeros).
    pub fn to_wire_string(self) -> String {
        normalize_decimal(self.0)
    }
}

pub fn normalize_decimal(value: Decimal) -> String {
    value.normalize().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_string_strips_trailing_zeros() {
        let value = Decimal::new(123450000, 8);
        assert_eq!(Quantity::new(value).to_wire_string(), "1.2345");
    }
}
