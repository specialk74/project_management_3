---
paths:
  - "src/undo_diff.rs"
  - "src/ui/swap.rs"
---

# Menu Modifica: undo/redo, scambia e cancella worker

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
