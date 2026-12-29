//! The module containing the Cachegrind summary parser
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use log::{debug, trace};

use crate::cachegrind::model::{CachegrindMetric, CachegrindProperties};
use crate::cachegrind::parser::parse_header;
use crate::common::model::{Header, Metrics};
use crate::error::{Error, Result};
use crate::valgrind::logfile_parser;

/// TODO: DOCS
pub fn parse(data: &Path, logfile: Option<&Path>) -> Result<(Header, Metrics<CachegrindMetric>)> {
    debug!(
        "Parsing cachegrind summary '{}' and logfile '{:?}'",
        data.display(),
        logfile.map(Path::display)
    );

    let (properties, metrics) = parse_data(data)?;

    let (pid, parent_pid) = if let Some(logfile) = logfile {
        let file = File::open(logfile)?;
        let header = logfile_parser::parse_header(BufReader::new(file).lines())?;
        (header.pid, header.parent_pid)
    } else {
        (0i32, None)
    };

    let header = Header {
        command: properties.cmd,
        pid,
        parent_pid,
        thread: None,
        part: None,
        desc: properties.desc,
    };

    Ok((header, metrics))
}

/// TODO: DOCS
pub fn parse_data(path: &Path) -> Result<(CachegrindProperties, Metrics<CachegrindMetric>)> {
    debug!("Parsing cachegrind summary '{}'", path.display());

    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut iter = reader.lines();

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
    }

    if let Some(metrics) = metrics {
        Ok((properties, metrics))
    } else {
        Err(Error::Malformed("No summary line found".to_owned()))
    }
}
