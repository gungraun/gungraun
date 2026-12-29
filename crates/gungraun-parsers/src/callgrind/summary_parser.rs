//! The module containing the Callgrind summary/total parser

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use log::{debug, trace};

use super::parser::parse_header;
use crate::callgrind::model::{CallgrindMetric, CallgrindProperties};
use crate::common::model::Metrics;
use crate::error::{Error, Result};

/// Parse the `total:` line in the callgrind output or `summary:` if total is not present
///
/// The format is described [here](https://valgrind.org/docs/manual/cl-format.html)
///
/// The summary would usually be the first choice, but there are bugs in the summary line if
/// callgrind client requests are used, which is why the total is used as primary metric and then
/// the summary.
///
/// Regarding the summary:
///
/// For the visualization to be able to show cost percentage, a sum of the cost of the full run has
/// to be known. Usually, it is assumed that this is the sum of all cost lines in a file. But
/// sometimes, this is not correct. The "summary:" line in the header gives the full cost for the
/// profile run.
///
/// This header line specifies a summary cost, which should be equal or larger than a total over all
/// self costs. It may be larger as the cost lines may not represent all cost of the program run.
pub fn parse(path: &Path) -> Result<(CallgrindProperties, Metrics<CallgrindMetric>)> {
    debug!("Parsing callgrind summary at '{}'", path.display());

    let file = File::open(path)?;
    let mut iter = BufReader::new(file).lines();

    let properties = parse_header(&mut iter)?;

    let mut metrics = None;
    for line in iter {
        let line = line?;

        if let Some(suffix) = line.strip_prefix("summary:") {
            trace!("Found line with summary: '{line}'");

            let mut inner = properties.metrics_prototype.clone();
            inner.add_iter_str(suffix.split_ascii_whitespace())?;
            metrics = Some(inner);

            trace!("Updated counters to '{metrics:?}'");
        }

        if let Some(suffix) = line.strip_prefix("totals:") {
            trace!("Found line with totals: '{line}'");

            let mut inner = properties.metrics_prototype.clone();
            inner.add_iter_str(suffix.split_ascii_whitespace())?;
            metrics = Some(inner);

            trace!("Updated counters to '{metrics:?}'");
            break;
        }
    }

    if let Some(metrics) = metrics {
        Ok((properties, metrics))
    } else {
        Err(Error::Malformed(
            "No summary or totals line found".to_owned(),
        ))
    }
}
