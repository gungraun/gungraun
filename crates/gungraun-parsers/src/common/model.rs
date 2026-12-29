//! TODO: DOCS

use std::hash::Hash;
use std::ops::Add;

use indexmap::IndexMap;

use crate::error::Result;

/// The combined header of output and log files
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    /// The path to the executed command with command-line arguments
    pub command: String,
    /// Some output files contain a description (desc:) field
    pub desc: Vec<String>,
    /// The parent pid of the profile
    pub parent_pid: Option<i32>,
    /// The part number (currently only Callgrind)
    pub part: Option<u64>,
    /// The pid of the profile
    pub pid: i32,
    /// The thread number (currently only Callgrind)
    pub thread: Option<usize>,
}

/// TODO: DOCS
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metrics<T: Hash + Eq>(pub IndexMap<T, u64>);

impl<K> Metrics<K>
where
    K: Hash + Eq + Clone,
{
    /// Sum this `Metric` with another `Metric`
    ///
    /// Do not use this method if both `Metrics` can differ in their keys order.
    pub fn add(&mut self, other: &Self) {
        for (this, other) in self.0.values_mut().zip(other.0.values()) {
            *this = this.add(other);
        }
    }

    /// Add metrics from an iterator over strings
    ///
    /// Adding metrics stops as soon as there are no more keys in this `Metrics` or no more values
    /// in the iterator. This property is especially important for the metrics from the Callgrind
    /// output files. From the documentation of the Callgrind format:
    ///
    /// > If a cost line specifies less event counts than given in the "events" line, the
    /// > rest is assumed to be zero.
    ///
    /// # Errors
    ///
    /// If one of the strings in the iterator is not parsable as u64 or f64
    pub fn add_iter_str<I, T>(&mut self, iter: T) -> Result<()>
    where
        I: AsRef<str>,
        T: IntoIterator<Item = I>,
    {
        for (this, other) in self.0.values_mut().zip(iter) {
            *this += other.as_ref().parse::<u64>()?;
        }

        Ok(())
    }
}

impl<I> FromIterator<I> for Metrics<I>
where
    I: Hash + Eq,
{
    fn from_iter<T>(iter: T) -> Self
    where
        T: IntoIterator<Item = I>,
    {
        Self(
            iter.into_iter()
                .map(|metric| (metric, 0))
                .collect::<IndexMap<_, _>>(),
        )
    }
}
