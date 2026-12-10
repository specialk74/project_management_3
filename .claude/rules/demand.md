---
paths:
  - "src/ui/demand.rs"
  - "src/demand.rs"
---

# Domanda e capacità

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
