//! TODO: DOCS

use serde::{Deserialize, Serialize};

use crate::common::model::Header;

/// The perf coordination log marker the harness uses to report calibrated repetition counts.
///
/// Perf-managed runs parse this prefix from the perf log body and treat the trailing value as the
/// repetition count selected by the harness.
pub const PERF_REPETITIONS_MARKER: &str = "gungraun::__perf_repetitions:";

/// Parsed metadata extracted from a perf log file.
///
/// Perf log parsing yields the structured header used for benchmark output and the repetition count
/// written by Gungraun's perf harness.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerfLogData {
    /// Structured header parsed from the log file prologue.
    pub header: Header,
    /// Repetition count parsed from the first perf repetition marker.
    ///
    /// If no repetition marker is present, this is `0`.
    pub repetitions: usize,
}

/// A single record from `perf stat --json` output.
///
/// Fields are context-dependent: core fields (`counter_value`, `event`) are always present;
/// aggregation fields appear based on the `--per-*` flag used; metric and runtime fields appear
/// based on other flags.
///
/// Based on the Linux kernel's `tools/perf/util/stat-display.c`, these are **all** the JSON fields
/// that `perf stat` can emit. Not all of them are documented in `man perf-stat`:
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct PerfStatRecord {
    /// Cache aggregation identifier (e.g. `"S0-D0-L3-ID0"`).
    /// Introduced by `--per-cache`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache: Option<String>,
    /// Cgroup name.
    /// Introduced by `-G` / `--cgroup`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cgroup: Option<String>,
    /// Cluster aggregation identifier (e.g. `"S0-D0-CLS0"`).
    /// Introduced by `--per-cluster`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cluster: Option<String>,
    /// Core aggregation identifier (e.g. `"S0-D0-C0"`).
    /// Introduced by `--per-core`, or with `--per-core` + no `--percore-show-thread`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub core: Option<String>,
    /// Counter value as a string. May be a float like `"1000000.000000"`,
    /// or `"<not supported>"` / `"<not counted>"` for unsupported or not counted events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counter_value: Option<String>,
    /// Number of hardware counters aggregated.
    /// Introduced by non-global aggregation modes (`--per-core`, `--per-socket`, etc.).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counters: Option<u64>,
    /// CPU identifier as a string (e.g. `"0"`).
    /// Introduced by `--per-core` (without `--percore-show-thread`) or `--per-thread` when the CPU
    /// ID is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<String>,
    /// Die aggregation identifier (e.g. `"S0-D0"`).
    /// Introduced by `--per-die`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub die: Option<String>,
    /// Event name (e.g. `"cycles"`, `"instructions"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// Time the event was enabled, in nanoseconds.
    /// Present when the counter was not running 100% of the time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_runtime: Option<u64>,
    /// Mean value of this [`Self::event`], added by Gungraun.
    ///
    /// This field is populated from [`PerfStats::mean`] when the record is re-constructed and
    /// written back from processed and analyzed perf data.
    ///
    /// [`PerfStats::mean`]: crate::metrics::model::PerfStats
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gungraun_mean: Option<f64>,
    /// Number of samples (n) of this [`Self::event`], added by Gungraun.
    ///
    /// This field is populated from [`PerfStats::n`] when the record is re-constructed and
    /// written back from processed and analyzed perf data.
    ///
    /// [`PerfStats::n`]: crate::metrics::model::PerfStats
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gungraun_n: Option<u64>,
    /// Timestamp as seconds since epoch (e.g. `1234.567890123`).
    /// Introduced by `-I` / `--interval-print`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<f64>,
    /// Metric threshold classification: `"unknown"`, `"bad"`, `"nearly bad"`, `"less good"`, or
    /// `"good"`.
    /// Introduced when metric threshold evaluation is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_threshold: Option<String>,
    /// Unit of a derived metric (e.g. `"insn per cycle"`).
    /// Present when a metric is associated with the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_unit: Option<String>,
    /// Value of a derived metric as a string, or `"none"`.
    /// Present when a metric is associated with the event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric_value: Option<String>,
    /// Metric group name.
    /// Introduced by `--metricgroup` / metric group grouping.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metricgroup: Option<String>,
    /// Node aggregation identifier (e.g. `"N0"`).
    /// Introduced by `--per-node`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    /// Percentage of time the counter was running (e.g. `100.00`).
    /// Present when `event_runtime` is present and the counter was not running 100% of the enabled
    /// time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pcnt_running: Option<f64>,
    /// Socket aggregation identifier (e.g. `"S0"`). Introduced by `--per-socket`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub socket: Option<String>,
    /// Thread identifier (e.g. `"comm-pid"`). Introduced by `--per-thread`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread: Option<String>,
    /// Event unit (e.g. `"nJ"`, `"MiB"`).
    /// Present when the event has an associated unit but can be empty for an absent unit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Relative standard deviation as a percentage (coefficient of variation).
    /// Despite the JSON key name `"variance"`, this is not statistical variance; it is `100 *
    /// stddev / mean` — the same value shown as `( +-X.XX% )` in text mode. Introduced by `-r` /
    /// `--repeat`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variance: Option<f64>,
}

/// TODO: DOCS
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerfStatRecords(pub Vec<PerfStatRecord>);
