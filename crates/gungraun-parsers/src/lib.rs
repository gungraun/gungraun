//! TODO: Add docs

#![cfg_attr(docsrs, feature(doc_cfg))]
#![doc(test(attr(warn(unused))))]
#![doc(test(attr(allow(unused_extern_crates))))]
#![warn(missing_docs)]

pub mod cachegrind;
pub mod callgrind;
pub mod common;
pub mod dhat;
pub mod error;
pub mod perf;
pub mod valgrind;
