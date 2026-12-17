#!/bin/sh
# TEMPORARY, while federation/package.json has @zerpto/ui as a local link (web.ui unstable).
# Used by the Dockerfile when UI_SOURCE=git (`make build-prod`): switches @zerpto/ui to the GitHub
# tag in the manifest and in the lockfile, without bumping any other package.
#
#   scripts/ui-git.sh <tag>     run in federation/; needs network and, for private repos, the
#                               GIT_AUTH_TOKEN build secret and pnpm (the build's Corepack cache)
#
# The manifest line is rewritten, then `pnpm install --lockfile-only --no-frozen-lockfile` brings
# the lockfile in line with it. pnpm keeps the locked version of every specifier that did not
# change, so only @zerpto/ui moves. A check then fails the build when any package other than
# @zerpto/ui left the lockfile. The image's own `pnpm install --frozen-lockfile` follows and stays
# frozen: it now has a lockfile that matches.
set -eu

tag="${1:-}"
[ -n "$tag" ] || { echo "ui-git.sh: the tag is missing (UI_TAG)" >&2; exit 1; }

TAG="$tag" perl -0pi -e 's{"\@zerpto/ui": "link:[^"]*"}{"\@zerpto/ui": "git+https://github.com/zerpto/web-ui.git#$ENV{TAG}"}m or die "ui-git.sh: no link line for \@zerpto/ui in package.json\n"' package.json

keys() {
    grep -E "^  '?[@a-zA-Z].*':$" "$1" | grep -v "^  '@zerpto/ui@" | sort
}
cp pnpm-lock.yaml /tmp/pnpm-lock.before
pnpm install --lockfile-only --no-frozen-lockfile --store-dir /pnpm/store

# Every other package entry must still be in the lockfile.
keys /tmp/pnpm-lock.before > /tmp/keys.before
keys pnpm-lock.yaml > /tmp/keys.after
removed="$(comm -23 /tmp/keys.before /tmp/keys.after)"
if [ -n "$removed" ]; then
    echo "ui-git.sh: pnpm-lock.yaml lost packages other than @zerpto/ui:" >&2
    echo "$removed" >&2
    exit 1
fi
