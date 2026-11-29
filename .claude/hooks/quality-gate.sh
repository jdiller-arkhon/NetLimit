#!/usr/bin/env bash
# Stop: build + test. On non-Windows only the cross-platform Core/Tests projects are built
# (the WPF App targets net8.0-windows). Exit 2 feeds failures back to Claude.
input=$(cat)
printf '%s' "$input" | grep -q '"stop_hook_active"[[:space:]]*:[[:space:]]*true' && exit 0
command -v dotnet >/dev/null || exit 0
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0
git diff --quiet HEAD 2>/dev/null && [ -z "$(git ls-files --others --exclude-standard)" ] && exit 0
case "$(uname -s)" in MINGW*|MSYS*|CYGWIN*) target=NetLimiterLite.sln ;; *) target=src/NetLimiterLite.Tests ;; esac
out=$(timeout 600 dotnet test "$target" --nologo -v q 2>&1) && exit 0
printf 'Quality gate failed (dotnet test %s). Fix before reporting done:\n%s\n' "$target" "$(printf '%s' "$out" | tail -50)" >&2
exit 2
