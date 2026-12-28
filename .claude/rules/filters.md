---
paths:
  - "src/ui/filters.rs"
  - "src/project_utils/**/*.rs"
---

# Filtri, visibilità e stato dei progetti

- **Filtri**: le prime sette voci (Progetti… `Cmd/Ctrl+P`, Workers (dalla settimana
  scorsa)… `Cmd/Ctrl+F`, Workers (tutte le settimane)… `Cmd/Ctrl+Shift+F`,
  Workers (settimana corrente)… `Cmd/Ctrl+G`, Dev… `Cmd/Ctrl+D`, Categorie…
  `Cmd/Ctrl+K`, Anni… `Cmd/Ctrl+Y`) aprono **un'unica dialog** `filters_window`
  (`src/ui/filters.rs`, `UiState.show_filters`) a **cinque colonne** — Workers |
  Progetti | Dev | Categorie | Anni — ognuna con campo di ricerca, Select All ed
  elenco con checkbox. La scorciatoia/voce di menù decide solo quale colonna riceve il
  focus (`UiState.filters_focus: Option<FilterPane>` + `filters_focus_dirty` one-shot;
  helper `open_filters`/`focus_pane`/`toggle_filters`). Ripremuta a dialog aperta, la
  stessa scorciatoia fa il **toggle di Select All** della sua colonna
  (`*_filter_toggle_all`), applicato agli elementi **attualmente elencati** (rispetta la
  ricerca); `Shift+…` deseleziona tutto senza aprire (**tranne `Shift+F`**, che è
  la modalità «tutte le settimane»). **`Cmd/Ctrl+J`** →
  `reset_all_filters(app, state, actions)`: rimette `worker_filter`/`dev_filter`/
  `category_filter`/`year_filter` a `None` (il criterio anno resta), rimette `worker_filter_mode` a `Recent`, svuota le ricerche e riabilita tutti
  i progetti, **di qualunque stato** (`Action::SetProjectEnabled`, che non marca il file come
  modificato). È **idempotente**: ripremuto non deseleziona nulla. Dettagli per colonna:
  - **Workers** — elenca solo i worker con `Worker.show_in_find` true (default true; la
    visibilità nel footer non conta); accanto a ogni nome il conteggio progetti
    `N/Aperti - M/Chiuso` via `worker_project_counts(app, mode)` = progetti
    distinti in cui il worker è **assegnato** (anche a effort 0 — conta l'assegnazione,
    non le ore), split per `is_closed`, ignora vista/filtri.
    **Modalità** `UiState.worker_filter_mode: WorkerFilterMode` (`mod.rs`, non
    persistita, tre `radio_value` in cima alla colonna con `label()`/`hint()`):
    `Recent` (**default**, Ctrl+F, user's request) = un **dev** compare solo se un
    worker selezionato è assegnato (anche a effort 0) da `recent_filter_start()` =
    settimana corrente − 1 in poi (`dev_worker_since`, filtro sui dev in
    `project_layout`; progetto senza dev rimasti ⇒ nascosto; dentro il dev le righe
    restano su tutte le settimane); `AllTime` (Ctrl+Shift+F, il vecchio Ctrl+F) =
    qualunque settimana; `CurrentWeek` (Ctrl+G) = gate sul **progetto** con
    `project_worker_in_current_week`. Le tre scorciatoie passano da
    `worker_filter_shortcut(state, mode)`: dialog chiusa ⇒ la apre in quella
    modalità; aperta in un'altra ⇒ commuta soltanto; nella stessa ⇒ toggle di
    Select All. `Shift+G` deseleziona ancora. Il menù ha una voce per modalità.
    `project_layout` (unica sorgente di grid+left_column) prende il `mode`. Tests
    `worker_filter_modes_pick_projects_and_devs_by_time`,
    `ctrl_f_shift_f_and_g_pick_the_worker_filter_mode`.
  - **Progetti** — visibilità enable/disable + ricerca/salto per tripletta (click sulla
    tripletta o Invio → `jump_to_project`, chiude la dialog e azzera la ricerca).
    Elenca solo i progetti il cui stato è nella vista corrente
    (`state.project_view.shows(status)`); la spunta vale per ogni stato. Accanto alla
    tripletta, piccolo e `text_dim()`, lo stato (`ProjectStatus::label`). Test
    `filters_project_list_follows_the_view_and_hides_any_status`.
  - **Dev** — `UiState.dev_filter: Option<HashSet<DevId>>`: mostra solo i progetti in cui
    un dev selezionato ha **almeno un worker assegnato** (`SingleDev::has_any_worker()`,
    anche a effort 0; resta escluso il dev mai compilato) e, dentro il progetto,
    **solo quei dev**.
    Predicato unico `dev_shown(app, proj, dev, &dev_filter)` applicato in
    `project_layout`; si combina in **AND** col filtro worker e, come quello, comprime
    l'header progetto alla sola tripletta (`filter_active`). Non persistito.
  - **Categorie** — `UiState.category_filter: CategoryFilter` =
    `Option<HashSet<Option<CategoryId>>>` (la voce `None` del set è «Senza
    categoria», prima in elenco). Predicato `category_shown(app, proj, &f)`,
    raccolto in `ProjectFilter` (vedi Anni), quindi vale anche per gli elenchi di
    export. Agisce sul **progetto intero**: non
    entra in `filter_active` (header completo) e non nasconde progetti senza dev.
    Indipendente dal selettore categoria del footer (`selected_category`, totali-anno).
    Non persistito.
  - **Anni** — `UiState.year_filter: YearFilter` = `Option<HashSet<i32>>` (anni da
    `available_years`: date di inizio/fine dei progetti) + `UiState.year_criterion:
    YearCriterion { Starts (default), Ends, Within }` scelto con radio nella colonna.
    `year_shown(app, proj, &f, crit)`: passa se il criterio vale per **almeno un**
    anno del set; `Within` = inizio e fine nello **stesso** anno; manca la data
    richiesta ⇒ nascosto. Tutti gli anni spuntati ⇒ `None` (filtro spento, qualunque
    criterio). Categoria + anno formano **`ProjectFilter { category, years,
    criterion }`** (`ProjectFilter::from_state(state)`, `.shows(app, proj)`), l'unica
    regola a livello progetto passata a `project_layout` **e** a
    `body_projects(app, view, &pf)`: agisce sul progetto intero (header completo,
    fuori da `filter_active`). Non persistiti.

  Restano finestre a sé: Milestone… (manager),
  Worker (visibilità e ghost)… (`worker_visibility_window`, titolo «Worker»,
  `UiState.show_worker_visibility` + `worker_visibility_search`; ha assorbito la
  vecchia «Ghost worker…»: **tutti** i worker, indipendente da
  hide_in_footer/show_in_find/filtro — unico punto sempre raggiungibile per il
  ghost —, ricerca, tre colonne di spunte; Select All in intestazione sui worker
  elencati solo per Footer ed Elenchi; **Ghost** → `Action::SetWorkerGhost`; **Footer** →
  `Action::SetWorkerHiddenInFooter` → `Workers::set_hidden_in_footer` (scrive
  `hide_in_footer: None` quando visibile) ed **Elenchi** →
  `Action::SetWorkerShownInFind` → `Workers::set_shown_in_find`; entrambi
  ritornano `bool` e marcano il file solo se cambiano; «(nascosto)» in grigio accanto al nome se
  `is_archived`, cioè entrambi spenti),
  Dev nei totali… (`dev_totals_window`, `UiState.show_dev_totals`: **tutti** i dev con
  spunta + Select All → `Action::SetDevHiddenInTotals` → `Devs::set_hidden_in_totals`;
  `Dev.hide_in_totals`, `#[serde(default, skip_serializing_if = "is_false")]`,
  persistito: il dev sparisce **solo** dal riquadro in basso a sinistra del footer —
  riga e somma «Totale», via `Devs::list_in_totals` usato sia per l'altezza in
  `footer` sia in `draw_left_footer` — e resta ovunque altrove; anche tasto destro
  sul nome dev nel footer ▸ «Nascondi dai totali»; unico punto per rimetterlo è la
  finestra),
  Stato progetti… (`closed_filter_window`, voce rinominata da «Closed…»): una combo
  per progetto **Attivo / On-Hold / Closed** → `Action::SetProjectStatus` →
  `Projects::set_status`. **On-hold** = `ProjectStatus::OnHold` in
  `project.rs`: salvato come `closed: Some(true)` **più** `on_hold: true`
  (`#[serde(default, skip_serializing_if = "is_false")]`), quindi `is_closed()` è
  vero e si comporta in tutto da chiuso (le versioni vecchie lo leggono chiuso);
  `set_closed` azzera sempre `on_hold`, `status()`/`set_status()` lo gestiscono.
  Cambia solo l'etichetta nella matrice («on-hold» invece di «chiuso»/«closed»).
  **Gotcha**: la finestra si chiude col click fuori, ma il menu di una combo è un
  livello a sé e la scelta di una voce chiude il menu **nello stesso frame**: il
  controllo usa `Popup::is_any_open` **o** il flag del frame precedente
  `closed_filter_popup_was_open` (test
  `status_combo_sets_on_hold_and_keeps_the_window_open`, che con il solo controllo
  sul frame corrente fallisce).

## Vista e filtro worker nel corpo

- **Worker filter active** → `draw_project_info` shows **only the tripletta** (other
  info hidden so it adds no height); projects with no matching workers disappear.
- **Project view mode** (`UiState.project_view: ProjectViewMode` — `Open`/`OnHold`/
  `OpenOnHold`/`All`, default `Open`, **not persisted**; menu Vista +
  `Cmd/Ctrl+1`/`2`/`3`/`4`; there is no closed-only view) filters
  which projects the central body shows, on top of the worker filter. The predicate
  `project_in_body(app, view, proj)` is the single rule (used by `project_layout` and
  `body_projects`) = `view.shows(status) && enable`: `ProjectViewMode::shows` maps
  `Open` → Active, `OnHold` → OnHold, `OpenOnHold` → not Closed, `All` → any.
  `enable` («Filtri ▸ Progetti…», not persisted) applies to **every status**: changing
  status (`Project::set_closed`/`set_status`) resets it to `true`, and loading/merging
  calls `Projects::reset_enable` (all visible). Tests `body_projects_respects_view_mode_and_closed`,
  `ctrl_1_to_4_switch_the_project_view`.
  `body_projects(app, view)` returns that set (ignoring the worker filter) and drives
  the PDF/SVG/minuta project lists so they match what's on screen. **Closed projects
  always render grayscale**: `grid`/`left_column` call
  `set_bw_mode(state.bw_mode || is_closed(proj))` per project and restore after.
