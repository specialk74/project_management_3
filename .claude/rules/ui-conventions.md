---
paths:
  - "src/ui/**/*.rs"
  - "src/ui_style.rs"
  - "src/main.rs"
---

# UI conventions (egui, theme, windows, toasts)

## Module mechanics of `src/ui/`

- **Module mechanics** (mechanical split, verified by the compiler): only free **functions**
  moved to submodules (plus `apply.rs`, an `impl PjmApp` block); every shared **type/enum/const stays in `mod.rs`**. Submodules do
  `use super::*` (so they see the core's items and, since the top-of-file crate imports were
  made `pub(crate) use`, the external types too); `mod.rs` re-exports each submodule with
  `pub(crate) use <m>::*` so the parent and siblings can call moved fns. Moved fns are
  `pub(crate)`, as are the types they expose (`Action`/`Col`/`ProjLayout`/… — otherwise
  `private_interfaces` warns). Note the `include_str!` for the manual is `../../docs/…` now.

## Theme and colors (`ui_style.rs`)

- Colors that depend on the theme are **functions**, not consts: `bg()`, `text()`,
  `text_dim()`, `text_faint()`, `row_even()`, `row_alt()`, `strip_bg()`,
  `strip_border()`, plus footer semantics `ok_green()`, `zero_yellow()`,
  `override_brown()`. They read a `DARK_THEME` thread-local set once per frame by
  `set_dark_theme(dark)`.
- Accent constants (e.g. `EFFORT_ORANGE`, `START_BG`, `DEADLINE_BG`, `CANARY`) stay
  theme-independent. **Text drawn on the always-yellow canary column must be
  `Color32::BLACK`**, not `bg()`.
- `g(color)` applies the B/W (grayscale) transform when B/W mode is on (`set_bw_mode`
  per frame). Wrap accent colors in `g(...)`; theme functions already return final
  colors.
- **Current week** — a **bright green border** (`THIS_WEEK_GREEN` `#00E676`,
  `THIS_WEEK_BORDER_W` 5 px, `this_week_border()` = `g(…)`), **no tint**: a
  coloured column was confused with milestone columns. The column rect comes from
  `week_col_rect(cols, cw, left, top, bottom, state.this_week)` and is outlined by
  `paint_this_week_border(ui, r, top, bottom)` (`mod.rs`; strips inside the
  column, sides always) **after** everything else in each piece: header
  (`toolbar.rs`, closed on top), `grid` (after the project loop, whole height,
  over closed projects too) and `draw_right_footer` (closed at the bottom), so the
  three form one frame. Test `current_week_has_a_green_border_in_header_grid_and_footer`.
  Same border in **Saturazione** (header date row closed on top in
  `draw_saturation_header`, body closed at the bottom after the `sat_grid`, both
  via `sat_col_rect` = column ± half `SAT_GAP`; `heat_cell` no longer has a green
  stroke, only the orange `selected` one) and **Effort per worker**
  (`draw_worker_table`, from the day row to Totale, closed on both ends, painted
  last; GUI only, not the PDF). Tests
  `current_week_has_the_green_border_in_header_and_body`,
  `current_week_has_the_green_border`. Both windows use the thinner
  `THIS_WEEK_BORDER_THIN_W` (2 px) via `paint_this_week_border_w`: their columns
  are narrow (32 / 24 px) and 5 px covered the cells.
  The old file field `week_color` was **removed** (old files still load: unknown
  field ignored, dropped on the next save; test `old_week_color_field_is_ignored`).
- **Month tint on the date rows** — a file-only setting: `App.month_colors`
  (`Vec<String>` of 12 `"#RRGGBB"`, Jan→Dec, always serialized) →
  `App::month_colors_rgb() -> [u32; 12]` (**per-month** fallback to
  `MONTH_COLORS_DEFAULT`, so a short or partly broken list keeps the other months;
  `validate` reports the bad entries) → `set_month_colors(...)` once per frame →
  `month_tint(month)` = `g(month_color(m))` at the strength of `App.month_tint_pct`
  (0–100, default `MONTH_TINT_PCT_DEFAULT` = 60, clamped by `set_month_tint_pct`, also
  set once per frame; out-of-range is reported by `validate`). Both the header cell
  (`toolbar.rs`) and the footer's date row (`footer.rs`) paint it with the shared
  `paint_month_tint(ui, cell, ws)` (`mod.rs`), **under** the current-week tint.
  A week is **5 parts** (Mon–Fri, `MONTH_BAND_DAYS`): `month_bands(ws)` groups those
  days by month and returns `(month, from, to)` fractions, so a week straddling two
  months is drawn as two bands sized by the days each month owns (a month change on
  Sat/Sun leaves one band); on merged (zoom) columns the group's weeks are concatenated
  and the fractions span the whole cell. Because the tint can be strong,
  `paint_month_tint` returns the background of the band **at the cell centre** (under
  the label), rebuilt with `blend(base, over)` (`Color32` is **premultiplied**, so
  `over`'s components are added to the attenuated `base`); the date is then drawn with
  `contrast_text(...)` instead of `text()`.
- Theme is resolved at the top of `PjmApp::ui()` from `UiState.theme_pref`
  (`Auto`/`Light`/`Dark`); `Auto` reads `ctx.system_theme()`. egui's own `Visuals`
  are set to match so menus/popups/text-edits follow the theme too.

## egui API conventions

Don't reintroduce deprecated egui APIs (now 0.38). To
close a menu from one of its items use `ui.close_kind(egui::UiKind::Menu)` (what the
old `close_menu()` did; `ui.close()` closes the *nearest* closable, which can be just
a submenu); panels are `egui::Panel::{left,right,top,bottom}` with
`exact_size`/`default_size` and `.show(ui, …)` (`show_inside` was renamed); the
toolbar uses `egui::MenuBar::new().ui(…)`; a non-scrollable synced `ScrollArea` uses
`.scroll_source(ScrollSource::NONE)`; `ctx.content_rect()`, `Button::selectable`,
`ui.scope_builder`.

**egui 0.37 specifics** (upgraded from 0.34, item A8 of `REVISIONE_CODICE.md`; now on
**egui 0.38** + **jiff 1.0**, item A16 — version bump only, no code change, everything
below still holds; `egui_extras` 0.38's date-picker exposes jiff 1.x types in its API, so the two move
together):
- Ids: `egui::Id::unique(…)` (what `Id::new` was) for absolute ids
  (`ui.interact`, `Window::id`, `Area::new`); `ui.scope_id()` (was `ui.id()`) as
  parent for `.with(…)`. A generic "salt" parameter must be `impl Hash + Debug`.
- Scroll offsets: `out.state.clamped_offset()` (the `offset` field is private).
  **Rubber-band overscroll is turned off** at startup
  (`style.spacing.scroll.kinetic.rubber_band = false` in `PjmApp::new`): header,
  footer and left column follow the grid's offset and would drift during a bounce.
- Fonts: egui 0.37 no longer loads the symbol/emoji fonts by default; `Cargo.toml`
  enables `egui`'s `monochrome_emoji_fonts` (direct `egui` dependency only for that
  feature). «✕» (U+2715) is in **no** egui font — use «✖». The test
  `every_ui_symbol_is_renderable` scans the string literals of `src/ui/*.rs` and
  fails on any non-drawable character.
- **Drag-to-scroll everywhere**: the user scrolls every view by pressing a mouse
  button (usually the right one) on the content and dragging, horizontally and
  vertically. egui 0.37 made content dragging touch-screen-only by default
  (`DragScroll::OnTouch`), so every user-facing `ScrollArea` uses
  `.scroll_source(drag_scroll())` (`mod.rs`: bar + wheel + `DragScroll::Always`).
  Only the synced followers (header, footer, grid's left column, saturation's
  fixed column/header) don't. **Every new `ScrollArea` must use `drag_scroll()`.**
  The compare window pans with its own background drag (`compare.rs`). Test
  `right_drag_scrolls_the_grid_both_ways` (fails with egui's default).
- **GPU on Windows**: `main.rs` calls `prefer_low_power_gpu(&mut native_options,
  env_set)` only under `#[cfg(windows)]`: `wgpu_options.wgpu_setup` →
  `PowerPreference::LowPower` unless `WGPU_POWER_PREF` is set. On a hybrid laptop
  (NVIDIA RTX 2000 Ada + iGPU) the default `HighPerformance` made drag-scrolling
  stutter with egui 0.37 (cross-adapter presentation); the user confirmed
  `WGPU_POWER_PREF=low` fixes it. The function compiles and is tested on every OS
  (`low_power_gpu_unless_the_env_var_decides`); only the call is Windows-only, and
  there is no Windows target installed here, so that one line is not compiled locally.
- `TextEdit::align(Align2)` replaces `horizontal_align`.
- Tests run frames with `ctx.run_ui_test(input, |ui| …)` (`test_util::RunUiTest`):
  it clears `textures_delta`, otherwise a dropped `FullOutput` panics in debug
  («Dropped TexturesDelta with N unapplied deltas»).

## Dialogs / windows

**Project lists show at most 15 rows** (`MAX_VISIBLE_PROJECTS`), then scroll: every
project list's `ScrollArea` uses `project_list_max_height(ui, key)` = 15 × the row
pitch measured on the previous frame by `remember_project_rows(ui, key, top, rows)`
(the pitch depends on the row widget — checkbox, combo — and the font). Applied to
`project_checklist` (Esporta multi, Minuta, Report), Filtri ▸ Progetti, Stato
progetti and Confronta. `project_checklist` also leaves room for the controls
**below** it, measured by `checklist_dialog_end(ui)` (call it last in the dialog's
content, same `ui`), so on a small screen «Esporta PDF…» stays on screen (tests
`project_checklist_shows_at_most_15_projects`,
`multi_export_button_stays_on_a_small_screen`). New project lists should follow it.
The same mechanism, via `rows_max_height(ui, key, rows)`, caps the dev and milestone
lists of the single-project `pdf_export_window` at `MAX_VISIBLE_EXPORT_ROWS` (10)
each (still also capped at 30% of the screen; test
`pdf_export_window_lists_show_at_most_10_rows`).

Each modeless window is a `fn xxx_window(ctx, …)` guarded by a `UiState` field and
called from the windows block in `ui()`. **Saturazione, Matrice, Torte and Effort
per worker are real OS windows**: their body goes through `os_window(ctx, key,
title, size, |ui| …) -> bool` (`mod.rs`, `ctx.show_viewport_immediate` +
`CentralPanel`; returns false on the OS close button → `show_* = false`). With
`ViewportClass::EmbeddedWindow` (tests, backends without viewports) egui draws
an inner `Window` instead, so the UI tests keep working unchanged. Immediate =
same frame and same `&App`/`&mut UiState` as before (no `Arc`). The worker
pickers `matrix_select_window`/`pies_select_window` are called **inside** their
viewport body (otherwise they'd pop up in the main window). Main-window
shortcuts only fire while the main window has focus. Examples: `dev_manage_window`
(`state.dev_manage`), `pdf_export_window` (`state.pdf_export`), `help_window`
(`state.show_help`), `filters_window` (dialog unica dei filtri), `milestone_manager_window`,
`move_dialog_window`, `popup_window` (single `Popup` enum for tripletta/start/end/
category/worker-max/etc.).

## Notifiche in-app (toast) — `src/ui/toasts.rs`

L'**unico** canale per riportare all'utente esiti ed errori; ha sostituito sia gli
`eprintln!` (invisibili) sia il vecchio `UiState.external_notice` in toolbar.

- Tipi in `mod.rs`: `ToastLevel { Info, Success, Warning, Error }` (con `icon()`,
  `color()`, `ttl()`) e `Toast { level, text, born: Instant }`; stato
  `UiState.toasts: Vec<Toast>`, cap `MAX_TOASTS` (5, escono le più vecchie).
- API: `state.toast_ok / toast_info / toast_warn / toast_error` (e `toast(level, …)`).
  Un testo **già presente** non crea un duplicato: rinfresca `born` (un `git push`
  che fallisce a ogni autosave non impila copie).
- Solo `Error` è **sticky** (`ttl() == None`, si chiude con ✖); gli altri livelli
  scadono da soli. `toasts_layer(ctx, state)` (ultima chiamata del blocco finestre in
  `ui()`) fa scadere, disegna in `Align2::RIGHT_BOTTOM` su `Order::Foreground` e
  chiama `request_repaint_after` sulla scadenza più vicina.
- Sorgenti collegate: `App::save` ora ritorna `Result<(), String>` e
  `PjmApp::save_to_disk` ritorna `bool` (**solo un salvataggio riuscito** azzera
  `changed`/`sync_baseline`; in uscita un errore **annulla la chiusura**);
  `save_export_dialog` (usata da `save_pdf_dialog`/`save_svg_dialog`/`save_md_dialog`)
  notifica successo col nome file o errore; gli export senza risultato usano
  `toast_warn`. Gli errori del **thread git** passano da
  `git_autosync::report` → `static LAST_ERROR: Mutex<Option<String>>` →
  `git_autosync::take_error()`, prelevato una volta per frame da
  `PjmApp::poll_background_errors`.
- Restano **modali** (non toast) gli errori bloccanti di caricamento:
  `UiState.load_error` + `load_error_window` (Apri…, Confronta…, validazione schema).
- Colori in `ui_style.rs`: `error_red()`, `warn_amber()`, `info_blue()`, `toast_bg()`
  (+ `ok_green()` già esistente), tutti theme-aware e passati per `g(...)`.
