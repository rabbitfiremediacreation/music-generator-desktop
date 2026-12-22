//! How precisely the diffusion transformer holds the weights of its layers.

use anyhow::{Context, Error, Result};
use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// Named as the app offers them. The official files hold BF16; the others are made from it
/// while loading.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub enum DitPrecision {
    #[default]
    #[serde(rename = "BF16")]
    Bf16,
    #[serde(rename = "8-bit")]
    Bits8,
    #[serde(rename = "4-bit")]
    Bits4,
}

impl DitPrecision {
    /// Bits to quantize to, nothing for the weights as published.
    pub fn bits(self) -> Option<i32> {
        match self {
            Self::Bf16 => None,
            Self::Bits8 => Some(8),
            Self::Bits4 => Some(4),
        }
    }

    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl FromStr for DitPrecision {
    type Err = Error;

    fn from_str(name: &str) -> Result<Self> {
        serde_json::from_value(name.into())
            .context("The DiT precision must be BF16, 8-bit or 4-bit")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_precision_is_read_by_the_name_it_is_saved_with() {
        for (name, bits) in [("BF16", None), ("8-bit", Some(8)), ("4-bit", Some(4))] {
            let precision: DitPrecision = name.parse().unwrap();
            assert_eq!(precision.bits(), bits);
            assert_eq!(serde_json::to_value(precision).unwrap(), name);
        }
        for unknown in ["", "bf16", "FP16", "2-bit", "8"] {
            assert!(unknown.parse::<DitPrecision>().is_err(), "{unknown}");
        }
        assert!(DitPrecision::default().is_default());
    }
}
