# gungraun-macros

## Overview

Proc macros behind `#[library_benchmark]`, `#[binary_benchmark]` and
`#[derive(IntoInner)]`. They validate attribute parameters against the annotated
function and generate shim modules, run-mode dispatchers and the `__BENCHES`
constants that the group macros in `crates/gungraun/src/macros.rs` consume.

## Where To Look

| Task                      | Location                    | Notes                                                          |
| ------------------------- | --------------------------- | -------------------------------------------------------------- |
| Shared parsing/validation | `src/common.rs`             | Used by both benchmark kinds                                   |
| Diagnostic UI tests       | `../gungraun/tests/ui/`     | `test_*_invalid*.rs` with `.stderr`, `test_*_valid*.rs`        |
| Runtime consumers         | `../gungraun/src/macros.rs` | `library_benchmark_group!`, `binary_benchmark_group!`, `main!` |
| Doc-test stubs            | `src/__doc_stubs.rs`        | Stub `gungraun` module for macro doc tests                     |

## Conventions

- Parameters parse as `MetaNameValue` pairs, with a positional fallback for
  `bench`/`benches`.
- Library expansion places the original function in `__gungraun_wrapper_mod`.
  This gives Callgrind's `DEFAULT_TOGGLE` a stable path even when benchmarks are
  nested or the compiler inlines or merges identical functions. Binary expansion
  has no such module.
- Per-benchmark `__gungraun_wrapper_id_mod*` shims are execution and DHAT
  frames; their bodies hold only benchmark-call plumbing.
- Library `setup`/`teardown` are paths called directly; binary ones accept any
  expression, stored as function pointers, with a path expression receiving
  `args`.
- Relative `file` paths resolve against the workspace root from `cargo metadata`
  at expansion time; on failure they stay relative to the working directory.
- The `cachegrind` feature gates generated start/stop instrumentation and pairs
  with the weak `cachegrind` feature of `gungraun`.
- When generated code references a new `gungraun::*` path, add it to
  `src/__doc_stubs.rs`.

## Anti-Patterns

- Do not duplicate parameter validation between `lib_bench.rs` and
  `bin_bench.rs`; it belongs in `common.rs`.
- Do not change the `__BENCHES` layout or `__get_config` signature without
  updating `crates/gungraun/src/macros.rs`.
- Do not move setup, teardown or framework allocation into
  `__gungraun_wrapper_id_mod*` shims; DHAT would attribute it to the benchmark.
- Do not add attribute parameters or diagnostics without invalid and valid UI
  cases in `../gungraun/tests/ui/`.
