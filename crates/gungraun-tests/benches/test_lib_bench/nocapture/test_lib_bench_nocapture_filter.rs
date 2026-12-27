use gungraun::prelude::*;
use gungraun::{Callgrind, Perf, Tool};

#[library_benchmark]
fn print_event_messages() {
    println!("Events enabled");
    println!("Events disabled");
}

#[library_benchmark]
fn print_benchmark_output() {
    println!("Benchmark output");
}

library_benchmark_group!(
    name = fallback_to_callgrind,
    config = LibraryBenchmarkConfig::default()
        .default_tool(Tool::Perf)
        .tool(Perf::default().enable(false))
        .tool(Callgrind::default()),
    benchmarks = [print_event_messages]
);

library_benchmark_group!(
    name = fallback_to_perf,
    config = LibraryBenchmarkConfig::default()
        .default_tool(Tool::Callgrind)
        .tool(Callgrind::default().enable(false))
        .tool(Perf::default().event_set("task-clock,cpu-clock,faults,context-switches")),
    benchmarks = [print_benchmark_output]
);

main!(library_benchmark_groups = [fallback_to_callgrind, fallback_to_perf]);
