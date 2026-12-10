---
paths:
  - "src/effort_csv.rs"
  - "src/view_csv.rs"
  - "src/powerbi.rs"
  - "src/powerbi_report.rs"
---

# CSV e Power BI

## CSV delle viste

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

## CSV della matrice effort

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

## Power BI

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
