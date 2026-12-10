---
paths:
  - "src/ui/pies.rs"
  - "src/worker_pies.rs"
---

# Torte dev/categorie per worker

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
