#!/usr/bin/env bash
# PostToolUse(Edit|Write): whitespace-format the edited C# file. No-op without the dotnet SDK.
f=$(cat | tr '\n' ' ' | sed -n 's/.*"file_path"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p')
case "$f" in *.cs) ;; *) exit 0;; esac
command -v dotnet >/dev/null || exit 0
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
proj=$(dirname "$f"); while [ "$proj" != "/" ] && [ "$proj" != "." ] && ! ls "$proj"/*.csproj >/dev/null 2>&1; do proj=$(dirname "$proj"); done
ls "$proj"/*.csproj >/dev/null 2>&1 && timeout 60 dotnet format whitespace "$proj" --include "$f" >/dev/null 2>&1
exit 0
