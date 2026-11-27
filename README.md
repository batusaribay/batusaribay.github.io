# batusaribay.github.io

A Rust CLI to generate a static project site from a GitHub profile README.

## Why this exists

The repository table in [`batusaribay/batusaribay`](https://github.com/batusaribay/batusaribay)
already lists every project with a description kept in sync from
`Cargo.toml`. This site renders that table as a grid of terminal panels
instead of maintaining a second list that can drift.

## How it works

The binary reads the block between `<!-- repositories:start -->` and
`<!-- repositories:end -->` in the profile README and writes a single
`index.html` with inline CSS. Each project becomes a panel whose name sits
on the top border, followed by its terminal preview and description. There
are no dependencies and the generator never touches the network.

The page has four themes, black (Omarchy's vantablack palette), white,
everforest, and solitude. `t` cycles forward, `T` cycles back, and the
choice is kept in `localStorage`. A first visit follows
`prefers-color-scheme`.

About forty lines of inline JavaScript handle vim-style navigation: `h` `j`
`k` `l` move between panels along the visible grid, `Enter` opens the
focused project, `Escape` clears focus. Moving into the first row scrolls
the page fully to the top. The arrow keys are left alone so they scroll the
page. Without JavaScript the page is a plain list of links.

Previews are the images each repository already keeps at the top of its
README: `preview.png` by default, `demo.gif` for `saturn-art`. They are
loaded from `raw.githubusercontent.com`, so updating a preview in a project
repository updates the site without a rebuild.

The workflow fetches the profile README from
`raw.githubusercontent.com`, runs the generator, and deploys `_site` to GitHub
Pages. It runs on every push, on demand, and daily at 06:30 UTC, thirty
minutes after the profile repository syncs its table.

## Usage

```text
batusaribay-site --readme <PATH> [--out <DIR>]

Options:
  --readme <PATH>  Profile README containing the repositories markers
  --out <DIR>      Output directory (default: _site)
  -h, --help       Print help
  -V, --version    Print version
```

```bash
cargo run --release -- --readme ~/Projects/profile/README.md --out _site
xdg-open _site/index.html
```

Tests:

```bash
cargo test
```

## Notes

* The table is the source of truth. A malformed table fails the build instead
  of publishing a broken page.
* Only rows pointing at `https://github.com/batusaribay/<name>` are accepted.
* A new preview filename must be added to `preview` in `src/main.rs`.
* The page contains projects only: no bio, no contact details, no footer.
* The look is character based: monospace type, box-drawing panel borders
  with the project name on the top edge, square corners, no icons. No window
  chrome, no cursor, no ASCII art.
* Navigation is positional, not stateful: the column count is read from the
  rendered grid on every key press, so it stays correct when the window is
  resized or the layout collapses to one column.
* Theme palettes come from Omarchy's `colors.toml` files. `black` uses the
  vantablack palette, since Omarchy has no theme called black.

## License

This project is licensed under the [MIT License](LICENSE).
