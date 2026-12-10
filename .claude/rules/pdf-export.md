---
paths:
  - "src/pdf_export.rs"
  - "src/ui/export.rs"
---

# PDF / SVG export, Report, Minuta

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
  **Dates on/off per dev** (single-project dialog only): checkbox «Date» on each dev
  row → `DevBar.show_dates` (`DevBar::new` / `Default` = on, `with_dates(bool)`;
  remembered with `formats`; the format combo and «applica a tutti» keep it) →
  `Row.show_dates`. Off = no dates anywhere: `dates_below()` is false (normal row
  height), `date_pct_label` returns only the percentages (or nothing), for
  `OffWindow` rows too. Tests `dates_can_be_hidden_per_dev`,
  `pdf_export_window_has_the_dates_checkbox_per_dev`.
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

## Report e Minuta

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
