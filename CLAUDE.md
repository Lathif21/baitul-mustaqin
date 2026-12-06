# CLAUDE.md

<!-- Template note (stripped from Claude's context): adapted for a Laravel + Inertia/Vue + Rust (Tauri)
monorepo. Put the project's plan in .claude/docs/ using the five file names below, and delete the
example feature once the first real feature exists. -->

## This project

The project's plan lives in `.claude/docs/` and is the source of truth for what to build. Read the
file that matches your task before writing code:

- `01-overview.md`: context, domain terms, decision log and open points
- `02-requirements.md`: requirements by ID (for example `AUTH-01`) with acceptance criteria
- `03-data-model.md`: tables, fields and constraints
- `04-tech-setup.md`: stack, architecture, environments and integrations
- `05-roadmap.md`: the current step and its tasks

If `.claude/docs/` or one of these files is missing, ask for the plan before writing code.

Project rules:

- Use the domain terms from `01-overview.md` in code, tests and the interface, so code and plan say
  the same thing.
- Open points listed in `01-overview.md` are not decided. Build their written proposal, keep it easy
  to change, and never treat a proposal as final.
- Legal and privacy requirements in `02-requirements.md` (for example UU PDP) apply to every change.
- Keep the plan current: tick roadmap tasks when they are done, and record decisions the way
  `05-roadmap.md` describes.

## Repository

- `web/`: Laravel server and web app (Inertia + Vue + TypeScript).
- `pos/`: desktop app for the central scan post (Tauri: Rust core in `pos/src-tauri/`, Vue view in
  `pos/src/`).
- `packages/ui/`: Vue components shared by `web` and `pos`.
- `fixtures/aturan/`: JSON test cases for rules implemented in both PHP and Rust.
- `fixtures/aksi/`: example device actions, the contract between `pos` and the server API.

## Commands

Run from the repository root. Roadmap Langkah 1 creates these scripts; until they exist, ask before
inventing replacements.

- `npm run verify`: format check, lint, type check and unit tests for PHP, TypeScript/Vue and Rust,
  including the shared rule fixtures. Run it before reporting a task as done.
- `npm run format`: format every file (oxfmt via Vite+, Pint, rustfmt).
- `npm run test:e2e`: Playwright end-to-end tests for `web`.
- `npm run test:e2e:pos`: end-to-end tests for `pos` (Tauri WebDriver).
- `npm run hooks:install` once per clone (turns on `.githooks/`), and `npm run test:e2e:pasang`
  once per machine (downloads Chromium for Playwright).
- `composer test` in `web/`, `npm run test:watch` in a workspace, `cargo test` in `pos/src-tauri/`:
  one language's tests while working test-first.
- `composer dev` in `web/` and `npm run tauri dev` in `pos/`: run the apps locally.

## Ask first

Ask in chat and wait for a clear yes before you:

- add, remove or upgrade a dependency (Composer, npm or Cargo)
- change the database schema or add a migration (PostgreSQL in `web/` or SQLite in `pos/`)
- change the `pos` sync API or the shape of a device action
- delete a file
- deviate from the plan documents
- silence a safety check: `@ts-expect-error`, `@ts-ignore`, `eslint-disable` / `oxlint-disable`, `@phpstan-ignore`,
  `#[allow(...)]`, `unsafe`, `.unwrap()` outside tests, a skipped or focused test (`.skip`, `.only`,
  `->skip()`, `#[ignore]`), or weakening any lint, type or test setting
- use an external (third-party) skill or plugin
- fill a gap the plan does not cover; ask the question rather than assuming the answer

## Workflow

1. Read the plan documents and the existing code for the feature you are changing.
2. For anything larger than a small fix, propose a short plan (files, steps, tests) and wait for approval.
3. Write business rules and use cases test-first: one failing test, the least code that passes it, then
   refactor. Repeat per behaviour.
4. A rule shared by server and `pos` goes through the `aturan-bersama` skill; a device action synced
   from `pos` goes through the `aksi-perangkat` skill.
5. Keep controllers, Inertia pages, Vue components and Tauri commands thin; logic lives in the
   feature's domain and use cases.
6. Cover key user flows with end-to-end tests (Playwright for `web`, Tauri WebDriver for `pos`).
7. Before reporting, run the `cek-privasi` skill on your change.
8. Finish when `npm run verify` passes with no new warnings. Report what you ran and the result.

**Boy Scout rule:** in files you are already changing, make small cleanups (clearer names, extracting a
function, removing dead code) and list them in your summary. Larger refactors go through "Ask first".

## Standards

Code follows _Clean Code_ and a light version of _Clean Architecture_ (Robert C. Martin). Details are in
`.claude/rules/`, which load when you work on matching files:

- `clean-code.md`: names, functions, comments, errors, formatting
- `architecture.md`: feature folders, layers and the Dependency Rule
- `testing.md`: test-first workflow and what good tests look like
- `laravel.md`: controllers, Form Requests, Eloquent, queues and the `pos` API
- `vue.md`: Inertia pages, components and shared `packages/ui` components
- `rust.md`: Tauri commands, errors, SQLite and sync
- `database.md`: migrations and SQL
- `privasi.md`: personal data under UU PDP

The same limits apply in every language: functions up to 20 lines, up to 3 parameters, files aim for
200 lines (warning) with 500 as the hard limit, lines up to 100 characters, and exhaustive matching on
union and enum types. Vite+ (oxlint and oxfmt, D-44) and `vue-tsc` (TypeScript/Vue), Pint,
PHPStan and PHPMD (PHP), and rustfmt and Clippy (Rust) enforce what each tool can; review covers
the rest. A hook formats and lints every file you edit; fix what it reports.

## Security

- Secrets (API keys, passwords, connection strings, device tokens) live in environment variables,
  `.env` files or the OS credential store, which Git ignores. Never in code, tests or commit messages.
- Validate all input and check permissions on the server, including every device action from `pos`.
- Database queries use parameters (Eloquent, query builder bindings, prepared statements), never
  strings built from user input.
- Keep personal data (names, NIK, addresses, emails, phone numbers, photos) out of URLs and logs.

## Git

- Commit messages follow Conventional Commits: `type(scope): subject`, for example
  `feat(kedatangan): reject scan masuk without izin`. Types: `feat`, `fix`, `docs`, `style`,
  `refactor`, `perf`, `test`, `build`, `ci`, `chore`. The scope is the feature folder name in lower
  case. Subject in imperative mood, lower case, no full stop.
- One logical change per commit.
- Git hooks run format, lint and type checks on commit, check the message, and run unit tests on push.

## Stack notes

- Laravel's English pluralisation does not fit Indonesian table names: every Eloquent model sets
  `$table` explicitly (`protected $table = 'santri';`).
- Primary keys are UUIDv7 (`HasUuids`). Entities created in `pos` keep the ID the device generated.
- Inertia pages receive data as props from controllers; they do not fetch from the API. The `/api/pos/`
  routes exist only for the `pos` app and use Sanctum device tokens.
- Components in `packages/ui` take props and emit events only; they never import Inertia or Tauri APIs.
- In `pos`, the Vue view calls Rust through Tauri commands and holds no business rules.
- Rust errors use typed error enums returned as `Result`; Tauri commands map them to messages the view
  can show.
