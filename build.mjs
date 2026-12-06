#!/usr/bin/env node
// Build the site from data/profile.json and each project's Cargo.toml.
//
//   node build.mjs [--out _site]
//
// No dependencies. Descriptions and versions are read from the repository that
// owns them, so Cargo.toml stays the source of truth.

import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = dirname(fileURLToPath(import.meta.url));
const USER = "batusaribay";
const NAME = /^[A-Za-z0-9_.-]+$/;
const PREVIEW = { "saturn-art": "demo.gif" };
const DEFAULT_PREVIEW = "preview.png";
const TIMEOUT_MS = 15_000;
const ASSETS = ["style.css", "favicon.png", "apple-touch-icon.png"];

const USAGE = `Usage: node build.mjs [--out <DIR>]

Generate the site from data/profile.json and each project's Cargo.toml.

Options:
  --out <DIR>  Output directory (default: _site)
  -h, --help   Print help`;

class BuildError extends Error {}

function fail(message) {
  throw new BuildError(message);
}

function parseArgs(argv) {
  let out = "_site";
  for (let index = 0; index < argv.length; index += 1) {
    const argument = argv[index];
    if (argument === "--out") {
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
  return { out };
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

function assetVersion(name) {
  return createHash("sha256")
    .update(readFileSync(join(ROOT, name)))
    .digest("hex")
    .slice(0, 8);
}

function loadProfile() {
  const path = join(ROOT, "data", "profile.json");
  let profile;
  try {
    profile = JSON.parse(readFileSync(path, "utf8"));
  } catch (error) {
    fail(`${path}: ${error.message}`);
  }
  if (!Array.isArray(profile.projects) || profile.projects.length === 0) {
    fail(`${path}: projects must be a non-empty array`);
  }
  const seen = new Set();
  for (const name of profile.projects) {
    if (typeof name !== "string" || !NAME.test(name) || name === "." || name === "..") {
      fail(`${path}: invalid project name: ${JSON.stringify(name)}`);
    }
    if (seen.has(name)) fail(`${path}: duplicate project: ${name}`);
    seen.add(name);
  }
  if (profile.email !== undefined && typeof profile.email !== "string") {
    fail(`${path}: email must be a string`);
  }
  if (profile.xmr !== undefined && typeof profile.xmr !== "string") {
    fail(`${path}: xmr must be a string`);
  }
  if (profile.socials !== undefined) {
    if (!Array.isArray(profile.socials)) fail(`${path}: socials must be an array`);
    for (const social of profile.socials) {
      if (
        typeof social?.name !== "string" ||
        typeof social?.url !== "string" ||
        !social.url.startsWith("https://")
      ) {
        fail(`${path}: each social needs a name and an https url`);
      }
    }
  }
  return profile;
}

async function fetchText(url) {
  let last = "unknown error";
  for (let attempt = 0; attempt < 2; attempt += 1) {
    try {
      const response = await fetch(url, { signal: AbortSignal.timeout(TIMEOUT_MS) });
      if (response.ok) return await response.text();
      last = `${response.status} ${response.statusText}`;
    } catch (error) {
      last = error.message;
    }
  }
  fail(`${url}: ${last}`);
}

function packageSection(text) {
  const lines = text.split(/\r?\n/);
  const start = lines.findIndex((line) => line.trim() === "[package]");
  if (start < 0) return "";
  const section = [];
  for (let index = start + 1; index < lines.length; index += 1) {
    if (/^\s*\[/.test(lines[index])) break;
    section.push(lines[index]);
  }
  return section.join("\n");
}

function unquote(value) {
  return value.replaceAll('\\"', '"').replaceAll("\\\\", "\\");
}

async function cargoPackage(name) {
  const url = `https://raw.githubusercontent.com/${USER}/${name}/HEAD/Cargo.toml`;
  const text = await fetchText(url);
  const section = packageSection(text);
  const descriptionMatch = /^description\s*=\s*"((?:[^"\\]|\\.)*)"\s*$/m.exec(section);
  if (!descriptionMatch) fail(`${name}: Cargo.toml has no package description`);
  const description = unquote(descriptionMatch[1])
    .split(/\s+/)
    .filter(Boolean)
    .join(" ");
  if (!description) fail(`${name}: empty package description`);
  const versionMatch = /^version\s*=\s*"([^"]*)"\s*$/m.exec(section);
  return {
    description,
    version: versionMatch?.[1].trim() || null,
  };
}

async function lastUpdate(name) {
  const url = `https://github.com/${USER}/${name}/commits.atom`;
  let text;
  try {
    text = await fetchText(url);
  } catch (error) {
    console.warn(`build: ${name}: no commit feed (${error.message})`);
    return null;
  }
  const entry = /<entry>[\s\S]*?<\/entry>/.exec(text)?.[0] ?? "";
  const updated = /<updated>([^<]+)<\/updated>/.exec(entry)?.[1]?.trim() ?? "";
  if (!/^\d{4}-\d{2}-\d{2}T/.test(updated)) {
    console.warn(`build: ${name}: commit feed has no usable date`);
    return null;
  }
  return { iso: updated, date: updated.slice(0, 10) };
}

function info(profile) {
  const email = profile.email?.trim() ?? "";
  const value = email
    ? `<a href="mailto:${escape(email)}">${escape(email)}</a>`
    : "not set";
  return `    <p class="kv"><span class="key">email</span>${value}</p>`;
}

function setupRows(text) {
  return text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => {
      const separator = line.indexOf(":");
      if (separator < 0) {
        return `    <p class="kv"><span class="key"></span>${escape(line)}</p>`;
      }
      const key = line.slice(0, separator).trim();
      const value = line.slice(separator + 1).trim();
      return `    <p class="kv"><span class="key">${escape(key)}</span>${escape(value)}</p>`;
    })
    .join("\n");
}

function crypto(profile) {
  const xmr = profile.xmr?.trim() ?? "";
  const value = xmr ? `<code>${escape(xmr)}</code>` : "not set";
  return `    <p class="kv"><span class="key">XMR</span>${value}</p>`;
}

function socials(profile) {
  const links = profile.socials ?? [];
  if (links.length === 0) {
    return `    <p class="kv"><span class="key">links</span>not set</p>`;
  }
  return links
    .map(({ name, url }) => {
      const label = url.replace(/^https?:\/\//, "");
      return `    <p class="kv"><span class="key">${escape(name)}</span><a href="${escape(url)}" target="_blank" rel="noreferrer">${escape(label)}</a></p>`;
    })
    .join("\n");
}

function card(project) {
  const url = `https://github.com/${USER}/${project.name}`;
  const file = PREVIEW[project.name] ?? DEFAULT_PREVIEW;
  const image = `https://raw.githubusercontent.com/${USER}/${project.name}/HEAD/${file}`;
  const name = escape(project.name);
  const meta = [];
  if (project.version) {
    meta.push(`<span class="version">v${escape(project.version)}</span>`);
  }
  if (project.updated) {
    meta.push(
      `<time datetime="${escape(project.updated.iso)}">updated ${escape(project.updated.date)}</time>`,
    );
  }
  const footer = meta.length
    ? `\n        <footer class="meta">${meta.join(' <span class="sep" aria-hidden="true">·</span> ')}</footer>`
    : "";
  return `      <article class="card" data-name="${name}">
        <h3><a href="${url}">${name}</a></h3>
        <a class="preview" href="${url}"><img src="${image}" alt="${name} preview" loading="lazy" decoding="async"></a>
        <p>${escape(project.description)}</p>${footer}
      </article>`;
}

function replaceAll(haystack, needle, value) {
  return haystack.replaceAll(needle, () => value);
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const profile = loadProfile();
  const projects = await Promise.all(
    profile.projects.map(async (name) => {
      const [pkg, updated] = await Promise.all([cargoPackage(name), lastUpdate(name)]);
      return { name, ...pkg, updated };
    }),
  );

  const template = readFileSync(join(ROOT, "template.html"), "utf8");
  const agents = readFileSync(join(ROOT, "content", "agents.md"), "utf8");
  const readmeTemplate = readFileSync(
    join(ROOT, "content", "readme-template.md"),
    "utf8",
  );
  const setup = readFileSync(join(ROOT, "content", "setup.md"), "utf8");

  let document = template;
  const styleVersion = assetVersion("style.css");
  const iconVersion = assetVersion("favicon.png");
  const touchVersion = assetVersion("apple-touch-icon.png");
  document = replaceAll(document, 'href="style.css"', `href="style.css?v=${styleVersion}"`);
  document = replaceAll(document, 'href="favicon.png"', `href="favicon.png?v=${iconVersion}"`);
  document = replaceAll(
    document,
    'href="apple-touch-icon.png"',
    `href="apple-touch-icon.png?v=${touchVersion}"`,
  );
  document = replaceAll(
    document,
    "{{PROJECTS}}",
    projects.map(card).join("\n"),
  );
  document = replaceAll(document, "{{INFO}}", info(profile));
  document = replaceAll(document, "{{CRYPTO}}", crypto(profile));
  document = replaceAll(document, "{{SOCIALS}}", socials(profile));
  document = replaceAll(document, "{{AGENTS}}", escape(agents));
  document = replaceAll(document, "{{README_TEMPLATE}}", escape(readmeTemplate));
  document = replaceAll(document, "{{SETUP}}", setupRows(setup));
  if (document.includes("{{")) {
    throw new Error("template has an unreplaced placeholder");
  }

  mkdirSync(args.out, { recursive: true });
  const index = join(args.out, "index.html");
  writeFileSync(index, document);

  for (const asset of ASSETS) {
    const source = join(ROOT, asset);
    const target = join(args.out, asset);
    if (resolve(source) !== resolve(target)) copyFileSync(source, target);
  }

  console.log(`generated ${index} (${projects.length} projects)`);
}

try {
  await main();
} catch (error) {
  console.error(`build: ${error.message}`);
  process.exit(1);
}
