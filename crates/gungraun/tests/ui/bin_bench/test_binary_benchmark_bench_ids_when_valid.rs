use gungraun::prelude::*;

#[binary_benchmark]
#[bench::first()]
#[bench::second()]
fn bench_distinct() -> gungraun::Command {
    gungraun::Command::new("some")
}

// The ids `same`, `same_0` and `same_1` are distinct
#[binary_benchmark]
#[bench::same(1)]
#[benches::same(2, 3)]
fn bench_and_benches(arg: i32) -> gungraun::Command {
    gungraun::Command::new(arg.to_string())
}

// The ids `same_0`, `same_1` and `same_2` are distinct
#[binary_benchmark]
#[benches::same(1, 2)]
#[bench::same_2(3)]
fn benches_and_bench(arg: i32) -> gungraun::Command {
    gungraun::Command::new(arg.to_string())
}

// The `iter` benchmarks get the ids `same_0`, `same_1`, ... at runtime, but never ids with
// leading zeros like `same_00` or `same_01`
#[binary_benchmark]
#[benches::same(iter = vec![1, 2])]
#[bench::same_00(3)]
#[bench::same_01(4)]
#[bench::same_0_0(5)]
fn benches_with_iter_and_bench(arg: i32) -> gungraun::Command {
    gungraun::Command::new(arg.to_string())
}

// The `iter` benchmarks get the ids `same_0`, `same_1`, ... and `same_0_0`, `same_0_1`, ... at
// runtime
#[binary_benchmark]
#[benches::same(iter = vec![1, 2])]
#[benches::same_0(iter = vec![3, 4])]
fn benches_with_iter_and_benches_with_iter(arg: i32) -> gungraun::Command {
    gungraun::Command::new(arg.to_string())
}

// The ids `same_0` and `same_1_0` are distinct
#[binary_benchmark]
#[benches::same(1)]
#[benches::same_1(2)]
fn benches_and_benches(arg: i32) -> gungraun::Command {
    gungraun::Command::new(arg.to_string())
}

// The same ids in different benchmark functions are allowed
#[binary_benchmark]
#[bench::same()]
fn bench_other() -> gungraun::Command {
    gungraun::Command::new("some")
}

fn main() {}
