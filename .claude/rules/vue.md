---
paths:
  - "**/*.vue"
  - "web/resources/js/**"
  - "pos/src/**"
  - "packages/ui/**"
---

# Vue

## Components

- `<script setup lang="ts">` with typed `defineProps` and `defineEmits`. No `any`; describe server
  props with types next to the page.
- A component shows data and emits intent. Business rules live on the server or in Rust; TypeScript
  only derives display values (labels, formatting, sorting a list it was given).
- One component per file, near 200 lines; extract a child when a template section has its own job.

## Web (Inertia)

- Pages in `web/resources/js/pages/<fitur>/` receive props and compose components from
  `features/<fitur>/` and `packages/ui`.
- Forms use Inertia `useForm`; show each server validation message beside its field.
- Navigation uses Inertia links and named routes; no `fetch` to the API.

## Pos

- Components call Rust only through typed wrappers in `pos/src/lib/perintah.ts`, one function per
  Tauri command. Components never call `invoke` directly.
- The scan input keeps focus, treats Enter as end of scan, and ignores input while a result is being
  handled.
- Scan results use colour, text and sound together (UI-03).

## Shared `packages/ui`

- Props in, events out. No Inertia, no Tauri, no global store, no data fetching, so the same
  component runs in both apps.

## Text and accessibility

- Interface text is Indonesian. Dates and times go through one shared formatter: `DD-MM-YYYY`,
  `HH:mm`, WIB.
- Every input has a label, every action works by keyboard, and status is never shown by colour alone.
