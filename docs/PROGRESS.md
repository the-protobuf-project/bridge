# Progress

Last updated 2026-12-22.

## State

Read-first step done. docs/DESIGN.md is written and waits for review. No code
exists, in this directory or in any other repo. This directory is not yet a
git repository.

## Next

1. Get answers to the open questions in DESIGN.md section 10.
2. On approval: git init here, kiln plugin new bridge --lang=rust, then
   phase 1 (onramp writes the map, its base file and the normalised spec).

## Notes for a new session

- Repo names differ from the brief: mcp is grpc-mcp-gateway, store is
  store-rust, the runtimes are under runtime/, codemode on kiln is the
  worktree .worktrees/codemode-bazel.
- The kiln working tree is behind origin/main. Read its docs with
  git show origin/main:docs/NAME.md. Installed kiln is 0.3.0.
- kiln's Claude Code plugin is installed (agents kiln:plugin-author,
  kiln:api-designer, kiln:compat-guard).
