# <name>

A Rust CLI to <action> or A Rust CLI for <purpose>

![<name> in a terminal](preview.png), use demo.gif for animated tools.

## Why this exists

The problem it solves in one paragraph.

## How it works

Architecture. Per paragraph separated by a blank line, no bullets.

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

Only what the reader cannot infer. Per note separated by a blank line, no bullets.

## Config

Optional. Reads `~/.config/{name}/config.toml` if present, or
`%APPDATA%\{name}\config.toml` on Windows. Flags override the file; defaults
apply otherwise.

```toml
default content
```

## Installation

**Requirements:** Rust, git, and external binaries.

```bash
cargo install --git https://github.com/<username>/<repository-name>.git --locked
```

## License

This project is licensed under the [MIT License](LICENSE).
