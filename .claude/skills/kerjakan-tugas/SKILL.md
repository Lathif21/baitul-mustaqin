---
name: kerjakan-tugas
description: Implement a task from the roadmap end to end, from reading the plan to ticking the task. Use when asked to work on, continue or pick up a roadmap step, a roadmap task, or a requirement ID such as KED-01.
---

# Kerjakan tugas

Each step ends on its completion criterion; move on only when it holds.

1. **Locate.** Open `.claude/docs/05-roadmap.md`. Take the task the user named, or the first unticked
   task of "Langkah saat ini". Read every requirement ID it cites in `02-requirements.md`, the tables
   it touches in `03-data-model.md`, and the related D- and OP- entries in `01-overview.md`.
   Done when you can list every acceptance criterion the task must meet.
2. **Find gaps.** Note anything the plan leaves open: a missing rule, an AC that contradicts another,
   a field not in the data model. Ask about each in chat and wait. An OP- entry is built as its
   written proposal, kept in one place so it is easy to change.
   Done when no question is left unasked.
3. **Plan.** Propose files, steps and tests in a short list. Name every "Ask first" item it needs
   (dependency, migration, pos API change). Skip this step only for a small fix.
   Done when the user approves.
4. **Build test-first.** One behaviour per red-green-refactor loop, tests named with the requirement
   ID (`.claude/rules/testing.md`). A rule that also runs in `pos` → `aturan-bersama` skill. A device
   action synced from `pos` → `aksi-perangkat` skill.
   Done when every AC from step 1 has a passing test, or a manual check you will name in the report.
5. **Privacy.** Run the `cek-privasi` skill on the change.
   Done when it reports no open finding.
6. **Verify.** Run `npm run verify`; run the end-to-end suite for every flow you touched.
   Done when both pass with no new warnings.
7. **Update the plan.** Tick the task. If it was the step's last task, move "Langkah saat ini" to the
   next step. Record any decision made along the way with the `catat-keputusan` skill.
8. **Report.** In Indonesian: what changed, the AC IDs covered, the commands you ran with their
   results, Boy Scout cleanups, and any question still open.
