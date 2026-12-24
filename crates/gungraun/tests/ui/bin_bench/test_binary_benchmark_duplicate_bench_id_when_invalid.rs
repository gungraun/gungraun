use gungraun::prelude::*;

mod test_when_bench_and_bench {
    use super::*;

    #[binary_benchmark]
    #[bench::first()]
    #[bench::same()]
    #[bench::same()]
    fn bench() -> gungraun::Command {
        gungraun::Command::new("some")
    }
}

mod test_when_benches_and_benches {
    use super::*;

    #[binary_benchmark]
    #[benches::same(1, 2)]
    #[benches::same(3, 4)]
    fn bench(arg: i32) -> gungraun::Command {
        gungraun::Command::new(arg.to_string())
    }
}

mod test_when_benches_and_benches_with_less_elements {
    use super::*;

    #[binary_benchmark]
    #[benches::same(1, 2, 3)]
    #[benches::same(4)]
    fn bench(arg: i32) -> gungraun::Command {
        gungraun::Command::new(arg.to_string())
    }
}

mod test_when_bench_and_benches {
    use super::*;

    #[binary_benchmark]
    #[bench::same_1(1)]
    #[benches::same(2, 3)]
    fn bench(arg: i32) -> gungraun::Command {
        gungraun::Command::new(arg.to_string())
    }
}

mod test_when_benches_and_bench {
    use super::*;

    #[binary_benchmark]
    #[benches::same(1, 2)]
    #[bench::same_0(3)]
    fn bench(arg: i32) -> gungraun::Command {
        gungraun::Command::new(arg.to_string())
    }
}

mod test_when_bench_and_benches_with_iter {
    use super::*;

    #[binary_benchmark]
    #[bench::same(1)]
    #[benches::same(iter = vec![2, 3])]
    fn bench(arg: i32) -> gungraun::Command {
        gungraun::Command::new(arg.to_string())
    }
}

mod test_when_benches_with_iter_and_bench {
    use super::*;

    #[binary_benchmark]
    #[benches::same(iter = vec![1, 2])]
    #[bench::same_0(3)]
    fn bench(arg: i32) -> gungraun::Command {
        gungraun::Command::new(arg.to_string())
    }
}

mod test_when_bench_and_benches_with_iter_and_index {
    use super::*;

    #[binary_benchmark]
    #[bench::same_0(1)]
    #[bench::same_10(2)]
    #[bench::same_1(3)]
    #[benches::same(iter = vec![4, 5])]
    fn bench(arg: i32) -> gungraun::Command {
        gungraun::Command::new(arg.to_string())
    }
}

mod test_when_benches_with_iter_and_benches {
    use super::*;

    #[binary_benchmark]
    #[benches::same(iter = vec![1, 2])]
    #[benches::same(3, 4)]
    fn bench(arg: i32) -> gungraun::Command {
        gungraun::Command::new(arg.to_string())
    }
}

mod test_when_benches_and_benches_with_iter {
    use super::*;

    #[binary_benchmark]
    #[benches::same(1, 2)]
    #[benches::same(iter = vec![3, 4])]
    fn bench(arg: i32) -> gungraun::Command {
        gungraun::Command::new(arg.to_string())
    }
}

mod test_when_bench_and_benches_with_file {
    use super::*;

    #[binary_benchmark]
    #[bench::same_2(String::new())]
    #[benches::same(file = "crates/gungraun/tests/fixtures/numbers.fix")]
    fn bench(line: String) -> gungraun::Command {
        gungraun::Command::new(line)
    }
}

mod test_when_three_times {
    use super::*;

    #[binary_benchmark]
    #[bench::same()]
    #[bench::same()]
    #[bench::same()]
    fn bench() -> gungraun::Command {
        gungraun::Command::new("some")
    }
}

fn main() {}
