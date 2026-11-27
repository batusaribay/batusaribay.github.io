# batusaribay.github.io

A static personal site: contact, crypto, projects, agent guidelines, and the
README template.

## Why this exists

The repository table in [`batusaribay/batusaribay`](https://github.com/batusaribay/batusaribay)
already lists every project with a description kept in sync from
`Cargo.toml`. This site presents that table, the contact details, and the two
reference documents in one place.

## How it works

`build.mjs` reads the profile README, extracts the repository table and the
contact details, and fills `template.html`. It also inlines `content/agents.md`
and `content/readme-template.md`. The result is a plain `index.html` and
`style.css`, with no framework and no runtime dependencies.

The page is a tabbed terminal: five categories (projects, agent guidelines,
readme template, contact, crypto), one visible at a time, with a keybind bar
that stays at the top while scrolling. Tabs update the URL hash, so a category can be linked
directly. Without JavaScript the tabs hide and all categories stack.

Previews are the images each repository keeps at the top of its README:
`preview.png` by default, `demo.gif` for `saturn-art`. They are loaded from
`raw.githubusercontent.com`, so updating a preview in a project repository
updates the site without a rebuild.

The workflow fetches the profile README from `raw.githubusercontent.com`, runs
the build, and deploys `_site` to GitHub Pages. It runs on every push, on
demand, and daily at 06:30 UTC, thirty minutes after the profile repository
syncs its table.

The page has three themes: black (Omarchy's vantablack palette), everforest,
and solitude. Black is the default. `t` cycles forward, `T` cycles back, and
the choice is kept in `localStorage`.

About forty lines of inline JavaScript handle vim-style navigation: `h` `j`
`k` `l` move between projects along the visible grid, `Enter` opens the
focused project, `Escape` clears focus. The bar lists the keys and shows the
up/down arrows for scrolling. On the guidelines and template tabs the arrows
scroll the document box instead of the page. Left and right switch tabs at any
time. Without JavaScript the page is a plain stack of categories.

## Usage

```bash
node build.mjs --readme ~/Projects/profile/README.md --out _site
xdg-open _site/index.html
```

Sync the two documents from Dropbox, rebuild, commit, and push:

```bash
scripts/sync-mds.sh
```

The committed `index.html` is the last local build; CI always rebuilds the
deployed copy from the current profile README.

## Notes

* The README table is the source of truth. A malformed table fails the build.
* Only rows pointing at `https://github.com/batusaribay/<name>` are accepted.
* A new preview filename must be added to `PREVIEW` in `build.mjs`.
* The docs live in `content/agents.md` and `content/readme-template.md`.
  `scripts/sync-mds.sh` copies them from `~/Dropbox/Notes` (or the directory
  passed as the first argument), rebuilds `index.html`, commits, and pushes.
* Preview images keep their own colors: dark background, green `$` prompt,
  white and gray text. The site does not tint them.
* The look is character based: monospace type, box-drawing panel borders with
  the project name on the top edge, square corners, no icons.
* Theme palettes come from Omarchy's `colors.toml` files. `black` uses the
  vantablack palette, since Omarchy has no theme called black.

## License

This project is licensed under the [MIT License](LICENSE).
