# valgrind-requests

## Overview

`no_std` Rust bindings for Valgrind client requests. Supported architectures use
inline assembly, others a C fallback; stubs-only builds compile every request to
a no-op.

## Where To Look

| Task                  | Location                      | Notes                                                                          |
| --------------------- | ----------------------------- | ------------------------------------------------------------------------------ |
| Platform support      | `build.rs`                    | bindgen over Valgrind headers, `client_requests_support` cfg, C fallback build |
| Asm or fallback route | `src/arch/mod.rs`             | Selected by the build-script cfg                                               |
| Request constants     | `src/bindings.rs`             | `include!` of generated `OUT_DIR/bindings.rs`                                  |
| Cross-target tests    | `../valgrind-requests-tests/` | Platform behaviour is verified there                                           |

## Conventions

- Features: `act -> stubs`, `std -> alloc`. `stubs` is the minimum public API;
  `alloc` only adds allocation-backed conveniences.
- Core APIs stay `no_std`; `CStr` printing (`valgrind_print`,
  `valgrind_print_backtrace`) works without `alloc`, the formatting macros need
  it.
- Tool modules mirror their headers and strip the `VALGRIND_` or tool prefix
  (`VR_RUNNING_ON_VALGRIND` becomes `valgrind::running_on_valgrind`).
- `is_def!` makes an unavailable request panic with a version-aware message.
- Build environment: `VALGRIND_REQUESTS_STRATEGY=strict` fails on targets
  without inline asm (default `fallback` uses the C FFI);
  `VALGRIND_REQUESTS_<TRIPLE>_VALGRIND_INCLUDE` points at Valgrind headers.
  Targets Valgrind does not support always fail to build.
- `stubs` needs clang/libclang for bindgen.
- Check the feature matrix with `just build-hack-valgrind-requests`.

## Anti-Patterns

- Do not make `act` imply `alloc`; active no-allocation builds are supported.
- Do not require `alloc` for core `CStr`-based requests.
- Do not add APIs that need `std` unless they are gated on it.
- Do not change `build.rs` without running the cross-target tests in
  `valgrind-requests-tests`.
