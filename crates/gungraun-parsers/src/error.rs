//! TODO: DOCS

use std::io;
use std::num::ParseIntError;

use thiserror::Error as ThisError;

/// TODO: DOCS
pub type Result<T> = std::result::Result<T, Error>;

/// TODO: DOCS
/// TODO: Improve the error messages
#[derive(ThisError, Debug)]
pub enum Error {
    /// TODO: DOCS
    #[error("parsing data should be present")]
    Empty,
    /// TODO: DOCS
    #[error("a command should be present")]
    MissingCommand,
    /// TODO: DOCS
    #[error("the data should not be malformed: {0}")]
    Malformed(String),
    /// TODO: DOCS
    #[error("failed due to I/O error")]
    IOError(#[from] io::Error),
    /// TODO: DOCS
    #[error("pid should be valid")]
    PidError(#[from] ParseIntError),
    /// TODO: DOCS
    #[error("{0}")]
    Unknown(String),
}
