#!/usr/bin/env bash
# Does HEAD need a new release? Prints "true" or "false".
#
# "false" when, since the last released version (tag v*), only .md files changed:
# the program would be the same. docs/MANUALE.md counts as code: it is embedded in
# the program. The comparison is with the last release, not with the previous commit,
# so code whose pipeline failed is still released by the next push.

set -euo pipefail
cd "$(dirname "$0")/.."

prev=$(git describe --tags --abbrev=0 --match 'v*' HEAD 2>/dev/null || true)
if [[ -z $prev ]]; then
    echo true
    exit 0
fi

# --no-renames: a source file renamed to .md is a removed source file
code=$(git diff --no-renames --name-only "$prev" HEAD -- . ':(exclude,glob)**/*.md')
manual=$(git diff --no-renames --name-only "$prev" HEAD -- docs/MANUALE.md)
if [[ -n $code || -n $manual ]]; then echo true; else echo false; fi
