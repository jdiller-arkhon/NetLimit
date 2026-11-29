#!/usr/bin/env bash
# PreToolUse(Bash): block destructive commands. Exit 2 = block; stderr is shown to Claude.
cmd=$(cat | tr '\n' ' ' | sed -n 's/.*"command"[[:space:]]*:[[:space:]]*"\(\([^"\\]\|\\.\)*\)".*/\1/p')
deny='(rm[[:space:]]+-[a-zA-Z]*[rf][a-zA-Z]*[[:space:]]+(/|~|\$HOME|\*|\.)([[:space:]]|$))|git[[:space:]]+push.*(--force([^-]|$)|[[:space:]]-f([[:space:]]|$))|--no-verify|git[[:space:]]+reset[[:space:]]+--hard[[:space:]]+origin|(>|tee|cp|mv)[^|;&]*\.env([[:space:]]|$|\.)|git[[:space:]]+clean[[:space:]]+-[a-z]*f'
if printf '%s' "$cmd" | grep -Eq "$deny"; then
  echo "Blocked by .claude/hooks/guard-bash.sh: destructive or verification-skipping command. Ask the user first or use a safer alternative." >&2
  exit 2
fi
exit 0
