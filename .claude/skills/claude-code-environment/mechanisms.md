| Need | Mechanism | Location |
|---|---|---|
| Always format after edits | Hook PostToolUse | .claude/settings.json |
| Block `rm -rf`, force-push | Hook PreToolUse | .claude/settings.json |
| Project commands & conventions | CLAUDE.md | repo root |
| On-demand procedures | Skill | .claude/skills/<name>/SKILL.md |
| User-only workflow (/deploy) | Skill + `disable-model-invocation: true` | .claude/skills/deploy/ |
| Specialist reviewer | Subagent | .claude/agents/reviewer.md |
| DB/issue tracker/docs access | MCP server | .mcp.json |

Example hook (verify schema in hooks docs):
```json
{ "hooks": { "PostToolUse": [ { "matcher": "Edit|Write",
  "hooks": [ { "type": "command", "command": "npx prettier --write \"$(jq -r '.tool_input.file_path')\" >/dev/null 2>&1 || true" } ] } ] } }
```
