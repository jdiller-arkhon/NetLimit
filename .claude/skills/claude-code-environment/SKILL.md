---
name: claude-code-environment
description: Configure Claude Code to improve its own output — writing an effective CLAUDE.md, creating skills, using hooks for deterministic enforcement (format, lint, typecheck, blocking dangerous commands), MCP servers, custom slash commands, subagents, permissions, and settings.json. Use when setting up a repo for Claude Code, when the same correction recurs, when asked to "make Claude always…", "add a hook", "add a skill/command/agent", or to tune CLAUDE.md.
---

# Claude Code Environment

## Purpose
Encode standards where they're enforced most reliably: deterministic rules in hooks, knowledge in skills, project facts in CLAUDE.md.

## Procedure
1. **Choose the right mechanism** ([mechanisms.md](mechanisms.md)):
   - Must *always* happen → **hook** (harness runs it; not optional for the model).
   - Project facts/commands/conventions needed every session → **CLAUDE.md** (concise).
   - Task-specific procedures/knowledge loaded on demand → **skill** (`.claude/skills/<name>/SKILL.md`).
   - Repeatable user-triggered workflows → skill with `disable-model-invocation: true` (or legacy `.claude/commands/`).
   - Isolated specialist work → **subagent** (`.claude/agents/*.md`) or skill with `context: fork`.
   - External systems/data → **MCP server** (`.mcp.json` for project scope).
2. **CLAUDE.md**: commands (build/test/lint/typecheck), architecture map, conventions, gotchas, "never do X". Short, specific, imperative. Import more with `@path`. Prune when stale; don't paste docs.
3. **Skills**: frontmatter `name` + `description` stating what and when, with trigger phrases (combined description + `when_to_use` truncated at 1,536 chars in the listing). SKILL.md < 500 lines (this library targets < 200) with supporting files linked. Optional: `paths` globs, `allowed-tools`, `context: fork`.
4. **Hooks** in `.claude/settings.json`: `PostToolUse` matcher `Edit|Write` → format/lint the changed file; `PreToolUse` on `Bash` → block dangerous commands; `Stop` → run typecheck/tests and report failures back. Keep hooks fast; exit code 2 blocks and feeds stderr to Claude.
5. **Permissions**: allowlist safe read-only commands; deny destructive ones; commit `.claude/settings.json`, keep personal overrides in `settings.local.json` (gitignored).
6. **Iterate**: when Claude repeats a mistake, decide: fact → CLAUDE.md; procedure → skill; must-never/must-always → hook.

## Don't
- Don't bloat CLAUDE.md (it costs context every session); don't put secrets in any of these files; don't write vague skill descriptions ("helps with code").

## Verification checklist
- [ ] Skills appear in `/skills`; description triggers on realistic prompts
- [ ] Hooks tested by triggering them; failures surface correctly
- [ ] CLAUDE.md commands actually work

## Common failure modes
- Advice-only CLAUDE.md rules that get ignored where a hook was needed; slow hooks stalling every edit.

Last verified: 2026-11-29 — Sources: code.claude.com/docs/en/skills (frontmatter fields, 1,536-char listing limit, <500-line guidance); code.claude.com/docs (hooks, memory/CLAUDE.md, subagents, MCP, settings). Hook event names/JSON shape: confirm in current hooks reference before writing.
