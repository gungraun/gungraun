# valgrind-requests-tests

## Overview

Tests that `valgrind-requests` emits the magic sequences and request codes
Valgrind expects on each architecture; they do not test Valgrind itself. Native
runs execute the test binaries directly; cross-target runs use `cross` with
custom QEMU system images that ship Valgrind. Not published.

## Where To Look

| Task           | Location                        | Notes                                                       |
| -------------- | ------------------------------- | ----------------------------------------------------------- |
| Test harness   | `tests/common/mod.rs`           | Runner detection, fixture loading, matchers                 |
| Per-tool tests | `tests/test_valgrind_requests/` | One module per tool                                         |
| Output wrapper | `src/bin/valgrind-wrapper.rs`   | Runs Valgrind and normalizes its stderr                     |
| Cross targets  | `Cross.toml` (this crate)       | Read by `just reqs-test`; the root `Cross.toml` is not used |

## Conventions

- Native: `cargo test -p valgrind-requests-tests --test tests`. Cross:
  `just reqs-test <target>` with a target from this crate's `Cross.toml`.
- Test binaries exit `0` outside Valgrind and `1` under it.
- Fixtures in `tests/fixtures/` are named
  `<test>[.since_<rust-version>][.<target>].stderr`, where `<target>` is a short
  name (`armv7`, `x86_64`, `freebsd`), not a triple.
- `build.rs` sets `VALGRIND_REQUESTS_TESTS_FIXTURES` and
  `VALGRIND_REQUESTS_TESTS_RUST_VERSION`.
- Features `_stubs` (default) and `_act` map to `valgrind-requests/stubs` and
  `valgrind-requests/act`.
- Tests select fixtures with `cfg!(target_arch)` and `cfg!(target_os)`.

## Anti-Patterns

- Do not expect `just test-all` to cover this crate; cross runs need `cross` and
  Docker.
- Do not add a test binary without its test module and fixtures.
- Do not assume targets share stderr output; add a target-specific fixture when
  it differs.
