#!/usr/bin/env bash
# Copy the agent guidelines and README template into the site, rebuild, and push.
#
#   scripts/sync-mds.sh [SOURCE_DIR]
#
# SOURCE_DIR defaults to ~/Dropbox/Notes. The profile README used for the
# rebuild defaults to ~/Projects/profile/README.md and can be overridden with
# the README environment variable.

set -euo pipefail

root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
source_dir=${1:-"$HOME/Dropbox/Notes"}
readme=${README:-"$HOME/Projects/profile/README.md"}

for name in AGENTS.md README.template.md; do
    if [ ! -f "$source_dir/$name" ]; then
        echo "sync-mds: missing $source_dir/$name" >&2
        exit 1
    fi
done

cp "$source_dir/AGENTS.md" "$root/content/agents.md"
cp "$source_dir/README.template.md" "$root/content/readme-template.md"

cd "$root"

if [ -f "$readme" ] && command -v node >/dev/null 2>&1; then
    node build.mjs --readme "$readme" --out .
else
    echo "sync-mds: skipped rebuild, no README at $readme" >&2
fi

git add content/agents.md content/readme-template.md
if [ -f index.html ]; then
    git add index.html
fi

if git diff --cached --quiet -- content index.html; then
    echo "sync-mds: docs already in sync"
    exit 0
fi

git commit -q -m "Sync docs" -- content index.html
git push
echo "sync-mds: pushed"
