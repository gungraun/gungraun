//! This module includes all the structs to model the Callgrind output

use std::hash::Hash;
use std::str::FromStr;

use indexmap::{IndexMap, indexmap};

use crate::common::model::Metrics;
use crate::error::{Error, Result};

/// TODO: DOCS
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum CallgrindMetric {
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
    /// The number of system calls done (--collect-systime=yes)
    SysCount,
    /// The elapsed time spent in system calls (--collect-systime=yes)
    SysTime,
    /// The cpu time spent during system calls (--collect-systime=nsec)
    SysCpuTime,
    /// The number of global bus events (--collect-bus=yes)
    Ge,
    /// Conditional branches executed (--branch-sim=yes)
    Bc,
    /// Conditional branches mispredicted (--branch-sim=yes)
    Bcm,
    /// Indirect branches executed (--branch-sim=yes)
    Bi,
    /// Indirect branches mispredicted (--branch-sim=yes)
    Bim,
    /// Dirty miss because of instruction read (--simulate-wb=yes)
    ILdmr,
    /// Dirty miss because of data read (--simulate-wb=yes)
    DLdmr,
    /// Dirty miss because of data write (--simulate-wb=yes)
    DLdmw,
    /// Counter showing bad temporal locality for L1 caches (--cachuse=yes)
    AcCost1,
    /// Counter showing bad temporal locality for LL caches (--cachuse=yes)
    AcCost2,
    /// Counter showing bad spatial locality for L1 caches (--cachuse=yes)
    SpLoss1,
    /// Counter showing bad spatial locality for LL caches (--cachuse=yes)
    SpLoss2,
}

/// The [`Positions`] type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PositionType {
    /// The address of an instruction
    Instr,
    /// The line number
    Line,
}

/// The properties and header data of a callgrind output file
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CallgrindProperties {
    /// The executed command with command-line arguments
    pub cmd: Option<String>,
    /// The "creator" of this output file
    pub creator: Option<String>,
    /// The `desc:` fields
    pub desc: Vec<String>,
    /// The prototype for all metrics in this file
    pub metrics_prototype: Metrics<CallgrindMetric>,
    /// The part number
    pub part: Option<u64>,
    /// The pid
    pub pid: Option<i32>,
    /// The prototype for all positions in this file
    pub positions_prototype: Positions,
    /// The thread
    pub thread: Option<usize>,
}

/// The call relationship among functions
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Calls {
    /// The call count
    amount: u64,
    /// The target [`Positions`]
    positions: Positions,
}

/// The positions
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Positions(pub IndexMap<PositionType, u64>);

impl FromStr for CallgrindMetric {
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
            "syscount" => Self::SysCount,
            "systime" => Self::SysTime,
            "syscputime" => Self::SysCpuTime,
            "ge" => Self::Ge,
            "bc" => Self::Bc,
            "bcm" => Self::Bcm,
            "bi" => Self::Bi,
            "bim" => Self::Bim,
            "ildmr" => Self::ILdmr,
            "dldmr" => Self::DLdmr,
            "dldmw" => Self::DLdmw,
            "accost1" => Self::AcCost1,
            "accost2" => Self::AcCost2,
            "sploss1" => Self::SpLoss1,
            "sploss2" => Self::SpLoss2,
            _ => {
                return Err(Error::Malformed(format!(
                    "Unknown callgrind metric: '{string}'"
                )));
            }
        };
        Ok(value)
    }
}

impl Calls {
    /// Creates new `Calls` struct.
    pub fn from<I, T>(mut iter: T, mut positions: Positions) -> Self
    where
        I: AsRef<str>,
        T: Iterator<Item = I>,
    {
        let amount = iter.next().unwrap().as_ref().parse().unwrap();
        positions.set_iter_str(iter);
        Self { amount, positions }
    }
}

impl Default for Metrics<CallgrindMetric> {
    fn default() -> Self {
        Self(indexmap! {CallgrindMetric::Ir => 0})
    }
}

impl FromStr for PositionType {
    type Err = Error;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        // "addr" is taken from the callgrind_annotate script although not officially documented
        match value.to_lowercase().as_str() {
            "instr" | "addr" => Ok(Self::Instr),
            "line" => Ok(Self::Line),
            _ => Err(Error::Malformed(format!(
                "Unknown positions type: '{value}"
            ))),
        }
    }
}

impl Positions {
    /// Creates a new `Positions` from the content of an iterator.
    pub fn try_from_iter_str<I, T>(iter: T) -> Result<Self>
    where
        I: AsRef<str>,
        T: Iterator<Item = I>,
    {
        iter.map(|s| s.as_ref().parse::<PositionType>().map(|p| (p, 0)))
            .collect::<Result<IndexMap<_, _>>>()
            .map(Positions)
    }

    /// Set the positions from the contents of an iterator
    pub fn set_iter_str<I, T>(&mut self, iter: T)
    where
        I: AsRef<str>,
        T: IntoIterator<Item = I>,
    {
        for ((_, old), pos) in self.0.iter_mut().zip(iter) {
            let pos = pos.as_ref();
            *old = if let Some(hex) = pos.strip_prefix("0x") {
                u64::from_str_radix(hex, 16).unwrap()
            } else {
                pos.parse::<u64>().unwrap()
            }
        }
    }

    /// Returns the length of the positions.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns `true` if positions is empty.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Default for Positions {
    fn default() -> Self {
        Self(indexmap! {PositionType::Line => 0})
    }
}
