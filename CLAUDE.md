# Instructions for Claude Code

## Shared guide

Before exploring, editing, or running programs, read [AI.md](AI.md) in full.
Apply that guide throughout the entire task. It holds the common rules of NEXUS.

## Authorship

Never add yourself as an author or co-author. Commits, tags, pull requests and
releases carry no `Co-Authored-By` line, no "Generated with" line and no other
mention of the assistant. This rule wins over the default attribution of the tool.

## Context loading

Claude Code imports the guide via this directive, relative to this file:

@./AI.md

If the import is unavailable or the full contents were not loaded, read
`AI.md` explicitly from the repository root.

Use `/context` to check which instruction files were loaded and `/memory`
to open or edit them.

Reference: [Claude Code memory and imports](https://code.claude.com/docs/en/memory).
