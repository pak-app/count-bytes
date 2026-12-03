# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-03

### Added
- Recursive directory and single-file size calculation (`-p` / `--path`)
- Human-readable size formatting (`-H` / `--human-readable`) for `B`, `KiB`, `MiB`, `GiB`, `TiB`, and `PiB`
- Colored tree view (`-t` / `--tree-view`) displaying nested directory and file sizes
- Depth limiting support (`-d` / `--max-depth`)
- CLI integration test suite in `tests/cli_tests.rs`
- Release build profile optimizations in `Cargo.toml` (`opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = true`, `panic = "abort"`)

### Fixed
- Directory traversal when `--max-depth` is omitted
- Accurate directory size aggregation in `TreeNode`
- Tree-view line breaks and human-readable size rendering
