# Gungraun Knowledge Base

Load `.opencode/AGENTS.md` too when present; it contains user-local authoring
and search rules.

## Overview

Gungraun is a Rust workspace for library and binary benchmarks under
deterministic Valgrind tools and Linux perf. Benchmark macros expand into a
harness that sends benchmark metadata to a separate `gungraun-runner` process,
which runs the tools, compares metrics and writes summaries.

## Structure

```text
.bumpversion/       # bump-my-version configs driven by `just bump`
.dicts/custom.txt   # cspell project words; cspell.json is readonly
hooks/              # git hooks installed by `just install-hooks`
docs/               # mdBook guide; runner help block is generated
scripts/            # CI and development helpers
```

## Where To Look

| Task                       | Location                                                                                     | Notes                                                        |
| -------------------------- | -------------------------------------------------------------------------------------------- | ------------------------------------------------------------ |
| Harness to runner handoff  | `crates/gungraun/src/__internal/mod.rs`, `crates/gungraun-runner/src/runner/run.rs`          | bincode over stdin; version check before anything else       |
| Harness/runner contract    | `crates/gungraun-runner/src/api.rs`                                                          | Types shared by both sides; re-exported enums are user API   |
| Target tool support        | `crates/gungraun-common/src/`                                                                | Compile-target detection; `SupportedTools` wire format       |
| Summary format             | `crates/gungraun-runner/src/summary/model.rs`, `crates/gungraun-summary/`                    | Runner owns the current model; summary crate versions it     |
| Benchmark system tests     | `crates/gungraun-tests/`                                                                     | `.conf.yml` cases with checked-in expectations               |
| Cross-target request tests | `crates/valgrind-requests-tests/`                                                            | `cross` + QEMU; outside `just test-all`                      |
| CI gates                   | `.github/workflows/basic.yml`, `.github/workflows/common.yml`, `.github/workflows/linux.yml` | Format, lint, deny, minimal versions, schema, docs, UI tests |

## Code Map

| Symbol                                  | Type       | Location                                      | Role                                                  |
| --------------------------------------- | ---------- | --------------------------------------------- | ----------------------------------------------------- |
| `library_benchmark`, `binary_benchmark` | proc macro | `crates/gungraun-macros/src/lib.rs`           | Expand benchmark functions into harness metadata      |
| `main!`                                 | macro      | `crates/gungraun/src/macros.rs`               | Generates the harness `main`; encodes metadata        |
| `Runner`                                | struct     | `crates/gungraun/src/__internal/mod.rs`       | Spawns `gungraun-runner` and writes metadata to stdin |
| `run`                                   | function   | `crates/gungraun-runner/src/runner/run.rs`    | Runner entry: CLI, `compare_versions`, dispatch       |
| `Tool`                                  | enum       | `crates/gungraun-runner/src/api.rs`           | Valgrind tool or perf selection                       |
| `SCHEMA_VERSION`                        | const      | `crates/gungraun-runner/src/summary/model.rs` | Current summary schema version                        |
| `SystemTestRunner`                      | struct     | `crates/gungraun-tests/src/bench/runner.rs`   | Runs system-test cases and asserts their output       |
| `do_client_request!`                    | macro      | `crates/valgrind-requests/src/lib.rs`         | Architecture-specific Valgrind client request         |

## Conventions

- Use `#[expect(...)]`, not `#[allow(...)]`: the workspace sets
  `allow_attributes = "warn"` and pedantic Clippy, and `just lint` denies
  warnings.
- Item and module order is enforced by Clippy `arbitrary_source_item_ordering`
  (`.clippy.toml`); imports are grouped std, external crates, then `crate`.
- Every public item has rustdoc (`#![warn(missing_docs)]`).
- Edition 2024; the MSRV is `msrv` in the `Justfile` and `rust-version` in
  `Cargo.toml`.
- Co-locate unit tests in `mod tests`; integration tests go in the crate's
  `tests/`. Runner behaviour is exercised mainly through `gungraun-tests`.
- Macro syntax is the stable user API. Runner `api` types are version-coupled to
  `gungraun` and do not follow semver; every notable change needs a version
  bump.
- Summary JSON omits `Option::None` fields; the fixed two-element `baselines`
  tuple is the exception and uses `null` for absent positions.
- Use typed library errors. Runner user-facing errors live in
  `crates/gungraun-runner/src/error.rs`; `Error::JobError` is for internal job
  failures.
- Every notable change gets a `CHANGELOG.md` entry.
- New words for cspell go in `.dicts/custom.txt` or an inline
  `spell-checker: ignore` comment.

## AI Contributions

Follow "Use of AI tools" in `CONTRIBUTING.md`:

- End every pull request and issue description you draft with
  `AI usage: <model>, <what it did>`, or `AI usage: none`.
- Add `Assisted-by: <model>` to commits where you wrote a substantial part of
  the change.
- Hand pull requests, issues, comments and commits to the human as drafts; the
  human reviews and submits them.

## Anti-Patterns

- Do not invoke `cargo` directly when an equivalent `just` recipe exists.
- Do not edit version numbers by hand; `just bump` rewrites the exact `=` pins,
  `LIBRARY_VERSION`, README and docs together.
- Do not edit `Cargo.lock` manually or add dependencies without approval;
  `just deny` allows crates.io sources and listed licenses only.
- Do not hand-edit the runner help block in `docs/src/cli_and_env/basics.md`;
  regenerate it with `just book-update-help`.
- Do not update expected test output before checking that the behaviour change
  is intentional.

## Commands

```bash
just fmt                          # Rust formatting on the pinned nightly
just fmt-prettier                 # JSON, YAML and Markdown formatting
just check-fmt-all                # rustfmt, taplo, prettier and cspell checks
just lint                         # Clippy, all features and targets
just test <package_name>          # One workspace package
just test-all                     # Main workspace suite
just test-ui                      # Compile-fail tests at MSRV
just test-doc                     # Documentation tests
just build-docs                   # Rustdoc as CI builds it
just system-test <bench_name>     # One benchmark system test
just reqs-test <target>           # Cross-target client request tests
just schema-gen-diff              # Check the latest summary schema is current
just install-hooks                # pre-commit and pre-push hooks
```

## Notes

- `just test-all` excludes valgrind-requests tests and benchmark system tests;
  run their dedicated recipes when changing those domains.
- The hooks run `check-fmt-all` and `lint` before commit, and `test-all`,
  `build-docs` and `schema-gen-diff` before push.
- Run `just fmt-prettier` after editing any `AGENTS.md` file.
- The default toolchain is `stable` (`rust-toolchain.toml`). `just fmt`,
  `test-cov` and `test-cov-runner` use `nightly_toolchain`; `test-cov-all`
  defaults to `msrv`.
- docs.rs builds with `--features stubs` and no Valgrind headers.
- Guide Rust blocks start with `# extern crate gungraun;`; run `just book-tests`
  after changing them.
- Releases run from `.github/workflows/release.yml`, which fails without a
  `## [<version>]` heading in `CHANGELOG.md`.
- `VISION.md` is a wishlist, not a plan.
