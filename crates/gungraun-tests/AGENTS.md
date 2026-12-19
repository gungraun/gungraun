# gungraun-tests

## Overview

End-to-end system tests: real benchmarks run under Valgrind and perf, and their
output is compared against checked-in expectations. They run outside
`just test-all`; use `just system-test <bench>` for targeted verification.

## Structure

```text
crates/gungraun-tests/
|- src/bench/            # `bench` harness binary: discovery, runs, assertions
|- src/helper/           # Small binaries used by binary benchmarks
|- benches/test_lib_bench/<name>/, benches/test_bin_bench/<name>/   # Cases
|- benches/guide/        # Guide examples, also run as system tests
|- benches/fixtures/     # `*.fix` inputs for file-parameter benchmarks
`- tests/                # Integration and unit tests for runner parsers and components
```

## Where To Look

| Task                 | Location                               | Notes                                             |
| -------------------- | -------------------------------------- | ------------------------------------------------- |
| Discovery and runs   | `src/bench/runner.rs`                  | `SystemTestRunner`; builds the runner first       |
| Output normalization | `src/bench/filter.rs`                  | stdout/stderr filters                             |
| Case files           | `benches/test_{lib,bin}_bench/<name>/` | `*.rs` or `*.rs.j2`, `*.conf.yml`, expected files |
| Adding a benchmark   | `DEVELOPERS.md`                        | Registration and layout                           |

## Conventions

- A case is a `.conf.yml` plus its benchmark source and expected files. Each
  benchmark is registered in `Cargo.toml` as `[[bench]]` with `harness = false`.
- `just system-test <bench>` verifies against expectations; `just bench <bench>`
  only runs it.
- `.conf.yml` files start with a comment block with these fields:

| Field             | Required | Purpose                                                                                      |
| ----------------- | -------- | -------------------------------------------------------------------------------------------- |
| Test Case         | Yes      | Unique identifier for the test usually the file name of the test without the `.rs` suffix    |
| Description       | Yes      | Brief explanation of what is being tested                                                    |
| Test Steps        | Yes      | Numbered sequence of actions performed during the test                                       |
| Test Inputs       | Yes      | Specific inputs, configurations, or scenarios being tested                                   |
| Expected Outcomes | Yes      | Clear, measurable expectations for correct execution                                         |
| Preconditions     | No       | Conditions that must be met before test execution                                            |
| Postconditions    | No       | Expected state after test execution (only include if it adds value beyond Expected Outcomes) |
| Test Environment  | No       | Specific environment requirements (e.g., tool versions)                                      |

- A config has `groups` with `runs`; groups and runs can be gated by `runs_on`
  and `rust_version`. A run with `flaky: N` retries N times on failure.
- `expected.files` names a YAML manifest of required output files;
  `summary.json` is validated against the versioned schema.
- Stdout filter patterns in `filter.rs` exclude the indentation.
- Templated cases (`template` in the config) render with Tera into the shared
  `benches/test_bench_template.rs`, which is reset to its stub afterwards;
  commit only the stub.
- Update expectations with `just system-test-overwrite <bench>`; use
  `just system-test-all-overwrite` only when all fixtures need regeneration.
  Review every fixture change as if written by hand.

## Anti-Patterns

- Always ask and wait for explicit user approval before running
  `just system-test-all` or `just system-test-all-overwrite`.
- Do not add a `Notes` section to `.conf.yml` headers; use only the fields
  above.
- Do not run system tests via `cargo test`; they need the `bench` harness.
