#!/usr/bin/env bash
# Copy the agent guidelines, README template, and setup notes into the site,
# rebuild, and push.
#
#   scripts/sync-docs.sh [SOURCE_DIR]
#
# SOURCE_DIR defaults to ~/Dropbox/Notes.

set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
source_dir=${1:-"$HOME/Dropbox/Notes"}

for name in AGENTS.md README-template.md SETUP.md; do
    if [ ! -f "$source_dir/$name" ]; then
        echo "sync-docs: missing $source_dir/$name" >&2
        exit 1
    fi
done

cp "$source_dir/AGENTS.md" "$root/content/agents.md"
cp "$source_dir/README-template.md" "$root/content/readme-template.md"
cp "$source_dir/SETUP.md" "$root/content/setup.md"

cd "$root"

if command -v node >/dev/null 2>&1; then
    node build.mjs --out . || echo "sync-docs: rebuild failed; CI will rebuild" >&2
fi

git add content/agents.md content/readme-template.md content/setup.md
if [ -f index.html ]; then
    git add index.html
fi

if git diff --cached --quiet -- content index.html; then
    echo "sync-docs: docs already in sync"
    exit 0
fi

git commit -q -m "Sync docs" -- content index.html
git push
echo "sync-docs: pushed"
