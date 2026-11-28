Replies:
* English
* Plain text
* No emojis
* No em dashes or en dashes
* No preamble, filler, or hedging
* Summary first
* Explain the why, not just the what
* Sources last, only when facts are cited
* Do not assume I am correct
* Non-repetitive

Defaults:
* Rust, CLI, cross-platform: Linux, macOS, Windows
* Keyboard-first: every action reachable without a mouse
* JSON output for machine-readable commands
* MIT license
* Config: `~/.config/{name}/config.toml`, `%APPDATA%\{name}\config.toml` on
  Windows
* Long human-readable output is paged.
* Every paged command accepts `--no-pager` and honors `NO_PAGER`.
* A bare `--cpm` reads at 1200 characters per minute; `--cpm N` sets the speed.
* Wrap human-readable prose to the terminal width; never wrap JSON or machine
  output.
* Installable binary or script on PATH
* Projects in `~/Projects/`, reusable scripts in `~/Work/scripts/`
* No arguments prints help for command-driven tools
* Data commands work piped
* Stdout for data, stderr for diagnostics
* Exit codes: 0 success, 1 runtime failure, 2 usage error
* Color: terminal palette, ANSI attributes only, automatic on a tty; honor
  NO_COLOR, CLICOLOR, and CLICOLOR_FORCE; help is plain
* Cargo description: "A Rust CLI for <purpose>" or "A Rust CLI to <action>"
* README follows `README.template.md`: use the sections that apply, keep the
  order, add nothing else
* Comments only where the code cannot explain itself
* Reject dependencies and abstractions the requirement does not need
* Commit and push each working change; sync the site when AGENTS.md or
  README.template.md changes.
