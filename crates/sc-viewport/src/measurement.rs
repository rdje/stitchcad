//! Format measurements for viewport readouts using exact unit ratios.

use sc_units::{round::div_round_half_away_from_zero_unsigned, Unit};

/// A unit and precision for displaying a distance stored in micrometres.
#[derive(Clone, Copy, Debug)]
pub struct DisplayUnit {
    symbol: &'static str,
    unit: Unit,
    decimals: u8,
}

impl DisplayUnit {
    /// Millimetre display at micrometre precision.
    pub const MILLIMETRES: Self = Self {
        symbol: "mm",
        unit: Unit::Millimetre,
        decimals: 3,
    };

    /// Units offered by the viewport, in menu order.
    const ALL: [Self; 3] = [
        Self::MILLIMETRES,
        Self {
            symbol: "cm",
            unit: Unit::Centimetre,
            decimals: 4,
        },
        Self {
            symbol: "in",
            unit: Unit::Inch,
            decimals: 5,
        },
    ];

    /// Resolve a supported measurement unit from the chooser's symbol.
    #[must_use]
    pub fn from_symbol(symbol: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|unit| unit.symbol == symbol)
    }

    /// The unit suffix used in a measurement readout.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        self.symbol
    }

    /// Display a length at the unit's fixed decimal resolution.
    #[must_use]
    pub fn format(self, micrometres: u64) -> Option<String> {
        let (numerator, denominator) = self.unit.ratio_to_micrometres();
        let scale = 10_u128.pow(u32::from(self.decimals));
        let ticks = div_round_half_away_from_zero_unsigned(
            u128::from(micrometres) * u128::from(denominator.unsigned_abs()) * scale,
            u128::from(numerator.unsigned_abs()),
        )
        .ok()?;
        let (whole, fraction) = (ticks / scale, ticks % scale);
        Some(format!(
            "{whole}.{fraction:0width$}",
            width = usize::from(self.decimals)
        ))
    }
}
