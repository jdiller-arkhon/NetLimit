# CLAUDE.md

## Working standards
- On every non-trivial task, follow `plan-then-execute` and `verify-before-claiming-done` (build, tests, and actually exercise the change; report evidence and anything unverified — WinDivert/admin runtime behavior cannot be verified outside a real Windows machine, so say so).
- Research current official docs (learn.microsoft.com, NuGet, reqrypt.org/windivert) before choosing libraries or version-sensitive APIs (`research-current-practices`).
- Consult the relevant skills in `.claude/skills/`. The method skills (A), plus `testing-strategy`, `refactoring-safely`, `security-hardening`, `dependency-selection`, `git-and-commit-discipline`, `ci-cd-quality-gates`, `documentation-and-handoff`, `accessibility-wcag`, and `ux-states-and-flows` apply here. Web-specific skills (Next.js, Tailwind, TypeScript, Postgres) do not apply to this C#/WPF project.
- Stack: .NET / C# (`NetLimiterLite.sln`), WPF app, xUnit-style tests in `src/NetLimiterLite.Tests`, WinDivert for packet diversion.
