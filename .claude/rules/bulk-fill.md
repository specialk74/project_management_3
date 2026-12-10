---
paths:
  - "src/ui/dialogs.rs"
  - "src/ui/grid.rs"
---

# Bulk fill, automatic effort, clearing effort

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
