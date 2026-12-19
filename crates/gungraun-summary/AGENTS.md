# gungraun-summary

## Overview

Typed data model and parsers for Gungraun `summary.json` files, one module per
supported schema version. Older modules are frozen snapshots; the current one
re-exports the runner's summary model.

## Where To Look

| Task              | Location      | Notes                                                        |
| ----------------- | ------------- | ------------------------------------------------------------ |
| Unknown version   | `src/util.rs` | Probes the `version` field, dispatches to the version parser |
| Schema generation | `src/main.rs` | `schema` feature binary; prints to stdout                    |
| Generated schemas | `schemas/`    | One file per schema version                                  |

## Conventions

- Each version module is self-contained: every type needed to decode its schema
  lives there or is re-exported. Use `<version>::parse` when the version is
  known, `util` otherwise.
- The crate's major version equals the latest supported schema version.
- The schema version bumps only on an incompatible model change.
- Adding a version: add its schema file first (`just schema-gen-move` overwrites
  the highest-sorted file), then extend `util::SummaryByVersion`,
  `util::Version`, its `FromStr`, `parse_slice`, the `main.rs` match and the
  tests.
- Parsers return `ParseError` or `UnsupportedVersion`; `Error` is
  `non_exhaustive`.
- Use the `float_64` helper in `util.rs` for non-finite `f64` values.

## Anti-Patterns

- Do not edit a frozen version module or its schema file; a test asserts the
  frozen schema.
- Do not hand-edit or delete files in `schemas/`; they are published history,
  regenerated with `just schema-gen-move` and checked by `just schema-gen-diff`.
- Do not change the runner summary model incompatibly without a new version; the
  current module re-exports it.
- Do not panic in parsers.
- Do not enable `schema` downstream unless you generate schemas; it pulls in
  `schemars`.
