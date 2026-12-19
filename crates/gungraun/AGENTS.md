# gungraun

**Scope:** user-facing benchmark API and the harness side of the runner handoff.

## Overview

The public facade: config builders, group and `main!` macros, and re-exported
runner `api` enums. The generated harness collects benchmark metadata and hands
it to `gungraun-runner`, which re-executes the harness with `--gungraun-run` for
library benchmarks and binary-benchmark setup/teardown.

## Where To Look

| Task                  | Location                                                    | Notes                                                 |
| --------------------- | ----------------------------------------------------------- | ----------------------------------------------------- |
| Library config        | `src/lib_bench.rs`                                          | `LibraryBenchmarkConfig` wraps `__internal` types     |
| Binary config         | `src/bin_bench.rs`                                          | Command, bench and setup/teardown builders            |
| Runner handoff        | `src/__internal/mod.rs`                                     | `Runner`, macro metadata structs, `LIBRARY_VERSION`   |
| Group and main macros | `src/macros.rs`                                             | `main!` encodes metadata with bincode's legacy config |
| Compile-fail tests    | `tests/ui_tests.rs`, `tests/ui/{lib_bench,bin_bench,both}/` | `trybuild`; needs the internal `__ui_tests` feature   |

## Conventions

- `perf` or `perf_stubs` is mandatory (`compile_error!` otherwise); check
  feature combinations with `just build-hack`.
- `stubs` exposes `client_requests`; `act` enables active Valgrind
  instrumentation. Keep `cachegrind` a weak `gungraun-macros?/cachegrind`
  dependency.
- Public structs wrap `__internal::Internal*` types. Only runner `api` enums are
  re-exported directly; `PerfMetric` is the one struct exception.
- Harness startup must support both metadata collection and runner-directed
  `--gungraun-run` execution.
- `$crate::__internal::*` paths used by generated code and the `--gungraun-run`
  protocol change in lockstep with `gungraun-macros` and the runner.
- Prelude re-exports carry `#[doc(no_inline)]`.
- Feature-gate every public item. `__internal` is `#[doc(hidden)]`.
- Doc examples that need client requests use
  `#[cfg_attr(not(feature = "stubs"), doc = "```rust,ignore")]`.

## Anti-Patterns

- Do not re-export `gungraun-runner` structs; wrap them with a builder in
  `lib_bench.rs` or `bin_bench.rs`.
- Do not use `__internal` types in public signatures or doc examples.
- Do not construct internal runner types outside the builders; that API is not
  stable.
- Do not add public items without a feature gate; downstream users may enable
  only `stubs` or `perf`.
- Do not hand-edit `tests/ui/**/*.stderr`; they are golden at MSRV and
  regenerated with `just test-ui-overwrite`.
