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
`template.html` and inlines `content/agents.md`, `content/readme-template.md`,
and `content/setup.md`. The output is `index.html`, `style.css`, and the icon
files, with no framework and no runtime dependencies.

The page is a tabbed terminal: four categories (info, projects, agent
guidelines, readme template), one visible at a time, with a top bar that stays
at the top while scrolling. My setup sits under the contact block on the info
tab. Tabs update the URL hash, so a category can be linked directly. Without
JavaScript the tabs hide and all categories stack.

Previews are the images each repository keeps at the top of its README:
`preview.png` by default, `demo.gif` for `saturn-art`. They are loaded from
`raw.githubusercontent.com`, so a new preview in a project repository appears
without a rebuild.

The workflow builds the site and deploys `_site` to GitHub Pages on every push,
on demand, and daily at 06:30 UTC. The build needs network access for the
`Cargo.toml` descriptions.

The page has four themes: flexoki light, solitude, everforest, and vantablack.
With no saved choice it follows the system color scheme, using solitude for a
dark system and flexoki light for a light one, and it changes when the system
does. `t` cycles forward, `T` cycles back, the theme picker in the top bar sets
one directly, and a manual choice is stored in `localStorage` and stops the
system follow. Older names such as `white` and `black` are mapped to the nearest
theme.

The top bar holds the tabs, a search button, a `?` button for the key map, a
`:` button for the command palette, and the theme picker. `/` opens the project
search. `h` `j` `k` `l` move between projects, `Enter` opens the focused
project, `O` opens it in a new tab, `y` copies its link, and `Y` copies
everything on the current tab, `g` and `G` go to the first and last, `d` and `u`
move half a page, `1` to `4` jump to a tab, and `H`/`L` or the left and right
arrows switch tabs. On the guidelines and template tabs, `j`, `k`, and the
arrows scroll the document box. `?` shows all keys at any time.

The command palette accepts `:theme everforest`, `:search rust`,
`:open calc`, `:help`, and `:q`.

On mobile the tabs scroll horizontally, the `?`, `:`, search, and theme controls
are available as buttons and a menu, and search opens in a dialog.
Without JavaScript the page is a plain stack of categories.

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

`data/profile.json` holds the email, XMR address, social links, and project
list.

Project descriptions come from each repository's `Cargo.toml`. The build needs
network access and fails when a description is missing.

A new preview filename goes in `PREVIEW` in `build.mjs`.

The docs are `content/agents.md`, `content/readme-template.md`, and
`content/setup.md`. `scripts/sync-mds.sh` copies them from `SOURCE_DIR`,
rebuilds, commits, and pushes.

Preview images keep their own colors: dark background, green `$` prompt, white
and gray text. The site does not tint them.

The look is character based: monospace type, box-drawing panel borders with the
project name on the top edge, square corners, no icons.

Theme palettes follow their upstream projects: Everforest, Flexoki Light,
Solitude, and Vantablack. Each keeps its own background, foreground, and border
colors.

## License

This project is licensed under the [MIT License](LICENSE).
