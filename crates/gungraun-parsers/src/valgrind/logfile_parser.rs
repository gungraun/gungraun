//! The module containing the basic elements for parsing log files

use std::sync::LazyLock;

use regex::Regex;

use crate::common::model::Header;
use crate::error::{Error, Result};

// The different regex have to consider --time-stamp=yes which adds a timestamp into the prefix
/// The regex matching an empty line which contains just the prefix
pub static EMPTY_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(==|--)([0-9:.]+\s+)?[0-9]+(==|--)\s*$").expect("Regex should compile")
});
/// Regex to extract `key: value` based lines
pub static EXTRACT_FIELDS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(==|--)([0-9:.]+\s+)?[0-9]+(==|--)\s*(?<key>.*?)\s*:\s*(?<value>.*)\s*$")
        .expect("Regex should compile")
});
/// Regex to extract the pid from the prefix
static EXTRACT_PID_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(==|--)([0-9:.]+\s+)?(?<pid>[0-9]+)(==|--).*").expect("Regex should compile")
});
/// A regex to strip the prefix
pub static STRIP_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(==|--)([0-9:.]+\s+)?[0-9]+(==|--) (?<rest>.*)$")
        .expect("Regex should compile")
});

/// Utility function to extract the pid from a `line` of a logfile
pub fn extract_pid(line: &str) -> Result<i32> {
    EXTRACT_PID_RE
        .captures(line.trim())
        .ok_or_else(|| Error::Malformed("Log output should not be malformed".to_owned()))?
        .name("pid")
        .ok_or_else(|| Error::Malformed("Log output should contain pid".to_owned()))?
        .as_str()
        .parse::<i32>()
        .map_err(Into::into)
}

/// Parse the logfile header
///
/// The logfile header is the same for all tools
pub fn parse_header<I, T>(mut lines: T) -> Result<Header>
where
    T: Iterator<Item = std::io::Result<I>>,
    I: AsRef<str>,
{
    let next = lines.next().transpose()?;

    let (pid, next) = if let Some(next) = next {
        (extract_pid(next.as_ref())?, next)
    } else {
        return Err(Error::Empty);
    };

    let mut parent_pid = None;
    let mut command = None;
    for line in std::iter::once(Ok(next)).chain(lines) {
        let line = line?;
        let line = line.as_ref();

        if EMPTY_LINE_RE.is_match(line) {
            // The header is separated from the body by at least one empty line. The first
            // empty line is removed from the iterator.
            break;
        } else if let Some(caps) = EXTRACT_FIELDS_RE.captures(line) {
            let key = caps.name("key").unwrap().as_str();

            // These unwraps are safe. If there is a key, there is also a value present
            match key.to_ascii_lowercase().as_str() {
                "command" => {
                    let value = caps.name("value").unwrap().as_str();
                    command = Some(value.to_owned());
                }
                "parent pid" => {
                    let value = caps.name("value").unwrap().as_str().to_owned();
                    parent_pid = Some(value.as_str().parse::<i32>()?);
                }
                _ => {
                    // Ignore other header lines
                }
            }
        } else {
            // Some malformed header line which we ignore
        }
    }

    Ok(Header {
        command: command.ok_or(Error::MissingCommand)?,
        pid,
        parent_pid,
        thread: None,
        part: None,
        desc: vec![],
    })
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::equals_sign(
        "==1746070== Cachegrind, a high-precision tracing profiler",
        1_746_070_i32
    )]
    #[case::hyphen(
        "--1746070-- warning: L3 cache found, using its data for the LL simulation.",
        1_746_070_i32
    )]
    #[case::timestamp(
        "==00:00:00:00.000 1811497== Callgrind, a call-graph generating cache profiler",
        1_811_497_i32
    )]
    fn test_extract_pid(#[case] haystack: &str, #[case] expected: i32) {
        let actual = extract_pid(haystack).unwrap();
        assert_eq!(actual, expected);
    }
}
