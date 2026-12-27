//! This module contains test fixtures for gungraun-runner types
//!
//! The fixtures are usable via the `__fixtures` feature gate in other packages than gungraun-runner
//! and in the gungraun-runner crate itself within cfg(test) modules

#![allow(missing_docs)]

pub mod api;
pub mod perf;

use std::borrow::Cow;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command as StdCommand, Stdio as StdStdio};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use bon::builder;
use gungraun_common::SupportedTools;

use crate::api::{
    CachegrindMetric, DelayKind, DhatMetric, EntryPoint, EventKind, ExitWith, PerfRunMode,
    RawToolArgs, SanitizeOutput, Tool, ToolOutputFormat, ToolSpec, ToolSpecOptions, ToolSpecs,
};
use crate::metrics::model::{Metric, Metrics, PerfStats, StatisticalMetric, ToolMetrics};
use crate::runner::bin_bench::Delay;
use crate::runner::cachegrind::args::CachegrindArgs;
use crate::runner::cachegrind::regression::CachegrindRegressionConfig;
use crate::runner::callgrind::args::CallgrindArgs;
use crate::runner::common::{Assistant, AssistantKind, BaselineKind, Config, ModulePath};
use crate::runner::dhat::regression::DhatRegressionConfig;
use crate::runner::format::OutputFormat;
use crate::runner::meta::Metadata;
use crate::runner::perf::args::{DEFAULT_PERF_EVENTS, PerfStatArgs};
use crate::runner::tasks::ProcessHandler;
use crate::runner::tool::args::{
    FairSched, ToolArgs, ToolArgsLike, ValgrindArgs, ValgrindTool, Vgdb,
};
use crate::runner::tool::config::{
    DEFAULT_PERF_ALPHA, DEFAULT_PERF_NON_ZERO_METRICS, DhatConfig, PerfConfig, ToolConfig,
    ToolConfigBuilder, ToolConfigOptions, ToolConfigs, ToolFlamegraphConfig,
};
use crate::runner::tool::parser::{Header, ParserOutput};
use crate::runner::tool::path::{ToolOutputPath, ToolOutputPathKind};
use crate::runner::tool::regression::ToolRegressionConfig;
use crate::runner::tool::run::{RunOptions, ToolCommand, ToolCommandChild};
use crate::units::Unit;

pub const DEFAULT_TOOL: Tool = Tool::Callgrind;

#[builder(finish_fn = "fx")]
pub fn assistant_f(kind: AssistantKind) -> Assistant {
    Assistant::new_main_assistant(kind, vec![], false)
}

#[builder(finish_fn = "fx")]
pub fn bench_child_f(
    exe: &Path,
    args: Option<&[&str]>,
    stdout: Option<StdStdio>,
) -> (PathBuf, Child) {
    let child = command_child_f()
        .exe(exe)
        .maybe_args(args)
        .maybe_stdout(stdout)
        .fx();

    (exe.to_path_buf(), child)
}

#[builder(finish_fn = "fx")]
pub fn cachegrind_regression_config_f(
    soft_limits: Option<Vec<(CachegrindMetric, f64)>>,
    hard_limits: Option<Vec<(CachegrindMetric, Metric)>>,
    fail_fast: Option<bool>,
) -> CachegrindRegressionConfig {
    CachegrindRegressionConfig {
        soft_limits: soft_limits.unwrap_or_default(),
        hard_limits: hard_limits.unwrap_or_default(),
        fail_fast: fail_fast.unwrap_or(false),
    }
}

#[builder(finish_fn = "fx")]
pub fn command_child_f(exe: &Path, args: Option<&[&str]>, stdout: Option<StdStdio>) -> Child {
    let mut command = StdCommand::new(exe);
    if let Some(args) = args {
        command.args(args);
    }
    if let Some(stdout) = stdout {
        command.stdout(stdout);
    }

    command
        .spawn()
        .expect("Spawning the process should succeed.")
}

#[builder(finish_fn = "fx")]
pub fn config_f(
    bench_bin: &Path,
    bench_file: Option<&Path>,
    metadata: Option<&Metadata>,
) -> Config {
    Config {
        bench_bin: bench_bin.to_path_buf(),
        bench_file: bench_file
            .map_or_else(|| PathBuf::from("does_not_exist.rs"), Path::to_path_buf),
        meta: metadata.map_or_else(|| metadata_f().fx(), Clone::clone),
        module_path: ModulePath::new("does_not_exist"),
        package_dir: PathBuf::from("test_package"),
    }
}

#[builder(finish_fn = "fx")]
pub fn delay_f(poll: Option<Duration>, timeout: Option<Duration>, kind: DelayKind) -> Delay {
    Delay {
        kind,
        poll: poll.unwrap_or(Duration::from_millis(50)),
        timeout: timeout.unwrap_or(Duration::from_secs(1)),
    }
}

#[builder(finish_fn = "fx")]
pub fn dhat_regression_config_f(
    soft_limits: Option<Vec<(DhatMetric, f64)>>,
    hard_limits: Option<Vec<(DhatMetric, Metric)>>,
    fail_fast: Option<bool>,
) -> DhatRegressionConfig {
    DhatRegressionConfig {
        soft_limits: soft_limits.unwrap_or_default(),
        hard_limits: hard_limits.unwrap_or_default(),
        fail_fast: fail_fast.unwrap_or(false),
    }
}

#[builder(finish_fn = "fx")]
pub fn force_shutdown_f(yes: Option<bool>) -> Arc<AtomicBool> {
    Arc::new(AtomicBool::new(yes.unwrap_or(false)))
}

#[builder(finish_fn = "fx")]
pub fn header_f(
    part: Option<u64>,
    #[builder(into)] command: Option<String>,
    pid: Option<i32>,
    thread: Option<usize>,
) -> Header {
    Header {
        command: command.unwrap_or_else(|| "/some/command".to_owned()),
        desc: vec![],
        parent_pid: None,
        part,
        pid: pid.unwrap_or(1),
        thread,
    }
}

#[builder(finish_fn = "fx")]
pub fn metadata_f(
    #[builder(default = vec![], with = FromIterator::from_iter)] raw_command_line_args: Vec<&str>,
    target: Option<&str>,
    supported_tools: Option<SupportedTools>,
) -> Metadata {
    // Cargo sets `--bench` for `cargo bench`; its absence selects test mode. Keep fixtures in
    // benchmark mode by default. Pass `--test=true` in `raw_command_line_args` to select test mode.
    let args = std::iter::once("--bench".to_owned())
        .chain(raw_command_line_args.into_iter().map(ToOwned::to_owned))
        .collect::<Vec<String>>();
    let target = target.unwrap_or("x86_64-unknown-linux-gnu");
    let supported_tools = supported_tools.unwrap_or_else(|| supported_tools_f().fx());

    Metadata::new(&args, target, supported_tools).expect("metadata should be valid")
}

#[builder(finish_fn = "fx")]
pub fn module_path_f() -> ModulePath {
    ModulePath::new("test::path")
}

#[builder(finish_fn = "fx")]
pub fn parser_output_f(
    path: Option<PathBuf>,
    header: Option<Header>,
    tool_metrics: Option<ToolMetrics>,
) -> ParserOutput {
    ParserOutput {
        details: vec![],
        header: header.unwrap_or_else(|| header_f().fx()),
        metrics: tool_metrics.unwrap_or_else(|| ToolMetrics::None),
        path: path.unwrap_or_else(|| PathBuf::from("/does/not/exist")),
    }
}

#[builder(finish_fn = "fx")]
pub fn process_handler_f(
    set_force_shutdown: Option<Arc<AtomicBool>>,
    assistant: Option<(AssistantKind, Child)>,
    setup_is_parallel: Option<bool>,
    bench: Option<ToolCommandChild>,
) -> ProcessHandler {
    let mut handler = ProcessHandler::new(
        set_force_shutdown.unwrap_or_else(|| force_shutdown_f().fx()),
        module_path_f().fx(),
        false,
        Duration::from_millis(50),
        None,
    );

    if let Some(parallel) = setup_is_parallel {
        handler.setup_is_parallel = parallel;
    }

    if let Some((kind, child)) = assistant {
        let started = std::time::Instant::now();
        match kind {
            AssistantKind::Setup => {
                handler.setup = Some((kind.id(), child));
                handler.setup_started = Some(started);
            }
            AssistantKind::Teardown => {
                handler.teardown = Some((kind.id(), child));
                handler.teardown_started = Some(started);
            }
        }
    }

    if let Some(child) = bench {
        handler.bench = Some(child);
        handler.process_started = Some(std::time::Instant::now());
    }

    handler
}

#[builder(finish_fn = "fx")]
pub fn run_options_f(env_clear: Option<bool>) -> RunOptions {
    // Sometimes necessary to be able to run the tests with valgrind
    let valgrind_lib = OsString::from("VALGRIND_LIB");

    let mut envs = HashMap::new();
    if let Some(value) = std::env::var_os(&valgrind_lib) {
        envs.insert(valgrind_lib, value);
    }

    RunOptions {
        current_dir: None,
        delay: None,
        env_clear: env_clear.unwrap_or(true),
        envs,
        exit_with: None,
        sandbox: None,
        setup: None,
        stderr: None,
        stdin: None,
        stdout: None,
        teardown: None,
    }
}

#[builder(finish_fn = "fx")]
pub fn setup_child_f(
    exe: &Path,
    args: Option<&[&str]>,
    stdout: Option<StdStdio>,
) -> (AssistantKind, Child) {
    let child = command_child_f()
        .exe(exe)
        .maybe_args(args)
        .maybe_stdout(stdout)
        .fx();
    (AssistantKind::Setup, child)
}

#[builder(finish_fn = "fx", on(Metric, into))]
pub fn statistical_metric_perf_f(
    metric: Metric,
    event_runtime: Option<u64>,
    pcnt_running: Option<f64>,
    rse: Option<f64>,
    n: Option<u64>,
    mean: Option<f64>,
    unit: Option<Unit>,
) -> StatisticalMetric<PerfStats> {
    StatisticalMetric::new(
        metric,
        PerfStats::new(event_runtime, pcnt_running, rse, n, mean),
        unit,
    )
}

#[builder(finish_fn = "fx")]
pub fn supported_tools_f(perf: Option<bool>, valgrind: Option<bool>) -> SupportedTools {
    SupportedTools {
        perf: perf.unwrap_or(true),
        valgrind: valgrind.unwrap_or(true),
    }
}

#[builder(finish_fn = "fx")]
pub fn teardown_child_f(
    exe: &Path,
    args: Option<&[&str]>,
    stdout: Option<StdStdio>,
) -> (AssistantKind, Child) {
    let child = command_child_f()
        .exe(exe)
        .maybe_args(args)
        .maybe_stdout(stdout)
        .fx();
    (AssistantKind::Teardown, child)
}

#[builder(finish_fn = "fx")]
pub fn test_file_f(dir: Option<&Path>) -> (PathBuf, File) {
    let path = if let Some(dir) = dir {
        dir.join("test-file")
    } else {
        PathBuf::from("test-file")
    };
    let file = File::create(&path).expect("Creating the test file should succeed");

    (path, file)
}

#[builder(finish_fn = "fx")]
pub fn tool_command_child_f(
    exe: &Path,
    args: Option<&[&str]>,
    output_path: ToolOutputPath,
    tool: Option<Tool>,
    exit_with: Option<ExitWith>,
    stdout: Option<StdStdio>,
) -> ToolCommandChild {
    let (path, child) = bench_child_f()
        .exe(exe)
        .maybe_args(args)
        .maybe_stdout(stdout)
        .fx();

    ToolCommandChild::new(
        tool.unwrap_or(DEFAULT_TOOL),
        child,
        path,
        exit_with,
        output_path,
        None,
    )
}

#[builder(finish_fn = "fx")]
pub fn tool_command_f(
    executable: Option<&Path>,
    output_path: &ToolOutputPath,
    metadata: Option<Metadata>,
    run_options: Option<&RunOptions>,
    tool_config: Option<&ToolConfig>,
) -> ToolCommand {
    let meta = metadata.unwrap_or_else(|| metadata_f().fx());

    let run_options = run_options.map_or_else(|| Cow::Owned(run_options_f().fx()), Cow::Borrowed);

    let tool_config = if let Some(tool_config) = tool_config {
        tool_config.clone()
    } else {
        tool_config_f().fx()
    };

    ToolCommand::new(
        &tool_config,
        &meta,
        output_path,
        &run_options,
        executable.unwrap_or_else(|| Path::new("benchmark")),
        None,
    )
    .unwrap()
}

#[builder(finish_fn = "fx")]
pub fn tool_config_builder_f(
    tool: Option<Tool>,
    is_default: Option<bool>,
    tool_spec: Option<ToolSpec>,
    #[builder(default = vec![], with = FromIterator::from_iter)] raw_command_line_args: Vec<&str>,
    valgrind_args: Option<RawToolArgs>,
) -> ToolConfigBuilder {
    ToolConfigBuilder::new(
        tool.unwrap_or(DEFAULT_TOOL),
        tool_spec,
        is_default.unwrap_or(true),
        &HashMap::default(),
        &module_path_f().fx(),
        Option::default(),
        &metadata_f()
            .raw_command_line_args(raw_command_line_args)
            .fx(),
        &valgrind_args.unwrap_or_default(),
        &EntryPoint::Default,
        None,
    )
    .expect("ToolConfigBuilder should be valid")
}

#[builder(finish_fn = "fx")]
pub fn tool_config_f(
    tool: Option<Tool>,
    is_default: Option<bool>,
    events: Option<String>,
    entry_point: Option<EntryPoint>,
    part: Option<usize>,
    sanitize_output: Option<SanitizeOutput>,
    has_analyzer: Option<bool>,
    options: Option<ToolConfigOptions>,
    timeout: Option<Duration>,
) -> ToolConfig {
    let tool = tool.unwrap_or(DEFAULT_TOOL);
    let args = match tool {
        Tool::Perf => ToolArgs::Perf(PerfStatArgs::default().into()),
        Tool::Callgrind => ToolArgs::Valgrind(
            CallgrindArgs::try_from_raw_tool_args(tool, &[])
                .unwrap()
                .into(),
        ),
        Tool::Cachegrind => ToolArgs::Valgrind(
            CachegrindArgs::try_from_raw_tool_args(tool, &[])
                .unwrap()
                .into(),
        ),
        _ => ToolArgs::Valgrind(ValgrindArgs::try_from_raw_tool_args(tool, &[]).unwrap()),
    };

    let options = options.unwrap_or_else(|| match tool {
        Tool::Perf => ToolConfigOptions::Perf(PerfConfig {
            alpha: DEFAULT_PERF_ALPHA,
            events: events.unwrap_or_else(|| DEFAULT_PERF_EVENTS.to_owned()),
            non_zero_metrics: DEFAULT_PERF_NON_ZERO_METRICS
                .iter()
                .map(ToString::to_string)
                .collect(),
            run_mode: PerfRunMode::default(),
            use_sampling: false,
            min_pcnt_running: 100.0,
        }),
        Tool::DHAT => ToolConfigOptions::DHAT(DhatConfig {
            frames: Vec::default(),
        }),
        Tool::Callgrind => ToolConfigOptions::Callgrind,
        Tool::Cachegrind => ToolConfigOptions::Cachegrind,
        Tool::Memcheck => ToolConfigOptions::Memcheck,
        Tool::Helgrind => ToolConfigOptions::Helgrind,
        Tool::DRD => ToolConfigOptions::DRD,
        Tool::Massif => ToolConfigOptions::Massif,
        Tool::BBV => ToolConfigOptions::BBV,
    });

    ToolConfig::new(
        args,
        ToolRegressionConfig::None,
        ToolFlamegraphConfig::None,
        entry_point.unwrap_or(EntryPoint::None),
        is_default.unwrap_or(true),
        sanitize_output.unwrap_or(SanitizeOutput::Yes),
        part,
        options,
        has_analyzer.unwrap_or(true),
        timeout,
    )
}

#[builder(finish_fn = "fx")]
pub fn tool_configs_f(
    #[builder(default = vec![], with = FromIterator::from_iter)] raw_command_line_args: Vec<&str>,
    tool_specs: Option<ToolSpecs>,
    default_tool: Option<Tool>,
    valgrind_args: Option<RawToolArgs>,
    default_entry_point: Option<EntryPoint>,
) -> ToolConfigs {
    let meta = metadata_f()
        .raw_command_line_args(raw_command_line_args)
        .fx();
    let module_path = module_path_f().fx();
    let mut output_format = OutputFormat::default();

    ToolConfigs::new(
        &mut output_format,
        tool_specs.unwrap_or_default(),
        &module_path,
        None,
        &meta,
        default_tool.unwrap_or(DEFAULT_TOOL),
        &default_entry_point.unwrap_or(EntryPoint::None),
        &valgrind_args.unwrap_or_default(),
        &HashMap::default(),
        None,
    )
    .expect("tool configs should be valid")
}

#[builder(finish_fn = "fx")]
pub fn tool_metrics_cachegrind_f(
    #[builder(default = vec![], with = FromIterator::from_iter)] metrics: Vec<(
        CachegrindMetric,
        Metric,
    )>,
    with_cache_metrics: Option<bool>,
) -> ToolMetrics {
    let metrics = if with_cache_metrics.is_some_and(|b| b) {
        let mut this = Metrics::with_metric_kinds([
            (CachegrindMetric::Ir, 0),
            (CachegrindMetric::Dr, 0),
            (CachegrindMetric::Dw, 0),
            (CachegrindMetric::I1mr, 0),
            (CachegrindMetric::D1mr, 0),
            (CachegrindMetric::D1mw, 0),
            (CachegrindMetric::ILmr, 0),
            (CachegrindMetric::DLmr, 0),
            (CachegrindMetric::DLmw, 0),
        ]);
        for (k, v) in metrics {
            this.insert(k, v);
        }
        this
    } else {
        Metrics::with_metric_kinds(metrics)
    };
    ToolMetrics::Cachegrind(metrics)
}

#[builder(finish_fn = "fx")]
pub fn tool_metrics_callgrind_f(
    #[builder(default = vec![], with = FromIterator::from_iter)] metrics: Vec<(EventKind, Metric)>,
    with_cache_metrics: Option<bool>,
) -> ToolMetrics {
    let metrics = if with_cache_metrics.is_some_and(|b| b) {
        let mut this = Metrics::with_metric_kinds([
            (EventKind::Ir, 0),
            (EventKind::Dr, 0),
            (EventKind::Dw, 0),
            (EventKind::I1mr, 0),
            (EventKind::D1mr, 0),
            (EventKind::D1mw, 0),
            (EventKind::ILmr, 0),
            (EventKind::DLmr, 0),
            (EventKind::DLmw, 0),
        ]);
        for (k, v) in metrics {
            this.insert(k, v);
        }
        this
    } else {
        Metrics::with_metric_kinds(metrics)
    };
    ToolMetrics::Callgrind(metrics)
}

#[builder(finish_fn = "fx")]
pub fn tool_output_path_f(
    target_dir: &Path,
    tool: Option<Tool>,
    name: Option<&str>,
    module_path_string: Option<&str>,
    init: Option<bool>,
    #[builder(default = vec![], with = FromIterator::from_iter)] files: Vec<(&str, &str)>,
) -> ToolOutputPath {
    let path = ToolOutputPath::new(
        ToolOutputPathKind::Out,
        tool.unwrap_or(Tool::Callgrind),
        &BaselineKind::Old,
        target_dir,
        &module_path_string.map_or_else(|| module_path_f().fx(), ModulePath::new),
        name.unwrap_or("foo"),
        false,
    )
    .unwrap();

    if init.unwrap_or(false) {
        path.init()
            .expect("Initializing the output path should succeed");
    }

    if !files.is_empty() {
        let dir = path.dest_dir();
        for (path, content) in files {
            std::fs::write(dir.join(path), content).unwrap();
        }
    }

    path
}

#[builder(finish_fn = "fx")]
pub fn tool_spec_f(
    tool: Option<Tool>,
    enable: Option<bool>,
    entry_point: Option<EntryPoint>,
    flamegraph_config: Option<crate::api::ToolFlamegraphConfig>,
    options: Option<ToolSpecOptions>,
    output_format: Option<ToolOutputFormat>,
    raw_tool_args: Option<RawToolArgs>,
    regression_config: Option<crate::api::ToolRegressionConfig>,
    sanitize_output: Option<SanitizeOutput>,
    show_log: Option<bool>,
) -> ToolSpec {
    let tool = tool.unwrap_or(DEFAULT_TOOL);
    let options = options.unwrap_or(ToolSpecOptions::None);

    ToolSpec {
        enable,
        entry_point,
        flamegraph_config,
        tool,
        output_format,
        raw_tool_args: raw_tool_args.unwrap_or_default(),
        regression_config,
        sanitize_output,
        show_log,
        options,
    }
}

#[builder(finish_fn = "fx")]
pub fn valgrind_args_f(
    tool: Option<ValgrindTool>,
    error_exitcode: Option<&str>,
    fair_sched: Option<FairSched>,
    other: Option<Vec<String>>,
    trace_children: Option<bool>,
    verbose: Option<bool>,
    vgdb: Option<Vgdb>,
) -> ValgrindArgs {
    let mut args = ValgrindArgs::new(tool.unwrap_or(ValgrindTool::Memcheck));
    if let Some(value) = error_exitcode {
        value.clone_into(&mut args.error_exitcode);
    }
    if let Some(value) = fair_sched {
        args.fair_sched = value;
    }
    if let Some(value) = other {
        args.other.extend(value);
    }
    if let Some(value) = trace_children {
        args.trace_children = value;
    }
    if let Some(value) = verbose {
        args.verbose = value;
    }
    if let Some(value) = vgdb {
        args.vgdb = value;
    }

    args
}
