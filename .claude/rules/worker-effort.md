---
paths:
  - "src/ui/worker_effort.rs"
  - "src/worker_effort.rs"
---

# Effort per worker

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
