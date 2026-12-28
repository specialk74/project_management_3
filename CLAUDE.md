# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

> Code review / refactoring backlog: **`REVISIONE_CODICE.md`** (Italian). Items have
> stable codes (A1, C1, …) and are done **only after the user approves them**. Keep it
> up to date on **every** change that touches an item: tick it, add a note of what was
> done, refresh the "Stato attuale" numbers and append to "Registro delle modifiche".
>
> Feature / UX roadmap: **`MIGLIORAMENTI.md`** (numbered #1…). Code-quality items go in
> `REVISIONE_CODICE.md`, not there.

> User-facing manual: see **`docs/MANUALE.md`** (Italian, complete). It is embedded
> into the app via `include_str!` and shown by the in-app Help window
> (**Aiuto ▸ Manuale d'uso…**). Keep it in sync when you change user-visible behavior.
> The `{{VERSION}}` placeholder in the manual is substituted at runtime with
> `crate::VERSION` (don't hardcode a version). The in-app TOC is **not** the
> Markdown index (egui_commonmark can't follow `#anchor` links): `help_window`
> rebuilds a clickable chapter list from the `## N.` headings (`chapter_title`) and
> scrolls with `scroll_to_rect`, hiding the Markdown `## Indice` (`is_index_section`).

## Detailed rules (`.claude/rules/`)

The details of each area live in `.claude/rules/*.md`. Claude Code loads each one by
itself when a file matching its `paths:` is **read with the Read tool**. They do not load
when a file is only seen through the shell (`grep`, `sed`, `cat`), and the shared
`src/ui/mod.rs` and `src/ui/tests.rs` only bring in `ui-conventions.md`: in those cases
**read the area's file yourself before changing it**.

| File | Read it for | Loaded with |
|---|---|---|
| `ui-conventions.md` | any change in `src/ui/`: theme, egui gotchas, `drag_scroll()`, windows, toasts | `src/ui/`, `src/ui_style.rs`, `src/main.rs` |
| `grid.md` | grid, header, footer, cell editing, ghost workers, progress %, zoom | `src/ui/grid.rs`, `src/ui/footer.rs`, `src/ui/toolbar.rs`, `src/project_utils/`, `src/single_dev_utils/` |
| `bulk-fill.md` | «Aggiungi efforts», automatic effort, «Cancella effort» | `src/ui/dialogs.rs`, `src/ui/grid.rs` |
| `milestones.md` | milestones (kind, categories, owner), «Sposta», project start/end moves | `src/milestones.rs`, `src/ui/dialogs.rs`, `src/ui/grid.rs` |
| `automation-rules.md` | rules engine, warnings, text import/export, rules window | `src/rules.rs`, `src/rules_text.rs`, `src/ui/rules.rs` |
| `undo-swap.md` | undo/redo and its flash, «Scambia worker», «Cancella worker dai progetti» | `src/undo_diff.rs`, `src/ui/swap.rs` |
| `registry.md` | worker / dev / category / priority management, clone project | `src/ui/registry.rs`, `src/app.rs`, `src/categories.rs`, `src/priorities.rs`, `src/workers_utils/`, `src/dev_utils/` |
| `filters.md` | filters dialog, project status (on-hold, closed), view mode | `src/ui/filters.rs`, `src/project_utils/` |
| `saturation.md` | worker saturation dashboard | `src/ui/saturation.rs` |
| `matrix.md` | project × worker matrix and its PDF | `src/ui/matrix.rs`, `src/worker_matrix.rs` |
| `pies.md` | pies per worker and their PDF/SVG; shared `TickCombo` | `src/ui/pies.rs`, `src/worker_pies.rs` |
| `demand.md` | demand and capacity per dev, worker dev shares | `src/ui/demand.rs`, `src/demand.rs` |
| `worker-effort.md` | effort-per-worker tables, chart, PDF | `src/ui/worker_effort.rs`, `src/worker_effort.rs` |
| `csv-powerbi.md` | every CSV export, Power BI project | `src/effort_csv.rs`, `src/view_csv.rs`, `src/powerbi.rs`, `src/powerbi_report.rs` |
| `pdf-export.md` | Gantt PDF/SVG, trend PDF, report, minuta, export dialogs | `src/pdf_export.rs`, `src/ui/export.rs` |
| `git-autosync.md` | commit and push on save | `src/git_autosync.rs`, `src/sync_merge.rs` |

Keep them up to date like this file: details go in the area's rule file, only what
applies everywhere goes here. A new area = a new file with its `paths:` + a row above.

## Commands

```bash
# Build
cargo build

# Run (loads workers.ron from the working directory)
cargo run

# Run with a specific data file
cargo run -- myfile.ron

# Run all tests
cargo test

# Run a single test
cargo test <test_name>
# e.g.: cargo test single_project_with_effortless_dev_produces_valid_pdf
```

The default data file is `workers.ron`, loaded from the working directory on
startup; a different file can be passed as a CLI argument. **File ▸ Apri…** opens a
native file-picker (via the `rfd` crate) filtered to `.ron` files.

## CI and versions

`.github/workflows/ci.yml`: on every push, clippy (`-D warnings`), tests and release build
on Windows x86-64 only (user's choice: macOS and Linux were dropped, so run clippy and
tests locally on the Mac before a push); on `main` it then publishes a GitHub Release
(last 5 kept), unless only `.md` files other than `docs/MANUALE.md` changed since the last
release (`tools/release-needed.sh`; a manual run always releases). The version comes from `tools/version.sh`: `version` in `Cargo.toml` +
commits since that line last changed. **Never bump the patch by hand**; change
`version` only for a new minor/major. The number reaches the program through
`PJM_VERSION`, read by `crate::VERSION` (`src/main.rs`, fallback `CARGO_PKG_VERSION`):
always show `crate::VERSION`, never `env!("CARGO_PKG_VERSION")`.

`src/update_check.rs`: a background thread (startup, then every 12 h) reads the redirect
of `releases/latest` with `curl` and, if newer than `crate::VERSION`, `poll_new_version`
shows a toast once and the «Nuova versione» button in the toolbar. Off in local builds
(no `PJM_VERSION`). Real-network test: `cargo test latest_release -- --ignored`.

Tests must not depend on today's date: with `App::new()` the first column is the current
week, so in late December the second one is the year boundary (use `second_week_x`).

## Code style

The build **and `cargo clippy --all-targets`** have **zero warnings**: keep it that
way. Functions with many parameters
use `#[allow(clippy::too_many_arguments)]` (project convention). The repo is **not**
`rustfmt`-formatted: don't run a global `cargo fmt`; to format only touched code use
`rustfmt +nightly --unstable-features --file-lines` with absolute paths, covering the
enclosing block.

## Architecture

This is a **Rust + egui/eframe** project management effort tracker (immediate-mode
GUI). It was originally written in Slint and has since been **fully rewritten in
egui** — there are no `.slint` files and no `build.rs`. Ignore any lingering Slint
references; the UI lives entirely in the `src/ui/` module.

### Source layout

- `src/main.rs` — module list, `eframe::run_native`, loads the RON file, launches `PjmApp`.
- `src/app.rs` — `App`: the whole persisted state; RON (de)serialization (`to_ron_string` / `from_ron_str`).
- `src/ui/` — the UI, split into a module (was one big `ui.rs`; see improvement #16):
  - `mod.rs` — the **core**: `eframe::App` (`PjmApp`), `UiState`, the `Action` enum + the
    loop that applies them, all shared **types** (`Editing`/`Popup`/`Col`/`ProjLayout`/…), and shared helpers
    (`columns_vec`, `col_*`, `dev_*`, `project_in_body`, `select_all_checkbox`,
    `project_checklist`, save dialogs, `weeks_vec`…).
  - `apply.rs` — `PjmApp::apply(Action)`: an exhaustive dispatcher (no `_`) that hands
    each action to its area: `apply_file`, `apply_compare`, `apply_project`,
    `apply_effort`, `apply_registry`, `apply_worker`, `apply_milestone`, `apply_rules`,
    `apply_export`, `apply_view_export`.
  - `tests.rs` — the UI tests (`#[cfg(test)] mod tests;` in `mod.rs`, a child module,
    so `use super::*` sees everything). `test_util.rs` (test-only, re-exported) holds
    the shared helpers: `screen(w, h)`, `click_events(pos, button)` (move/press/
    release — send them in **three separate frames**), `drawn_texts(out)`,
    `text_pos(out, label)`. Use them in new tests instead of re-writing the event
    arrays or the `Shape::Text` extraction.
  - `toolbar.rs` (`toolbar`/`header`/`add_field`), `grid.rs` (`body`/`grid`/`left_column`/
    `draw_dev_cells`/`project_layout`/`draw_project_info`/paint helpers…), `footer.rs`
    (`footer`/`draw_left_footer`/`draw_right_footer`…), `dialogs.rs` (all the modeless
    `*_window` fns + `move`/`popup` helpers), `export.rs` (PDF/SVG/minuta dialogs +
    `bar_format_selector`/`draw_bar_format_preview`), `help.rs` (manual window + parsing),
    `saturation.rs` (worker-saturation dashboard), `filters.rs` (dialog unica dei
    filtri Workers/Progetti/Dev), `toasts.rs` (notifiche in-app), `matrix.rs` (matrice
    progetti × worker: `matrix_select_window` + `matrix_window`, plus the shared
    `worker_pick_window`), `pies.rs` (torte dev/categorie per worker:
    `pies_select_window` + `pies_window`), `demand.rs` (`demand_window`, Vista ▸
    Domanda e capacità…, data in `src/demand.rs`), `swap.rs` (`swap_worker_window` / `remove_worker_window`,
    Modifica ▸ Scambia worker… / Cancella worker dai progetti…), `worker_effort.rs` (finestra «Effort per
    worker»; data in `src/worker_effort.rs`).
- `src/ui_style.rs` — sizes, fonts, colors, theme (light/dark) and B/W mode, `cumulative_color`.
- `src/pdf_export.rs` — PDF Gantt export (`build_pdf`, `build_pdf_project`).
- `src/effort_csv.rs` — CSV export of the effort matrix (File ▸ Esporta CSV…).
- `src/powerbi.rs` — fixed-name CSVs for Power BI rewritten on every save (File menu checkbox), plus the `.pbip` project; `src/powerbi_report.rs` — its report pages (PBIR) and DAX measures.
- `src/rules.rs` — automation rules (milestones placed relative to an anchor), see
  `.claude/rules/automation-rules.md`; window in `src/ui/rules.rs`; text export/import in
  `src/rules_text.rs`.
- `src/view_csv.rs` — CSV export of the views (Matrice, Torte, Saturazione, Effort per worker, Domanda e capacità).
- `src/worker_matrix.rs` / `src/worker_pies.rs` / `src/worker_effort.rs` — data
  shared by the matrix / pies / effort-per-worker windows and their PDF (and SVG)
  exports.
- `src/demand.rs` — demand and capacity per dev and month (Vista ▸ Domanda e capacità…, #60).
- Data modules: `workers_utils/`, `dev_utils/`, `project_utils/`, `single_dev_utils/`, `single_effort_utils/`, `categories.rs`, `milestones.rs`, `date_utils/`, `sync_merge.rs`.

### Data Model

```
App (workers.ron)
├── start_week / end_week : WeekId   — grid time range
├── month_colors: Vec<String>        — 12 "#RRGGBB", Jan→Dec, date-row tint (file-only)
├── month_tint_pct: i32              — month tint strength 0..100 (default 60, file-only)
├── corner_pct: i32                  — PDF/SVG corner rounding 0..100 (default 40, file-only)
├── workers   : Workers              — named people (max hours, colors, hidden-in-footer, show_in_find, ghost)
├── devs      : Devs                 — roles (e.g. "Frontend"); each has bg+font color + hide_in_totals
├── categories: Categories
├── priorities: Priorities           — free list (Must/Should/Could by default), see `registry.md`
├── milestones: Milestones           — name + color + kind + categorie di stampa (Internal/External), shared across projects
├── sovra     : HashMap<(WeekId, WorkerId), Effort>  — per-week per-worker allocation
└── projects  : Projects
    └── Project (tripletta, name, start, end, category, priority, enable, closed, milestones)
        └── SingleDev (per DevId)
            ├── effort : Effort              — planned hours
            ├── note   : Option<String>      — dev-level note
            ├── hide_effort : bool
            ├── declared_history : Vec<DeclaredPoint{week,pct}>  — dev-declared progress %
            │                       over time (one entry per week, latest = current value)
            └── weeks  : HashMap<WeekId, SingleEffortWeek>
                └── worker_id : HashMap<WorkerId, SingleEffort>  { effort, note }
```

- **`WeekId(usize)` is a day number, not a week index.** Adjacent weeks are 7 apart (`WEEK_STEP = 7`). The displayed label is the first day of the week (`%y-%m-%d`).
- `Effort(usize)` stores hours directly (not a percentage).
- Cell display format: `"WorkerName|effort"` (the `|` separator is parsed in Rust).

### Immediate-mode data flow

There is no retained widget tree and no binding layer. Each frame:

1. `PjmApp::ui()` runs. It creates a fresh `let mut actions: Vec<Action> = …`.
2. All panels/widgets are drawn from the current `&App` (read-only) and push
   `Action`s into `actions` in response to input.
3. After drawing, the actions are applied: each `Action` mutates `self.app` and,
   for anything user-visible, calls `mark_changed()`.

So the pattern is **draw from state → collect `Action`s → apply `Action`s**. When
adding a feature that mutates data, add an `Action` variant + a handler in
`src/ui/apply.rs`, in **two** places: the dispatcher `apply` (the compiler asks for it)
and the `match` of its area, whose fallback is `unreachable!` (test
`every_action_is_handled_by_its_area`). Don't mutate `App` directly inside drawing code.

### Coordinate-based rendering

The grid, left column and footer are **not** built from nested egui widgets. Each
does a single `ui.allocate_exact_size(...)` and then paints everything at absolute
coordinates via `ui.painter()`. Interactions use `ui.interact(rect, id, sense)`.
This is why layout math is explicit and shared (see below).

### Shared column axis and layout

To keep header, grid and footer perfectly aligned (they share horizontal scroll):

- **`columns_vec(app, level) -> Vec<Col>`** is the single source of truth for the
  column axis. `Col::Weeks(Vec<i32>)` is one grid column (one or more weeks merged
  by the zoom level; length 1 at zoom 0), `Col::YearEnd(i32)` is a narrow canary
  year-boundary column. Helpers: `col_width`, `cols_width`, `col_x_offset`.
- **`project_layout(ui, app, filter, compact, merged) -> Vec<ProjLayout>`** is the
  single source of truth for row heights, shared by `left_column` and `grid` so the
  two columns can never diverge. `dev_inner_h` / `dev_block_height` compute per-dev
  block heights. It is computed **once per frame** in `body` via
  `body_layout(ui, app, state, filter, dev_filter)` and passed as `&[ProjLayout]` to
  `left_column`, `grid` and the jump-to-project (tests that call `grid` directly use
  `body_layout` too).

### Shared conventions

- **Dates are `jiff::civil::Date`** everywhere (chrono was removed, item A13 of
  `REVISIONE_CODICE.md`), the same type `egui_extras::DatePickerButton` edits: no
  conversions. Helpers in `date_utils::dates`: `ymd(y, m, d) -> Option<Date>`,
  `days_to_local` / `local_to_days` (day number = days since 1970-01-01, **saved in
  the `.ron`: the origin must never change**), `year_of(days) -> i32`,
  `month_of(days) -> (i32, u32)`, `parse_ymd` (`yy-mm-dd`/`yyyy-mm-dd`, exact day),
  `parse_date_str` (Monday of the week). jiff's `year()/month()/day()` are
  `i16/i8/i8`: prefer `year_of`/`month_of` to casts. Formatting is `.strftime(…)`
  (`.format(…)` only on the date picker widget); `Date::to_string()` is ISO.
- **«Oggi» has a single source**: `date_utils::dates::today()` (local date — never
  `Utc::now`, which shows the previous week on Monday after midnight in Italy),
  `today_days()` and `current_monday_days()`. `current_week_id()` wraps the latter,
  and `UiState.this_week` is refreshed at the top of every `ui()` frame, so grid,
  footer and saturation agree even if the app stays open across a Monday. Exports
  use the same functions. Only wall-clock timestamps (git commit, file name, toast
  time) call `jiff::ZonedDateTime::now()` directly.
- **Workers are always alphabetical** (user's rule): one order,
  `workers_utils::workers::name_order(a, b)` (case-insensitive, then exact
  name); `Workers::list()` uses it, and so do `Workers::sort_by_name(&mut
  ids)` / `cmp_by_name(a, b)` for id lists (e.g. «week, then worker» sorts in
  `bulk_clear_*`/`bulk_fill_occupied`, `bulk_clear_workers`, the bulk-fill
  `chosen`, compare's `dev_workers`) and `name_order` for name lists
  (`gather_slots`, minuta worker notes, effort CSV). **Never sort workers by
  `WorkerId`** or by plain `String` order. Test
  `workers_are_listed_alphabetically_not_by_creation`.
- **Grid cell data**: `gather_slots` returns `(text "Worker|ore", note,
  Option<WorkerId>)`; `draw_cell_static` receives the id, so never look a worker up
  by name again in the cell path. Parse a typed `"Worker|ore"` only with
  `parse_cell` / `cell_worker` (`grid.rs`). Search fields filter with
  `search_matches(q, text)` (`filters.rs`); confirmation dialogs go through
  `confirm_window(ctx, title, ok_label, body) -> Option<bool>` (`dialogs.rs`);
  week labels come from `date_utils::dates::week_label(days)`; the project's
  display name is `Project::label(id)` (via `ui::project_label`).

### Toolbar menus (in `toolbar`)

- **File**: Salva (`Cmd/Ctrl+S`), Apri…, Esporta… (PDF Gantt), Andamento… (PDF trend % nel tempo), Minuta… (esporta note progetti in Markdown), Report… (PDF riepilogo progetti), Esporta CSV… (matrice effort), **Esporta per Power BI a ogni salvataggio** (checkbox), Esci.
- **Aggiungi**: + Progetto, **Clona progetto…**, **Worker, dev e categorie…**, and `add_field` inputs for Worker / Dev / Categoria / Milestone.
- **Modifica**: Annulla / Ripeti, Scambia worker…, Cancella worker dai progetti… (`undo-swap.md`).
- **Filtri**: dialog unica dei filtri, Milestone…, Worker (visibilità e ghost)…, Dev nei totali…, Stato progetti… (`filters.md`).
- **Vista**: Vista compatta, Bianco/Nero, **Progetti** (Solo attivi `Cmd/Ctrl+1` / Solo on-hold `Cmd/Ctrl+2` / Attivi + on-hold `Cmd/Ctrl+3` / Tutti `Cmd/Ctrl+4` — `UiState.project_view: ProjectViewMode`, non persistito), **Tema** (Auto/Chiaro/Scuro), **Zoom settimane** (Normale/2/4), Saturazione worker…, Matrice progetti/worker…, Torte dev/categorie per worker…, Domanda e capacità…, Effort per worker…, Avvisi delle regole….
- **Aiuto**: Manuale d'uso… (opens `help_window`).

### RON persistence & external changes

`App` (de)serializes to RON. New persisted fields must be `#[serde(default)]` for
backward compatibility. The app watches the file's mtime and, if it changes on disk
while open, either notifies + auto-applies or asks (Mantieni le mie / Ricarica);
see `sync_merge.rs`.
