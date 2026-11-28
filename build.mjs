#!/usr/bin/env node
// Build the site from the profile README, the template, and the local docs.
//
//   node build.mjs --readme ~/Projects/profile/README.md --out _site
//
// No dependencies. The project table in the README is the source of truth.

import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = dirname(fileURLToPath(import.meta.url));
const USER = "batusaribay";
const START = "<!-- repositories:start -->";
const END = "<!-- repositories:end -->";
const HEADER = "| Name | Description |";
const NAME = /^[A-Za-z0-9_.-]+$/;
const PREVIEW = { "saturn-art": "demo.gif" };
const DEFAULT_PREVIEW = "preview.png";
const SOCIALS = [
  { name: "Hack The Box", url: "https://app.hackthebox.com/users/2163551" },
  { name: "TryHackMe", url: "https://tryhackme.com/p/batusaribay" },
  { name: "CyLab Academy", url: "https://learn.cylabacademy.org/users/batusaribay" },
];

const USAGE = `Usage: node build.mjs --readme <PATH> [--out <DIR>]

Generate the site from the repository table in a GitHub profile README.

Options:
  --readme <PATH>  Profile README containing the repositories markers
  --out <DIR>      Output directory (default: _site)
  -h, --help       Print help`;

class BuildError extends Error {}

function fail(message) {
  throw new BuildError(message);
}

function parseArgs(argv) {
  let readme = null;
  let out = "_site";
  for (let index = 0; index < argv.length; index += 1) {
    const argument = argv[index];
    if (argument === "--readme") {
      readme = argv[index + 1];
      index += 1;
      if (!readme) fail("--readme requires a path");
    } else if (argument === "--out") {
      out = argv[index + 1];
      index += 1;
      if (!out) fail("--out requires a directory");
    } else if (argument === "-h" || argument === "--help") {
      console.log(USAGE);
      process.exit(0);
    } else {
      fail(`unknown argument: ${argument}\n\n${USAGE}`);
    }
  }
  if (!readme) fail(`missing --readme\n\n${USAGE}`);
  return { readme, out };
}

const ENTITIES = {
  "&": "&amp;",
  "<": "&lt;",
  ">": "&gt;",
  '"': "&quot;",
  "'": "&#39;",
};

function escape(value) {
  return value.replace(/[&<>"']/g, (character) => ENTITIES[character]);
}

function unescape(value) {
  return value.replaceAll("\\|", "|").replaceAll("\\\\", "\\");
}

function divider(line) {
  const match = /^\|(-+)\|(-+)\|$/.exec(line);
  return match !== null;
}

function row(line) {
  const match =
    /^\| \[([A-Za-z0-9_.-]+)\]\(https:\/\/github\.com\/batusaribay\/([A-Za-z0-9_.-]+)\) \| (.*) \|$/.exec(
      line,
    );
  if (!match) return null;
  const [, name, linked, description] = match;
  if (name !== linked) return null;
  if (name === "." || name === "..") return null;
  if (!NAME.test(name)) return null;
  return { name, description };
}

function cleanDescription(value) {
  if (value.replaceAll("\\|", "").includes("|")) {
    fail("unescaped pipe in description");
  }
  const description = unescape(value).split(/\s+/).filter(Boolean).join(" ");
  if (!description) fail("empty description");
  if (/[\x00-\x1f\x7f]/.test(description)) {
    fail("control character in description");
  }
  return description;
}

function parseProjects(text) {
  const starts = text.split(START).length - 1;
  const ends = text.split(END).length - 1;
  if (starts !== 1 || ends !== 1) {
    fail(`README must contain exactly one ${START} and ${END}`);
  }
  const start = text.indexOf(START);
  const end = text.indexOf(END);
  if (end < start + START.length) {
    fail("repository end marker precedes the start marker");
  }
  const offset = text.slice(0, start).split("\n").length;
  const lines = text
    .slice(start + START.length, end)
    .split("\n")
    .map((line, index) => ({ line: offset + index, text: line.trim() }))
    .filter((entry) => entry.text.length > 0);

  if (lines.length < 3) fail("repository table is empty");
  const [header, rule, ...rows] = lines;
  if (header.text !== HEADER) {
    fail(`line ${header.line}: expected ${JSON.stringify(HEADER)}`);
  }
  if (!divider(rule.text)) {
    fail(`line ${rule.line}: expected a table divider`);
  }

  const projects = [];
  const seen = new Set();
  for (const entry of rows) {
    const parsed = row(entry.text);
    if (!parsed) fail(`line ${entry.line}: not a repository row: ${JSON.stringify(entry.text)}`);
    if (seen.has(parsed.name)) {
      fail(`line ${entry.line}: duplicate repository: ${parsed.name}`);
    }
    let description;
    try {
      description = cleanDescription(parsed.description);
    } catch (error) {
      fail(`line ${entry.line}: ${error.message}`);
    }
    seen.add(parsed.name);
    projects.push({ name: parsed.name, description });
  }
  if (projects.length === 0) fail("repository table is empty");
  return projects;
}

function contact(text) {
  const email = /\[[^\]]*\]\(mailto:([^)]+)\)/.exec(text)?.[1];
  const value = email
    ? `<a href="mailto:${escape(email)}">${escape(email)}</a>`
    : "not set";
  return `    <p class="kv"><span class="key">email</span>${value}</p>`;
}

function crypto(text) {
  const xmr = /XMR:\s*`([^`]+)`/.exec(text)?.[1];
  const value = xmr ? `<code>${escape(xmr)}</code>` : "not set";
  return `    <p class="kv"><span class="key">XMR</span>${value}</p>`;
}

function socials() {
  return SOCIALS.map(({ name, url }) => {
    const label = url.replace(/^https?:\/\//, "");
    return `    <p class="kv"><span class="key">${escape(name)}</span><a href="${escape(url)}" target="_blank" rel="noreferrer">${escape(label)}</a></p>`;
  }).join("\n");
}

function card(project) {
  const url = `https://github.com/${USER}/${project.name}`;
  const file = PREVIEW[project.name] ?? DEFAULT_PREVIEW;
  const image = `https://raw.githubusercontent.com/${USER}/${project.name}/HEAD/${file}`;
  const name = escape(project.name);
  return `      <article class="card">
        <h3><a href="${url}">${name}</a></h3>
        <a class="preview" href="${url}"><img src="${image}" alt="${name} preview" loading="lazy" decoding="async"></a>
        <p>${escape(project.description)}</p>
      </article>`;
}

function replaceAll(haystack, needle, value) {
  return haystack.replaceAll(needle, () => value);
}

function main() {
  const args = parseArgs(process.argv.slice(2));
  const readme = readFileSync(args.readme, "utf8");
  const projects = parseProjects(readme);
  const template = readFileSync(join(ROOT, "template.html"), "utf8");
  const agents = readFileSync(join(ROOT, "content", "agents.md"), "utf8");
  const readmeTemplate = readFileSync(
    join(ROOT, "content", "readme-template.md"),
    "utf8",
  );

  let document = template;
  document = replaceAll(
    document,
    "{{PROJECTS}}",
    projects.map(card).join("\n"),
  );
  document = replaceAll(document, "{{CONTACT}}", contact(readme));
  document = replaceAll(document, "{{CRYPTO}}", crypto(readme));
  document = replaceAll(document, "{{SOCIALS}}", socials());
  document = replaceAll(document, "{{AGENTS}}", escape(agents));
  document = replaceAll(document, "{{README_TEMPLATE}}", escape(readmeTemplate));

  mkdirSync(args.out, { recursive: true });
  const index = join(args.out, "index.html");
  writeFileSync(index, document);

  const styleSource = join(ROOT, "style.css");
  const styleTarget = join(args.out, "style.css");
  if (resolve(styleSource) !== resolve(styleTarget)) {
    copyFileSync(styleSource, styleTarget);
  }

  console.log(`generated ${index} (${projects.length} projects)`);
}

try {
  main();
} catch (error) {
  if (error instanceof BuildError) {
    console.error(`build: ${error.message}`);
    process.exit(1);
  }
  throw error;
}
