//! Sift core library: streaming log parsing, filtering, aggregation,
//! correlation, redaction and incident-bundle generation.
//!
//! The library contains no `unsafe` code. All processing is streaming and
//! bounded by explicit limits (see [`PipelineOptions`]).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod aggregate;
pub mod error;
pub mod event;
pub mod export;
pub mod filter;
pub mod output;
pub mod parsers;
pub mod pipeline;
pub mod redaction;
pub mod shutdown;
pub mod timestamp;

pub use aggregate::{Aggregator, FileStats, IncidentWindow, ScanReport};
pub use error::{Result, SiftError};
pub use event::{LogEvent, Severity, SourceFormat};
pub use export::{BundleOptions, BundleReport, RedactOptions, RedactReport};
pub use filter::Filter;
pub use pipeline::{
    CorrelateOptions, InputSource, PipelineOptions, QueryOptions, QueryReport, ScanOptions,
    discover_inputs, parse_timestamp_str,
};
pub use redaction::{RedactionPolicy, Redactor};
pub use shutdown::Shutdown;
