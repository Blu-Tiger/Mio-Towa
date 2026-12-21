#!/bin/sh
set -eu

HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/.." && pwd)"

for p in "$HERE"/*.patch; do
	name="$(basename "$p")"
	if git -C "$REPO" apply --reverse --check "$p" 2>/dev/null; then
		echo "already applied: $name"
		continue
	fi
	echo "applying: $name"
	if ! git -C "$REPO" apply --whitespace=nowarn "$p" 2>/dev/null; then
		git -C "$REPO" apply --3way --whitespace=nowarn "$p"
	fi
done
