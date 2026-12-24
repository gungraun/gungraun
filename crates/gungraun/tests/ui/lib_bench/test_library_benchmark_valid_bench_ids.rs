use gungraun::prelude::*;

#[library_benchmark]
#[bench::first()]
#[bench::second()]
fn bench_distinct() {}

// The ids `same`, `same_0` and `same_1` are distinct
#[library_benchmark]
#[bench::same(1)]
#[benches::same(2, 3)]
fn bench_and_benches(_arg: i32) {}

// The ids `same_0`, `same_1` and `same_2` are distinct
#[library_benchmark]
#[benches::same(1, 2)]
#[bench::same_2(3)]
fn benches_and_bench(_arg: i32) {}

// The `iter` benchmarks get the ids `same_0`, `same_1`, ... at runtime, but never ids with
// leading zeros like `same_00` or `same_01`
#[library_benchmark]
#[benches::same(iter = vec![1, 2])]
#[bench::same_00(3)]
#[bench::same_01(4)]
#[bench::same_0_0(5)]
fn benches_with_iter_and_bench(_arg: i32) {}

// The `iter` benchmarks get the ids `same_0`, `same_1`, ... and `same_0_0`, `same_0_1`, ... at
// runtime
#[library_benchmark]
#[benches::same(iter = vec![1, 2])]
#[benches::same_0(iter = vec![3, 4])]
fn benches_with_iter_and_benches_with_iter(_arg: i32) {}

// The ids `same_0` and `same_1_0` are distinct
#[library_benchmark]
#[benches::same(1)]
#[benches::same_1(2)]
fn benches_and_benches(_arg: i32) {}

// The same ids in different benchmark functions are allowed
#[library_benchmark]
#[bench::same()]
fn bench_other() {}

fn main() {}
