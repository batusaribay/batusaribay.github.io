# batusaribay.github.io

A static site for projects.

## Why this exists

Project information tends to be scattered across repository pages, a profile,
and notes. This site collects it into one static page with previews and
reference documents. It is plain HTML and CSS, so GitHub Pages can host it
without a server or a framework.

## How it works

`build.mjs` reads `data/profile.json`, fetches each project's `Cargo.toml` from
`raw.githubusercontent.com`, and uses its package description. It fills
`template.html` and inlines `content/agents.md` and
`content/readme-template.md`. The output is `index.html` and `style.css`, with
no framework and no runtime dependencies.

The page is a tabbed terminal: six categories (projects, agent guidelines,
readme template, contact, socials, crypto), one visible at a time, with a
keybind bar that stays at the top while scrolling. Tabs update the URL hash, so
a category can be linked directly. Without JavaScript the tabs hide and all
categories stack.

Previews are the images each repository keeps at the top of its README:
`preview.png` by default, `demo.gif` for `saturn-art`. They are loaded from
`raw.githubusercontent.com`, so a new preview in a project repository appears
without a rebuild.

The workflow builds the site and deploys `_site` to GitHub Pages on every push,
on demand, and daily at 06:30 UTC. The build needs network access for the
`Cargo.toml` descriptions.

The page has three themes: black, everforest, and solitude. Black is the
default. `t` cycles forward, `T` cycles back, and the choice is stored in
`localStorage`.

About forty lines of inline JavaScript handle vim-style navigation: `h` `j`
`k` `l` move between projects along the visible grid, `Enter` opens the
focused project, `Escape` clears focus. The bar lists the keys and shows the
up/down arrows for scrolling. On the guidelines and template tabs the arrows
scroll the document box instead of the page. Left and right switch tabs at any
time. Without JavaScript the page is a plain stack of categories.

## Usage

```bash
node build.mjs --out _site
xdg-open _site/index.html
```

Optional document refresh:

```bash
scripts/sync-mds.sh [SOURCE_DIR]
```

The committed `index.html` is the last local build; CI rebuilds the deployed
copy.

## Notes

* `data/profile.json` holds the email, XMR address, social links, and project
  list.
* Project descriptions come from each repository's `Cargo.toml`. The build
  needs network access and fails when a description is missing.
* A new preview filename goes in `PREVIEW` in `build.mjs`.
* The docs are `content/agents.md` and `content/readme-template.md`.
  `scripts/sync-mds.sh` copies them from `SOURCE_DIR`, rebuilds, commits, and
  pushes.
* Preview images keep their own colors: dark background, green `$` prompt,
  white and gray text. The site does not tint them.
* The look is character based: monospace type, box-drawing panel borders with
  the project name on the top edge, square corners, no icons.
* Theme palettes come from Omarchy's `colors.toml` files. `black` uses the
  vantablack palette, since Omarchy has no theme called black.

## License

This project is licensed under the [MIT License](LICENSE).
