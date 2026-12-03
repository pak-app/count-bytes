# Count Bytes (`cb`)

A simple CLI tool to calculate the size of directories and files — a lightweight alternative to the `du` command on Linux.

## Features

- Calculate total size of a directory or file
- Human-readable output (KiB, MiB, GiB, TiB, PiB)
- Limit directory traversal depth with `--max-depth`
- Show individual file sizes inside directories with `--show-only-files`
- Colored tree view for directory sizes with `--tree-view` (`-t`)
- Show only directories with `--show-only-dir`

## Installation

```bash
git clone https://github.com/pak-app/count-bytes.git
cd count-bytes
cargo build --release
```

The compiled binary will be at `target/release/cb`.

## Usage

```bash
cb [OPTIONS]
```

### Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--path` | `-p` | Directory or file path to measure | `.` |
| `--human-readable` | `-H` | Show sizes in human-readable format | `false` |
| `--max-depth` | `-d` | Maximum depth for directory traversal | unlimited |
| `--show-only-files` | | Show file sizes inside directories | `false` |
| `--tree-view` | `-t` | Show sizes in tree view (directories only) | `false` |
| `--show-only-dir` | | Show only directories | `false` |

## Examples

Measure the current directory:
```bash
cb
```

Measure a specific path with human-readable sizes:
```bash
cb -p /path/to/dir -H
```

Limit traversal to 2 levels deep:
```bash
cb -p /path/to/dir -d 2
```

Show individual file sizes inside a directory:
```bash
cb -p /path/to/dir --show-only-files
```

Tree view of directory sizes (human-readable):
```bash
cb -p /path/to/dir -t -H
```

Measure a single file:
```bash
cb -p /path/to/file.txt
```

## Testing

Run the integration test suite with:
```bash
cargo test
```

## Project Structure

```
src/
  main.rs       # Entry point — dispatches to file or directory processing
  cli.rs        # CLI argument parsing with clap
  directory.rs  # Recursive directory size calculation
  files.rs      # Single file size retrieval
  ui.rs         # Output formatting, human-readable sizes, and colored tree view
tests/
  cli_tests.rs  # End-to-end CLI integration tests
```

## License

MIT
