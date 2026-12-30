#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")"
node cloudflare.mjs
exec "${WRANGLER:-wrangler}" pages deploy target/cloudflare --project-name tinyasr --branch main --commit-dirty=true --commit-hash "$(git rev-parse HEAD)" "$@"
