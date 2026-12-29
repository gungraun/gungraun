//! Parse `perf stat -j` JSON output into benchmark [`Metrics`].

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use crate::error::{Error, Result};
use crate::perf::model::{PerfStatRecord, PerfStatRecords};

/// TODO: DOCS
pub fn parse(path: &Path) -> Result<PerfStatRecords> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    parse_reader(reader)
}

/// TODO: DOCS
pub fn parse_reader<R>(reader: R) -> Result<PerfStatRecords>
where
    R: std::io::Read,
{
    serde_json::Deserializer::from_reader(reader)
        .into_iter::<PerfStatRecord>()
        .collect::<std::result::Result<Vec<_>, _>>()
        .map(PerfStatRecords)
        .map_err(|error| Error::Malformed(error.to_string()))
}
