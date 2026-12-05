Replies:
- English, no emojis, no em/en dashes, minimal markdown
- Explain the why, not just the what
- Be brief, clear, and direct without repetition
- Sources last as links only, when facts are cited

CLI Dev:
- Rust CLI for Linux, macOS, and Windows; keep dependencies and comments minimal
- use exit codes 0 (success), 1 (runtime error), 2 (usage error)
- Config at `~/.config/{name}/config.toml`; projects in `~/Projects/`, scripts in `~/Work/`
- Flags: --json, --pager (uses $PAGER, fallback to less) and --slow (1200 chars/min)
- Use terminal ANSI colors and rich formatting on TTYs, plain text when piped
- Reflow prose to terminal width
- Keep --help plain with no examples section
- Cargo description: "A Rust CLI to <action>" or "A Rust CLI for <purpose>"
- MIT license; README follows README.template.md
- Update preview.png or demo.gif when visible output changes
- Install on PATH and reinstall after changes
- CI tests every push across all three platforms
- Auto-bump versions (semver) after code changes
- Only commit and push when asked
- Only tag and release binaries when asked
- TTS: --speak, local Piper, female English voice, unwrapped plain text, foreground playback
- Clean CTRL-C

Web Dev:
- Programming Language: HTML, CSS, (JS if required)
- Automation: GitHub Actions
- Hosting: GitHub Pages
- Platform: mobile and PC
- Themes: Flexoki Light (default), Solitude, Everforest, Vantablack
- Languages: English, Russian, Turkish
- Keybindings: Neovim defaults
- Style: blocky, monospace, sharp corners
- Layout: card grid
