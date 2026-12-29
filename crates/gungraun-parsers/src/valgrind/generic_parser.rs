//! TODO: DOCS

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use super::logfile_parser::{EMPTY_LINE_RE, STRIP_PREFIX_RE, parse_header};
use crate::common::model::Header;
use crate::error::Result;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum State {
    HeaderSpace,
    Body,
}

/// TODO: DOCS
pub fn parse(path: &Path) -> Result<(Header, Vec<String>)> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut iter = reader
        .lines()
        .skip_while(|l| l.as_ref().is_ok_and(|l| l.trim().is_empty()));

    let header = parse_header(&mut iter)?;
    let mut details = vec![];

    let mut state = State::HeaderSpace;
    for line in iter {
        let line = line?;
        match &state {
            State::HeaderSpace if EMPTY_LINE_RE.is_match(&line) => {}
            State::HeaderSpace | State::Body => {
                if state == State::HeaderSpace {
                    state = State::Body;
                }

                if let Some(caps) = STRIP_PREFIX_RE.captures(&line) {
                    let rest_of_line = caps.name("rest").unwrap().as_str();
                    details.push(rest_of_line.to_owned());
                } else {
                    details.push(line);
                }
            }
        }
    }

    // Remove the last empty lines from the details
    while let Some(last) = details.last() {
        if last.trim().is_empty() {
            details.pop();
        } else {
            break;
        }
    }

    Ok((header, details))
}
