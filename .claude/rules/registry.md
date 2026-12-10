---
paths:
  - "src/ui/registry.rs"
  - "src/app.rs"
  - "src/categories.rs"
  - "src/priorities.rs"
  - "src/workers_utils/**/*.rs"
  - "src/dev_utils/**/*.rs"
---

# Worker, dev, categorie, priorità; clona progetto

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
  and the pies filter on it (see `matrix.md` / `pies.md` in `.claude/rules/`). Tests
  `priorities_default_round_trip_usage_and_validate`,
  `priority_row_opens_the_choice_and_sets_the_priority`.
