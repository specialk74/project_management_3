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
> `CARGO_PKG_VERSION` (don't hardcode a version). The in-app TOC is **not** the
> Markdown index (egui_commonmark can't follow `#anchor` links): `help_window`
> rebuilds a clickable chapter list from the `## N.` headings (`chapter_title`) and
> scrolls with `scroll_to_rect`, hiding the Markdown `## Indice` (`is_index_section`).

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

## Architecture

This is a **Rust + egui/eframe** project management effort tracker (immediate-mode
GUI). It was originally written in Slint and has since been **fully rewritten in
egui** — there are no `.slint` files and no `build.rs`. Ignore any lingering Slint
references; the UI lives entirely in the `src/ui/` module.

### Source layout

- `src/main.rs` — module list, `eframe::run_native`, loads the RON file, launches `PjmApp`.
- `src/app.rs` — `App`: the whole persisted state; RON (de)serialization (`to_ron_string` / `from_ron_str`).
- `src/ui/` — the UI, split into a module (was one big `ui.rs`; see improvement #16):
  - `mod.rs` — the **core**: `eframe::App` (`PjmApp`), `UiState`, the `Action` enum + apply
    loop, all shared **types** (`Editing`/`Popup`/`Col`/`ProjLayout`/…), and shared helpers
    (`columns_vec`, `col_*`, `dev_*`, `project_in_body`, `select_all_checkbox`,
    `project_checklist`, save dialogs, `weeks_vec`…).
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
    worker», vedi Vista; data in `src/worker_effort.rs`).
  - **`draw_dev_cells` is only the column-loop orchestrator** (~165 lines): each case of
    a column lives in a **private** helper of `grid.rs` (not re-exported) —
    `draw_year_end_cell`, `milestones_in_group` + `draw_milestone_strip` (the milestone /
    «Sposta» context menu, tooltip-only when `merged`), `draw_compact_bar`,
    `draw_cumulative_row`, `draw_merged_cell`, and the two branches of a worker cell,
    `draw_cell_editor` (keyboard, autocomplete, copy/paste, caret) and `draw_cell_static`
    (colors, click → editing, right-click → note / bulk fill). The cell helpers take a
    `CellCtx { proj, dev, week, row }` instead of four loose parameters. All the rects are
    derived from the column's `col_rect`, so the geometry stays in one place.
  - **Module mechanics** (mechanical split, verified by the compiler): only free **functions**
    moved to submodules; every shared **type/enum/const stays in `mod.rs`**. Submodules do
    `use super::*` (so they see the core's items and, since the top-of-file crate imports were
    made `pub(crate) use`, the external types too); `mod.rs` re-exports each submodule with
    `pub(crate) use <m>::*` so the parent and siblings can call moved fns. Moved fns are
    `pub(crate)`, as are the types they expose (`Action`/`Col`/`ProjLayout`/… — otherwise
    `private_interfaces` warns). Note the `include_str!` for the manual is `../../docs/…` now.
- `src/ui_style.rs` — sizes, fonts, colors, theme (light/dark) and B/W mode, `cumulative_color`.
- `src/pdf_export.rs` — PDF Gantt export (`build_pdf`, `build_pdf_project`).
- `src/effort_csv.rs` — CSV export of the effort matrix (File ▸ Esporta CSV…).
- `src/powerbi.rs` — fixed-name CSVs for Power BI rewritten on every save (File menu checkbox), plus the `.pbip` project; `src/powerbi_report.rs` — its report pages (PBIR) and DAX measures.
- `src/rules.rs` — automation rules (milestones placed relative to an anchor), see
  «Automation rules» below; window in `src/ui/rules.rs`; text export/import in
  `src/rules_text.rs`.
- `src/view_csv.rs` — CSV export of the views (an «Esporta CSV…» button in Matrice,
  Torte, Saturazione, Effort per worker, Domanda e capacità — see that view): `matrix_csv` (row = project × worker × cell
  dev: hours + `Worker share %`), `pies_csv` (row = worker × dev × project, with Priority and
  Status: Hours/Done/Planned) + `pies_capacity_csv(pies, split)` (row = worker: Hours, Done,
  Planned, Capacity, Used %, Future capacity, Free hours — the last two empty unless
  `split_shown`), saved together by one click via `save_multi_export_dialog`
  (`name_hours.csv` / `name_capacity.csv`),
  `worker_effort_csv` (row = worker × table row × assigned week, 0 included, + week
  status Vacation/Sick), `saturation_csv` (row = worker × column: Period, Allocated,
  Capacity, Saturation %, Over; fed by `saturation_export_csv` in
  `ui/saturation.rs`, which shares `saturation_view` with the window). Actions
  `ExportWorkerMatrixCsv/ExportWorkerPiesCsv/ExportWorkerEffortCsv { from, to }` and
  `ExportSaturationCsv` rebuild the data with the window's session filters (and the
  matrix sort) and save via `PjmApp::save_view_csv(stem, csv, rows)`. All CSV text
  goes through `effort_csv::csv_text(header, rows)` (BOM, `;`, CRLF, quoting);
  shared helpers `week_fields`, `category_name`, `priority_name`, `status_en`.
  `saturation_window` now takes `actions`.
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
├── priorities: Priorities           — free list (Must/Should/Could by default), see «Project priority»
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
adding a feature that mutates data, add an `Action` variant + a handler; don't
mutate `App` directly inside drawing code.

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
- **Viewport culling in the grid**: `grid` skips `draw_dev_cells` for dev blocks
  outside `ui.clip_rect()` (+ `CULL_MARGIN` = one column) and `draw_dev_cells` skips
  week columns outside it — but still adds their `week_total` to `running`, because
  the cumulative row sums every week from the left. The block/column holding the
  open `Editing` cell is **always** drawn (an editor that stops being drawn loses
  focus and would commit by itself). The left column is not culled (it has
  editable fields and is per-dev, not per-week). Tests
  `grid_skips_offscreen_columns_but_keeps_the_cumulative`,
  `grid_keeps_drawing_the_cell_being_edited_when_scrolled_away`.

### Theme and colors (`ui_style.rs`)

- Colors that depend on the theme are **functions**, not consts: `bg()`, `text()`,
  `text_dim()`, `text_faint()`, `row_even()`, `row_alt()`, `strip_bg()`,
  `strip_border()`, plus footer semantics `ok_green()`, `zero_yellow()`,
  `override_brown()`. They read a `DARK_THEME` thread-local set once per frame by
  `set_dark_theme(dark)`.
- Accent constants (e.g. `EFFORT_ORANGE`, `START_BG`, `DEADLINE_BG`, `CANARY`) stay
  theme-independent. **Text drawn on the always-yellow canary column must be
  `Color32::BLACK`**, not `bg()`.
- `g(color)` applies the B/W (grayscale) transform when B/W mode is on (`set_bw_mode`
  per frame). Wrap accent colors in `g(...)`; theme functions already return final
  colors.
- **Current week** — a **bright green border** (`THIS_WEEK_GREEN` `#00E676`,
  `THIS_WEEK_BORDER_W` 5 px, `this_week_border()` = `g(…)`), **no tint**: a
  coloured column was confused with milestone columns. The column rect comes from
  `week_col_rect(cols, cw, left, top, bottom, state.this_week)` and is outlined by
  `paint_this_week_border(ui, r, top, bottom)` (`mod.rs`; strips inside the
  column, sides always) **after** everything else in each piece: header
  (`toolbar.rs`, closed on top), `grid` (after the project loop, whole height,
  over closed projects too) and `draw_right_footer` (closed at the bottom), so the
  three form one frame. Test `current_week_has_a_green_border_in_header_grid_and_footer`.
  Same border in **Saturazione** (header date row closed on top in
  `draw_saturation_header`, body closed at the bottom after the `sat_grid`, both
  via `sat_col_rect` = column ± half `SAT_GAP`; `heat_cell` no longer has a green
  stroke, only the orange `selected` one) and **Effort per worker**
  (`draw_worker_table`, from the day row to Totale, closed on both ends, painted
  last; GUI only, not the PDF). Tests
  `current_week_has_the_green_border_in_header_and_body`,
  `current_week_has_the_green_border`. Both windows use the thinner
  `THIS_WEEK_BORDER_THIN_W` (2 px) via `paint_this_week_border_w`: their columns
  are narrow (32 / 24 px) and 5 px covered the cells.
  The old file field `week_color` was **removed** (old files still load: unknown
  field ignored, dropped on the next save; test `old_week_color_field_is_ignored`).
- **Month tint on the date rows** — a file-only setting: `App.month_colors`
  (`Vec<String>` of 12 `"#RRGGBB"`, Jan→Dec, always serialized) →
  `App::month_colors_rgb() -> [u32; 12]` (**per-month** fallback to
  `MONTH_COLORS_DEFAULT`, so a short or partly broken list keeps the other months;
  `validate` reports the bad entries) → `set_month_colors(...)` once per frame →
  `month_tint(month)` = `g(month_color(m))` at the strength of `App.month_tint_pct`
  (0–100, default `MONTH_TINT_PCT_DEFAULT` = 60, clamped by `set_month_tint_pct`, also
  set once per frame; out-of-range is reported by `validate`). Both the header cell
  (`toolbar.rs`) and the footer's date row (`footer.rs`) paint it with the shared
  `paint_month_tint(ui, cell, ws)` (`mod.rs`), **under** the current-week tint.
  A week is **5 parts** (Mon–Fri, `MONTH_BAND_DAYS`): `month_bands(ws)` groups those
  days by month and returns `(month, from, to)` fractions, so a week straddling two
  months is drawn as two bands sized by the days each month owns (a month change on
  Sat/Sun leaves one band); on merged (zoom) columns the group's weeks are concatenated
  and the fractions span the whole cell. Because the tint can be strong,
  `paint_month_tint` returns the background of the band **at the cell centre** (under
  the label), rebuilt with `blend(base, over)` (`Color32` is **premultiplied**, so
  `over`'s components are added to the attenuated `base`); the date is then drawn with
  `contrast_text(...)` instead of `text()`.
- Theme is resolved at the top of `PjmApp::ui()` from `UiState.theme_pref`
  (`Auto`/`Light`/`Dark`); `Auto` reads `ctx.system_theme()`. egui's own `Visuals`
  are set to match so menus/popups/text-edits follow the theme too.

### egui API conventions

The build **and `cargo clippy --all-targets`** have **zero warnings**: keep it that
way, and don't reintroduce deprecated egui APIs (now 0.38). Functions with many parameters
use `#[allow(clippy::too_many_arguments)]` (project convention). The repo is **not**
`rustfmt`-formatted: don't run a global `cargo fmt`; to format only touched code use
`rustfmt +nightly --unstable-features --file-lines` with absolute paths, covering the
enclosing block. To
close a menu from one of its items use `ui.close_kind(egui::UiKind::Menu)` (what the
old `close_menu()` did; `ui.close()` closes the *nearest* closable, which can be just
a submenu); panels are `egui::Panel::{left,right,top,bottom}` with
`exact_size`/`default_size` and `.show(ui, …)` (`show_inside` was renamed); the
toolbar uses `egui::MenuBar::new().ui(…)`; a non-scrollable synced `ScrollArea` uses
`.scroll_source(ScrollSource::NONE)`; `ctx.content_rect()`, `Button::selectable`,
`ui.scope_builder`.

**egui 0.37 specifics** (upgraded from 0.34, item A8 of `REVISIONE_CODICE.md`; now on
**egui 0.38** + **jiff 1.0**, item A16 — version bump only, no code change, everything
below still holds; `egui_extras` 0.38's date-picker needs jiff 1.0, so the two move
together):
- Ids: `egui::Id::unique(…)` (what `Id::new` was) for absolute ids
  (`ui.interact`, `Window::id`, `Area::new`); `ui.scope_id()` (was `ui.id()`) as
  parent for `.with(…)`. A generic "salt" parameter must be `impl Hash + Debug`.
- Scroll offsets: `out.state.clamped_offset()` (the `offset` field is private).
  **Rubber-band overscroll is turned off** at startup
  (`style.spacing.scroll.kinetic.rubber_band = false` in `PjmApp::new`): header,
  footer and left column follow the grid's offset and would drift during a bounce.
- Fonts: egui 0.37 no longer loads the symbol/emoji fonts by default; `Cargo.toml`
  enables `egui`'s `monochrome_emoji_fonts` (direct `egui` dependency only for that
  feature). «✕» (U+2715) is in **no** egui font — use «✖». The test
  `every_ui_symbol_is_renderable` scans the string literals of `src/ui/*.rs` and
  fails on any non-drawable character.
- **Drag-to-scroll everywhere**: the user scrolls every view by pressing a mouse
  button (usually the right one) on the content and dragging, horizontally and
  vertically. egui 0.37 made content dragging touch-screen-only by default
  (`DragScroll::OnTouch`), so every user-facing `ScrollArea` uses
  `.scroll_source(drag_scroll())` (`mod.rs`: bar + wheel + `DragScroll::Always`).
  Only the synced followers (header, footer, grid's left column, saturation's
  fixed column/header) don't. **Every new `ScrollArea` must use `drag_scroll()`.**
  The compare window pans with its own background drag (`compare.rs`). Test
  `right_drag_scrolls_the_grid_both_ways` (fails with egui's default).
- **GPU on Windows**: `main.rs` calls `prefer_low_power_gpu(&mut native_options,
  env_set)` only under `#[cfg(windows)]`: `wgpu_options.wgpu_setup` →
  `PowerPreference::LowPower` unless `WGPU_POWER_PREF` is set. On a hybrid laptop
  (NVIDIA RTX 2000 Ada + iGPU) the default `HighPerformance` made drag-scrolling
  stutter with egui 0.37 (cross-adapter presentation); the user confirmed
  `WGPU_POWER_PREF=low` fixes it. The function compiles and is tested on every OS
  (`low_power_gpu_unless_the_env_var_decides`); only the call is Windows-only, and
  there is no Windows target installed here, so that one line is not compiled locally.
- `TextEdit::align(Align2)` replaces `horizontal_align`.
- Tests run frames with `ctx.run_ui_test(input, |ui| …)` (`test_util::RunUiTest`):
  it clears `textures_delta`, otherwise a dropped `FullOutput` panics in debug
  («Dropped TexturesDelta with N unapplied deltas»).

### Toolbar menus (in `toolbar`)

- **File**: Salva (`Cmd/Ctrl+S`), Apri…, Esporta… (PDF Gantt), Andamento… (PDF trend % nel tempo), Minuta… (esporta note progetti in Markdown), Report… (PDF riepilogo progetti), Esporta CSV… (matrice effort), **Esporta per Power BI a ogni salvataggio** (checkbox), Esci.
  - **Power BI** (MIGLIORAMENTI #61, `src/powerbi.rs`): `App.powerbi_export: bool`
    (`#[serde(default = "default_true", skip_serializing_if = "is_true")]`, on by
    default, compared in `undo_diff`) → checkbox → `Action::SetPowerBiExport(on)`
    (mark_changed; turning it on exports at once). `PjmApp::save_to_disk` and the
    exit save call `export_powerbi()` → `powerbi::export(app, current_file)`:
    `build_files(app, now)` = the view CSVs with **fixed names** (`FILES`) and fixed
    rules — period = whole grid (`start_week` → `end_week + 6`), no window filters,
    every status (demand: Active + OnHold), `matrix_candidates` workers — written to
    `folder_for(file)` = `<dir>/<stem>_powerbi` by `write_if_changed` (skip when
    identical, tmp + rename). Errors ⇒ `toast_warn` (the `.ron` save already
    succeeded). The «Esporta CSV…» buttons keep `dated_file_name`.
    **Model**: `export` also calls `write_model(dir, model_name(file))`, which
    creates only the **missing** files of a Power BI Desktop project
    (`model_files`): `<stem>.pbip`, `<stem>.Report/definition.pbir` (version
    1.0, `byPath` `../<stem>.SemanticModel`) + a legacy empty `report.json`,
    `<stem>.SemanticModel/definition.pbism` (version 1.0 = `model.bim`) and
    `model.bim` (`model_bim`: one import table per `TABLES` entry — file, table
    name, CSV header —, column types from `column_type`, M partition from
    `table_query` = `Csv.Document(File.Contents(CartellaCsv & file), ";",
    65001)` + `PromoteHeaders` + `TransformColumnTypes(…, "it-IT")`, and the
    `CartellaCsv` text parameter = absolute folder with a trailing separator).
    `model.bim` JSON is written by hand (`json_str`, `m_str`). **Report pages**
    (`src/powerbi_report.rs`, JSON via `serde_json`): `report_files(name)` =
    PBIR (`definition.pbir` version **4.0** + `definition/` with report 3.0.0,
    version, `pages/pages.json`, `pages/<id>/page.json` 2.0.0 FitToWidth,
    `visuals/<id>_NN/visual.json` visualContainer 2.3.0): 8 pages, one table
    each (no relationships, so a slicer filters only its table): Matrice,
    Effort, Torte, Saturazione mesi/settimane (pivot with `linearGradient3`
    background), Effort per worker, Domanda e capacità, Domanda per progetto.
    Fields are `F::{Col, Sum, Measure}`; `MEASURES` (unique names model-wide,
    `0%`) are DAX that follow the slicers. **Write rules** (`write_model`):
    `project_files` (pbip, pbism) only if missing; `write_semantic_model`: if
    Desktop converted the model to **TMDL** (`<name>.SemanticModel/definition/`,
    it deletes `model.bim`) never recreate `model.bim` (two definitions = the
    project won't open) and `add_tmdl_measures` inserts the missing measures
    before the first `\tpartition` (`tmdl_with_measure`, keeps the file's EOL);
    else write `model_bim(dir, true)` if missing or still equal to the old
    `model_bim(dir, false)`; any other `model.bim` is Desktop's.
    `write_report` writes the pages only while `report_has_visuals` is false
    (PBIR `pages/*/visuals/*` or a legacy non-empty `visualContainers`),
    removing the empty legacy `report.json` / `definition/` first; delete
    `<name>.Report` to regenerate. **Verified in Power BI Desktop 2.150
    (25.12)** on the real file (all 57 files valid against Microsoft's JSON
    schemas, pages render). `*_powerbi/` is
    in `.gitignore`. ~25 ms in release on the real file. Tests
    `export_writes_every_file_with_a_fixed_name_and_only_when_it_changes`,
    `old_and_desktop_saved_projects_get_pages_and_measures`,
    `every_visual_field_exists_in_its_table`, `report_has_the_pages_and_their_visuals`,
    `powerbi_export_defaults_on_and_is_written_only_when_off`,
    `powerbi_export_menu_item_is_on_by_default_and_toggles`, `columns_get_their_power_bi_type`.
  - **Minuta** (`minuta_window` + `build_minuta` in `export.rs`, stato `MinutaState`):
    note settimanali di progetto, più recenti prima. La spunta **«Includi le note dei
    worker»** (`MinutaState.worker_notes` → `Action::GenerateMinuta.worker_notes`,
    default off) aggiunge sotto ogni settimana le note delle **celle effort**
    (`SingleEffort.note`) come `- **Worker** (Dev): testo`, raccolte da
    `project_worker_notes` (ordine: dev del progetto, poi nome worker; righe extra
    rientrate di 2 spazi da `worker_note_bullet`). Con l'opzione attiva una settimana
    con **solo** note di cella compare lo stesso, e quelle note contano anche per il
    filtro «Solo progetti con note». Le note **Dev** (`SingleDev.note`) e quelle
    **worker/settimana del footer** (`Worker.week_notes`) restano fuori dalla minuta.
- **Modifica**: **Annulla** (`Cmd/Ctrl+Z`) / **Ripeti** (`Cmd/Ctrl+Shift+Z`) →
  `Action::Undo/Redo`. Snapshot-based: `UiState.undo: UndoHistory { past,
  future, current }` of `App::to_ron_string()` (`UNDO_DEPTH` 50, ~2 ms per
  snapshot in release on a 520 KB file). `mark_changed` sets
  `UiState.undo_dirty`; after the action loop `record_undo` (skipped while
  `pointer.any_down()`, so a drag — colour picker etc. — is one step) pushes
  the previous `current` if the new state differs; `apply(Undo|Redo)` first
  calls `record_undo`, then `restore_snapshot` (`App::from_ron_str` +
  `preserve_project_filter` — project visibility is not undone — +
  `compute_sovra`, `changed = true`, edit buffers cleared, `editing = None`).
  `reset_undo` at startup and on every `self.app = loaded/theirs/merged`
  (Open, external reload/merge): no going back past a colleague's changes.
  Shortcuts follow `undo_shortcut_applies(editing, text_focus)`: with an open
  cell only if nothing was typed (`Editing::untouched` = `buf == orig_text`, the
  new field set by `Editing::open`) — then the cell is closed without commit
  (`state.editing = None` before drawing) and Undo/Redo runs; otherwise not
  while `egui_wants_keyboard_input()` (the `TextEdit` undoes typing). Test
  `undo_shortcut_works_on_an_untouched_open_cell`. **Show the change**: `apply(Undo|Redo)` clones
  the app before restoring and calls `undo_diff::changes(before, after)` →
  `Changes { cells: (proj, dev, week, worker), devs, projects, other }`, all by
  **`PartialEq`** (`Project` derives it now; `WorkerId` derives `Ord`) — never
  compare RON text: the data hold `HashMap`s, serialized in a random order, so
  every project looked changed (the whole grid glowed and the scroll went to
  the top); test `finds_cells_devs_projects_and_other_changes` re-reads the RON.
  Workers, devs, categories, milestones, settings ⇒ `other`. Grid sites ⇒
  `UiState.undo_flash: Option<UndoFlash>` with `pending: Some(undo)`; `body`
  resolves it once with the layout (`resolve_undo_flash` → `undo_target`, the
  first site in grid order, same y maths as `grid`): scrolls only if the target
  is outside the viewport (centred: `pending_scroll_y`, and
  `centered_scroll_x` for a cell) and toasts «Modifica annullata/ripetuta:
  ABC · Dev · yy-mm-dd (e altri N punti)»; if hidden by filters/view it only
  `toast_warn`s «… non visibile …» and drops the flash. `grid` collects the dev
  blocks / project rects; `draw_dev_cells` records each changed cell's rect in
  `UndoFlash.drawn` (cleared every frame), and `paint_undo_flash` draws
  `UNDO_FLASH` magenta (fill + stroke) on **only those cells** (fallback: the
  week column inside the dev when the cell is gone or the column is merged),
  dev blocks, project rects, with `UndoFlash::strength(t)` (in 0.2 s, hold to 0.9 s, out by
  `UNDO_FLASH_SECS` 2.2 s; `start` = first paint), then clears it. Non-grid
  changes ⇒ just a toast. Redo stays `Cmd/Ctrl+Shift+Z` only (`Cmd/Ctrl+Y` is
  Filtri ▸ Anni). Tests `finds_cells_devs_projects_and_other_changes`,
  `undo_flash_fades_in_and_out`, `undo_scrolls_to_the_change_and_makes_it_glow`.
  Tests `undo_history_records_undoes_and_redoes`,
  `undo_and_redo_restore_the_data_but_keep_project_visibility`.
  Below a separator: **Scambia worker…** and **Cancella worker dai progetti…**
  (moved here from Aggiungi at the user's request).
  - **Scambia worker…** → `UiState.swap_worker: Option<SwapWorker { from, to,
    ticked: HashSet<(ProjectId, DevId)>, from_search, to_search, from_date, date }>` → `swap_worker_window`
    (`src/ui/swap.rs`): three columns via `horizontal_top` with fixed widths and
    `add_space(SWAP_GAP)` between them — **not** vertical `ui.separator()`s, which
    take the whole available height and make an auto-sized window grow every
    frame. Left and centre = `show_in_find` workers only (user's request; a
    left choice no longer listed is dropped), centre enabled once the left
    one is chosen; both single-choice via
    `single_worker_column` (ticking one disables the others; the centre also
    disables the left choice). Right = `worker_projects(app, from, start, None)
    -> Vec<SwapProject { proj, devs: Vec<SwapDev { dev, hours, cells }> }>`
    (cells incl. effort 0 in `[start, end]`, every status, `Projects::list` order,
    project's dev order): a project row (checkbox `.indeterminate` when only
    some devs are ticked; toggles all its devs via `set_ticks`) with its devs
    indented below (user's request: choose the dev per project) + Select All;
    `ticked` keeps only listed pairs. Bottom: «Da oggi in avanti» (`current_week_id()`) / «Da una data in
    avanti» + `DatePickerButton` → `SwapWorker::start()` = Monday of the date.
    Summary + `swap_conflicts` («N celle hanno già Bob: le ore si sommano»). OK →
    `Action::SwapWorker { from, to, targets: Vec<(ProjectId, DevId)>, start }` →
    `swap_worker(app, …) -> (cells, projects)` (`mod.rs`): every cell of `from`
    (ticked project × dev pairs, week ≥ start)
    moves to `to` with the same hours and its note; where `to` already has a
    cell the hours **add up** (user's choice) and `to`'s note stays (taken from
    `from` only if empty); toast. Tests
    `swap_worker_moves_cells_and_sums_where_the_other_is_already_there`,
    `swap_worker_window_picks_one_worker_per_side_and_the_projects` (it settles
    3 frames before each click: the window still moves for a few frames;
    `text_positions` in `test_util.rs` finds the same name in both columns).
  - **Cancella worker dai progetti…** → `UiState.remove_worker:
    Option<RemoveWorker { worker, ticked, search, range, from, to, asking }>` →
    `remove_worker_window` (`swap.rs`, same columns: `single_worker_column` +
    the shared `project_dev_column` over `Targets::new(worker_projects(app, w,
    start, end), &mut ticked)`; `visible_workers`, `date_field` shared too).
    Bottom: «Da oggi in poi» (`start = current_week_id()`, `end = None`) or
    «Dal … al …» (`week_of_day` of each date, both inclusive; end < start ⇒
    red line, nothing listed). «Cancella…» sets `asking` → `confirm_window`
    («Cancellare gli effort?», «Sì, cancella» / «Annulla» back) →
    `Action::RemoveWorkerEffort { worker, targets, start, end }` →
    `remove_worker_cells(app, …) -> (cells, projects)` (`mod.rs`,
    `Projects::remove_worker_effort`: hours, effort-0 assignments and cell
    notes; `in_period` shared with `worker_projects`). Tests
    `remove_worker_cells_clears_only_the_chosen_devs_and_period`,
    `remove_worker_window_asks_then_clears_the_period`.
- **Aggiungi**: + Progetto, **Clona progetto…**, **Worker, dev e categorie…**, and `add_field` inputs for Worker / Dev / Categoria / Milestone.
  - **Worker, dev e categorie…** (`src/ui/registry.rs`, `registry_window`;
    `UiState.show_registry` / `registry_tab: RegistryTab` / `registry_search` /
    `registry_names` = name being edited per `(tab, id)`, committed on
    `lost_focus` unless Esc): tabs Worker/Dev/Categorie/Priorità; the header row is
    **outside** the `ScrollArea` (stays put), so rows are fixed-width cells
    (`reg_cell`: `allocate_ui_with_layout` + `set_min_size`/`set_max_width`;
    `REG_NAME_W` 340 / `REG_USE_W` / `REG_HIDDEN_W` / `REG_DEL_W`), not an
    `egui::Grid`, striped by hand (`Shape::Noop` slot + `row_alt()`); test
    `registry_header_stays_visible_when_scrolled`. The Dev tab adds a «Nei
    totali» column (`RegistryRow.in_totals`, `REG_TOTALS_W`) =
    `!hide_in_totals` → `Action::SetDevHiddenInTotals`, independent of
    «Nascosto» (test `registry_dev_tab_has_the_in_totals_column`). One row each = name
    `TextEdit` → `Action::Rename{Worker,Dev,Category}` (`Workers/Devs/
    Categories::rename` → `Result<bool, String>`, rules in
    `app::check_new_name`: non-empty, no `|`, case-insensitive unique per type;
    `Err` ⇒ `toast_warn`; renaming a worker also renames it in the name-keyed
    `worker_filter`), usage (`App::workers_usage` one pass → (cells incl.
    effort 0, projects), `dev_usage`, `category_usage`), «Nascosto» and 🗑
    (enabled only when unused). **Hidden = archived**: data stay, only the
    *choices* skip it — worker: `SetWorkerArchived` = footer + Elenchi off
    together (`Workers::is_archived`, no new field); dev: `Dev.hidden`
    (`#[serde(default, skip_serializing_if = "is_false")]`, `Devs::is_hidden/
    set_hidden/list_visible`) skipped in `dev_manage_window` (unless already in
    the project), Filtri ▸ Dev, `devs_combo` (pies and Domanda e capacità) **only
    when unused** (`dev_usage == 0`; a used hidden dev still has data in those
    views, so it stays listed as «Name (nascosto)» and can be unticked — it was
    the «can't untick DMS» bug), and the matrix «Ore per dev» rows when it has
    no hours; category: `Categories.hidden: BTreeSet`
    (skip if empty) skipped in the project category popup (unless current),
    Filtri ▸ Categorie, `categories_combo`, the footer selector (unless
    selected). In the combos hidden items stay in the «all» set and the last
    tick is counted among the visible ones (`can_untick(set, visible, item)`).
    **Delete only if unused**: `App::delete_worker` (no cells; also drops its
    `sovra` keys) / `delete_dev` (in no project) / `delete_category` (no
    project), then `forget_worker/dev/category` clean the session state
    (filters, matrix/pies/saturation selections, footer selection). Tests
    `rename_checks_empty_pipe_and_duplicates`, `delete_only_what_is_not_used`,
    `hidden_devs_categories_and_workers_round_trip`,
    `registry_window_shows_usage_and_deletes_only_unused`,
    `registry_actions_rename_hide_delete_and_clean_the_session`,
    `hidden_dev_is_not_offered_to_projects_that_lack_it`.
  - **Clona progetto…** → `UiState.clone_project: Option<CloneProject>` →
    `clone_project_window` (`dialogs.rs`: all projects incl. closed, listed and
    searched by tripletta only — `project_label`, name as fallback —, no fields)
    → `Action::CloneProject { src }` → free fn `clone_project(app, src)` (`mod.rs`;
    same name, tripletta = `clone_tripletta(orig)` = «ABC Copia», or «Copia»):
    `Projects::clone_project` deep-clones the `Project` (everything), forces
    `Active` + enabled and re-indexes the order to put it **right after** the
    source; then each placement of a milestone **owned by the source** is swapped
    for a new owned milestone of the copy (same name/color/kind/categories/week),
    globals stay shared — so `App::validate` stays clean. The handler jumps to the
    copy and toasts. Test
    `clone_project_copies_everything_and_duplicates_own_milestones`.
- **Filtri**: le prime sette voci (Progetti… `Cmd/Ctrl+P`, Workers (dalla settimana
  scorsa)… `Cmd/Ctrl+F`, Workers (tutte le settimane)… `Cmd/Ctrl+Shift+F`,
  Workers (settimana corrente)… `Cmd/Ctrl+G`, Dev… `Cmd/Ctrl+D`, Categorie…
  `Cmd/Ctrl+K`, Anni… `Cmd/Ctrl+Y`) aprono **un'unica dialog** `filters_window`
  (`src/ui/filters.rs`, `UiState.show_filters`) a **cinque colonne** — Workers |
  Progetti | Dev | Categorie | Anni — ognuna con campo di ricerca, Select All ed
  elenco con checkbox. La scorciatoia/voce di menù decide solo quale colonna riceve il
  focus (`UiState.filters_focus: Option<FilterPane>` + `filters_focus_dirty` one-shot;
  helper `open_filters`/`focus_pane`/`toggle_filters`). Ripremuta a dialog aperta, la
  stessa scorciatoia fa il **toggle di Select All** della sua colonna
  (`*_filter_toggle_all`), applicato agli elementi **attualmente elencati** (rispetta la
  ricerca); `Shift+…` deseleziona tutto senza aprire (**tranne `Shift+F`**, che è
  la modalità «tutte le settimane»). **`Cmd/Ctrl+J`** →
  `reset_all_filters(app, state, actions)`: rimette `worker_filter`/`dev_filter`/
  `category_filter`/`year_filter` a `None` (il criterio anno resta), rimette `worker_filter_mode` a `Recent`, svuota le ricerche e riabilita tutti
  i progetti, **di qualunque stato** (`Action::SetProjectEnabled`, che non marca il file come
  modificato). È **idempotente**: ripremuto non deseleziona nulla. Dettagli per colonna:
  - **Workers** — elenca solo i worker con `Worker.show_in_find` true (default true; la
    visibilità nel footer non conta); accanto a ogni nome il conteggio progetti
    `N/Aperti - M/Chiuso` via `worker_project_counts(app, mode)` = progetti
    distinti in cui il worker è **assegnato** (anche a effort 0 — conta l'assegnazione,
    non le ore), split per `is_closed`, ignora vista/filtri.
    **Modalità** `UiState.worker_filter_mode: WorkerFilterMode` (`mod.rs`, non
    persistita, tre `radio_value` in cima alla colonna con `label()`/`hint()`):
    `Recent` (**default**, Ctrl+F, user's request) = un **dev** compare solo se un
    worker selezionato è assegnato (anche a effort 0) da `recent_filter_start()` =
    settimana corrente − 1 in poi (`dev_worker_since`, filtro sui dev in
    `project_layout`; progetto senza dev rimasti ⇒ nascosto; dentro il dev le righe
    restano su tutte le settimane); `AllTime` (Ctrl+Shift+F, il vecchio Ctrl+F) =
    qualunque settimana; `CurrentWeek` (Ctrl+G) = gate sul **progetto** con
    `project_worker_in_current_week`. Le tre scorciatoie passano da
    `worker_filter_shortcut(state, mode)`: dialog chiusa ⇒ la apre in quella
    modalità; aperta in un'altra ⇒ commuta soltanto; nella stessa ⇒ toggle di
    Select All. `Shift+G` deseleziona ancora. Il menù ha una voce per modalità.
    `project_layout` (unica sorgente di grid+left_column) prende il `mode`. Tests
    `worker_filter_modes_pick_projects_and_devs_by_time`,
    `ctrl_f_shift_f_and_g_pick_the_worker_filter_mode`.
  - **Progetti** — visibilità enable/disable + ricerca/salto per tripletta (click sulla
    tripletta o Invio → `jump_to_project`, chiude la dialog e azzera la ricerca).
    Elenca solo i progetti il cui stato è nella vista corrente
    (`state.project_view.shows(status)`); la spunta vale per ogni stato. Accanto alla
    tripletta, piccolo e `text_dim()`, lo stato (`ProjectStatus::label`). Test
    `filters_project_list_follows_the_view_and_hides_any_status`.
  - **Dev** — `UiState.dev_filter: Option<HashSet<DevId>>`: mostra solo i progetti in cui
    un dev selezionato ha **almeno un worker assegnato** (`SingleDev::has_any_worker()`,
    anche a effort 0; resta escluso il dev mai compilato) e, dentro il progetto,
    **solo quei dev**.
    Predicato unico `dev_shown(app, proj, dev, &dev_filter)` applicato in
    `project_layout`; si combina in **AND** col filtro worker e, come quello, comprime
    l'header progetto alla sola tripletta (`filter_active`). Non persistito.
  - **Categorie** — `UiState.category_filter: CategoryFilter` =
    `Option<HashSet<Option<CategoryId>>>` (la voce `None` del set è «Senza
    categoria», prima in elenco). Predicato `category_shown(app, proj, &f)`,
    raccolto in `ProjectFilter` (vedi Anni), quindi vale anche per gli elenchi di
    export. Agisce sul **progetto intero**: non
    entra in `filter_active` (header completo) e non nasconde progetti senza dev.
    Indipendente dal selettore categoria del footer (`selected_category`, totali-anno).
    Non persistito.
  - **Anni** — `UiState.year_filter: YearFilter` = `Option<HashSet<i32>>` (anni da
    `available_years`: date di inizio/fine dei progetti) + `UiState.year_criterion:
    YearCriterion { Starts (default), Ends, Within }` scelto con radio nella colonna.
    `year_shown(app, proj, &f, crit)`: passa se il criterio vale per **almeno un**
    anno del set; `Within` = inizio e fine nello **stesso** anno; manca la data
    richiesta ⇒ nascosto. Tutti gli anni spuntati ⇒ `None` (filtro spento, qualunque
    criterio). Categoria + anno formano **`ProjectFilter { category, years,
    criterion }`** (`ProjectFilter::from_state(state)`, `.shows(app, proj)`), l'unica
    regola a livello progetto passata a `project_layout` **e** a
    `body_projects(app, view, &pf)`: agisce sul progetto intero (header completo,
    fuori da `filter_active`). Non persistiti.

  Restano finestre a sé: Milestone… (manager),
  Worker (visibilità e ghost)… (`worker_visibility_window`, titolo «Worker»,
  `UiState.show_worker_visibility` + `worker_visibility_search`; ha assorbito la
  vecchia «Ghost worker…»: **tutti** i worker, indipendente da
  hide_in_footer/show_in_find/filtro — unico punto sempre raggiungibile per il
  ghost —, ricerca, tre colonne di spunte; Select All in intestazione sui worker
  elencati solo per Footer ed Elenchi; **Ghost** → `Action::SetWorkerGhost`; **Footer** →
  `Action::SetWorkerHiddenInFooter` → `Workers::set_hidden_in_footer` (scrive
  `hide_in_footer: None` quando visibile) ed **Elenchi** →
  `Action::SetWorkerShownInFind` → `Workers::set_shown_in_find`; entrambi
  ritornano `bool` e marcano il file solo se cambiano),
  Dev nei totali… (`dev_totals_window`, `UiState.show_dev_totals`: **tutti** i dev con
  spunta + Select All → `Action::SetDevHiddenInTotals` → `Devs::set_hidden_in_totals`;
  `Dev.hide_in_totals`, `#[serde(default, skip_serializing_if = "is_false")]`,
  persistito: il dev sparisce **solo** dal riquadro in basso a sinistra del footer —
  riga e somma «Totale», via `Devs::list_in_totals` usato sia per l'altezza in
  `footer` sia in `draw_left_footer` — e resta ovunque altrove; anche tasto destro
  sul nome dev nel footer ▸ «Nascondi dai totali»; unico punto per rimetterlo è la
  finestra),
  Stato progetti… (`closed_filter_window`, voce rinominata da «Closed…»): una combo
  per progetto **Attivo / On-Hold / Closed** → `Action::SetProjectStatus` →
  `Projects::set_status`. **On-hold** = `ProjectStatus::OnHold` in
  `project.rs`: salvato come `closed: Some(true)` **più** `on_hold: true`
  (`#[serde(default, skip_serializing_if = "is_false")]`), quindi `is_closed()` è
  vero e si comporta in tutto da chiuso (le versioni vecchie lo leggono chiuso);
  `set_closed` azzera sempre `on_hold`, `status()`/`set_status()` lo gestiscono.
  Cambia solo l'etichetta nella matrice («on-hold» invece di «chiuso»/«closed»).
  **Gotcha**: la finestra si chiude col click fuori, ma il menu di una combo è un
  livello a sé e la scelta di una voce chiude il menu **nello stesso frame**: il
  controllo usa `Popup::is_any_open` **o** il flag del frame precedente
  `closed_filter_popup_was_open` (test
  `status_combo_sets_on_hold_and_keeps_the_window_open`, che con il solo controllo
  sul frame corrente fallisce).
  - **Esporta CSV…** (MIGLIORAMENTI #12; `src/effort_csv.rs`, dialog
    `csv_export_window` in `export.rs`, `UiState.csv_export: Option<CsvExportState
    { entries, choices }>` preselected with `body_projects`, `UiState.csv_choices:
    Option<CsvChoices { limit, range, zero }>` remembered for the session —
    `CsvChoices::initial()` = no limit, current year, no zeros) →
    `Action::ExportEffortCsv { projects, opts: CsvOptions { range, zero } }` →
    `effort_csv::build_effort_csv` → `save_export_dialog("CSV")`, toast_warn with
    0 rows. **Long format** for pivots: one row per cell (project × dev × worker ×
    week, `WORKER_ID_ZERO` skipped), columns `HEADER` (English like the other
    exports): Tripletta, Project, Category, Priority, Status, Dev, Worker, Week
    (Monday, ISO), Year, Month, Hours, Note; order = given projects, project's
    dev order, week, worker name. Excel-friendly: `;` separator, UTF-8 BOM, CRLF,
    quoting of `;`/`"`/newlines. `range` uses `week_overlaps`. Tests in
    `effort_csv.rs` and `csv_export_window_sends_projects_and_options`.
  - **Report** (`report_window` in `export.rs`, stato `ReportState { entries }`
    preselezionato con `body_projects`, → `Action::GenerateReport { projects }` →
    `pdf_export::build_report_pdf`): PDF di riepilogo, **una pagina (o più) per
    progetto** via `report_pages` — tripletta, categoria, info, inizio/fine
    (`mm/dd/yyyy`), avanzamento presunto/effettivo, poi la tabella di **tutti** i dev
    (`list_devs`) da `report_devs` → `ReportDev { planned, used, allocated, missing }`:
    usato = `effort_up_to(oggi)`, allocato = tutte le ore in griglia, mancante =
    stimato − usato (negativo = sforamento, in **rosso**); le % sono sullo stimato
    del dev (`ReportDev::pct`, `None` ⇒ «—» con stimato 0). La tabella continua su
    pagine successive (intestazione ripetuta) se i dev non entrano.
    **Fine anno**: se `report_year_end(app, proj, today)` è `Some((anno, 31/12))`
    (inizio ≤ anno di oggi < anno di fine, entrambe le date presenti) la tabella ha
    **due gruppi in più** e la colonna nome si stringe (`REPORT_NAME_W_YEAR`):
    `ReportDev.year_split = (fino_31_12, dal_1_1)` con `fino_31_12 =
    effort_up_to(31/12) − usato` (settimane keyed per lunedì: quella che parte
    entro il 31/12 conta nell'anno) e `dal_1_1 = mancante − fino_31_12` (negativo
    ⇒ rosso). Titoli dei gruppi rimpiccioliti se non entrano.
- **Vista**: Vista compatta, Bianco/Nero, **Progetti** (Solo attivi `Cmd/Ctrl+1` / Solo on-hold `Cmd/Ctrl+2` / Attivi + on-hold `Cmd/Ctrl+3` / Tutti `Cmd/Ctrl+4` — `UiState.project_view: ProjectViewMode`, non persistito), **Tema** (Auto/Chiaro/Scuro), **Zoom settimane** (Normale/2/4), Saturazione worker… (dashboard read-only: `saturation_window`; mostra i worker con `show_in_find` true **o** non nascosti nel footer, ignorando il filtro Ctrl+F).
  Finestra ridimensionabile in entrambe le direzioni (gli scroll riempiono
  `available_height`). Colonne = `SatCol { year, label, full, weeks }`
  (`saturation_columns`: label `mm-dd` / `mm` senza anno, `full` col year per il
  tooltip). L'intestazione (riga anno da `year_spans` + riga date) è disegnata da
  `draw_saturation_header` in uno `ScrollArea::horizontal` a parte, **fuori** dallo
  scroll verticale, che segue `UiState.sat_scroll_x` del corpo; la colonna fissa
  segue `sat_scroll_y`. Allineamento a passo fisso `SAT_CW + SAT_GAP` (griglia con
  `min_col_width(SAT_CW)`), `SAT_HEAD_PAD` compensa la barra verticale del corpo.
  Test `header_stays_visible_and_aligned_when_scrolled_down`.
  The menu item re-ticks `saturation_future_only` on every opening.
  Hover: the heat cell under the pointer writes `(worker, col index)` into a local
  `hover_next`, published to `UiState.sat_hover` at the end (repaint on change);
  header and fixed column, drawn first, read `sat_hover` and paint date / name with
  `hi_bg()`/`hi_text()`/`HI_BOLD_DX`. Test `hovering_a_cell_highlights_its_worker_and_week`.
  **Matrice progetti/worker…**: the menu item opens `matrix_window` **directly**,
  with `UiState.matrix_workers` reset to **all** `matrix_candidates` (worker
  `show_in_find`) on every opening (same for the pies with `pies_workers`); the
  window's «Worker…» button opens `matrix_select_window` (search + Select All, live,
  «OK» closes it) to untick some. `matrix_window` (`UiState.matrix_from`/`matrix_to: Option<i32>` in giorni, `None` =
  oggi; `DatePickerButton`). In mezzo alla barra la combo anni (`years_combo`,
  anni da `available_years`, stato `UiState.matrix_years: BTreeSet<i32>`, solo
  sessione) imposta Da/A con `years_range` (1/1 del più vecchio → 31/12 del più
  recente); un cambio manuale di Da/A (`range_end_picker` → `bool`) la svuota.
  Accanto, `categories_combo` → `UiState.matrix_categories:
  BTreeSet<Option<CategoryId>>` (vuoto = tutte, `None` = «Senza categoria»,
  solo sessione), applicato da `worker_matrix::build_filtered` (righe, riepilogo e
  totali; `build` = senza filtro) e stampato nel sottotitolo del PDF. Idem
  `statuses_combo` → `UiState.matrix_statuses: BTreeSet<ProjectStatus>` (vuoto o
  tutti e tre = nessun filtro, solo sessione), ultimo argomento di
  `build_filtered`: filtra righe/riepilogo/totali e riempie `MatrixData.statuses`
  (indici in `ProjectStatus::ALL`), l'elenco delle sotto-righe per stato da
  disegnare in GUI e PDF; nel PDF «Status: …» nel sottotitolo se non sono tutti
  (`MATRIX_STATUS_EN`). Test `status_filter_limits_rows_summary_and_sub_rows`,
  `matrix_pdf_follows_the_status_filter`.
  I dati vengono da `src/worker_matrix.rs`
  (`build(app, &workers, from, to) -> MatrixData`, condiviso con l'export):
  colonne = worker, righe = **tutti** i progetti (aperti e chiusi, ignora Vista e
  filtri) in cui un worker è **assegnato, anche a effort 0**, in una settimana che
  si **sovrappone** a `[from, to]` (`week_overlaps`: lunedì..domenica); cella =
  nomi dei dev **con ore e %** (`MatrixRow.hours`, parallel to `cells`, 0 = only
  assigned; text `name + cell_hours_label(h, worker_hours(&dev_hours[w]))` =
  `Frontend 120h 18%`, % of the worker's hours in the period, just ` 0h` for 0;
  the name is truncated, never hours/%; GUI `MX_COL_W` = 124 for it). PDF cells:
  `matrix_cell_font` keeps at least `MATRIX_MIN_NAME_CHARS` (4) of the name
  (`matrix_short_name`) by shrinking the font down to `MATRIX_MIN_CELL_FONT`
  (5.5 pt), **one size per cell** (min over its lines), then
  `matrix_cell_text` truncates the name at that size (test
  `matrix_cell_keeps_part_of_the_dev_name`). In the PDF
  the cells and the worker names are measured with the **real font metrics**
  (`font_text_w_mm` via the `ttf-parser` crate — already in egui's tree, now a
  direct dependency — plus `truncate_to_font_w`/`text_center_font`): the
  per-char estimate `text_w_mm` let «MCSW 226h» overflow and truncated «Test SYS
  50h» needlessly. The rest of the PDFs still use `text_w_mm`. Tests
  `cells_show_hours_and_truncate_the_dev_name_not_the_hours`,
  `matrix_pdf_cells_show_hours`, `font_width_follows_the_glyphs`; righe raggruppate per categoria (per id, «Senza categoria» in
  fondo) colorate con `category_color` (palette fissa per id, le categorie non
  hanno un colore nel file); i progetti chiusi (`MatrixRow.closed`) restano nel
  gruppo, riga con la tinta della categoria spenta verso il grigio
  (`closed_colors`) + strisce (`hatch_segments`), condivisi GUI/PDF, e
  «chiuso»/«closed»; `summary[cat][worker]` = progetti per categoria (righe subito
  sotto la matrice, senza intestazione propria),
  `totals[worker]` = progetti totali (riga «Totale progetti» / «Total projects»),
  seguiti da `status_totals[worker]: [attivi, on-hold, closed]` (ordine
  `ProjectStatus::ALL`); ogni categoria ha la stessa suddivisione in
  `summary_status[cat][worker]`. Sotto-righe «Attivi/On-Hold/Closed» (GUI,
  `STATUS_LABELS`, `MX_SUB_H`) / «Active/On-Hold/Closed» (PDF, `MATRIX_SUB_H`)
  dopo ogni categoria e dopo il totale. Nel PDF il riepilogo è un elenco di
  `SumRow` disegnate una per una con salto pagina (`new_page`, intestazione worker
  ripetuta) — test `matrix_summary_breaks_across_pages`.
  GUI: `draw_matrix` ridisegna la riga dei worker **in fondo**, a
  `clip_rect().top().max(rect.top())`, così resta fissa in cima scorrendo
  (test `worker_header_stays_visible_when_scrolled`). The **label column is
  sticky too** (horizontal scroll): labels, label-only fills, the label borders
  and the label hover slot are drawn at `lx = clip_rect().left().max(x0)` with
  `p`, while every worker-column item (cell texts, cell veil slot, worker
  separators, header names, inverted hovered name, sort click rects) uses `pc`
  = `p` clipped to the right of `lx + MX_LABEL_W`, so scrolled columns slide
  under it. **Gotcha**: `Painter::set` applies the clip of the painter that
  calls it, so each slot (`reserve` keeps a label slot and a cells slot,
  `HiText` picks by `col`) is filled with the painter that created it; a
  pointer over the label column never hits a worker (`hit.col = None` when
  `pos.x < lx + MX_LABEL_W`). Test
  `label_column_stays_visible_when_scrolled_horizontally`. Hover: `mx_hit(pos, …,
  rows)` → `MxHit { row, col }` (righe progetto + riepilogo raccolte in `rows`,
  le intestazioni di categoria escluse); velo `mx_veil()` (nero nel tema chiaro,
  bianco nel tema scuro) su tutta la colonna (non la riga intera); etichetta
  della riga e contenuto della cella puntata (dev, o valore nel riepilogo) **gialli
  in grassetto su fondo scuro** (`mx_hi_text()`/`mx_hi_bg()`; grassetto simulato
  con una seconda passata a `MX_BOLD_DX`, l'app ha un solo peso di font;
  uguali nei due temi: le righe
  progetto sono pastello anche col tema scuro). Tutto va **sotto/al posto dei
  testi** senza conoscere l'hover in anticipo: per ogni fascia (`Band { Group,
  Project, Summary }`) si riserva uno slot `p.add(Shape::Noop)` dopo lo sfondo,
  e ogni testo evidenziabile è a sua volta uno slot (`HiText`, via `put`);
  a fine disegno, calcolato `mx_hit`, si riempiono con `p.set` (test
  `hover_highlight_is_yellow_on_dark_in_dark_theme`).
  Nome del worker puntato a colori invertiti (fondo `text()`, nome `bg()`).
  **Worker header**: plain names on the neutral strip, **no dev colours** (they
  were removed — the dev split lives in the pies; tests
  `worker_header_has_no_dev_colors`, `matrix_pdf_worker_header_has_no_dev_colors`).
  `MatrixData.dev_hours[w]` = hours per dev (DevId order, >0 only) summed over
  the matrix's rows (category/status filters apply) in the weeks overlapping
  `[from, to]`, still used by the «Ore per dev» rows and the cell %.
  **Sort by a worker's hours**: clicking a worker name (`ui.interact` on the
  sticky header cells) makes `draw_matrix_sorted` return that worker;
  `matrix_window` toggles `UiState.matrix_sort: Option<WorkerId>` (session) and
  applies `worker_matrix::sort_by_worker(&mut m, w)` after `build_filtered` —
  stable sort by (category group, worker absent, hours desc), sets
  `MatrixData.sorted_by` (index), which draws «▼ » before the name
  (`mx_head_name`) and adds `Sorted by hours of …` to the PDF subtitle; the
  export handlers (PDF, CSV) get the same data from `matrix_view_data(app,
  state, from, to)` (filters + sort; the pies have `pies_view_data`), the
  single source shared with the windows. `draw_matrix` is a `#[cfg(test)]`
  wrapper (the test helper wants a closure returning `()`). Tests
  `sort_by_worker_orders_rows_within_each_category`,
  `clicking_a_worker_name_asks_to_sort_by_his_hours`.
  **Worker separators**: the vertical border between label column/workers and
  between workers is thick (`MX_SEP_W` 2.5 px, `mx_sep_color()` = `text()`; PDF
  `MATRIX_SEP_W` 0.6 mm black), the left edge stays thin; in the GUI the header's
  `vlines` are drawn **after** the inverted hovered name, which would cover half of
  it. **Hours by dev** (bottom of the summary, GUI «Ore per dev» / PDF «Hours by
  dev»): a header row with `worker_hours(&dev_hours[w])` then one row per dev in
  `MatrixData.devs` (= **all** `app.devs.list()`, even with no hours), label in the
  dev's colors, cell = `dev_share_label(h, pct)` (`30h · 75%`) from
  `dev_share(&dev_hours[w], dev)` (`None` ⇒ empty; pct rounded). In the PDF these
  are the `SumRow::DevHead`/`Dev(i)` rows, so they page-break like the rest. Tests
  `dev_share_is_hours_and_rounded_percent_of_the_worker_total`,
  `dev_rows_show_hours_and_percent_and_workers_are_split_by_thick_lines`,
  `matrix_pdf_has_dev_hour_rows_and_thick_worker_borders`. `worker_matrix::build`
  esiste solo nei test (`#[cfg(test)]`); il codice usa `build_filtered`.
  **Esporta PDF…** → `Action::ExportWorkerMatrix { from, to, years }` (anni della
  combo, stampati nel sottotitolo da `matrix_subtitle`) →
  `pdf_export::build_matrix_pdf` (A4 orizzontale, inglese; colonne in blocchi da
  `MATRIX_COL_MIN`, in ogni blocco solo le righe dei suoi worker, righe paginate con
  intestazione ripetuta, riepilogo in coda al blocco).
  **Torte dev/categorie per worker…** (`src/ui/pies.rs`, data/geometry in
  `src/worker_pies.rs`): same flow as the matrix, with its **own** session state
  (`pies_select_open`/`show_pies`/`pies_workers`/`pies_worker_search`/`pies_from`/
  `pies_to`/`pies_years`/`pies_categories`/`pies_devs`). The worker dialog is the shared
  **Priority filter**: `worker_pies::build_filtered(…, &devs, &pris, now)` is the
  real builder (`build` is a `#[cfg(test)]` wrapper with no priority filter);
  `pris` = `UiState.pies_priorities: BTreeSet<Option<PriorityId>>` from
  `priorities_combo` (`pies.rs`, same «all = every item ticked» rules, `None` =
  «Senza priorità», session only), AND with categories and devs, applied to the
  pies, tables, totals and free hours; exports pass it to `build_pies_pdf/svgs`
  and `pies_subtitle` prints `Priority: …` / `Priorities: …`. Test
  `priority_filter_limits_hours_and_free_hours`. **Status filter**: the matrix's
  `statuses_combo` (now `pub(crate)`, with an id salt: `"pies_statuses"`) →
  `UiState.pies_statuses: BTreeSet<ProjectStatus>` (empty = all, session only)
  → `build_filtered(…, &pris, &statuses, now)` (AND with the rest, on
  `Projects::status`); `build_pies_pdf/svgs` take `statuses` and
  `pies_subtitle` prints `Status: …` (via `MATRIX_STATUS_EN`, nothing when all
  three). The pies CSV handlers pass it too. Test `status_combo_filters_the_pies`.
  `worker_pick_window(…) -> WorkerPick { Open, Show, Closed }` (`matrix.rs`, also
  behind `matrix_select_window`); `years_combo` and `categories_combo` take an
  id salt, and
  `range_end_picker`/`years_range` are shared too. `worker_pies::build(app,
  &workers, from, to, &cats, &devs, now) -> Vec<WorkerPie>` (`devs` = dev filter from
  `devs_combo` in `pies.rs` → `UiState.pies_devs`, session only, empty = all;
  these combos show «all» as **every item ticked** — `categories_combo`,
  `statuses_combo`, `priorities_combo`, `devs_combo` and Effort per worker's
  `workers_combo` are thin wrappers over **one** generic `TickCombo { salt,
  title, all_word, width, height, hover }.show(ui, &[TickItem<T> { id, name,
  colors, hidden }], &mut set)` (`matrix.rs`; it also drops ids no longer
  listed and turns a full set into empty), built on `ticked_in_all` /
  `toggle_in_all` / `can_untick(set, visible, item)` (unticking from «all»
  keeps the others, re-ticking the last returns to empty, the last ticked
  visible one is disabled; test `toggling_from_all_keeps_the_others_ticked`);
  `categories_combo` takes its list from `filters::all_category_items`),
  AND with the categories, both pies (and the free hours); exports pass the devs and `pies_subtitle` prints
  `Dev(s): …`. `cats` empty = all, else only
  projects of those categories — totals and % follow): **hours** (effort 0 ignored) of all
  projects in weeks overlapping `[from, to]` (`week_overlaps`), per dev → per
  category (by id, «Senza» last) → per project (`ProjHours { project,
  category, hours }`, `Projects::list` order inside a category:
  `DevHours.projects` / `projects_in(cat)`, and `WorkerPie.projects` across
  devs) plus per category; `total` 0 ⇒ «Nessuna ora nel
  periodo.» and skipped by exports. Rings as `Seg { key, hours, from, to }`
  (fractions of the worker total): `dev_ring`, `dev_category_ring` (each dev's
  categories inside its slice), `dev_project_ring` (outer, third ring: each
  dev·category's projects inside it), `category_ring`. Project colour =
  `WorkerPie::project_color(p)` = `project_shade(category_color, k, n)` (the
  k-th of the worker's n projects in that category, darkened 8%→42%, so never
  equal to the category and the same under every dev). Tooltips
  (`seg_tip_projects`) of dev and dev·category slices, and of the category
  pie, list their projects (tripletta, hours, %); tables add indented project
  rows (`project_cell`/`swatch_cell`) under each category. Both tables have a
  **Priorità** column after the name column (`priority_cell`, capped at `PRI_W`
  80 px, text = `effort_csv::priority_name`, empty when none), filled only on
  project rows; then a **Stato** column (`status_cell`, `ProjectStatus::label`),
  also project rows only (the capacity table too: `capacity_rows` blanks = 4).
  In the PDF/SVG they are the first two value columns `Priority` / `Status`
  (`effort_csv::status_en`) of `PieTable` (empty strings on dev/category/total
  rows); text columns are `PIE_TEXT_W` (13 mm) wide instead of `PIE_NUM_W`
  (`pie_col_w(head)`, columns laid out from the right). Tests
  `tables_show_the_project_priority`, `pies_pdf_has_a_page_per_worker_with_hours`. GUI radii
  `PIE_R_IN` 78 / `PIE_R_CAT` 120 / `PIE_R` 162; PDF `PIE_R_IN_MM` 21.5 /
  `PIE_R_CAT_MM` 32.5 / `PIE_R_MM` 44. Geometry shared GUI/PDF with a
  `y_up` flag: angle 0 at 12 o'clock, clockwise (`arc_point`, `arc`, `sector`),
  `label_pos` = label centre only if the text fits (chord × ring thickness),
  `hit` for hover tooltips. GUI slices are **`egui::Mesh`** triangle strips
  (`paint_sector`) — a ring slice isn't convex, so no filled polygon; PDF uses
  `Shape::Poly`. Percentages via `pct_label` (`<1%` for hours that round to 0).
  **Grid gotcha**: the tables' numeric cells (`num`) are a fixed `NUM_W` rect
  with the text painted `RIGHT_CENTER` — a `right_to_left` layout inside an
  `egui::Grid` cell doesn't right-align, and in the **last** column (no width
  bound) it stretched to the window edge, pushing «% del dev» out of the table
  (test `table_values_stay_under_their_headers`).
  **Capacity pies** (second row, `draw_worker_pies` → `pie_pair`; skipped with
  a notice when `capacity == 0`): `cap_dev_category_pie` = the first pie's three
  rings in fractions of `WorkerPie::cap_base()` (= `capacity.max(total)`) via
  `dev_ring_on/dev_category_ring_on/dev_project_ring_on(base)`, labels on the
  capacity (`paint_ring`'s `total` arg is only the label denominator), plus the
  grey `free_seg()` across all rings; `work_pie` (**only when total > capacity**,
  GUI and PDF/SVG — below 100% the Free slice says it all; `pie_panel_pages`
  takes `right: Option<&PieTable>`) = `work_ring()` → `WorkKey {
  Work, Free, Over }` (`WorkKey::rgb`, shared GUI/PDF), one full red `Over` slice
  labelled with the real % when total > capacity. Tables:
  `dev_category_table(…, on_cap: true)` («% capacità», then `capacity_rows`:
  Libero or red «Oltre la capacità», and Capacità) and `work_table`. PDF:
  `pies_capacity_pages` (title `PIES_CAP_TITLE`, after each worker's pies pages;
  `PieRow.red`, `pie_capacity_rows`); the header and the two-panel pagination
  are shared helpers `pies_header` / `pie_panel_pages`. SVG: a second item per
  worker named `<name>_capacity`. Tests `capacity_rings_split_work_free_and_overflow`,
  `capacity_pies_show_free_hours_or_the_overflow`,
  `pies_capacity_page_shows_free_or_over_capacity`.
  Export: `Action::ExportWorkerPies { from, to, years, svg }` →
  **Done / planned**: every value is a `worker_pies::Hours { total, done }`
  (`planned()` = rest; `WorkerPie` keeps `total`/`done` fields); `build` takes
  `now` = current Monday (`current_monday_days()`): weeks starting `< now` are
  done, the **current week is planned** (unlike the grid's presumed progress) so
  that the free hours start from the same week as the footer's green number
  (`worker_remaining_hours`). Pies use `total` only; the tables get
  Fatte/Pianificate/Totale (PDF Done/Planned/Total, `pie_hour_cells`/
  `pie_hour_heads`, GUI `hour_cells`/`hour_heads`) only when
  `split_shown(to, now)` (`to >= now`: the period reaches the current week).
  **Capacity**: `WorkerPie.capacity` = `worker_pies::capacity(app, w,
  &period_weeks(from, to))` = Σ `get_effective_max_hours` over the Mondays of
  the weeks overlapping the period — the **Saturazione** rule (ferie/malattia
  only via the week limit, ghost ignored). Shown after the worker summary as
  «· disponibili Nh, occupazione P%» (red + strong when > 100%) and in the PDF
  subtitle as `Capacity: Nh (P% used)`. Test
  `capacity_sums_the_effective_max_of_the_period_weeks`.
  **Free hours** (only with `split`): `WorkerPie.future_capacity` = capacity of
  the period weeks **from** `now` on (the planned ones; = the footer's green
  number when the period ends on 31/12 of the current year), `free_hours()` =
  `future_capacity − planned()` (`i64`, negative = over capacity): the planned
  hours **follow the Dev/Categorie filters and the period** (the old
  `planned_all`, which ignored the filters, was removed at the user's request).
  GUI: a line
  under the worker summary (`future_text`, red + strong when negative); PDF: the
  subtitle is three whole lines (filters / totals+capacity / free hours, red
  bold when over) — never pieces placed side by side, `text_w_mm` is only an
  estimate. Test `free_hours_are_future_capacity_minus_planned`.
  GUI layout = PDF layout: each block is title, pie, table **below**
  (`draw_worker_pies`, test `tables_are_drawn_below_the_pies`), built by
  `pie_block`: block width = max(`PIE_D`, table width), pie centred in it (the
  pie fns take that `width`), a narrower table padded to the centre. The table
  is drawn after the pie, so its width comes from the **previous frame** (egui
  temp data, the table fns return `Grid` width; `request_repaint` on change —
  test `pie_is_centered_over_its_table`); the two blocks
  sit side by side (`PIE_SPACING` 72 px apart), stacked when narrower than
  `side_by_side_min_w(split)`; the «Categoria» cells are `category_cell` —
  swatch + name in an exact-size rect capped at `CAT_W` (110 px, `fit_text`
  ellipsis, full name in the tooltip; test
  `category_column_is_capped_and_tables_are_spaced`); the PDF tables go through `pie_table` (columns
  `PIE_NUM_W` apart from the right edge). Test
  `planned_hours_split_shows_done_and_planned_columns`.
  `pdf_export::build_pies_pdf` (`pies_pages` → one A4 page per worker, two
  panels, each with a big pie centred under its title and the table
  (`PieTable`) **below**; `pie_table_layout`:
  no shrinking (the old `pie_table_scale` is gone): rows that don't fit **continue on extra pages** —
  title «… (cont.)», header repeated, «Total» only on the last chunk (test
  `pies_tables_continue_on_more_pages`); subtitle from `pies_subtitle` with
  years + categories) or
  `build_pies_svgs` (one SVG per worker, no footer, unpaged: `created = None`
  ⇒ one chunk at full size growing downward, `render_svg` crops) → `save_multi_export_dialog`
  with the worker name made safe by `file_safe` as suffix. Tests
  `pies_sum_hours_by_dev_and_category`, `pie_geometry_labels_and_hit`,
  `worker_pies_draw_slices_labels_and_tables`,
  `pies_pdf_has_a_page_per_worker_with_hours`.
  **Domanda e capacità…** (MIGLIORAMENTI #60 phases 1–2, was «Domanda per dev»;
  `src/ui/demand.rs`, data in
  `src/demand.rs`): read-only OS window (`os_window`), `UiState.show_demand` /
  `demand_range: Option<(i32, i32)>` (`None` = worker_effort's `default_range()`,
  now `pub(crate)`) / `demand_years` / `demand_categories` / `demand_statuses`
  (reset to Active + OnHold on every opening from the menu) /
  `demand_priorities`, same combos and pickers as Effort per worker / matrix.
  `demand::build(app, from, to, now, cats, statuses, pris) -> DemandData {
  cols: Vec<DemandCol { Month{year, month}, NoEnd, Late }>, rows:
  Vec<DemandRow { dev, cells }>, total }`: **assigned** = grid hours
  (`effort_tot`) in the month of the week's Monday (Monday in `[from, to]`);
  **unassigned** = per project × dev `planned − effort_up_to(MAX)` (if > 0)
  spread evenly (`f64`) over `spread_weeks(start, end, now)` = from
  `max(now, project start)` to the project end (inclusive); no end ⇒ `NoEnd`,
  end before `now` ⇒ `Late` (both outside the period, dropped when unused);
  every status/category/priority via the filters (empty = all), not the body
  view. Rows only for devs with demand (`Devs::list` order). Cells
  (`DemandCell { assigned, unassigned, projects: Vec<ProjDemand> }`) painted at
  coordinates by `draw_demand_table` / `draw_cell` (total, «a + u» LayoutJob
  blue / orange, a bar scaled to the biggest dev cell, tooltip =
  `projects_by_weight`). Dev filter `devs_combo` → `UiState.demand_devs`
  (last arg of `build`, empty = all: only those rows, totals follow); caption
  at normal size + `demand_legend` (blue / orange swatches with hints).
  **Esporta PDF…** → `Action::ExportDemand { from, to }` →
  `pdf_export::build_demand_pdf(app, &data, from, to, years, cats, devs, pris,
  statuses)` (subtitle via `pies_subtitle`; `demand_pages`: columns in blocks of
  `dm_cols_per_page()` with «Total» in the last block, rows in chunks of
  `dm_rows_per_page()`, legend + «Total» row on every page; `dm_cell_shapes`
  mirrors `draw_cell`) → `save_pdf_dialog`. Tests in `demand.rs`,
  `demand_window_shows_assigned_and_unassigned_per_dev_and_month`,
  `demand_pdf_has_the_table_and_splits_rows_and_columns`. Phase 4 (scenarios)
  is still open in MIGLIORAMENTI #60.
  **CSV (phase 3)**: «Esporta CSV…» → `Action::ExportDemandCsv { from, to }` →
  two files via `save_multi_export_dialog` («domanda_capacita»):
  `view_csv::demand_csv` (`DEMAND_HEADER`, row = dev × period × project of the
  cell) and `demand_capacity_csv` (`DEMAND_CAPACITY_HEADER`, row = dev × period;
  Capacity / Gap empty for No end / Overdue and undeclared devs) — capacity in
  a separate file because it isn't per project (a pivot would sum it again).
  `Period` = `yyyy-mm` / `No end` / `Overdue` (`demand_period`); fractional
  hours via `hours_dec` (1 decimal, **decimal comma**, integers bare). Tests
  `demand_csv_has_project_rows_and_capacity_rows`,
  `hours_use_a_decimal_comma`.
  **Capacity (phase 2)**: `Worker.dev_shares: Vec<(DevId, u32)>` (`#[serde(default,
  skip_serializing_if = "Vec::is_empty")]`, old files load) via
  `Workers::dev_shares/dev_share/set_dev_shares` (drops 0 and duplicates, sorted,
  ≤ 100, returns `bool`) / `remove_dev_shares` (called by `App::delete_dev`);
  `App::validate` reports unknown devs and sums > 100. `DemandCell` gained
  `capacity` + `cap_workers` (`gap()` = capacity − demand, `no_demand()`,
  `is_empty()` = no demand and no capacity); `DemandRow.declared` = some
  `capacity_workers` (not archived, not ghost) has a share on the dev;
  `DemandData::grand()` / `any_declared()`. `build` adds, per
  `period_mondays(from, to)` (Monday in the period) and worker,
  `get_effective_max_hours × pct / 100` to the month (Saturazione rule); not
  filtered by the project filters. `propose_shares(app, w, now)` = hours per dev
  in the 26 weeks before `now`, integer % summing to 100 (largest remainder).
  Row backgrounds are the table's own `dm_row_bg(odd)` (dark #1E1E1E / #2A2A2A,
  light white / #E9E9E9) — **not** `row_even()/row_alt()`, whose dark #808080
  hid the grey text and the colours; `dm_assigned_color` / `dm_unassigned_color`
  are theme-aware (lighter on dark, darker on light). Test
  `row_backgrounds_keep_every_text_readable` (WCAG contrast, both themes).
  GUI: cell rows `DM_ROW_H` 52 / `DM_CELL_W` 100, `CellStyle { max, strong,
  show_cap, bg }` (`show_cap` = declared row and a month / Totale column), third
  line `cap_job` («cap 80h · +37h», gap green / red), black capacity tick on the
  bar, reddish background when short, tooltip with demand / capacity / verdict
  and `cap_workers_by_weight`; «capacità non dichiarata» under the dev name;
  legend + «Quote dei worker…» (opens the registry's Workers tab). Under the
  legend a `CollapsingHeader` «Come si legge una cella» (default open, GUI only,
  **not** in the PDF — user's request) with `demand_cell_key`: a sample cell
  (120 + 40 vs cap 140, short) drawn by `draw_cell` (`CellStyle.tooltip: false`)
  and `DM_KEY_NOTES` linked by lines at each element's height, plus
  `DM_KEY_BG_NOTE` below; it replaced the grey «Ogni cella: …» line. Registry:
  Workers tab column «Dev (capacità)» (`REG_SHARES_W` 360, `RegistryRow.shares`,
  `shares_summary`; the button truncates, its tooltip lists every share one per
  line) → `UiState.worker_devs_edit: Option<WorkerDevsEdit { worker,
  shares, note }>` → `worker_devs_window` («Dev di …»: DragValue % for **every**
  dev, hidden ones marked «nascosto», in a `ScrollArea` capped at
  `WORKER_DEVS_LIST_H`,
  total ≤ 100 or OK disabled, «Proponi dagli ultimi 6 mesi», «Azzera») →
  `Action::SetWorkerDevShares`. PDF: `dm_cell_shapes(…, show_cap)` third line
  shrunk to fit, tick, `DM_SHORT_BG`; rows shrink to fit one page:
  `dm_row_h(n)` = available ÷ (n + 1) clamped to [`DM_ROW_MIN_H` 9, `DM_ROW_H` 13]
  and every offset / font of `dm_cell_shapes(…, rh, …)` scales by `rh / DM_ROW_H`
  (14 devs + Total fit; `DM_LABEL_W` 30, `DM_CELL_MIN_W` 14.5 so a year + No end +
  Overdue + Total is one column block — before, 9 rows per page and «Total»
  alone on pages 3–4); two-line legend; title «Demand and
  capacity by dev». Tests `capacity_comes_from_the_worker_shares`,
  `proposed_shares_follow_the_last_six_months`,
  `dev_shares_are_normalized_saved_only_when_set_and_dropped_with_the_dev`,
  `worker_dev_shares_are_edited_from_the_registry`, plus the window and PDF
  tests. Older program versions drop `dev_shares` on save.
  **Effort per worker…** (`src/ui/worker_effort.rs`, data in `src/worker_effort.rs`;
  `UiState.show_worker_effort` + `worker_effort_range: Option<(i32, i32)>`, `None` =
  `default_range()` = current Monday → today + 12 months, button «Da oggi a un anno»,
  session only; between Da and A the shared `years_combo` →
  `UiState.worker_effort_years` sets the range with `years_range`, a manual
  Da/A change or «Da oggi a un anno» clears it — test
  `years_combo_sets_the_period_and_manual_change_clears_it`; **worker filter**
  `workers_combo` → `UiState.worker_effort_workers: BTreeSet<WorkerId>` (empty =
  all, «all ticked» rules, `forget_worker` cleans it), applied by
  `worker_effort_data(app, state, weeks)` = window + PDF/CSV export handlers
  (`WeWorker.id` added) — test `worker_filter_limits_the_tables_and_the_exports`): read-only, one table per worker
  (`show_in_find`, stacked in one `ScrollArea::both` with `drag_scroll()`; workers
  separated like the pies: `worker_heading` band for the name row and
  `worker_divider` between workers, both in `mod.rs` — tests
  `workers_are_separated_by_a_thick_line_and_a_heading_band`,
  `pies_of_two_workers_are_separated_by_a_thick_line`, helper
  `worker_divider_rects`/`same_rgb` in `test_util.rs`), **painted
  at coordinates** by `draw_worker_table` (an `egui::Grid` can't span columns). Header
  = three rows: year and month **grouped** over their weeks (`worker_effort::spans`
  with `year_of` / `month_of`; a week belongs to its Monday's month; GUI months
  `MONTHS_IT`), then `day_label` (Monday's day, current week bold via `HI_BOLD_DX`) —
  so a column is only `WE_CELL_W` = 24 px (PDF 4.9 mm, font 6 pt; label column `WE_LABEL_W` 21 mm so that 53 weeks — the default one-year period — fit on a page, test `a_year_of_weeks_fits_on_one_worker_effort_page`). Rows = project × dev
  (`WeWorker::row_label` = «tripletta – Dev», or just «tripletta» when
  `single_dev()`: every row of that worker has the same dev; GUI and PDF — that
  dev, `WeWorker::only_dev()`, then goes beside the worker name: GUI «Name — Dev»,
  PDF title «Effort by worker — Name (Dev)»). Labels never truncate: they
  **wrap** and the row grows — GUI lays them out with `painter().layout(…, WE_LABEL_W -
  8)` before allocating (row h = max(`WE_ROW_H`, galley + 4)); PDF uses
  `wrap_to_font_w` (words, then chars for an over-long word), `we_row_h(lines)` (+
  `WE_LINE_H` per extra line, hours vertically centred) and paginates rows by height
  with `we_row_chunks` where the worker is **assigned, effort 0
  included**; cells = hours (empty = not assigned). `WeWorker.status` (per week,
  `Workers::get_week_status`) paints the **whole week column** of that worker blue for
  Ferie / red for Malattia (`we_status_fill`, footer colors; PDF `WE_VACATION` /
  `WE_SICK`), hours stay written in white. Last row **Totale** (PDF «Total», on every page:
  `we_row_chunks` reserves one `WE_ROW_H`): `WeWorker::week_total(i)` = Σ of the
  table's rows (shown projects only); `WeWorker.max` = `get_effective_max_hours` per
  week (week limit or worker max, ghost ignored) → `week_mark(i)`: `Over` (total >
  max, total cell red `we_over_fill`/`WE_OVER` + white, wins even over Ferie/Malattia)
  or `Empty` (total 0, effort-0 assignments included, **not** in a Ferie/Malattia
  week: whole column + total yellow `we_empty_fill`/`WE_EMPTY`, black text) or
  `Under` (`total * 5 < max * 4`, i.e. < 80%, checked in Ferie/Malattia weeks too —
  there even total 0; never with max 0: total cell only orange
  `we_under_fill`/`WE_UNDER`, black text, wins over the status colour). Tests
  `week_totals_are_red_over_the_week_max_and_yellow_when_empty`,
  `week_totals_are_red_over_max_and_empty_weeks_are_yellow`,
  `worker_effort_pdf_has_week_totals_red_over_max_and_yellow_when_empty`.
  **Chart above each table** (GUI `draw_worker_chart`, `WE_CHART_H` 110 px, same
  columns: point at each column centre; PDF `we_chart_shapes(w, cols)` on every
  page for that page's week block, between `WE_CHART_TOP` and `WE_CHART_TOP -
  WE_CHART_H`, so `WE_TOP` = table top moved down), **normalized to the
  week's max**: blue = `chart_pct(i)` = `week_total(i)` ÷ `max[i]` × 100
  (`we_hours_color()` / `WE_HOURS`), red = the max = flat 100% (effective
  max, 40h default). `WeWorker::chart_gap(i)` (Ferie, Malattia or max 0) breaks **both**
  lines; `chart_runs(range)` = consecutive non-gap weeks (a single week = a
  dot), `chart_top(range)` = highest drawn % rounded up to 10, at least 100.
  Scale (0 / 50 / 100% + top when above) and legend in the label column; GUI
  hover tooltip = «32h su 40h (80%)» (or ferie/malattia/max 0). Tests
  `chart_breaks_on_vacation_sick_and_zero_max`,
  `chart_sits_above_the_table_and_breaks_on_vacation`,
  `worker_effort_chart_breaks_and_sits_above_the_table`.
  GUI colour tests compare **unmultiplied RGB**:
  a new egui window fades in, so the first frames have a low alpha. Projects = `worker_effort_projects` = `body_projects(app,
  project_view, ProjectFilter::from_state)`, shared with the export. No totals.
  **Esporta PDF…** → `Action::ExportWorkerEffort { from, to }` →
  `pdf_export::build_worker_effort_pdf(&data, &weeks, from, to)`: A4 landscape,
  English (`MONTHS_EN`), one page per worker **with rows** (others skipped, `None` if
  nobody); `worker_effort_pages` splits into blocks of `we_weeks_per_page()` weeks ×
  `we_rows_per_page()` rows, repeating title «Effort by worker — Name (k/n)», header and
  label column. Tests in both modules and
  `worker_effort_pdf_has_a_page_per_worker_and_splits_when_too_big`.
- **Aiuto**: Manuale d'uso… (opens `help_window`).

### Dialogs / windows

**Project lists show at most 15 rows** (`MAX_VISIBLE_PROJECTS`), then scroll: every
project list's `ScrollArea` uses `project_list_max_height(ui, key)` = 15 × the row
pitch measured on the previous frame by `remember_project_rows(ui, key, top, rows)`
(the pitch depends on the row widget — checkbox, combo — and the font). Applied to
`project_checklist` (Esporta multi, Minuta, Report), Filtri ▸ Progetti, Stato
progetti and Confronta. `project_checklist` also leaves room for the controls
**below** it, measured by `checklist_dialog_end(ui)` (call it last in the dialog's
content, same `ui`), so on a small screen «Esporta PDF…» stays on screen (tests
`project_checklist_shows_at_most_15_projects`,
`multi_export_button_stays_on_a_small_screen`). New project lists should follow it.
The same mechanism, via `rows_max_height(ui, key, rows)`, caps the dev and milestone
lists of the single-project `pdf_export_window` at `MAX_VISIBLE_EXPORT_ROWS` (10)
each (still also capped at 30% of the screen; test
`pdf_export_window_lists_show_at_most_10_rows`).

Each modeless window is a `fn xxx_window(ctx, …)` guarded by a `UiState` field and
called from the windows block in `ui()`. **Saturazione, Matrice, Torte and Effort
per worker are real OS windows**: their body goes through `os_window(ctx, key,
title, size, |ui| …) -> bool` (`mod.rs`, `ctx.show_viewport_immediate` +
`CentralPanel`; returns false on the OS close button → `show_* = false`). With
`ViewportClass::EmbeddedWindow` (tests, backends without viewports) egui draws
an inner `Window` instead, so the UI tests keep working unchanged. Immediate =
same frame and same `&App`/`&mut UiState` as before (no `Arc`). The worker
pickers `matrix_select_window`/`pies_select_window` are called **inside** their
viewport body (otherwise they'd pop up in the main window). Main-window
shortcuts only fire while the main window has focus. Examples: `dev_manage_window`
(`state.dev_manage`), `pdf_export_window` (`state.pdf_export`), `help_window`
(`state.show_help`), `filters_window` (dialog unica dei filtri), `milestone_manager_window`,
`move_dialog_window`, `popup_window` (single `Popup` enum for tripletta/start/end/
category/worker-max/etc.).

### Notifiche in-app (toast) — `src/ui/toasts.rs`

L'**unico** canale per riportare all'utente esiti ed errori; ha sostituito sia gli
`eprintln!` (invisibili) sia il vecchio `UiState.external_notice` in toolbar.

- Tipi in `mod.rs`: `ToastLevel { Info, Success, Warning, Error }` (con `icon()`,
  `color()`, `ttl()`) e `Toast { level, text, born: Instant }`; stato
  `UiState.toasts: Vec<Toast>`, cap `MAX_TOASTS` (5, escono le più vecchie).
- API: `state.toast_ok / toast_info / toast_warn / toast_error` (e `toast(level, …)`).
  Un testo **già presente** non crea un duplicato: rinfresca `born` (un `git push`
  che fallisce a ogni autosave non impila copie).
- Solo `Error` è **sticky** (`ttl() == None`, si chiude con ✖); gli altri livelli
  scadono da soli. `toasts_layer(ctx, state)` (ultima chiamata del blocco finestre in
  `ui()`) fa scadere, disegna in `Align2::RIGHT_BOTTOM` su `Order::Foreground` e
  chiama `request_repaint_after` sulla scadenza più vicina.
- Sorgenti collegate: `App::save` ora ritorna `Result<(), String>` e
  `PjmApp::save_to_disk` ritorna `bool` (**solo un salvataggio riuscito** azzera
  `changed`/`sync_baseline`; in uscita un errore **annulla la chiusura**);
  `save_export_dialog` (usata da `save_pdf_dialog`/`save_svg_dialog`/`save_md_dialog`)
  notifica successo col nome file o errore; gli export senza risultato usano
  `toast_warn`. Gli errori del **thread git** passano da
  `git_autosync::report` → `static LAST_ERROR: Mutex<Option<String>>` →
  `git_autosync::take_error()`, prelevato una volta per frame da
  `PjmApp::poll_background_errors`.
- Restano **modali** (non toast) gli errori bloccanti di caricamento:
  `UiState.load_error` + `load_error_window` (Apri…, Confronta…, validazione schema).
- Colori in `ui_style.rs`: `error_red()`, `warn_amber()`, `info_blue()`, `toast_bg()`
  (+ `ok_green()` già esistente), tutti theme-aware e passati per `g(...)`.

### Key UI mechanics

- **Ghost worker** (`Worker.ghost`, `#[serde(default, skip_serializing_if)]`): a
  worker flagged as an anomaly — its effective max is treated as 0. Toggle via
  **Filtri ▸ Worker (visibilità e ghost)…** (all workers, «Ghost» column) or right-click the footer worker name
  (`Action::SetWorkerGhost`). Detection helpers on `SingleDev`:
  `has_worker_matching(pred)` / `weeks_with_worker(pred)` (effort>0 only). Effects
  when a ghost has effort in a dev: (1) the dev **name blinks** normal↔purple in
  `draw_left_devs` (time-based, requests repaint); (2) the grid cell and the
  footer week cell are **always purple** (highest priority, beats hidden/saturation).
  The GUI uses `GHOST_PURPLE` (in `ui_style.rs`, wrapped in `g(...)`) to distinguish
  ghosts from over-allocated workers (which stay red); **exports keep ghosts red**:
  (3) project PDF/SVG bars overlay **red** on `Row.ghost_weeks` + red dev-name
  label — gated by the export checkbox, see **Ghost in export** below;
  (4) the trend PDF draws the incoming presunta segment + dot **red and thicker** for
  a ghost week.
- **Date picker conversions** live only in `date_utils::picker` (`days_to_jiff`,
  `jiff_to_days`, `date_str_to_jiff`, `jiff_to_date_str`, `today_jiff`):
  `egui_extras::DatePickerButton` uses `jiff`, everything else uses `chrono`. The
  `yy-mm-dd`/`yyyy-mm-dd` parsing is `dates::parse_ymd` (exact day), shared with
  `parse_date_str` (Monday of the week).
- **«Oggi» has a single source**: `date_utils::dates::today()` (local date — never
  `Utc::now`, which shows the previous week on Monday after midnight in Italy),
  `today_days()` and `current_monday_days()`. `current_week_id()` wraps the latter,
  and `UiState.this_week` is refreshed at the top of every `ui()` frame, so grid,
  footer and saturation agree even if the app stays open across a Monday. Exports
  use the same functions. Only wall-clock timestamps (git commit, file name, toast
  time) still call `chrono::Local::now()` directly.
- **Vai a oggi** (`Cmd/Ctrl+T`): ricalcola `columns_vec` con lo zoom/compact correnti,
  trova la colonna che contiene `current_week_id()` e imposta `UiState.pending_scroll_x`
  con `centered_scroll_x(cols, idx, cw, ui.available_width() - LEFT_W)` — lo stesso
  helper usato per lo scroll iniziale in `PjmApp::new`.
- **Date/worker highlight** (`GridHighlight { week, worker }` in `mod.rs`): the
  header and the footer are drawn **before** the grid, so the grid writes
  `UiState.grid_hl_next` (reset at the top of `ui()`) and they read
  `grid_hl` (previous frame); at the end of `ui()` a change is published and
  `request_repaint()`ed. `grid()` sets `week` = first week of the `Col::Weeks`
  under the pointer (`rect_contains_pointer`, YearEnd ignored);
  `draw_cell_static` adds the hovered cell's `worker`; the footer does the
  same (`draw_right_footer`: column under the pointer → `week`, worker row →
  `worker`; `draw_left_footer`: hovered worker name → `worker` only); an open
  `Editing` overrides all of them (week of the cell, worker parsed from `buf`). Painted with the
  shared `hi_bg()`/`hi_text()`/`HI_BOLD_DX`/`paint_highlight` (the matrix's
  `mx_hi_*` now delegate to them): header date (compact: background only),
  footer date row, footer worker name and the worker × week cell. Tests
  `grid_hover_records_column_and_worker_to_highlight`,
  `header_and_footer_paint_the_highlighted_date_and_worker`,
  `footer_hover_records_column_and_worker_to_highlight`.
- **Footer worker name** (`draw_left_footer`): **left-click** toggles
  `UiState.footer_selected_worker` (session only) via `toggle_selected_worker`
  (same worker ⇒ off, another ⇒ switches); `draw_cell_static` paints that worker's
  `Worker|ore` rows with `hi_bg()` + `hi_text()` (bold = second pass at `HI_BOLD_DX`),
  and the footer name stays highlighted. **Right-click** menu: «Ore max…» (opens
  `Popup::WorkerMax`, formerly on left-click) and «Ghost». Tests
  `footer_click_toggles_and_switches_the_selected_worker`,
  `selected_worker_is_highlighted_in_the_dev_cells`.
- **Footer remaining hours** (green number right of each worker name in
  `draw_left_footer`): `worker_remaining_hours` = Σ `get_effective_max_hours`
  over `remaining_weeks` (current week → 31/12 if the selected year is the
  current one, else the whole year; grid weeks only), filtered by
  `remaining_counted_weeks` (with «Nulli», `effort_filter_mode == 1`, only weeks
  with `sovra` 0). Week limits lower it; **assigned hours are not subtracted**.
  Hover tooltip from `remaining_tooltip(..., assigned)` (test
  `remaining_hours_tooltip_explains_the_number`): with `assigned =
  Some(worker_assigned_hours(app, w, &year_weeks))` (Σ `sovra` = cells of all
  projects) it adds «Già assegnate: Ah, quindi libere: Fh» / «… oltre la
  capacità» — the same free hours as the pies' «Da qui a fine periodo» line
  when the pies have no Dev/Categorie filter
  (period to 31/12, no category filter; verified equal on real data). `None`
  with «Nulli» (counted weeks have no assigned hours by definition). Test
  `assigned_hours_sum_sovra_over_the_weeks`.
- **Footer date row** (`draw_right_footer`): left-click on a non-merged date opens
  the same `Popup::BulkWeekMax` as the header date (→ `Action::SetBulkWeekLimit`,
  all workers). Test `footer_date_click_opens_the_bulk_week_limit`.
  The popup (built by `bulk_week_popup(app, week, date)`, shared by header and
  footer) has the checkbox «Metti tutti i worker in ferie» (`Popup::BulkWeekMax {
  holiday, holiday_initial }`, initial = `App::all_on_holiday(week)`), drawn via
  `hours_popup_window_with(…, extra)`. Every confirm button sends
  `SetBulkWeekLimit { holiday: Option<bool> }` → `App::set_bulk_week`: `Some(true)`
  = limit (the typed hours, not forced to 0) then Ferie to everyone not in Malattia; `Some(false)` (unticked
  after starting ticked) = drop Ferie and restore the global max, then limit;
  `None` = limit only. Tests `bulk_week_holiday_keeps_the_typed_hours_and_spares_sick_workers`,
  `bulk_week_popup_has_the_holiday_checkbox_and_sends_the_choice`.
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
- **Cell editing**: left-click a grid cell to edit; typing triggers worker-name
  autocomplete (`find_completion`: **only workers with `show_in_find`** — the
  «Elenchi» tick —; a hidden worker typed in full is still accepted on commit;
  test `cell_completion_skips_workers_hidden_from_lists`); `Esc` cancels.
  **Reopening a filled cell clears the effort**: `Editing::open` turns
  «Alice|4» into `buf`/`typed`/`start_text` = «Alice|» (`orig_text` keeps
  «Alice|4»); `untouched()` = `buf == start_text`, and an untouched commit
  (Enter, nav keys, focus lost) pushes **no** `CommitCell`, so arrowing over
  cells never zeroes them; Esc discards as before; Copy/Cut use
  `copy_text()` (= `orig_text` while untouched). Test
  `reopening_a_cell_clears_the_effort_until_confirmed`.
  **Keyboard navigation** (only while a cell is open): arrows, `Tab`/`Shift+Tab`
  (→/←) and `Enter`/`Shift+Enter` (→/← too, like Tab — user's request; at
  the end of the dev's row `nav_target` is `None` ⇒ commit + close) commit
  and open the neighbour cell.
  `nav_target(app, &state.nav_order, from, NavDir)` (`grid.rs`, pure, unit-tested)
  skips non-editable weeks (`week_editable`) and, vertically, devs of projects
  where that week isn't editable; up/down cross devs and projects in grid order
  (`UiState.nav_order`, refreshed by `grid` while editing); `None` at the edge →
  commit only. The editor pushes `CommitCell` **then** `Action::OpenCellEditor`,
  whose handler builds `Editing::open(…)` from the already-updated data. Gotchas:
  egui moves focus on Tab/arrows, so the editor sets `set_focus_lock_filter`
  **and** also treats a nav key that arrives in the same frame the focus is lost
  as navigation (the filter only applies from the second focused frame); on its
  first frame the editor calls `scroll_into_view`, and `body` consumes
  `pending_scroll_x/y` with `take()` **before** drawing the grid so that a request
  made while drawing survives to the next frame. Cell value is `"Worker|effort"`.
  `Cmd/Ctrl+C/X/V` copy/cut/paste (carrying the cell note for internal paste).
- **Bulk fill** (`UiState.bulk_fill: Option<BulkFill>` + `bulk_fill_window` in
  `dialogs.rs`): right-click an **empty** grid cell → dialog with the `show_in_find`
  workers (search + Select All), «Ore a settimana» and «Per quante settimane». OK →
  `Action::BulkFillEffort` → `bulk_fill_effort(app, proj, dev, start, workers, effort,
  weeks)` (free fn in `mod.rs`, unit-tested): writes the effort to every selected
  worker for N consecutive weeks starting at the clicked week (**inclusive**, going
  forward), **overwriting** (after the «Sovrascrivere?» question, see Automatic effort) any existing value for that worker (`add_effort` keeps the
  note), and stops at `app.end_week` — the dialog shows the effective week count.
  **Weeks with no free hours are skipped** (user's rule: capacity counts,
  not the Ferie/Malattia label): the weeks come from `bulk_fill_weeks(app,
  proj, dev, worker, start, n, until)` (`mod.rs`) = the first `n` weeks from
  `start` where `week_free_hours(app, proj, dev, worker, week)` > 0 (=
  effective max − `sovra` + the worker's own cell on that dev, which gets
  rewritten); with ≥ 1 free hour the requested effort is written **in full**
  even above the free hours (user's choice «Scrivi comunque»); up to
  `fill_limit(app, proj)` = the **project end week** (inclusive) when set and
  inside the grid, else `end_week` (`(WeekId, is_project_end)`;
  `fill_limit_label` = «fine del progetto» / «fine della griglia» for the
  messages; both fills never go past it — test
  `fills_stop_at_the_project_end`; `bulk_fill_weeks` takes `proj`). «Fino a fine progetto» checkbox (`BulkFill.to_end`, enabled only
  when the project has an end date): `weeks` = calendar weeks from the start
  to `fill_limit` (the skipping can't push past the end anyway),
  weeks field + date picker disabled, no red «solo N settimane» line; test
  `bulk_fill_until_the_project_end`. «Fino a milestone» combo (`BulkFill.to_milestone`,
  exclusive with `to_end`): choices = `bulk_fill_milestones(app, proj,
  start)` (placed in the project from the start week to `fill_limit`, by
  week); `weeks` = calendar weeks to the milestone, and
  `BulkFillEffort.until: Option<WeekId>` → `bulk_fill_weeks(…, until)` stops
  there (inclusive) even when full weeks would push further; test
  `bulk_fill_until_a_milestone` — so each worker still gets `n` weeks and the end slides later,
  even past the «fino al» date (user's choice); the shifted week is
  overwritten like any other. The dialog computes the same plans per selected
  worker: summary end = farthest last week, a blue line per worker with
  skipped weeks («Alice: nessuna ora libera il … (saltate) → fino al …»,
  = the weeks up to the last one not in the plan) and a red one
  if the grid end cuts it; `BulkFillEffort.weeks` is the requested `n`. Tests
  `bulk_fill_skips_weeks_without_free_hours`,
  `bulk_fill_window_reports_skipped_full_weeks` (UI tests click «Inserisci»
  after one extra settle frame: a longer blue line resizes the window).
  `bulk_clear_window` and the auto fill don't use `bulk_fill_weeks`. The per-worker lines
  (here and in the auto fill's «Name: Nh in N settimane») sit in
  `fill_notes_scroll` (vertical `ScrollArea`, `drag_scroll()`, max
  `FILL_NOTES_MAX_H` 140 px) so Inserisci/Annulla never leave the screen;
  test `fill_windows_keep_the_buttons_on_screen_with_many_workers`. Only
  on non-merged columns (merged/zoom cells `continue` before the slot loop).
  «oppure fino al:» is a `DatePickerButton` **linked** to «Per quante settimane»
  (no extra state: the date shown is `bulk_fill_last_week(start, n)`, a picked
  date rewrites `weeks_text` with `weeks_until(start, day)` — inclusive, ≤ 0 ⇒
  «data di fine prima…» and Inserisci disabled). The same dialog
  (`BulkFill::new(proj, dev, week)`; its `opened` flag = first frame drawn,
  replaces the old `UiState.*_was_open` fields) also opens from the milestone strip's
  context menu ▸ **Aggiungi efforts…** (top level, next to «Sposta»; not in the
  outside-the-period menu), on the clicked week, even when cells are occupied.
  Tests `bulk_fill_end_date_counts_weeks_inclusively`,
  `bulk_fill_window_shows_the_end_date_of_the_weeks`,
  `add_efforts_menu_item_opens_the_bulk_fill_on_the_clicked_week`.
- **Automatic effort** (milestone strip menu ▸ «Aggiungi automatic effort…»,
  right below «Aggiungi efforts…», enabled only when the dev's
  `planned_effort` > 0): `UiState.auto_fill: Option<BulkFill>` (same struct,
  weeks unused) → `auto_fill_window` (`dialogs.rs`; workers + «Ore a
  settimana (massimo)»; the worker list is the shared `bulk_fill_listed` /
  `bulk_fill_workers`, also used by `bulk_fill_window`) →
  `Action::AutoFillEffort { proj, dev, start, workers, hours }` →
  `auto_fill_plan(app, proj, dev, start, workers, hours) -> AutoFillPlan {
  planned, allocated, cells: Vec<(WeekId, WorkerId, usize)>, left }`
  (`mod.rs`, pure): to place = planned − all hours of the dev in the grid;
  from `start`, each week each worker (list order) gets `min(hours, left)`
  (integers only; last week filled in order), never above the week's free
  capacity = `get_effective_max_hours(w, week)` − `App.sovra[(week, w)]`
  (all projects; full ⇒ week skipped; same rule as Saturazione). **`Ferie`
  weeks are not skipped** (user's rule: the week's effective max counts,
  not the label; a 0 limit makes the week full), like «Aggiungi efforts».
  Skipped per worker: weeks where they
  already have a cell on that dev unless overwriting (see below),
  until `fill_limit(app, proj)` (`left` = what didn't fit, toasted).
  **Overwrite question** (both fills, user's choices): «occupied» = that
  worker already has a cell (effort 0 included) on that dev that week
  (`cell_effort(app, proj, dev, week, worker) -> Option<usize>`). On
  «Inserisci», if any of the cells to write is occupied
  (`bulk_fill_occupied(app, proj, dev, &plans)` / `AutoFillPlan.overwritten`)
  the window sets `UiState.fill_overwrite: Option<FillOverwrite { occupied,
  overwrite: Action, keep: Action }>` instead of pushing; both fill windows
  stop drawing while it is set; `fill_overwrite_window` (`dialogs.rs`)
  lists them (max 12 lines) → «Sovrascrivi» / «Mantieni» push the action and
  close the fill window, «Annulla»/Esc only drop the question. Both actions
  carry `overwrite: bool`: `bulk_fill_effort(…, overwrite)` without it skips
  the occupied week (it still counts among the N — not like Ferie);
  `auto_fill_plan(…, backward, overwrite)` with it **frees** the old hours
  (`left += old`, and `sovra − old` for the capacity) so the total ends at
  the planned effort; the dialog's summary uses `overwrite = true`. Tests
  `fills_overwrite_or_keep_occupied_cells`,
  `fill_dialogs_ask_before_overwriting`.
  **Direction**: radio «In avanti / All'indietro» (`BulkFill.backward` →
  `AutoFillEffort.backward` → last arg of `auto_fill_plan`): backward walks
  from `start` down to `fill_start(app, proj, today)` → `(WeekId, FillFrom {
  Today, Project, Grid })` = the latest of the **current week** (never into
  the past, user's request), the project start (if inside the grid) and
  `start_week`; `auto_fill_plan` takes `today` as last arg (`current_week_id()`
  in the dialog and the handler), so the partial week is the earliest; `cells` are
  sorted by week at the end either way; messages via
  `auto_fill_limit_label(app, proj, backward, today)` («settimana corrente» /
  «inizio del progetto» / «inizio della griglia»). Test
  `auto_fill_can_go_backward_to_the_project_start`. **Adaptive**: checkbox
  «Adattivo» (`BulkFill.adaptive`, user's choices: free capacity, checkbox,
  every worker to the max in list order) disables the hours field and sends
  `hours = AUTO_FILL_ADAPTIVE` (`usize::MAX`, no cap): each worker takes all
  its free capacity of the week. Test
  `adaptive_auto_fill_fills_each_week_up_to_the_free_capacity`. All four choices
  were the user's. Tests
  `auto_fill_plan_spreads_what_is_left_of_the_planned_effort`,
  `auto_fill_menu_item_and_dialog_fill_up_to_the_planned_effort`.
- **Cancella effort… (range)** (milestone strip menu, below «Aggiungi
  automatic effort…», enabled when `bulk_clear_workers(app, proj, dev,
  WeekId(0))` — workers with a cell, effort 0 included, from that week on, no
  `WORKER_ID_ZERO` — is non-empty): `UiState.bulk_clear: Option<BulkFill>`
  (same struct) → `bulk_clear_window` (`dialogs.rs`; those workers, all
  ticked on opening; the range widgets are shared with `bulk_fill_window`
  via `fill_range(app, bf) -> FillRange` + `fill_range_ui(…, clearing, …)`;
  calendar weeks, no Ferie skipping) → «Cancella…» sets
  `UiState.confirm_bulk_clear: Option<BulkClear { proj, dev, cells }>` →
  `bulk_clear_confirm_window` (`confirm_window`, list max 12; «Annulla»/Esc
  back to the window) → `Action::BulkClearEffort { cells: Vec<(WeekId,
  WorkerId)> }` → `Projects::remove_worker_effort` → `SingleDev::remove_worker`
  (cell incl. note; empty week removed). Cells from `bulk_clear_cells(app,
  proj, dev, start, weeks, until, workers)` (≤ `fill_limit` and the
  milestone). User's choices: same window as Aggiungi, effort 0 and notes
  deleted too. **«Cancella tutto»** checkbox (`BulkFill.all`, user's choice
  = every week of the dev for the ticked workers): range widgets disabled,
  workers from `bulk_clear_workers(…, WeekId(0))` (ticking it adds them to
  the selection), cells from `bulk_clear_all_cells(app, proj, dev, workers)`
  (no week limit); the menu item is enabled whenever the dev has any cell.
  Test `bulk_clear_all_removes_every_week_of_the_dev`.
  Tests `bulk_clear_removes_the_chosen_cells_only`,
  `clear_effort_menu_item_asks_then_clears`.
- **Cancella gli effort** (dev-name context menu, below «Elimina riga»): «Cancella
  gli effort…» (that dev) and «Cancella gli effort di tutti i dev…» (whole project)
  set `UiState.confirm_clear_efforts: Option<ClearEfforts { proj, dev: Option<DevId> }>`
  → `clear_efforts_window` (`dialogs.rs`, «Sì, cancella» / «Annulla») →
  `Action::ClearEfforts` → `Projects::clear_efforts(proj, dev)` → `SingleDev::clear_efforts`:
  empties `weeks` (cells incl. effort 0 and cell notes); planned effort, dev note and
  declared history stay. Returns `bool`, so the handler marks changed only on a real
  change; the items are disabled when there are no cells (`SingleDev::has_cells`).
  Tests `clear_efforts_empties_one_dev_or_all_devs_keeping_planned`,
  `clear_efforts_window_asks_then_confirms`.
- **Dev remains** (left column, under the planned effort: planned − all
  grid hours): background `remains_bg(remains)` (`grid.rs`) = `REMAINS_OK_GREEN`
  only when exactly 0, `Color32::RED` for every other value; text always
  white. Test `dev_remains_is_green_only_at_zero`.
- **Notes** (yellow triangle indicator): right-click a non-empty cell → effort note;
  right-click a dev name → **Nota Dev…**; right-click a footer worker cell → **Note**.
- **Project progress %** — two figures, both planned-effort-weighted and both `None`
  (⇒ `—`) when there's no planned effort:
  - **actual/declared** (`Project::progress_pct` → `Projects::project_progress_pct`):
    `Σ(planned_i · declared_i) / Σ(planned_i)` (earned value).
  - **presumed** (`Project::presumed_progress_pct(today)` →
    `Projects::project_presumed_progress_pct`): budget consumed so far =
    `Σ(effort_up_to(today)_i) / Σ(planned_i)` — can exceed 100 (over-budget), so it's
    `Option<u32>`. `today` is `current_week_id()` in the grid, `WeekId(today)` in export.
  Shown together as **`presunta%/attuale%`**: an **«Avanz.: PP%/AA%»** row at the
  bottom of the project info header in `draw_project_info` (non-compact,
  non-worker-filter). Adds one info row, so `project_layout`'s `extra_rows` is **6** in
  normal mode (tripletta, categoria + priorità on one row, inizio, fine, avanzamento,
  then the hours row). **Hours row** at the **bottom** of the project area
  (`top = max(y, rect.bottom() - ROW_H)` in `draw_project_info`, so it stays on
  the bottom when the devs make the block taller): `«{planned}h / {spent}h»`, no
  labels (explained in the hover tooltip), a `LayoutJob` so only the spent part
  turns red, from `Projects::project_hours_totals(proj, current_week_id())` →
  `Project::hours_totals(today) -> (planned, spent)` over **all** devs (unlike
  `progress_breakdown`, devs with planned 0 count too); spent red
  (`g(error_red())`) when > planned. Tests
  `hours_totals_sum_planned_and_spent_of_every_dev`,
  `project_area_ends_with_planned_and_spent_hours`. Both percentages **and** the value shown by the grid come from a single
  source, `Project::progress_breakdown(today) -> Option<(used, planned, weighted_declared)>`
  (`progress_pct`/`presumed_progress_pct` are thin wrappers over it); the grid's hover
  tooltip prints the **actual numbers** behind each figure (`usato/pianificato`,
  `dichiarate≈…/pianificato`).
- **Dev progress %** (under the dev name, non-compact only, in `draw_left_devs`): two
  small figures — a **presumed** % (read-only) = effort used up to today ÷ planned
  (`SingleDev::effort_up_to(current_week_id())` / `planned_effort()`; red when >100%,
  hidden when planned=0), and next to it an **editable declared** % typed by the dev
  (`Action::SetDevDeclaredPct` → `Projects::set_dev_declared_pct`, buffer in
  `UiState.declared_buffers`). The declared field's background is **red when declared <
  presumed, green when ≥**; when the **planned effort is 0 the declared field is hidden
  and not editable** (gated on `used_pct.is_some()`). Both are optionally drawn in
  PDF/SVG (see export toggle below). The declared value is stored as a **dated history**
  `SingleDev.declared_history: Vec<DeclaredPoint{week, pct}>`: `set_declared_pct(week,
  pct)` records it for the **current week** (`current_week_id()`) — one entry per week
  (same week overwrites), no-ops when unchanged (returns `bool`, so the handler only
  `mark_changed()`s on a real change); `declared_pct()` returns the latest (or 0).
  **Not backward compatible**: the old `declared_pct: u8` RON field was removed — old
  files still load (unknown field ignored) but their previous declared value is
  discarded (history starts empty). `declared_history()` exposes the series for the
  planned dev/project progress **trend PDF** (to be built next).
- **Milestone / move**: right-click the top strip of a dev's column → **Aggiungi
  milestone qui**, **Aggiungi efforts…** (see Bulk fill) and **Sposta** (blocco /
  efforts). «Sposta efforts» (formerly «Sposta devs»; always the whole devs) adds «Sposta inizio qua» / «Sposta fine qua» date pickers linked to the
  weeks field (`MoveDialog::Params.from: Option<MoveFrom { first, last, delta }>`,
  `None` for «Sposta blocco»; pickers show `first`/`last` shifted by `delta`).
  `make_move_devs_params(…, week)` opens with the group's **end on the right-clicked
  week** (`SelectDevs.week`), `delta = weeks_to_date(last, week)` pre-filled and
  selected (typing replaces it); a picked date sets `delta = weeks_to_date(first|last,
  day)`, typed weeks set `delta`. The group keeps its offsets (tests `move_devs_*`).
  Below them, **Sposta/Imposta inizio|fine
  progetto qua** (`bound_menu_items(app, proj, week)` in `mod.rs`: inside the period
  both, before the start only the start, after the end only the end; «Imposta» when
  the date is missing; the no-op one disabled). `bound_move_loss` lists the cells
  (any dev, effort 0 included) and milestone placements that would fall outside the
  new period: empty ⇒ `Action::MoveProjectBound` at once, otherwise
  `UiState.bound_move: Option<BoundMove>` → `bound_move_window` (`dialogs.rs`,
  «Cancella e sposta» / «Annulla»). The handler's `move_project_bound` deletes only
  those and sets the date. **Outside** the period the context menu holds only that
  item (`bound_menu`, no milestone/Sposta submenus). No menu on merged (zoom) columns. Several **different** milestones
  can share a week (`Project.milestones` is keyed by `MilestoneId`, so it's the
  *same* milestone that can't repeat within a project); the grid paints the week
  column as **N equal vertical bands**, one per milestone, ordered by id
  (`paint_milestone_bands` in `grid.rs`, `MS_BAND_MIN_W` = 4 px minimum band —
  beyond that only the first ones are drawn, the hover tooltip still lists all).
- **Cancella tutte le milestone…** (bottom of the «Aggiungi milestone qui» submenu,
  disabled when nothing is placed) → `UiState.confirm_clear_milestones:
  Option<ProjectId>` → `clear_milestones_window` (`dialogs.rs`, lists the placements)
  → `Action::ClearProjectMilestones` → `Projects::clear_project_milestones` →
  `Project::clear_milestones`: removes **only the placements** of that project
  (globals and own); milestone definitions — owned ones included — stay. Returns
  `bool` (mark changed only on a real change). Tests
  `clear_project_milestones_removes_placements_but_keeps_definitions`,
  `clear_milestones_window_asks_then_confirms`.
- **New milestone colour** (`Milestones::pick_color`): a random unused entry
  of `PALETTE` (16, all mid-luminance), else `fallback_color(seed)` (HSL hue
  from the seed, lightness bisected to the luminance with equal contrast vs
  both theme backgrounds `#1E1E1E`/`#F5F5F5`). Rule `readable_on_both_themes`
  = WCAG contrast ≥ `MIN_THEME_CONTRAST` (2.5) with each (test-only, checks
  palette + fallback in `new_milestone_colors_are_readable_on_both_themes`).
  Existing milestones and the manager's colour picker are untouched.
- **Milestone kind** (`MilestoneKind { Goal, Trigger }`, `#[serde(default)]` =
  `Goal`, so old RON files load as goals): a milestone is not only an arrival
  flag, it can be the **trigger of an event**. The kind belongs to the
  **milestone** (next to name/color), not to the placement, so it holds in every
  project. Picked at creation (**Aggiungi ▸ Milestone**, `UiState.new_milestone_kind`
  → `Action::CreateMilestone(name, kind)`) and changeable anytime in
  `milestone_manager_window` (`Action::SetMilestoneKind`). Two widgets, same items
  (`milestone_kind_items`): `milestone_kind_combo` (a `ComboBox`) **only inside
  windows**, and `milestone_kind_submenu` (a `SubMenuButton` «Tipo: … ⏵») **inside
  toolbar menus** — a `ComboBox` there breaks, because its dropdown lives in its
  own layer and the menu (`CloseOnClickOutside`) reads the click as "outside" and
  closes before the item is even selected (egui 0.34–0.37; guarded by the test
  `milestone_kind_submenu_keeps_the_add_menu_open`). On screen the kind only shows
  as an **icon before the name** in the grid's «Aggiungi milestone qui» menu
  (`MilestoneKind::icon()` — `⚑` / `⚡`, glyphs already covered by egui's bundled
  fonts, checked by `milestone_kind_icons_are_renderable`); the week column itself
  is unchanged. In **PDF/SVG** `pole_tip` draws the usual triangular pennant for
  `Goal` and a **mini lightning bolt** (6-point polygon) for `Trigger`, same color,
  same pole/label/arch layout.
- **Milestone categories** (`MilestoneCategory { Internal, External }`, field
  `Milestone.categories: Vec<MilestoneCategory>`, `#[serde(default,
  skip_serializing_if = "Vec::is_empty")]`): **print-only** metadata — the grid
  ignores them. **Empty = Internal**, so old RON files keep printing as before;
  `Milestone::has_category` / `effective_categories` apply that fallback and
  `Milestones::set_category(id, cat, on)` normalizes through
  `normalize_categories` (ordered, deduped, **never empty** — dropping the last
  one falls back to Internal, and the UI disables that last toggle). Picked at
  creation (**Aggiungi ▸ Milestone**, `milestone_categories_submenu` →
  `UiState.new_milestone_categories` → `Action::CreateMilestone(name, kind,
  categories)` → `Milestones::add_with`) and editable per row in
  `milestone_manager_window` (`milestone_categories_toggles` compact Int/Ext
  selectable labels → `Action::SetMilestoneCategory`). Same two widgets rule as
  the kind: a **submenu** inside toolbar menus, plain widgets inside windows.
- **Project-owned milestones** (`Milestone.owner: Option<ProjectId>`,
  `#[serde(default, skip_serializing_if = "Option::is_none")]`, so old files load
  as global): `None` = system-wide milestone, `Some(p)` = private to that project.
  `Milestones::list_for_project(p)` (globals + `p`'s own) drives the grid's
  «Aggiungi milestone qui» menu — `list()` stays "everything" and is what the
  manager shows, with the owner's `project_label` beside the name. Created only
  from that grid menu: a `milestone_categories_submenu` («Categorie: …», bound to
  `UiState.new_project_milestone_categories`, remembered across insertions) over
  the `add_field` «Nuova milestone solo qui…» →
  `Action::CreateProjectMilestone { proj, week, name, categories }` →
  `add_owned(name, Goal, categories, Some(proj))` **plus** `add_project_milestone`
  (created and placed in one go; kind/color are adjusted later in the manager,
  and so are the categories if needed). The submenu's toggle rule lives in the
  free fn `toggle_category` (ordered, deduped, never empty), shared with the
  toolbar path and unit-tested. The scope is
  fixed at creation — there is no global⇄project switch. `App::validate` reports
  a placement whose milestone belongs to another project.
  **Menu gotcha**: that submenu is built with `SubMenuButton` +
  `MenuConfig::close_behavior(CloseOnClickOutside)` — a context menu defaults to
  `CloseOnClick`, which closes the whole menu the moment you click **into the
  text field**, so the name could never be typed (caught by, and guarded with,
  `project_milestone_field_keeps_the_context_menu_open`, which drives real
  right-click/click/type/Enter events). `add_field` returns the text field's
  `Response` for that test.
- **Project priority** (`src/priorities.rs`): `App.priorities: Priorities` is a
  free list managed like the categories (`PriorityId`, add/rename/hide/delete
  if unused — `App::priority_usage`/`delete_priority`, `forget_priority`), but
  its map is a **`BTreeMap`** (stable file order). `#[serde(default =
  "Priorities::with_defaults")]`: a new file or one written before priorities
  starts with `DEFAULT_PRIORITIES` Must/Should/Could. `Project.priority:
  Option<PriorityId>` (`skip_serializing_if = "Option::is_none"`, part of
  `header_eq`, `project_diff::HeaderField::Priority`, `undo_diff`/`sync_merge`
  globals). UI: on the **category row** of `draw_project_info` (non-compact),
  right part (width of the text, max 45%; «prio —» faint when unset), its own
  click rect → `Popup::Priority` → `Action::SetProjectPriority`; Aggiungi ▸
  Priorità (`Action::AddPriority`, checked by `check_new_name`); registry tab
  `RegistryTab::Priorities`; `validate` reports a missing priority. The matrix
  and the pies filter on it (see them). Tests
  `priorities_default_round_trip_usage_and_validate`,
  `priority_row_opens_the_choice_and_sets_the_priority`.
  **Matrix**: `worker_matrix::build_filtered(…, cats, statuses, pris)` (last
  arg, `UiState.matrix_priorities`, `priorities_combo` with salt
  `matrix_priorities`, placed right of Categorie; width `PRI_COMBO_W`);
  `MatrixRow.priority` is drawn **right-aligned in the label column** (GUI
  `fit_text` ≤ half the column, tripletta shrinks; PDF `text_right`, also in
  the tooltip) and `MatrixData.priorities` (the filter) adds `Priority: …` /
  `Priorities: …` to the PDF subtitle (`priority_name_en`, `None` = «No
  priority»). Tests `priority_filter_limits_rows_and_rows_carry_the_priority`,
  `project_row_shows_the_priority_beside_the_tripletta`,
  `matrix_pdf_shows_the_priority_and_its_filter`. In the pies the combo sits
  between Categorie and Dev.
- **Automation rules** (MIGLIORAMENTI #58, phases 1–5; `src/rules.rs`, window
  `src/ui/rules.rs`, Aggiungi ▸ Regole di automazione…): `App.rules: Rules`
  (`BTreeMap<RuleId, Rule>` + `last_id`, `#[serde(default, skip_serializing_if
  = "Rules::is_empty")]`, globals in `sync_merge`/`undo_diff`). `Rule { name,
  enabled, scope: RuleScope { All, Category, Priority, Project }, target:
  Target { Milestone(m), ProjectStart, ProjectEnd }, anchor: Anchor {
  DevStart(d), DevEnd(d), FirstEffort, LastEffort, ProjectStart, ProjectEnd,
  FirstMilestone, LastMilestone, Milestone(m) }, offset_weeks }` = target
  placed at anchor week + 7·offset. In the file the target is `goal`;
  phase-1 rules (`target: (id)`, milestone only) still load through `#[serde(from
  = "RuleFile")]` (+ `plain_some`, RON wants `Some(…)` for options; `untagged`
  enums don't work with RON) — test `old_rules_with_a_milestone_target_still_load`.
  Engine = `Ctx::resolve(Target)` with a memo over targets: dates and
  milestones can depend on each other (date anchors resolve the governed date;
  First/LastMilestone resolve every placed or governed milestone **except the
  target itself**), cycles are blocked. A governed **date** with a missing
  anchor keeps its current value (never cleared); rules never touch effort
  cells. Grid: governed dates can't be edited (`draw_project_info` right-click
  on Inizio/Fine does nothing, tooltip `rule_date_tip`; `bound_menu` items
  disabled). **Phase 3** (`Target::kind()` → `RuleKind { Aligned, AddDev,
  MoveDev }`; `anchor_fits(target, anchor)` filters the anchor combo and is
  auto-applied when the target changes kind): `Target::AddDev(b)` + condition
  `Anchor::DevPresent(a)` (a ≠ b) — `required_devs(app, proj)`, applied at the
  start of `apply` until a fixed point (chains), never removes; the dev manage
  window disables removing a required dev (test
  `a_dev_required_by_a_rule_cannot_be_removed`). `Target::DevStart(b)` =
  **on demand only** (excluded from `governing`/`apply`): `pending_moves(app,
  id) -> Vec<DevMove { proj, dev, from, to, outside }>` (anchor resolved with a
  `Ctx`; anchors on b itself or First/LastEffort don't fit) → «Applica ora…»
  (`UiState.rule_preview` → `rule_preview_window`) → `Action::ApplyRuleNow` →
  `apply_moves` → `Projects::shift_dev` (`SingleDev::shift_weeks` of every week,
  no truncation: hours outside the period stay, flagged in the preview).
  Tests in `rules.rs`, `rule_preview_lists_the_moves_and_applies_them`.
  **Phase 4 (warnings)**: `Target::Check(point: Anchor, Cmp { NotBefore,
  NotAfter })` (`RuleKind::Warning`, changes nothing; `Anchor` now derives
  `Ord`/`Hash`) — `warnings(app, proj) -> Vec<RuleWarning { rule, text }>`
  (point and anchor resolved with a `Ctx`, only when both exist; text via
  `anchor_label`, shared with the window's option labels), `all_warnings(app)`.
  Shown: «⚠» right of the tripletta in `draw_project_info` (tooltip list, click
  → window), a toast only for **new** (project, rule) pairs via
  `PjmApp::refresh_warnings(notify)` (true in `mark_changed`; false in
  `reset_undo` and `restore_snapshot`; `UiState.known_warnings`), and
  `rule_warnings_window` (Vista ▸ Avvisi delle regole…, or «⚠ Avvisi (N)…» in
  the rules window; project link → `jump_to_project`). In the rules window's
  detail a `Check` shows point + comparison combos. Tests `warning_rules_flag_violations_only_when_both_points_exist`,
  `rule_warnings_notify_new_ones_and_show_in_grid_and_list`,
  `warning_rule_row_shows_point_comparison_and_count`.
  **Phase 5**: `src/rules_text.rs` — `export_rules(app)` (one `[regola]` block
  per rule, `chiave = valore`, references **by name** in quotes, `\"` escape;
  `target_text`/`anchor_text`/`scope_text` also used by the log) and
  `parse_rules`/`import_rules(app, text) -> ImportReport { added, duplicates,
  errors }` (adds, skips identical rules, every bad block reported with its
  line; keywords lowercase, names case-insensitive; a project-owned milestone
  is `milestone "X" del progetto "ABC"`). `rules::diagnose(app, when)` = the
  «Log…» text: per rule header + missing refs / bad anchor / disabled, then per
  in-scope project `diagnose_project` (placed / anchor missing with
  `missing_reason` / beaten by a more specific rule / cycle / move pending /
  warning or respected), out-of-scope projects counted. Window buttons →
  `Action::ExportRulesText` / `ImportRulesText` (rfd pick → `PjmApp::import_rules_text`,
  toast + `UiState.rules_import_errors` → `rules_import_report_window`) /
  `ExportRulesLog` (`save_export_dialog`). Tests in `rules_text.rs`,
  `diagnosis_explains_why_a_rule_does_or_does_not_act`,
  `rules_text_import_reports_and_buttons_send_actions`.
  **Project status** (MIGLIORAMENTI #59): `Rule.inactive: Inactive {
  on_hold, closed }` (`#[serde(default, skip_serializing_if =
  "Inactive::is_none")]`, default = **active projects only**); every engine
  path uses `Rule::applies_to(app, proj)` = `scope.matches` &&
  `inactive.allows(status)` (never `scope.matches` alone). A project that
  leaves the allowed states keeps its placements/dates, just ungoverned.
  Window: `states_combo` (`STATE_CHOICES`) beside the scope combo; text form
  `stati = attivi[, on-hold][, closed]` (`states_text`/`parse_states`, line
  optional, «attivi» required). Tests
  `rules_act_only_on_active_projects_unless_asked`,
  `inactive_states_round_trip_and_default_to_active_only`,
  `states_round_trip_and_bad_values_are_reported`.
  **Preview on activation**: row edits go through `update_or_confirm` — when
  the edited rule is enabled and the change is activation / scope / states /
  target / anchor (not offset or name), `rules::preview_changes(app, id,
  &rule)` (apply on two clones, `changes_between` diffs devs, start/end,
  milestones → `Vec<RuleChange { proj, text }>`) and, if non-empty, sets
  `UiState.rule_activation: Option<RuleActivation>` instead of sending
  `UpdateRule`; `rule_activation_window` («Attivare/Modificare la regola?»,
  via `confirm_window`) sends it on «Applica». `RuleActivation { pending:
  RulePending { Update { id, rule, was_enabled } | Import(ImportPlan) },
  changes }`: **text import** goes through it too — `PjmApp::import_rules_text`
  = `rules_text::plan_import` (parse + dedupe, nothing added) →
  `rules::preview_added` (both previews share `preview_with`) → window
  «Importare le regole?» → `Action::ImportRules(plan)` → `finish_import`
  (`ImportPlan::apply`, toast + report); no changes ⇒ imported at once;
  «Annulla» ⇒ info toast. `import_rules` is now `#[cfg(test)]`.
  **Orphans** (disable / delete / narrow): `rules::orphans(app, id,
  after: Option<&Rule>) -> Vec<Orphan { proj, milestone, week }>` = placements
  governed by `id` that **no** rule would govern with `after` in its place
  (`None` = deleted; a clone with the new rules, `governing` only, no
  `apply`); a milestone taken over by another rule isn't one. `update_or_confirm`
  now triggers on any structural change (enabled flip too): `changes` when
  the rule ends enabled, `orphans` when it was enabled; 🗑 →
  `delete_or_confirm` (`RulePending::Delete(id)`). `RuleActivation` carries
  `orphans` + `remove_orphans` (checkbox «Toglile dai progetti», off by
  default); «Applica» pushes the rule action **then** one
  `RemoveProjectMilestone` per orphan (one undo step). Dates and added devs
  are never offered for removal. The `DeleteRule` toast is just «Regola …
  eliminata.». Tests `orphans_are_placements_no_rule_would_govern_any_more`,
  `deleting_a_rule_asks_whether_to_remove_its_milestones`.
  **Mark in the grid**: `RULE_MARK` («⚙», `mod.rs`). `draw_dev_cells` computes
  `governing(app, proj)` once per dev block (skipped when there are no rules);
  per column the private `rule_notes_here(app, &governed, &ms_here, is_start,
  is_deadline)` lists governed milestones / start / end there and, if any,
  `paint_rule_mark` draws «⚙» (`bg()` on a `text()` disc, readable on any
  band) at the right end of the top `ROW_H` strip; the notes are appended to the
  strip's tooltip (`draw_milestone_strip(…, rule_notes, …)`, also on merged
  columns). `draw_project_info` prefixes governed «Inizio:/Fine:» with «⚙ ».
  Test `governed_milestones_and_dates_are_marked_in_the_grid`.
  **Rules of one project**: `rules::project_rules(app, proj) ->
  Vec<ProjectRuleLine { rule, applies, text }>` (every rule: applying ones
  with `diagnose_project`, the others with the reason — missing refs via the
  new `missing_refs` (also used by `status`), bad anchor, «spenta», out of
  scope, status excluded); `project_is_governed` = a governed target that is
  **present** (placed milestone, existing date) or a required dev — not just
  `governing` non-empty, which an «All» rule makes true everywhere.
  `rules_text::rule_summary` = one-line rule. UI: «⚙» right of the tripletta
  (left of «⚠») when governed, and «Regole di questo progetto…» at the bottom
  of the milestone strip context menu → `UiState.project_rules:
  Option<ProjectId>` → `project_rules_window` (recomputed each frame, «Non
  agiscono qui» in a `CollapsingHeader`, button to the rules window). Tests
  `project_rules_explain_each_rule_from_the_project`,
  `rule_summary_reads_like_the_text_format`,
  `project_rules_window_opens_from_the_tripletta_mark`.
  **Window filters** (session only): `UiState.rules_search` /
  `rules_type_filter: RuleTypeFilter { All, Milestone, Date, Dev, Warning }` /
  `rules_enabled_filter: RuleEnabledFilter` (types in `mod.rs`), a row above
  the grid; `rule_passes_filters(app, id, rule, search, type, enabled)`
  searches `rule_label` + `rule_summary` (lowercased for `search_matches`);
  «N di M regole» and «✖ Filtri». **Status column**: `RuleStatus` also has
  `excluded_state` (enabled rule, in scope, status not allowed), `beaten`
  (aligned: applies but another rule governs the target) and `no_anchor()`
  (= governed − placed); `status_text` appends them with « · » and explains
  each in the tooltip. Tests
  `status_counts_no_anchor_beaten_and_excluded_projects`,
  `rules_window_filters_by_search_type_and_enabled`.
  **Warning lists + Blocca**: `Rule.check: CheckOpts { points, anchors, block }`
  (`skip_serializing_if = "CheckOpts::is_default"`, also in `RuleFile`) =
  the **extra** points/anchors of a `Check` (first point stays in
  `Target::Check`, first anchor in `Rule::anchor`, so `Target` stays `Copy`);
  `Rule::points()` / `anchors()` (deduped; extras only for `Check`),
  `fits()` (replaces `anchor_fits(r.target, r.anchor)` everywhere),
  `blocks()`. `warnings` checks **every pair** and `RuleWarning` carries
  `point`, `anchor`, `gap` (days past the limit). `missing_refs`,
  `using_milestone/using_dev` include the extras. **Blocking**:
  `PjmApp::apply_guarded` (the action loop; not for Undo/Redo) stores
  `UiState.block_base: Option<BlockBase { app, changed, undo_dirty }>` when
  `rules::has_blocking`; `mark_changed`, after `rules::apply`, calls
  `rules::block_regression(&base.app, &self.app)` (pairs of blocking rules:
  new key or larger `gap` ⇒ message; skipped when `rules` differ — rule
  edits never block) and on `Some` restores app/changed/undo_dirty, toasts a
  warning and returns before `refresh_warnings`. Window: `multi_anchor_combo`
  (checkbox per item, last can't be unticked) for points and anchors of a
  warning, «Blocca» checkbox in the detail. Text:
  comma lists via `split_list` (quote-aware) / `parse_anchor_list`,
  `rule_target_text` / `rule_anchor_text`, `blocca = sì`. Tests
  `warning_lists_check_every_pair`,
  `block_regression_spots_new_and_worse_violations_only`,
  `warning_lists_and_block_round_trip`,
  `blocking_rule_reverts_the_whole_action_that_violates_it`,
  `rules_window_has_the_block_checkbox_for_warnings`.
  **Window layout = list + detail** (it used to be one wide `egui::Grid` row
  per rule that overflowed horizontally): `rules_window` (default width
  `RULES_WINDOW_W` 1100) = `rules_toolbar`, a closed `CollapsingHeader` with
  `RULES_HELP`, `rules_filters`, then `horizontal_top`: left
  `RULES_LIST_W` (380) vertical `ScrollArea` of `rule_list_item` (Attiva
  checkbox → `update_or_confirm`, name / `rule_summary` / `status_text` as
  click-sensing labels → `UiState.rule_selected`), right `rule_detail` (a
  two-column `Grid`, one field per row, all combos `RULE_FIELD_W` 320:
  Attiva, Nome, Progetti + stati, Cosa, Controlla + confronto (warnings),
  Ancora / Se, Settimane (not for AddDev), Blocca (warnings), Stato; then
  Applica ora / Clona / 🗑 Elimina). Selection defaults to the first shown
  rule; `Action::AddRule` selects the new rule. Test helper `text_rect`.
  Tests `rules_window_fits_a_1536_px_screen`,
  `rules_window_selects_a_rule_from_the_list`.
  **Coloured dev / milestone names**: `ref_job(app, text, plain, font) ->
  LayoutJob` (`ui/rules.rs`) colours every name that follows the word «dev» /
  «milestone» (keyword case-insensitive, optional `"`, longest name first,
  word boundaries) — dev in `dev_color` (its bg colour), milestone in its
  colour, both through `rule_ref_text` (theme-aware: dark theme lum < 90 ⇒
  lightened, light theme lum > 130 ⇒ darkened; `g`) — on `rule_ref_bg(dev)`
  (`ui_style.rs`: dark theme `RULE_REF_DEV_BG` blue-grey / `RULE_REF_MS_BG`
  brown, light theme `RULE_REF_DEV_BG_LIGHT` / `RULE_REF_MS_BG_LIGHT`
  pale blue / pale amber); the rest gets `plain` (`PLACEHOLDER` = the
  widget's colour). The one-line summary (list + «Regole — ABC») uses
  `rule_summary_font` = Small + `RULE_SUMMARY_FONT_DELTA` (2). One rule for every text: `ref_choice_combo` (target and
  single anchor; plain `choice_combo` = `combo_with` with a plain formatter)
  and `multi_anchor_combo` (now takes `app`) — items and selected text —,
  the list summary, `project_rules_window` (summary + result) and
  `rule_warnings_window`. Milestone targets are labelled «Milestone X» so the
  keyword is there. Tests `rule_texts_color_dev_and_milestone_names`,
  `rule_name_chips_follow_the_theme`,
  `rule_summary_is_a_bit_larger_than_small_text` (tests
  read whole galley texts, so labels stay whole strings). Tests
  `preview_lists_what_a_rule_would_change`,
  `activating_a_rule_shows_the_changes_before_applying`,
  `importing_rules_that_change_projects_asks_first`.
  **«All but …»**: `RuleScope::AllExcept(Vec<ProjectId>)` (`excluded()`), rank
  between `All` and `Priority` (ranks now All 0 < AllExcept 1 < Priority 2 <
  Category 3 < Project(s) 4); in `scope_combo` the «Tutti i progetti tranne…»
  entry turns the project checkboxes into exclusions; text form `tutti tranne
  "ABC", "XYZ"` (also empty). Tests `all_except_skips_the_excluded_projects`,
  `all_except_round_trips`, `rules_window_all_except_excludes_the_ticked_project`.
  **Several projects per rule**: `RuleScope::Projects(Vec<ProjectId>)` (old
  `Project(p)` still loads and works; `RuleScope` is no longer `Copy`;
  `matches`/`rank` take `&self`, rank 3 like `Project`; `projects()` lists
  them). Window: custom `scope_combo` (single choices + one checkbox per
  project; unticking the last → `All`), `auto_scope` forces
  `Projects(vec![owner])` for project-owned milestones; text form `progetti
  "ABC", "XYZ"`. **Clona** button → `cloned_rule` (same values, «… (copia)»,
  disabled) → `Action::AddRule`. Tests
  `a_rule_can_cover_several_chosen_projects`,
  `several_projects_round_trip_and_bad_lists_are_reported`,
  `rules_window_picks_several_projects_and_clones_a_rule`. **Always aligned**: `rules::apply(&mut app)` runs inside
  `PjmApp::mark_changed` (so after every mutating action, before the undo
  snapshot — Undo reverts the effect too) and in `reset_undo` (file opened /
  reloaded / merged: `changed = true` if it moved something). Per project,
  `governing(app, proj)` picks for each milestone the enabled rule with the
  highest `scope.rank()` (Project 3 > Category 2 > Priority 1 > All 0, ties =
  older), only if the milestone is `available_for` that project;
  `evaluate` resolves chains with a memo and marks cycles (and rules depending
  on them) as `blocked` (left untouched). The target **exists iff the anchor
  exists** (dev anchors via `effort_span`, > 0 hours). Grid: in «Aggiungi
  milestone qui» governed milestones are disabled (place and «Rimuovi»), tooltip
  with `rule_label`. Window (now list + detail, see below; `choice_combo` for
  scope / target / anchor — a project-owned target forces the scope to
  `RuleScope::Project(owner)` via `auto_scope` (scope combo disabled, also
  applied to `new_rule` and to existing rules when the window draws; test
  `project_milestone_rules_get_the_project_as_scope`), `DragValue` for weeks, name buffered in
  `UiState.rule_names` and committed on lost focus) → `Action::AddRule` (new
  rules start **disabled**) / `UpdateRule` / `DeleteRule` (placements stay);
  status from `rules::status` (placed/governed, blocked, missing refs, also in
  `App::validate`). Deleting a milestone used by a rule asks first
  (`confirm_delete_milestone_window`); deleting it or a used dev toasts a
  warning. Tests in `rules.rs` and `rules_apply_on_every_change_and_undo_with_it`,
  `opening_a_file_aligns_it_to_the_rules`,
  `rules_window_adds_rules_and_shows_their_status`.
- **Worker filter active** → `draw_project_info` shows **only the tripletta** (other
  info hidden so it adds no height); projects with no matching workers disappear.
- **Project view mode** (`UiState.project_view: ProjectViewMode` — `Open`/`OnHold`/
  `OpenOnHold`/`All`, default `Open`, **not persisted**; menu Vista +
  `Cmd/Ctrl+1`/`2`/`3`/`4`; there is no closed-only view) filters
  which projects the central body shows, on top of the worker filter. The predicate
  `project_in_body(app, view, proj)` is the single rule (used by `project_layout` and
  `body_projects`) = `view.shows(status) && enable`: `ProjectViewMode::shows` maps
  `Open` → Active, `OnHold` → OnHold, `OpenOnHold` → not Closed, `All` → any.
  `enable` («Filtri ▸ Progetti…», not persisted) applies to **every status**: changing
  status (`Project::set_closed`/`set_status`) resets it to `true`, and loading/merging
  calls `Projects::reset_enable` (all visible). Tests `body_projects_respects_view_mode_and_closed`,
  `ctrl_1_to_4_switch_the_project_view`.
  `body_projects(app, view)` returns that set (ignoring the worker filter) and drives
  the PDF/SVG/minuta project lists so they match what's on screen. **Closed projects
  always render grayscale**: `grid`/`left_column` call
  `set_bw_mode(state.bw_mode || is_closed(proj))` per project and restore after.
- **Zoom (merge weeks)** → merged columns are **read-only**, sum effort, hide worker
  names (per dev: cumulative row + one summed cell); milestones/start/end stay
  visible; a group never crosses the year boundary. Only in non-compact view.
- **Year boundary**: `Col::YearEnd` canary column shows per-dev missing hours and a
  project total (`T:…`) for projects straddling the year.

### PDF / SVG export (`pdf_export.rs`)

**Exports are in English with US dates** (the GUI stays Italian): every string drawn
into PDF/SVG is English (`MONTHS_EN`, "Today"/"today", report headings…), full dates use
`US_DATE` (`%m/%d/%Y` — footer `created`, report start/end) and `short_date` gives
`"Sep 22"` (month first). Keep new export text in English.

Drawing is backend-agnostic: `page_shapes(...)` builds a `Vec<Shape>` (Rect/Poly/
Line/Text in mm, origin bottom-left), then `render_pdf(fonts, &shapes)` emits
printpdf `Op`s and `render_svg(&shapes)` emits an SVG string (Y-flipped, cropped to
content). `project_shapes(app, proj, name, dev_info, today, created, order, chart_only, fmt)`
gathers rows/flags for a project; `chart_only` drops the tripletta/description and
the footer date.

- **Export options are a parameter, not global state**: every Gantt builder
  (`build_pdf_selected`, `build_pdf_project_fmt`, `build_svg_project_fmt`, and the
  test-only wrappers) takes `opts: &ExportOptions` (`pdf_export.rs`): `show_pct`
  (default off), `show_year` (on), `scope` (`Mix`), `milestones:
  Option<HashSet<MilestoneId>>` (`None` = all), `show_ghost` (on), `ghost_red` (on),
  `range: Option<(i32, i32)>` (`None` = auto axis). It flows `project_shapes_fmt` →
  `page_shapes` → helpers (`dev_date`/`dev_range`/`segment_dates` get `show_year`,
  `pct_label` gets `show_pct`). The UI builds it with
  `UiState::export_options(milestones, range)` from the remembered dialog choices;
  `scoped_exports(&base, &scopes, |opts| …)` clones it once per scope. There is
  nothing to reset after an export. Tests pass `&ExportOptions::default()` or
  `ExportOptions { field: …, ..Default::default() }`.
- **Progress % in export** (`ExportOptions::show_pct`, default off): when on,
  each dev row appends `presunta%/dichiarata%` **after the date label (far right,
  same 7.0 date font)** — `Row.presumed_pct` / `Row.declared_pct`, computed in
  `project_shapes` from `today` (`-` when planned=0). **No-effort rows omit it** (they
  `continue` before the date label), so only devs with effort show percentages.
  The same flag also prints the **overall project progress under the "Today" marker**:
  **"Today" in bold** with `(presunta%/attuale%)` on the line below it, at the flag-date
  font (7.0); `progress_pct`+`presumed_pct` are passed into `page_shapes`. Shown only
  when today is within the chart axis.
  (In the on-screen grid the two under-name percentages instead use `cell_font`, the
  effort/residuo size — a separate choice from the PDF's date-font.)
  The export dialogs (`pdf_export_window`, `pdf_multi_export_window`) expose a
  **«Includi percentuali di avanzamento»** checkbox bound to `UiState.export_progress_pct`
  (remembered across exports, not persisted), copied into `ExportOptions::show_pct`.
- **Year in dev dates** (`ExportOptions::show_year`, default **on**): the «Includi l'anno nelle date dei dev ('26)» checkbox
  (`year_checkbox` in `export.rs`, `UiState.export_show_year: ExportYear` — a
  newtype like `ExportGhost` so it starts **on**; remembered, not persisted) of both Gantt dialogs. `dev_date(days, show_year)` = `short_date` + ` 'YY`
  (`"Sep 22 '26"`) and is used **only** for the date label after each dev bar;
  milestone flag dates keep `short_date`.
  The label is `dev_range(start, end, show_year)` with end = **Friday** of the last effort week
  (`r.end_day + DEV_END_OFFSET`, 4 days after its Monday), so a one-week dev reads
  `Mon - Fri` of that week; with the year on, a same-year range shows it only on the
  end (`Sep 21 - Oct 9 '26`), a cross-year one on both. Only the label: the bar already spans to `end_day + 7`.
- **Remembered dialog choices** (in memory only, lost on exit): the single-project
  dialog stores, **per project**, dev ticks + order and milestone ticks in
  `UiState.export_project_memory: HashMap<ProjectId, ExportProjectMemory>`
  (written every frame by `pdf_export_window`, also on Annulla); `Action::ExportPdf`
  rebuilds the lists with `restore_dev_entries` (remembered devs keep order/tick,
  new ones appended ticked) and `milestones.get(id).unwrap_or(true)`. The
  multi-project dialog keeps `UiState.export_multi_memory: HashMap<ProjectId, bool>`
  (projects never seen start ticked). Global options (format, %, year, ghost,
  scopes) were already remembered.
- **Export period** (single-project dialog only): `period_row` (`export.rs`, top
  row, two `DatePickerButton`s + «Inizio/fine progetto») edits `PdfExport.range:
  (i32, i32)` (days). First opening = `project_export_range(app, proj)`
  (start/end of the project); then it is remembered **per project** in
  `ExportProjectMemory.range` and never touched again, even if the project's dates
  change. Rides in `Action::ExportPdfProject/ExportSvgProject { …, range }` →
  `ExportOptions::range`. `ExportOptions::window()` snaps it to whole weeks `[Monday(from),
  Monday(to)+7)`; `project_shapes_fmt` drops effort weeks, ghost weeks and
  milestones outside it (`in_window`; a dev with effort **only outside** gets
  `Row.off = Some(OffWindow::{Ended, NotStarted, Gap})` (`OffWindow::of`) and
  `page_shapes` draws no bar/line, just `dev_range` + `pct_label` at the chart's
  left edge / right edge / centre — test
  `devs_outside_the_export_range_show_their_dates_at_the_edges`; a dev with no
  effort at all stays a `no_effort` thin row; `max_week` stays the all-weeks max so `Proportional`
  heights don't change), and `page_shapes` uses `opts.window()` as the exact axis
  instead of the month-snapped auto range (+2 months). Bars are clipped by
  `x_of`'s clamp while the date label keeps the dev's real `start_day/end_day`;
  when the label fits neither right nor left of a bar clipped at both edges it
  goes above the bar, right-aligned. `from > to` disables the export buttons.
  Because the window snaps to whole weeks it can start with a few days of the
  previous month (e.g. «Da» 1/1/2026 → Mon 29/12/2025), too narrow for a month
  label: the **orange year labels** at the axis ends use the first/last month whose
  name is actually drawn (`labeled` in `page_shapes`), not the axis extremes —
  otherwise the chart reads «2025 · Jan Feb…». Test
  `year_labels_follow_the_first_and_last_readable_month`.
  Tests `export_range_limits_axis_milestones_and_devs`,
  `export_range_starts_from_project_dates_and_is_remembered_per_project`.

- **Milestone scope** (`MilestoneScope { Internal, External, Mix }` in
  `milestones.rs`; `ExportOptions::scope`, default `Mix`): which flags
  `project_shapes` draws.
  `Internal` («Solo internal») → those carrying `MilestoneCategory::Internal`
  (uncategorized = Internal); `External` («Solo external») → those carrying
  `External`; an Int/Ext milestone is in **both**; `Mix` → **all**
  (`Milestones::in_scope`). Chosen in **every** Gantt export dialog by
  `milestone_scope_selector` (`src/ui/export.rs`, three checkboxes) bound to
  `UiState.export_scopes: ExportScopes { internal, external, mix }` (default **all
  three** ⇒ three files, remembered across exports, not persisted; the export
  buttons are disabled when none is ticked). The list goes into
  `Action::ExportPdfSelected/ExportPdfProject/ExportSvgProject { …, scopes }`,
  whose handlers call `scoped_exports(&base, &scopes, build)` (`mod.rs`): one
  `build_*` per scope with `ExportOptions { scope, ..base }`, each tagged with
  `MilestoneScope::file_suffix()`. Saving goes through `save_multi_export_dialog`: **one**
  rfd dialog, one file with the chosen name when a single scope was picked, and
  `path_with_suffix` (`name_internal.pdf` / `name_external.pdf` / `name_mix.pdf`)
  when more than one was
  (`save_svg_dialog` is gone; SVG goes through the same path). The trend PDF has
  no milestones, so it is unaffected.
- **Per-milestone selection** (single-project dialog only): `PdfExport.milestones:
  Vec<(MilestoneId, WeekId, bool)>` is filled when `Action::ExportPdf` opens
  `pdf_export_window` (from `list_project_milestones`, sorted by week then id,
  ticked unless remembered otherwise — see **Remembered dialog choices**). The dialog draws a «Milestone da includere» checklist (Select All +
  one checkbox per milestone, labelled `icon nome — yy-mm-dd [Int/Ext]` in the
  milestone color) **beside** the dev list (two `ui.columns`, so the dialog stays short on 1920×1080 @125%); the ticked ids ride along in
  `Action::ExportPdfProject/ExportSvgProject { …, milestones }` and become
  `ExportOptions::milestones = Some(ids)` (`None` = no restriction, what the
  multi-project export uses). `ExportOptions::milestone_shown` applies
  **allow-list AND scope**, so a milestone must be ticked *and* in scope.
- **Ghost in export** (`ExportOptions::show_ghost`, default **true** = historical
  behavior): the «Includi i worker ghost (anche a
  effort 0)» checkbox of both Gantt dialogs (`ghost_checkbox` in `export.rs`,
  bound to `UiState.export_ghost: ExportGhost` — a newtype because `UiState`
  derives `Default` and this one starts **on**; remembered across exports, not
  persisted). `ExportGhost { show, red }`: `show` is the checkbox, `red` a
  sub-option (radio «— colore: Rosso / Colore del dev» on the same row as the checkbox, enabled only when
  `show`, default red), copied into `ExportOptions::show_ghost` / `ghost_red`. In
  `page_shapes` the overlays use `ghost_col` = `RED` or the
  row's `r.color`; with dev color the dev-name label stays **black**. Gantt
  PDF/SVG only — the trend PDF ignores it (always red). Effects inside `project_shapes`: `ghost_weeks(dev)` is
  empty when off, and when on it uses `SingleDev::weeks_with_worker_assigned`
  (**assignment, effort 0 included**) instead of the >0-only `weeks_with_worker`
  that the trend PDF still uses. With it on, the `order = None` path (multi-project
  export, normally devs **with** effort only) also emits a `no_effort` row for a dev
  whose sole assignment is a zero-effort ghost, and `page_shapes` paints red
  segments over the thin `no_effort` line (it `continue`s before the usual bar
  overlay), so a ghost at 0 is visible either way.
- **Rounded corners** (`App.corner_pct`, `#[serde(default = "default_corner_pct")]`,
  **always serialized**, no UI — same family as `month_colors`/`month_tint_pct`;
  default `pdf_export::CORNER_PCT_DEFAULT` = 40, out-of-range reported by
  `App::validate`): percentage of the **maximum** radius (`pct/100 · min(w,h)/2`),
  so 0 = square and 100 = pill-shaped ends. It is a file setting, not a dialog
  choice, so it is **not** in `ExportOptions`: `project_shapes_fmt` reads
  `app.corner_pct` (clamped 0–100) and passes it as `corner` to `page_shapes` →
  `rect_round(…, corner)` / `round_rect_pts(…, corner)`. `rect_round(...)` replaces
  `rect_fill` for the **effort bars** (all three `BarFormat`s), the **ghost
  overlay** on them, the **month axis cells** and the red **"Today" progress bar**
  on the axis; it emits a `Shape::Poly` from
  `round_rect_pts` (6 segments per corner, no renderer change needed since Poly
  already renders to PDF and SVG) and falls back to a real `Shape::Rect` at 0.
  Today's vertical line/triangle, the thin no-effort row and the grey footer band stay square.
  **Missing file-only settings are written on load**: `App::load_reporting_missing`
  returns `missing_file_settings(raw)` (`month_colors`/`month_tint_pct`/
  `corner_pct` absent from the text); `PjmApp::write_missing_settings` (startup via
  `PjmApp::new`, and **File ▸ Apri…**) saves immediately + info toast, so an old file
  gains `corner_pct: 40` without waiting for another edit.
  The ghost overlay merges **consecutive** ghost weeks into one rect via
  `contiguous_runs` (both on the bar and on the thin no-effort row) — one rect per
  week would read as a row of detached tiles once the corners are rounded; the
  `Proportional` format keeps one rect per week because each has its own height.
  **Test gotcha**: bars are polygons now, so shape-counting tests must count
  `Rect` **and** `Poly` (see `segmented_and_proportional_formats_produce_valid_output`).
- **Bar format** (`BarFormat`, passed through every `build_*`): how a dev's bar is
  drawn. `Continuous` (default, historical) = one rect first→last effort week;
  `Segmented` = one rect per run of consecutive effort weeks (gaps show), via
  `contiguous_runs`; `Proportional` = one rect per week, half-height ∝ week-sum /
  `proportional_ref(max_week)` — the dev's max weekly sum but never below
  `PROPORTIONAL_REF_MIN` (40h), so a 40h week is only full-height if the dev never
  works more elsewhere (busiest week reaches full `bar_hh`, same as the other two).
  `Row` carries `weeks: Vec<(day, hours)>` + `max_week` for the last two, and its own
  **`fmt`**: the format is **per dev** (`page_shapes` reads `r.fmt`, it no longer takes
  a format). `project_shapes(…, fmt)` is a wrapper giving every dev the same format
  over `project_shapes_fmt(…, fmt_of: &dyn Fn(DevId) -> BarFormat)`; likewise
  `build_pdf_project`/`build_svg_project` wrap `build_*_project_fmt(app, proj,
  &[(DevId, BarFormat)])`, which `Action::ExportPdfProject/ExportSvgProject { devs:
  Vec<(DevId, BarFormat)>, … }` call. Single-project dialog: a `dev_bar_format_combo`
  per dev row (`PdfExport.formats`, remembered per project in
  `ExportProjectMemory.formats`; unseen devs start from `UiState.bar_format`), and
  `bar_format_selector(ui, title, &mut fmt) -> bool` (live
  `draw_bar_format_preview` thumbnails) acts as **«applica a tutti»** — it returns
  `true` on any click, even on the already-selected option. Multi-project dialog: the
  same selector, one format for all (`UiState.bar_format`, remembered, **not**
  persisted).
  **Dates below the runs**: the per-dev choice is a `DevBar { fmt, dates_below }`
  (`From<BarFormat>` = no dates; `dates_below()` is false for `Continuous`), so the
  `*_fmt` builders take `&[(DevId, DevBar)]` and `fmt_of` returns `DevBar`;
  `build_pdf`/`build_pdf_selected` take `impl Into<DevBar>`. The dev combo lists
  `DEV_BAR_CHOICES` (5 entries); the multi dialog adds the checkbox
  `UiState.export_dates_below`. `Row.dates_below` → in `page_shapes` each
  `contiguous_runs` run gets start (Monday) / end (Friday, `+DEV_END_OFFSET`) on two
  lines centred under it (`segment_dates`, `SEG_DATE_FONT`), and the right label
  keeps only the percentages (nothing if they are off). Rows are **variable-height**:
  dates rows add `SEG_DATES_H`, and everything scales down together when the page
  would overflow.
- **Test-only wrappers** (`#[cfg(test)]`, the app calls the `*_fmt` / `_selected`
  variants): `build_pdf`, `build_pdf_project`, `build_svg_project`, `project_shapes`.
  The model modules no longer carry `#![allow(unused)]`/`#![allow(dead_code)]`:
  helpers used only by tests are marked `#[cfg(test)]` so dead code shows up as a warning.
- `build_pdf(app, fmt)` — one Gantt page per eligible project (enabled, not closed, has
  start AND end). Dev rows are only those **with** effort, sorted by start date (`order=None`).
- **One PDF writer**: every `build_*_pdf` turns its pages into `Vec<Shape>` and calls
  `pdf_document(title, &pages)` (fonts, `PdfPage`s, save; `None` with no pages).
  `build_pdf`/`build_pdf_selected` share `gantt_pdf(app, bar, keep)`.
- `build_pdf_selected(app, &[ProjectId], fmt)` — same as `build_pdf` but only the given
  projects (still enabled + has start AND end; **closed are allowed** — the caller's
  selection already reflects the view mode), in display order.
- `build_pdf_project(app, proj, ordered_devs, fmt)` — single project, user dev order.
  Devs **with** effort → colored bar; **without** → thin full-width line. Exports even
  with an empty dev list.
- `build_svg_project(app, proj, ordered_devs, fmt)` — same chart as the single-project PDF
  but chart-only (no tripletta/description/date) as an SVG string.
- **Trend PDF** (`build_trend_pdf(app, &[ProjectId])`, **File ▸ Andamento…** →
  `Action::ExportTrend` on `body_projects`): a **line chart of % over time**, **one page
  per project** (with a plottable dev). `trend_page_shapes` draws, for each dev with
  planned > 0 (color = GUI dev bg color): **presunta** as a solid polyline (weekly
  cumulative `effort_up_to(w)/planned`, **from that dev's own first effort week** — no
  0-anchor before it — to the last effort week, **can go past today**) and **dichiarata**
  as a dashed polyline (from `declared_history`, **held to the current week and no
  further**), plus a **black aggregate project pair** (planned-weighted; presunta starts
  at the **first effort in absolute**). X axis = months (only data weeks + today, snapped;
  project start **and** end excluded, so the chart starts at the first data point), Y axis
  = **auto 0..max** (rounded to a multiple of 20 with headroom, so over-budget >100% is
  visible). Includes title (tripletta+name), a solid/dashed style key, a dev-colour
  legend, a red **"today"** line, a **red horizontal 100% reference line** (the rest of
  the Y grid is grey, every 20%), and the same grey footer bar; **no milestone flags**.
  Every polyline **vertex is marked with a dot** (`dot`/`dots` helpers) so the exact
  data points that build each line are visible. Reusable drawing helpers:
  `dashed_seg`/`polyline`/`polyline_dashed`/`dot`/`dots`, `declared_at`.
- Triggering (in `Action::ExportPdf`): the visible set is `body_projects(app,
  view)` (enabled + current Vista mode). If exactly **one** project is visible
  the UI opens `pdf_export_window` (Select All, drag-to-
  reorder via egui `dnd_drag_source`/`dnd_release_payload`, per-dev checkbox); if
  **more than one**, it opens `pdf_multi_export_window` (Select All + per-project
  checkbox) → `Action::ExportPdfSelected` → `build_pdf_selected`; with **none**,
  nothing is exported.

### RON persistence & external changes

`App` (de)serializes to RON. New persisted fields must be `#[serde(default)]` for
backward compatibility. The app watches the file's mtime and, if it changes on disk
while open, either notifies + auto-applies or asks (Mantieni le mie / Ricarica);
see `sync_merge.rs`.

### Git auto-sync (`git_autosync.rs`)

Every save goes through `PjmApp::save_to_disk` (manual `Action::Save` + autosave) or,
on exit-save, an explicit blocking call. If the data file's folder is inside a git
work tree **and the `.ron` is already tracked** (`git ls-files` non-empty), the module
runs `git add -- <file>` → `git commit` (only the `.ron`; skips if nothing changed) →
`git push`. An **untracked** `.ron` is left alone — the program never `git add`s a file
the user hasn't chosen to track. It is **best-effort**: not a repo / untracked file /
no remote / offline never blocks or breaks the on-disk save. A **real failure**
(`add` non eseguibile, `push` fallito) goes through `report`, which logs to stderr
**and** parks the message in `static LAST_ERROR: Mutex<Option<String>>`; the UI drains
it with `take_error()` once per frame (`PjmApp::poll_background_errors`) and turns it
into an error toast — the thread can't touch `UiState` itself.
`commit_and_push` runs on a background thread (single-flight via an `AtomicBool`, so
autosaves can't pile up); `commit_and_push_blocking` runs inline and is used on exit
so the push finishes before the process ends. `GIT_TERMINAL_PROMPT=0` prevents git
from hanging on a credentials prompt. Only the `.ron` is staged — the `.bakN` files
are never committed.
