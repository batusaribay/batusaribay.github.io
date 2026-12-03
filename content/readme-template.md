# <name>

A Rust CLI to <action> or A Rust CLI for <purpose>

![<name> in a terminal](preview.png), use demo.gif for animated tools.

## Why this exists

Problem, audience, what this replaces. One paragraph.

## How it works

Architecture

## Usage

```text
<name> [OPTIONS] <COMMAND>

Commands:
  ...     ...

Options:
  -h, --help     Print help
  -V, --version  Print version
```

```bash
Examples
```

## Notes

Only what the reader cannot infer.

## Config

Optional. Reads `~/.config/{name}/config.toml` if present, or
`%APPDATA%\{name}\config.toml` on Windows. Flags override the file; defaults
apply otherwise.

```toml
default config content
```

## Installation

**Requirements:** Rust, git, and external binaries.

```bash
cargo install --git https://github.com/<username>/<repository-name>.git --locked
```

## License

This project is licensed under the [MIT License](LICENSE).
