---
paths:
  - "src/ui/grid.rs"
  - "src/ui/footer.rs"
  - "src/ui/toolbar.rs"
  - "src/project_utils/**/*.rs"
  - "src/single_dev_utils/**/*.rs"
---

# Grid, header and footer

## Drawing

- **`draw_dev_cells` is only the column-loop orchestrator** (~165 lines): each case of
  a column lives in a **private** helper of `grid.rs` (not re-exported) —
  `draw_year_end_cell`, `milestones_in_group` + `draw_milestone_strip` (the milestone /
  «Sposta» context menu, tooltip-only when `merged`), `draw_compact_bar`,
  `draw_cumulative_row`, `draw_merged_cell`, and the two branches of a worker cell,
  `draw_cell_editor` (keyboard, autocomplete, copy/paste, caret) and `draw_cell_static`
  (colors, click → editing, right-click → note / bulk fill). The cell helpers take a
  `CellCtx { proj, dev, week, row }` instead of four loose parameters. All the rects are
  derived from the column's `col_rect`, so the geometry stays in one place.

- **Viewport culling in the grid**: `grid` skips `draw_dev_cells` for dev blocks
  outside `ui.clip_rect()` (+ `CULL_MARGIN` = one column) and `draw_dev_cells` skips
  week columns outside it — but still adds their `week_total` to `running`, because
  the cumulative row sums every week from the left. The block/column holding the
  open `Editing` cell is **always** drawn (an editor that stops being drawn loses
  focus and would commit by itself). The left column is not culled (it has
  editable fields and is per-dev, not per-week). Tests
  `grid_skips_offscreen_columns_but_keeps_the_cumulative`,
  `grid_keeps_drawing_the_cell_being_edited_when_scrolled_away`.

## Cells, highlight, footer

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
  label — gated by the export checkbox, see **Ghost in export** in `.claude/rules/pdf-export.md`;
  (4) the trend PDF draws the incoming presunta segment + dot **red and thicker** for
  a ghost week.

- **Archived worker with work ahead** (`Workers::is_archived` = «Nascosto», both
  Footer and Elenchi off; **not** `is_hidden_in_footer` alone): with effort>0 from
  `state.this_week` on, the dev name (`SingleDev::has_worker_matching_from`) and those
  cells blink **red**; red beats the ghost purple. GUI only, exports unchanged. All
  alarm blinks share `alarm_blink(ui)` (same phase, requests the repaint). Test
  `hidden_worker_with_work_ahead_blinks_red`.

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

## Remains, notes, progress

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
  PDF/SVG (see «Progress % in export» in `.claude/rules/pdf-export.md`). The declared value is stored as a **dated history**
  `SingleDev.declared_history: Vec<DeclaredPoint{week, pct}>`: `set_declared_pct(week,
  pct)` records it for the **current week** (`current_week_id()`) — one entry per week
  (same week overwrites), no-ops when unchanged (returns `bool`, so the handler only
  `mark_changed()`s on a real change); `declared_pct()` returns the latest (or 0).
  **Not backward compatible**: the old `declared_pct: u8` RON field was removed — old
  files still load (unknown field ignored) but their previous declared value is
  discarded (history starts empty). `declared_history()` exposes the series for the
  planned dev/project progress **trend PDF** (to be built next).

## Zoom and year boundary

- **Zoom (merge weeks)** → merged columns are **read-only**, sum effort, hide worker
  names (per dev: cumulative row + one summed cell); milestones/start/end stay
  visible; a group never crosses the year boundary. Only in non-compact view.
- **Year boundary**: `Col::YearEnd` canary column shows per-dev missing hours and a
  project total (`T:…`) for projects straddling the year.
