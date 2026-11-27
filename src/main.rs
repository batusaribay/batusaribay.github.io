use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

const USER: &str = "batusaribay";
const START: &str = "<!-- repositories:start -->";
const END: &str = "<!-- repositories:end -->";
const HEADER: &str = "| Name | Description |";

const USAGE: &str = "\
Usage: batusaribay-site --readme <PATH> [--out <DIR>]

Generate a static project page from the repository table in a GitHub
profile README.

Options:
  --readme <PATH>  Profile README containing the repositories markers
  --out <DIR>      Output directory (default: _site)
  -h, --help       Print help
  -V, --version    Print version";

struct Args {
    readme: PathBuf,
    out: PathBuf,
}

struct Project {
    name: String,
    description: String,
}

const PAGE: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="dark light">
<meta name="description" content="Projects by Batu.">
<title>projects</title>
<style>
:root {
  color-scheme: dark;
  --bg: #000000;
  --fg: #e6e6e6;
  --muted: #8c8c8c;
  --bright: #ffffff;
  --line: #222222;
  --line-hover: #6e6e6e;
}
html[data-theme="white"] {
  color-scheme: light;
  --bg: #ffffff;
  --fg: #1a1a1a;
  --muted: #666666;
  --bright: #000000;
  --line: #d6d6d6;
  --line-hover: #999999;
}
html[data-theme="everforest"] {
  --bg: #2d353b;
  --fg: #d3c6aa;
  --muted: #9da9a0;
  --bright: #efebd4;
  --line: #3d484d;
  --line-hover: #7fbbb3;
}
html[data-theme="solitude"] {
  --bg: #101315;
  --fg: #cacccc;
  --muted: #8a9297;
  --bright: #e6e8e8;
  --line: #343d41;
  --line-hover: #798186;
}
* { box-sizing: border-box; }
html { -webkit-text-size-adjust: 100%; }
body {
  margin: 0 auto;
  padding: 3rem 1.5rem;
  max-width: 74rem;
  background: var(--bg);
  color: var(--fg);
  font: 0.95rem/1.6 ui-monospace, SFMono-Regular, Menlo, Consolas, "Liberation Mono", monospace;
}
.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: -1px;
  padding: 0;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
  border: 0;
}
.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(20rem, 1fr));
  gap: 1.9rem 1.25rem;
}
.card {
  position: relative;
  padding-top: 0.85rem;
  border: 1px solid var(--line);
  scroll-margin-block: 1.5rem;
}
.card:hover, .card:focus-within { border-color: var(--line-hover); }
.card h2 {
  position: absolute;
  top: 0;
  left: 0.8rem;
  transform: translateY(-50%);
  margin: 0;
  padding: 0 0.45rem;
  background: var(--bg);
  font: 600 0.95rem/1 ui-monospace, SFMono-Regular, Menlo, Consolas, "Liberation Mono", monospace;
}
.card h2 a { color: var(--bright); text-decoration: none; }
.card h2 a:hover { text-decoration: underline; }
.card h2 a:focus-visible {
  outline: 1px solid var(--fg);
  outline-offset: 2px;
}
.preview {
  display: block;
  border-bottom: 1px solid var(--line);
}
.preview img {
  display: block;
  width: 100%;
  aspect-ratio: 2.4 / 1;
  object-fit: cover;
}
.card p {
  margin: 0;
  padding: 0.8rem 1rem 1rem;
  color: var(--muted);
  font-size: 0.9rem;
}
.keys {
  margin: 2.25rem 0 0;
  color: var(--muted);
  font-size: 0.85rem;
}
.keys kbd { font: inherit; color: var(--fg); }
::selection { background: var(--fg); color: var(--bg); }
@media (max-width: 34rem) {
  body { padding: 2rem 1rem; }
  .grid { gap: 1.6rem 1rem; }
}
</style>
<noscript><style>.keys { display: none; }</style></noscript>
<script>
try {
  const stored = localStorage.getItem("theme");
  if (["black", "white", "everforest", "solitude"].includes(stored)) {
    document.documentElement.dataset.theme = stored;
  } else if (matchMedia("(prefers-color-scheme: light)").matches) {
    document.documentElement.dataset.theme = "white";
  }
} catch (error) {}
</script>
</head>
<body>
<h1 class="sr-only">projects</h1>
<main class="grid">
<!--CARDS-->
</main>
<p class="keys"><kbd>hjkl</kbd> move, <kbd>enter</kbd> open, <kbd>t</kbd> theme: <span id="theme-name">black</span></p>
<script>
const themes = ["black", "white", "everforest", "solitude"];
const root = document.documentElement;
const themeName = document.getElementById("theme-name");
let theme = themes.includes(root.dataset.theme) ? root.dataset.theme : "black";

const applyTheme = (name, persist) => {
  theme = name;
  root.dataset.theme = name;
  themeName.textContent = name;
  if (persist) {
    try { localStorage.setItem("theme", name); } catch (error) {}
  }
};
applyTheme(theme, false);

document.addEventListener("keydown", (event) => {
  if (event.altKey || event.ctrlKey || event.metaKey) return;
  const target = event.target;
  if (target instanceof Element && target.closest("input, textarea, select, [contenteditable]")) return;
  const cards = Array.from(document.querySelectorAll(".card"));
  if (!cards.length) return;
  const card = target instanceof Element ? target.closest(".card") : null;
  let index = card ? cards.indexOf(card) : -1;
  const columns = getComputedStyle(document.querySelector(".grid")).gridTemplateColumns.split(" ").filter(Boolean).length || 1;
  const move = (delta) => {
    index = index < 0 ? 0 : index + delta;
    index = Math.max(0, Math.min(cards.length - 1, index));
    cards[index].querySelector("a").focus({ preventScroll: true });
    if (index < columns) {
      window.scrollTo(0, 0);
    } else {
      cards[index].scrollIntoView({ block: "nearest" });
    }
  };
  switch (event.key) {
    case "t": applyTheme(themes[(themes.indexOf(theme) + 1) % themes.length], true); return;
    case "T": applyTheme(themes[(themes.indexOf(theme) + themes.length - 1) % themes.length], true); return;
    case "h": move(-1); break;
    case "l": move(1); break;
    case "j": move(columns); break;
    case "k": move(-columns); break;
    case "Escape": document.activeElement.blur(); return;
    default: return;
  }
  event.preventDefault();
});
</script>
</body>
</html>
"#;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("batusaribay-site: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let args = parse_args(args)?;
    let text = fs::read_to_string(&args.readme)
        .map_err(|error| format!("{}: {error}", args.readme.display()))?;
    let projects = parse(&text).map_err(|error| format!("{}: {error}", args.readme.display()))?;
    let index = args.out.join("index.html");
    fs::create_dir_all(&args.out).map_err(|error| format!("{}: {error}", args.out.display()))?;
    fs::write(&index, render(&projects))
        .map_err(|error| format!("{}: {error}", index.display()))?;
    eprintln!(
        "generated {} ({} projects)",
        index.display(),
        projects.len()
    );
    Ok(())
}

fn parse_args(args: Vec<String>) -> Result<Args, String> {
    let mut readme = None;
    let mut out = PathBuf::from("_site");
    let mut args = args.into_iter();
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("batusaribay-site {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "--readme" => {
                readme = Some(PathBuf::from(
                    args.next().ok_or("--readme requires a path")?,
                ));
            }
            "--out" => {
                out = PathBuf::from(args.next().ok_or("--out requires a directory")?);
            }
            other => return Err(format!("unknown argument: {other}\n\n{USAGE}")),
        }
    }
    let readme = readme.ok_or_else(|| format!("missing --readme\n\n{USAGE}"))?;
    Ok(Args { readme, out })
}

fn parse(text: &str) -> Result<Vec<Project>, String> {
    if text.matches(START).count() != 1 || text.matches(END).count() != 1 {
        return Err(format!("README must contain exactly one {START} and {END}"));
    }
    let start = text.find(START).unwrap();
    let end = text.find(END).unwrap();
    if end < start + START.len() {
        return Err("repository end marker precedes the start marker".to_string());
    }
    let offset = text[..start].matches('\n').count() + 1;
    let mut lines = text[start + START.len()..end]
        .lines()
        .enumerate()
        .map(|(number, line)| (offset + number, line.trim()))
        .filter(|(_, line)| !line.is_empty());

    let (header_line, header) = lines.next().ok_or("repository table is empty")?;
    if header != HEADER {
        return Err(format!("line {header_line}: expected {HEADER:?}"));
    }
    let (divider_line, divider) = lines.next().ok_or("repository table is empty")?;
    if !is_divider(divider) {
        return Err(format!("line {divider_line}: expected a table divider"));
    }

    let mut projects = Vec::new();
    let mut seen = HashSet::new();
    for (line, value) in lines {
        let (name, raw) = parse_row(value)
            .ok_or_else(|| format!("line {line}: not a repository row: {value:?}"))?;
        if !seen.insert(name) {
            return Err(format!("line {line}: duplicate repository: {name}"));
        }
        if raw.replace("\\|", "").contains('|') {
            return Err(format!("line {line}: unescaped pipe in description"));
        }
        let description =
            clean_description(raw).map_err(|error| format!("line {line}: {error}"))?;
        projects.push(Project {
            name: name.to_string(),
            description,
        });
    }
    if projects.is_empty() {
        return Err("repository table is empty".to_string());
    }
    Ok(projects)
}

fn parse_row(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("| [")?;
    let (name, rest) = rest.split_once("](")?;
    let (url, rest) = rest.split_once(") | ")?;
    let description = rest.strip_suffix(" |")?;
    if !valid_name(name) {
        return None;
    }
    if url != format!("https://github.com/{USER}/{name}") {
        return None;
    }
    Some((name, description))
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && name.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
}

fn is_divider(line: &str) -> bool {
    let Some(inner) = line
        .strip_prefix('|')
        .and_then(|value| value.strip_suffix('|'))
    else {
        return false;
    };
    let mut cells = inner.split('|');
    match (cells.next(), cells.next(), cells.next()) {
        (Some(left), Some(right), None) => {
            !left.is_empty()
                && !right.is_empty()
                && left.chars().all(|character| character == '-')
                && right.chars().all(|character| character == '-')
        }
        _ => false,
    }
}

fn clean_description(value: &str) -> Result<String, &'static str> {
    let unescaped = value.replace("\\|", "|").replace("\\\\", "\\");
    let words: Vec<&str> = unescaped.split_whitespace().collect();
    if words.is_empty() {
        return Err("empty description");
    }
    let description = words.join(" ");
    if description.chars().any(char::is_control) {
        return Err("control character in description");
    }
    Ok(description)
}

fn preview(name: &str) -> String {
    let file = match name {
        "saturn-art" => "demo.gif",
        _ => "preview.png",
    };
    format!("https://raw.githubusercontent.com/{USER}/{name}/HEAD/{file}")
}

fn escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

fn render(projects: &[Project]) -> String {
    let cards = projects
        .iter()
        .map(|project| {
            let name = escape(&project.name);
            let url = format!("https://github.com/{USER}/{}", project.name);
            format!(
                "  <article class=\"card\">\n    <h2><a href=\"{url}\">{name}</a></h2>\n    <a class=\"preview\" href=\"{url}\"><img src=\"{preview}\" alt=\"{name} preview\" loading=\"lazy\" decoding=\"async\"></a>\n    <p>{description}</p>\n  </article>",
                preview = preview(&project.name),
                description = escape(&project.description),
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    PAGE.replace("<!--CARDS-->", &cards)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, description: &str) -> String {
        format!("| [{name}](https://github.com/batusaribay/{name}) | {description} |")
    }

    fn readme(rows: &[String]) -> String {
        format!(
            "## I'm Batu\n\n{START}\n{HEADER}\n|------|-------------|\n{}\n{END}\n",
            rows.join("\n")
        )
    }

    #[test]
    fn parses_rows() {
        let text = readme(&[row("calc", "A Rust CLI"), row("wiki", "Read Wikipedia")]);
        let projects = parse(&text).unwrap();
        assert_eq!(projects.len(), 2);
        assert_eq!(projects[0].name, "calc");
        assert_eq!(projects[1].description, "Read Wikipedia");
    }

    #[test]
    fn unescapes_pipes_and_backslashes() {
        let text = readme(&[row("calc", r"left \| right"), row("wiki", r"back \\ slash")]);
        let projects = parse(&text).unwrap();
        assert_eq!(projects[0].description, "left | right");
        assert_eq!(projects[1].description, "back \\ slash");
    }

    #[test]
    fn collapses_whitespace() {
        let text = readme(&[row("calc", "  two   spaces  ")]);
        assert_eq!(parse(&text).unwrap()[0].description, "two spaces");
    }

    #[test]
    fn rejects_missing_markers() {
        assert!(parse(&row("calc", "A Rust CLI")).is_err());
    }

    #[test]
    fn rejects_duplicate_markers() {
        let text = readme(&[row("calc", "A Rust CLI")]) + START;
        assert!(parse(&text).is_err());
    }

    #[test]
    fn rejects_reversed_markers() {
        let text = format!("{END}\n{HEADER}\n|------|-------------|\n{START}\n");
        assert!(parse(&text).is_err());
    }

    #[test]
    fn rejects_empty_table() {
        let text = format!("{START}\n{HEADER}\n|------|-------------|\n{END}\n");
        assert!(parse(&text).is_err());
    }

    #[test]
    fn rejects_wrong_user() {
        let text =
            readme(&["| [calc](https://github.com/someone/calc) | A Rust CLI |".to_string()]);
        assert!(parse(&text).is_err());
    }

    #[test]
    fn rejects_http() {
        let text =
            readme(&["| [calc](http://github.com/batusaribay/calc) | A Rust CLI |".to_string()]);
        assert!(parse(&text).is_err());
    }

    #[test]
    fn rejects_duplicate_rows() {
        let text = readme(&[row("calc", "one"), row("calc", "two")]);
        assert!(parse(&text).is_err());
    }

    #[test]
    fn rejects_unescaped_pipe() {
        let text = readme(&[row("calc", "left | right")]);
        assert!(parse(&text).is_err());
    }

    #[test]
    fn rejects_empty_description() {
        let text = readme(&[row("calc", "   ")]);
        assert!(parse(&text).is_err());
    }

    #[test]
    fn rejects_wrong_header() {
        let text = format!(
            "{START}\n| Repo | About |\n|------|-------------|\n{}\n{END}\n",
            row("calc", "A Rust CLI")
        );
        assert!(parse(&text).is_err());
    }

    #[test]
    fn renders_a_card_per_project() {
        let document = render(&[
            Project {
                name: "calc".into(),
                description: "A Rust CLI".into(),
            },
            Project {
                name: "wiki".into(),
                description: "Read Wikipedia".into(),
            },
        ]);
        assert_eq!(document.matches("<article class=\"card\">").count(), 2);
        assert!(document.contains("https://github.com/batusaribay/calc"));
        assert!(document.contains("Read Wikipedia"));
    }

    #[test]
    fn uses_preview_images() {
        let document = render(&[Project {
            name: "calc".into(),
            description: "A Rust CLI".into(),
        }]);
        assert!(document.contains(
            "src=\"https://raw.githubusercontent.com/batusaribay/calc/HEAD/preview.png\""
        ));
        assert!(document.contains("alt=\"calc preview\""));
    }

    #[test]
    fn saturn_uses_animated_preview() {
        let document = render(&[Project {
            name: "saturn-art".into(),
            description: "A Rust CLI".into(),
        }]);
        assert!(document.contains("HEAD/demo.gif"));
    }

    #[test]
    fn contains_no_personal_text() {
        let document = render(&[Project {
            name: "calc".into(),
            description: "A Rust CLI".into(),
        }]);
        for text in ["I'm Batu", "XMR", "batusaribay@gmail.com", "penetration"] {
            assert!(!document.contains(text));
        }
    }

    #[test]
    fn escapes_html() {
        let document = render(&[Project {
            name: "calc".into(),
            description: "<script>alert(1)</script>".into(),
        }]);
        assert!(document.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(!document.contains("<script>alert(1)"));
    }

    #[test]
    fn is_self_contained_html() {
        let document = render(&[Project {
            name: "calc".into(),
            description: "A Rust CLI".into(),
        }]);
        assert!(document.starts_with("<!doctype html>"));
        assert!(!document.contains("<script src"));
        assert!(!document.contains("http://"));
    }

    #[test]
    fn has_keyboard_navigation() {
        let document = render(&[Project {
            name: "calc".into(),
            description: "A Rust CLI".into(),
        }]);
        for fragment in [
            "\"h\"",
            "\"j\"",
            "\"k\"",
            "\"l\"",
            "\"t\"",
            "\"T\"",
            "scrollIntoView",
            "window.scrollTo(0, 0)",
            "localStorage.setItem",
            "<kbd>hjkl</kbd>",
            "<kbd>enter</kbd>",
            "id=\"theme-name\"",
        ] {
            assert!(document.contains(fragment), "missing {fragment}");
        }
        for fragment in ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "arrows"] {
            assert!(
                !document.contains(fragment),
                "should not contain {fragment}"
            );
        }
    }

    #[test]
    fn uses_theme_palettes() {
        let document = render(&[]);
        for fragment in [
            "--bg: #000000",
            "--bg: #ffffff",
            "--bg: #2d353b",
            "--bg: #101315",
            "html[data-theme=\"white\"]",
            "html[data-theme=\"everforest\"]",
            "html[data-theme=\"solitude\"]",
        ] {
            assert!(document.contains(fragment), "missing {fragment}");
        }
    }
}
