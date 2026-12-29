//! Module containing dhat files for json output parser the

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use super::model::DhatData;
use crate::error::{Error, Result};

/// Parse the dhat output file at `path` into [`DhatData`]
pub fn parse(path: &Path) -> Result<DhatData> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    serde_json::from_reader(reader)
        .map_err(|error| Error::Unknown(format!("error parsing dhat data: {error}")))
}
