#!/usr/bin/env bash
set -euo pipefail

DEMO="$(cd "$(dirname "$0")" && pwd)"
# Tape name to record (without .tape). Defaults to the hero demo; e.g.
# `record.sh colors` records demo/colors.tape -> demo/colors.gif.
DEMO_NAME="${1:-demo}"

# cd into fixtures so "kanban demo.json" works (not "kanban demo/fixtures/demo.json")
cd "$DEMO/fixtures"

# The Settings beats press `e`, which opens $EDITOR on the config buffer. The
# tape is written against the bundled nvim wrapper, so default EDITOR to it when
# the caller (e.g. the nix demo shell) has not already set one.
export EDITOR="${EDITOR:-$DEMO/nvim-editor.sh}"

# A clean, stable prompt keeps the recording tidy; PROMPT_COMMAND re-asserts it
# in the shell VHS spawns before every prompt.
PROMPT_COMMAND='PS1="> "' vhs $DEMO/$DEMO_NAME.tape

# Move demo.gif to demo directory
mv "$DEMO_NAME".gif "$DEMO/$DEMO_NAME.gif"

# Reset demo.json fixture to clean state (the app mutates it during recording),
# drop the migration backup the store leaves behind when it upgrades the
# fixture to the current format version on open, and remove any isolated
# config files the tape created via KANBAN_CONFIG (e.g. demo-colors.toml).
git checkout demo.json 2>/dev/null || true
rm -f ./*.v*.backup ./*.toml 2>/dev/null || true

echo "Done: $DEMO/$DEMO_NAME.gif"
echo "Reset demo.json to clean state"
