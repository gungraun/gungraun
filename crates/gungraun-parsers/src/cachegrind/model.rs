//! This module includes all the structs to model the Cachegrind output

use std::str::FromStr;

use indexmap::indexmap;

use crate::common::model::Metrics;
use crate::error::Error;

/// Identifiers for Cachegrind metrics that can appear in a parsed summary.
///
/// This enum covers both raw Cachegrind events and Gungraun-derived values such as hit rates and
/// estimated cycles.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum CachegrindMetric {
    /// The default event. I cache reads (which equals the number of instructions executed)
    Ir,
    /// D Cache reads (which equals the number of memory reads) (--cache-sim=yes)
    Dr,
    /// D Cache writes (which equals the number of memory writes) (--cache-sim=yes)
    Dw,
    /// I1 cache read misses (--cache-sim=yes)
    I1mr,
    /// D1 cache read misses (--cache-sim=yes)
    D1mr,
    /// D1 cache write misses (--cache-sim=yes)
    D1mw,
    /// LL cache instruction read misses (--cache-sim=yes)
    ILmr,
    /// LL cache data read misses (--cache-sim=yes)
    DLmr,
    /// LL cache data write misses (--cache-sim=yes)
    DLmw,
    /// Conditional branches executed (--branch-sim=yes)
    Bc,
    /// Conditional branches mispredicted (--branch-sim=yes)
    Bcm,
    /// Indirect branches executed (--branch-sim=yes)
    Bi,
    /// Indirect branches mispredicted (--branch-sim=yes)
    Bim,
}

/// The properties and header data of a cachegrind output file
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CachegrindProperties {
    /// The executed command with command-line arguments
    pub cmd: String,
    /// The `desc:` fields
    pub desc: Vec<String>,
    /// The prototype for all metrics in this file
    pub metrics_prototype: Metrics<CachegrindMetric>,
}

impl FromStr for CachegrindMetric {
    type Err = Error;

    fn from_str(string: &str) -> std::result::Result<Self, Self::Err> {
        let lower = string.to_lowercase();
        let value = match lower.as_str() {
            "ir" => Self::Ir,
            "dr" => Self::Dr,
            "dw" => Self::Dw,
            "i1mr" => Self::I1mr,
            "d1mr" => Self::D1mr,
            "d1mw" => Self::D1mw,
            "ilmr" => Self::ILmr,
            "dlmr" => Self::DLmr,
            "dlmw" => Self::DLmw,
            "bc" => Self::Bc,
            "bcm" => Self::Bcm,
            "bi" => Self::Bi,
            "bim" => Self::Bim,
            _ => {
                return Err(Error::Malformed(format!(
                    "Unknown cachegrind metric: '{string}'"
                )));
            }
        };
        Ok(value)
    }
}

impl Default for Metrics<CachegrindMetric> {
    fn default() -> Self {
        Self(indexmap! {CachegrindMetric::Ir => 0})
    }
}
