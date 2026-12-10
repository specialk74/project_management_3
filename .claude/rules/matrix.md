---
paths:
  - "src/ui/matrix.rs"
  - "src/worker_matrix.rs"
---

# Matrice progetti × worker

The filter combos (`TickCombo`, in `src/ui/matrix.rs`) are described in `.claude/rules/pies.md`.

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

**Priority**: `worker_matrix::build_filtered(…, cats, statuses, pris)` (last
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
