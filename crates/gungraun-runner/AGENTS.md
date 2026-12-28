# gungraun-runner

**Scope:** orchestration, tool execution, metric processing and summary
emission.

## Overview

Spawned by the `gungraun` harness, the runner reads benchmark metadata from
stdin, builds Valgrind or perf commands, runs them, parses their output and
writes terminal and JSON summaries. Its `api`, `summary` and `schema` features
expose data types without the runtime.

## Where To Look

| Task              | Location                                                           | Notes                                                |
| ----------------- | ------------------------------------------------------------------ | ---------------------------------------------------- |
| Startup           | `src/runner/run.rs`                                                | CLI, `compare_versions`, receives config, dispatches |
| CLI arguments     | `src/runner/args.rs`                                               | User-facing clap args; harness-only args in `run.rs` |
| Command building  | `src/runner/meta.rs`                                               | `Metadata::to_tool_command`                          |
| Process lifecycle | `src/runner/tool/run.rs`                                           | Spawns tools, captures output, checks exit status    |
| Output paths      | `src/runner/tool/path.rs`                                          | `ToolOutputPath` naming and directory layout         |
| Regression limits | `src/runner/tool/regression.rs`, `src/runner/<tool>/regression.rs` | Per-tool limits and checks                           |
| Summary writing   | `src/summary/logic.rs`, `src/summary/output.rs`                    | Builds and saves `summary.json`                      |
| Behaviour tests   | `../gungraun-tests/`                                               | Runner behaviour is tested end to end there          |

## Conventions

- `runner` is the default feature and the full runtime. `summary` exposes api,
  metric and summary models without it; `schema` adds schema generation.
- Keep metric and summary models separate from their runner-only `logic.rs`;
  models must build under `summary`/`schema` without runner dependencies and
  derive `JsonSchema` via `#[cfg_attr(feature = "schema", derive(JsonSchema))]`.
- `api.rs` is the bincode contract with the harness. Enums re-exported by
  `gungraun` are user-facing: document every enum and variant. Keep runner-only
  transport types internal.
- `gungraun` and the runner must have the same version; a mismatch fails with
  `Error::VersionMismatch`.
- An incompatible summary-model change bumps `SCHEMA_VERSION` in
  `src/summary/model.rs` together with `gungraun-summary`, its schema file and
  the system tests. Compatible changes are additive.
- `ToolOutputPath` names are read back as baselines and asserted by system
  tests; renaming them breaks both.
- User-facing errors live in `error.rs`; internal job failures go through
  `Error::new_job_error`. A fatal regression exits with code 3, other errors
  with 1.
- `max_term_width` in `src/runner/args.rs` matches `__GUNGRAUN_TERM_WIDTH` in
  the `Justfile`; after changing CLI help run `just book-update-help`.
- Annotate unit tests that change environment variables with
  `#[serial_test::serial]` and tests that read them with
  `#[serial_test::parallel]`. Every test that parses `CommandLineArgs` or builds
  `Metadata`, also through a fixture, reads them. `#[serial]` only excludes
  other annotated tests. Set variables through `EnvVarGuard` in
  `src/runner/args.rs`, which removes them even if the test panics.

## Anti-Patterns

- Do not merge a model and its processing logic into one module.
- Do not treat every `pub` item as public API; outside `api`, `summary` and
  `schema` most are workspace-internal.
