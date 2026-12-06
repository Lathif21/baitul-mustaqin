---
name: catat-keputusan
description: Record a project decision, an answered open point, or a newly found gap in the plan documents under .claude/docs. Use when the user decides something about the project, answers an OP- question, changes an earlier decision, or a gap appears during implementation.
---

# Catat keputusan

The rules for numbering and replacing entries are in `.claude/docs/05-roadmap.md` (Mencatat
keputusan). This skill is the procedure.

1. **Classify.** Decided now → new `D-`. An OP- answered → it becomes a new `D-` and leaves the
   open points table. An earlier D- changed → new `D-`, and the old row becomes "Diganti oleh D-xx"
   with a one-line summary of what it said. Still open → new `OP-` with the question and your
   proposal.
2. **Write the entry** in `01-overview.md` with the next free number. State the decision itself in
   one or two sentences, in Indonesian, using glossary terms. Add a glossary row if it introduces a
   new term.
3. **Update what depends on it.** Search `.claude/docs/`, `CLAUDE.md` and `.claude/` for the old ID and
   for the affected concept; adjust acceptance criteria in `02-requirements.md`, tables in
   `03-data-model.md`, setup in `04-tech-setup.md`, and tasks in `05-roadmap.md`.
   Done when a search for the old ID finds only the "Diganti oleh" row and intended references, and
   no document states the old behaviour.
4. **Commit** separately as `docs(plan): <ringkasan>` when the user wants a commit.
