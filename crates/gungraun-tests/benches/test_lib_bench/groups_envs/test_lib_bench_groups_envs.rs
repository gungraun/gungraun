#![allow(clippy::unit_arg)]

use std::hint::black_box;

use gungraun::prelude::*;
use gungraun_tests::print_env;

/// Set in the environment of the system test but doesn't match [`TEST_VAR_PATTERN`]
pub const TEST_OTHER_VAR: &str = "__GUNGRAUN_OTHER_TEST_VAR";
pub const TEST_VAR_1: &str = "__GUNGRAUN_TEST_VAR_1";
pub const TEST_VAR_2: &str = "__GUNGRAUN_TEST_VAR_2";
pub const TEST_VAR_PATTERN: &str = "__GUNGRAUN_TEST_VAR_*";

#[library_benchmark]
#[bench::single(&[TEST_VAR_1])]
fn bench_print_env_single(args: &[&str]) {
    black_box(print_env(black_box(args)));
}

#[library_benchmark]
#[bench::multiple(&[TEST_VAR_1, TEST_VAR_2])]
fn bench_print_env_multiple(args: &[&str]) {
    black_box(print_env(black_box(args)));
}

#[library_benchmark]
#[bench::pattern(&[TEST_VAR_1, TEST_VAR_2])]
fn bench_print_env_pattern(args: &[&str]) {
    assert!(
        std::env::var_os(TEST_OTHER_VAR).is_none(),
        "Environment variable not matching the pass-through pattern must not be present"
    );
    black_box(print_env(black_box(args)));
}

#[library_benchmark]
#[bench::single(&["FOO=BAR"])]
fn bench_print_env_custom_single(args: &[&str]) {
    black_box(print_env(black_box(args)));
}

#[library_benchmark]
#[bench::multiple(&["FOO=BAR", "BAR=BAZ"])]
fn bench_print_env_custom_multiple(args: &[&str]) {
    black_box(print_env(black_box(args)));
}

#[library_benchmark(config = LibraryBenchmarkConfig::default().env("FOO", "BAR"))]
#[bench::multiple(
    args = (&["FOO=BAR", "BAR=BAZ"]),
    config = LibraryBenchmarkConfig::default().env("BAR", "BAZ")
)]
fn bench_print_env_when_config(args: &[&str]) {
    black_box(print_env(black_box(args)));
}

library_benchmark_group!(
    name = pass_through_single,
    config = LibraryBenchmarkConfig::default()
        .env_clear(true)
        .pass_through_env(TEST_VAR_1),
    benchmarks = bench_print_env_single
);

library_benchmark_group!(
    name = pass_through_multiple,
    config = LibraryBenchmarkConfig::default()
        .env_clear(true)
        .pass_through_envs([TEST_VAR_1, TEST_VAR_2]),
    benchmarks = bench_print_env_multiple
);

library_benchmark_group!(
    name = pass_through_pattern,
    config = LibraryBenchmarkConfig::default()
        .env_clear(true)
        .pass_through_env(TEST_VAR_PATTERN),
    benchmarks = bench_print_env_pattern
);

library_benchmark_group!(
    name = custom_single,
    config = LibraryBenchmarkConfig::default()
        .env_clear(true)
        .env("FOO", "BAR"),
    benchmarks = bench_print_env_custom_single
);

library_benchmark_group!(
    name = custom_multiple,
    config = LibraryBenchmarkConfig::default()
        .env_clear(true)
        .envs([("FOO", "BAR"), ("BAR", "BAZ")]),
    benchmarks = bench_print_env_custom_multiple
);

library_benchmark_group!(
    name = configs,
    config = LibraryBenchmarkConfig::default().env_clear(false),
    benchmarks = bench_print_env_when_config
);

main!(
    config = LibraryBenchmarkConfig::default().env_clear(false),
    library_benchmark_groups = [
        pass_through_single,
        pass_through_multiple,
        pass_through_pattern,
        custom_single,
        custom_multiple,
        configs
    ]
);
