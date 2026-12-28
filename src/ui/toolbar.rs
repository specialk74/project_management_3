//! (estratto da `ui.rs` — vedi miglioramento #16)

use super::*;

/// Riga "campo di testo + bottone +<label>" usata nel menù "Aggiungi" e nel
/// menù contestuale della griglia. Chiama `on_submit` col nome (non vuoto) alla
/// pressione di Invio o del bottone e svuota il campo; la tendina resta aperta
/// per inserimenti multipli. Ritorna la `Response` del campo di testo (serve ai
/// test per cliccarci dentro).
pub(crate) fn add_field(
    ui: &mut egui::Ui,
    label: &str,
    hint: &str,
    value: &mut String,
    mut on_submit: impl FnMut(String),
) -> egui::Response {
    ui.horizontal(|ui| {
        let e = ui.add(
            egui::TextEdit::singleline(value)
                .hint_text(hint)
                .desired_width(140.0),
        );
        let submit = (e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            || ui.button(format!("+ {label}")).clicked();
        if submit && !value.is_empty() {
            on_submit(std::mem::take(value));
        }
        e
    })
    .inner
}

pub(crate) fn toolbar(
    ui: &mut egui::Ui,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    egui::MenuBar::new().ui(ui, |ui| {
        // ── File ─────────────────────────────────────────────────────────────
        ui.menu_button("File", |ui| {
            if ui.button("Salva").clicked() {
                actions.push(Action::Save);
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui.button("Apri…").clicked() {
                actions.push(Action::Open);
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui
                .button("Confronta/Importa progetto…")
                .on_hover_text(
                    "Confronta i progetti con un altro file .ron e importa i dev scelti",
                )
                .clicked()
            {
                actions.push(Action::OpenCompare);
                ui.close_kind(egui::UiKind::Menu);
            }
            ui.separator();
            if ui.button("Esporta…").clicked() {
                actions.push(Action::ExportPdf);
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui
                .button("Andamento…")
                .on_hover_text("PDF dell'andamento nel tempo di % presunta e dichiarata, una pagina per progetto")
                .clicked()
            {
                actions.push(Action::ExportTrend);
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui.button("Minuta…").clicked() {
                // Apre la dialog con i progetti del corpo centrale (abilitati +
                // modalità Vista corrente) preselezionati.
                state.minuta = Some(MinutaState {
                    entries: body_projects(app, state.project_view, &ProjectFilter::from_state(state))
                        .into_iter()
                        .map(|id| (id, true))
                        .collect(),
                    only_current: true,
                    only_with_notes: true,
                    worker_notes: false,
                });
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui
                .button("Report…")
                .on_hover_text(
                    "PDF di riepilogo dei progetti scelti: dati del progetto, avanzamento \
                     e ore stimate/usate/mancanti di ogni dev",
                )
                .clicked()
            {
                // Progetti del corpo centrale (abilitati + Vista corrente)
                // preselezionati, come nella minuta.
                state.report = Some(ReportState {
                    entries: body_projects(app, state.project_view, &ProjectFilter::from_state(state))
                        .into_iter()
                        .map(|id| (id, true))
                        .collect(),
                });
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui
                .button("Esporta CSV…")
                .on_hover_text(
                    "Matrice effort in CSV per Excel e tabelle pivot: una riga per cella \
                     (progetto, categoria, priorità, stato, dev, worker, settimana, ore, nota)",
                )
                .clicked()
            {
                // Come il report: progetti del corpo centrale preselezionati,
                // opzioni dell'ultima volta.
                state.csv_export = Some(CsvExportState {
                    entries: body_projects(app, state.project_view, &ProjectFilter::from_state(state))
                        .into_iter()
                        .map(|id| (id, true))
                        .collect(),
                    choices: state.csv_choices.unwrap_or_else(CsvChoices::initial),
                });
                ui.close_kind(egui::UiKind::Menu);
            }
            let mut powerbi = app.powerbi_export;
            if ui
                .checkbox(&mut powerbi, "Esporta per Power BI a ogni salvataggio")
                .on_hover_text(format!(
                    "A ogni salvataggio riscrive i CSV delle viste (effort, matrice, torte, \
                     effort per worker, saturazione, domanda e capacità), sempre con lo \
                     stesso nome, nella cartella:\n{}\nPeriodo: tutta la griglia; nessun \
                     filtro delle finestre.",
                    crate::powerbi::folder_for(&state.current_file).display()
                ))
                .changed()
            {
                actions.push(Action::SetPowerBiExport(powerbi));
            }
            ui.separator();
            if ui.button("Esci").clicked() {
                // Richiede la chiusura: se ci sono modifiche non salvate,
                // `handle_exit` intercetta e mostra la conferma; altrimenti esce.
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                ui.close_kind(egui::UiKind::Menu);
            }
        });

        // ── Modifica ─────────────────────────────────────────────────────────
        ui.menu_button("Modifica", |ui| {
            let undo = egui::Button::new("Annulla").shortcut_text("Cmd/Ctrl+Z");
            if ui.add_enabled(state.undo.can_undo(), undo).clicked() {
                actions.push(Action::Undo);
                ui.close_kind(egui::UiKind::Menu);
            }
            let redo = egui::Button::new("Ripeti").shortcut_text("Cmd/Ctrl+Shift+Z");
            if ui.add_enabled(state.undo.can_redo(), redo).clicked() {
                actions.push(Action::Redo);
                ui.close_kind(egui::UiKind::Menu);
            }
            ui.separator();
            if ui.button("Scambia worker…").clicked() {
                state.swap_worker = Some(SwapWorker::default());
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui.button("Cancella worker dai progetti…").clicked() {
                state.remove_worker = Some(RemoveWorker::default());
                ui.close_kind(egui::UiKind::Menu);
            }
        });

        // ── Aggiungi ─────────────────────────────────────────────────────────
        // I campi di testo restano nel menù: non chiudiamo la tendina dopo un
        // inserimento, così si possono aggiungere più elementi di seguito.
        // Con il comportamento predefinito (`CloseOnClick`) un click su una
        // casella di testo interna chiuderebbe subito la tendina, impedendo di
        // digitare: usiamo `CloseOnClickOutside` così i click sui campi e sui
        // bottoni "+ …" la lasciano aperta.
        egui::containers::menu::MenuButton::new("Aggiungi")
            .config(
                egui::containers::menu::MenuConfig::new()
                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
            )
            .ui(ui, |ui| {
                if ui.button("+ Progetto").clicked() {
                    actions.push(Action::NewProject);
                    ui.close_kind(egui::UiKind::Menu);
                }
                if ui.button("Clona progetto…").clicked() {
                    state.clone_project = Some(CloneProject::default());
                    ui.close_kind(egui::UiKind::Menu);
                }
                if ui.button("Worker, dev e categorie…").clicked() {
                    state.show_registry = true;
                    ui.close_kind(egui::UiKind::Menu);
                }
                if ui.button("Regole di automazione…").clicked() {
                    state.show_rules = true;
                    ui.close_kind(egui::UiKind::Menu);
                }
                ui.separator();

                add_field(
                    ui,
                    "Worker",
                    "Nome worker…",
                    &mut state.new_worker,
                    |name| {
                        actions.push(Action::AddWorker(name));
                    },
                );
                add_field(ui, "Dev", "Nome dev…", &mut state.new_dev, |name| {
                    actions.push(Action::AddDev(name));
                });
                add_field(
                    ui,
                    "Categoria",
                    "Nome categoria…",
                    &mut state.new_category,
                    |name| actions.push(Action::AddCategory(name)),
                );
                add_field(
                    ui,
                    "Priorità",
                    "Nome priorità…",
                    &mut state.new_priority,
                    |name| actions.push(Action::AddPriority(name)),
                );
                // Milestone: prima si sceglie il tipo (traguardo / trigger di
                // evento), poi il nome. La scelta resta per l'inserimento
                // successivo, comodo per creare più trigger di fila. Qui serve
                // il sottomenù e non la combo: vedi `milestone_kind_combo`.
                milestone_kind_submenu(ui, &mut state.new_milestone_kind);
                // …e le categorie di stampa (Internal e/o External), che
                // decidono in quale PDF la milestone comparirà.
                milestone_categories_submenu(ui, &mut state.new_milestone_categories);
                let kind = state.new_milestone_kind;
                let categories = state.new_milestone_categories.clone();
                add_field(
                    ui,
                    "Milestone",
                    "Nome milestone…",
                    &mut state.new_milestone,
                    |name| actions.push(Action::CreateMilestone(name, kind, categories.clone())),
                );
            });

        // ── Filtri ───────────────────────────────────────────────────────────
        ui.menu_button("Filtri", |ui| {
            // Le tre voci aprono la STESSA dialog unica ("Filtri"): cambia solo
            // la colonna che riceve il focus. La spunta segnala il filtro attivo.
            if ui.button("Progetti…  (⌘/Ctrl+P)").clicked() {
                toggle_filters(state, FilterPane::Projects);
                ui.close_kind(egui::UiKind::Menu);
            }
            let filter_on = state.worker_filter.is_some();
            for (mode, text) in [
                (WorkerFilterMode::Recent, "Workers (dalla settimana scorsa)…  (⌘/Ctrl+F)"),
                (WorkerFilterMode::AllTime, "Workers (tutte le settimane)…  (⌘/Ctrl+Shift+F)"),
                (WorkerFilterMode::CurrentWeek, "Workers (settimana corrente)…  (⌘/Ctrl+G)"),
            ] {
                if ui.selectable_label(filter_on && state.worker_filter_mode == mode, text).clicked() {
                    state.worker_filter_mode = mode;
                    toggle_filters(state, FilterPane::Workers);
                    ui.close_kind(egui::UiKind::Menu);
                }
            }
            if ui
                .selectable_label(state.dev_filter.is_some(), "Dev…  (⌘/Ctrl+D)")
                .clicked()
            {
                toggle_filters(state, FilterPane::Devs);
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui
                .selectable_label(state.category_filter.is_some(), "Categorie…  (⌘/Ctrl+K)")
                .clicked()
            {
                toggle_filters(state, FilterPane::Categories);
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui
                .selectable_label(state.year_filter.is_some(), "Anni…  (⌘/Ctrl+Y)")
                .clicked()
            {
                toggle_filters(state, FilterPane::Years);
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui.button("Milestone…").clicked() {
                state.show_milestone_manager = !state.show_milestone_manager;
                state.milestone_manager_just_opened = state.show_milestone_manager;
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui.button("Worker (visibilità e ghost)…").clicked() {
                state.show_worker_visibility = !state.show_worker_visibility;
                state.worker_visibility_just_opened = state.show_worker_visibility;
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui.button("Dev nei totali…").clicked() {
                state.show_dev_totals = !state.show_dev_totals;
                state.dev_totals_just_opened = state.show_dev_totals;
                ui.close_kind(egui::UiKind::Menu);
            }
            let closed_btn = ui.button("Stato progetti…");
            // La finestra "Stato progetti" si ancora sotto questa voce di menù.
            state.closed_btn_pos = closed_btn.rect.left_bottom();
            if closed_btn.clicked() {
                state.show_closed_filter = !state.show_closed_filter;
                state.closed_filter_just_opened = state.show_closed_filter;
                ui.close_kind(egui::UiKind::Menu);
            }
        });

        // ── Vista ────────────────────────────────────────────────────────────
        ui.menu_button("Vista", |ui| {
            if ui
                .selectable_label(state.compact_mode, "Vista compatta")
                .clicked()
            {
                state.compact_mode = !state.compact_mode;
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui.selectable_label(state.bw_mode, "Bianco/Nero").clicked() {
                state.bw_mode = !state.bw_mode;
                ui.close_kind(egui::UiKind::Menu);
            }
            ui.separator();
            // Modalità progetti: filtra il corpo centrale (e di riflesso gli
            // export) tra attivi / on-hold / attivi + on-hold / tutti. Non persistita.
            ui.label(
                egui::RichText::new("Progetti")
                    .strong()
                    .color(g(EFFORT_ORANGE)),
            );
            for (mode, label) in [
                (ProjectViewMode::Open, "Solo progetti attivi  (⌘/Ctrl+1)"),
                (ProjectViewMode::OnHold, "Solo progetti on-hold  (⌘/Ctrl+2)"),
                (ProjectViewMode::OpenOnHold, "Attivi + on-hold  (⌘/Ctrl+3)"),
                (ProjectViewMode::All, "Tutti  (⌘/Ctrl+4)"),
            ] {
                if ui.selectable_label(state.project_view == mode, label).clicked() {
                    state.project_view = mode;
                    ui.close_kind(egui::UiKind::Menu);
                }
            }
            ui.separator();
            // Tema chiaro/scuro: Auto segue il sistema (macOS "Automatico" =
            // chiaro di giorno, scuro la sera), oppure forzato manualmente.
            ui.label(egui::RichText::new("Tema").strong().color(g(EFFORT_ORANGE)));
            if ui
                .selectable_label(state.theme_pref == ThemePref::Auto, "Auto (sistema)")
                .clicked()
            {
                state.theme_pref = ThemePref::Auto;
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui
                .selectable_label(state.theme_pref == ThemePref::Light, "Chiaro")
                .clicked()
            {
                state.theme_pref = ThemePref::Light;
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui
                .selectable_label(state.theme_pref == ThemePref::Dark, "Scuro")
                .clicked()
            {
                state.theme_pref = ThemePref::Dark;
                ui.close_kind(egui::UiKind::Menu);
            }
            ui.separator();
            // Zoom settimane: mergia 2 o 4 settimane (somma effort, sola lettura).
            // Disponibile solo in vista normale; ignorato in vista compatta.
            ui.add_enabled_ui(!state.compact_mode, |ui| {
                ui.label(
                    egui::RichText::new("Zoom settimane")
                        .strong()
                        .color(g(EFFORT_ORANGE)),
                );
                if ui
                    .selectable_label(state.zoom_level == 0, "Normale")
                    .clicked()
                {
                    state.zoom_level = 0;
                }
                if ui
                    .selectable_label(state.zoom_level == 1, "2 settimane")
                    .clicked()
                {
                    state.zoom_level = 1;
                }
                if ui
                    .selectable_label(state.zoom_level == 2, "4 settimane")
                    .clicked()
                {
                    state.zoom_level = 2;
                }
            });
            ui.separator();
            if ui.button("Saturazione worker…").clicked() {
                state.show_saturation = true;
                // Si apre sempre da settimana corrente; la spunta resta
                // modificabile finché la finestra è aperta.
                state.saturation_future_only = true;
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui.button("Matrice progetti/worker…").clicked() {
                // Si parte subito con tutti i worker: si tolgono dalla finestra
                // (pulsante «Worker…»).
                state.matrix_workers = matrix_candidates(app).into_iter().map(|(id, _)| id).collect();
                state.show_matrix = true;
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui.button("Torte dev/categorie per worker…").clicked() {
                state.pies_workers = matrix_candidates(app).into_iter().map(|(id, _)| id).collect();
                state.show_pies = true;
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui.button("Effort per worker…").clicked() {
                state.show_worker_effort = true;
                ui.close_kind(egui::UiKind::Menu);
            }
            if ui.button("Domanda e capacità…").clicked() {
                // A ogni apertura: progetti attivi e on-hold (i chiusi non hanno
                // più lavoro da assegnare); si cambia dalla combo Stato.
                state.demand_statuses = [ProjectStatus::Active, ProjectStatus::OnHold].into_iter().collect();
                state.show_demand = true;
                ui.close_kind(egui::UiKind::Menu);
            }
            ui.separator();
            if ui.button("Avvisi delle regole…").clicked() {
                state.show_rule_warnings = true;
                ui.close_kind(egui::UiKind::Menu);
            }
        });

        // ── Aiuto ────────────────────────────────────────────────────────────
        ui.menu_button("Aiuto", |ui| {
            if ui.button("Manuale d'uso…").clicked() {
                state.show_help = true;
                ui.close_kind(egui::UiKind::Menu);
            }
        });

        // I selettori Anno e Categoria sono stati spostati nel footer sinistro
        // (vedi `draw_left_footer`): l'anno sopra i totali-anno per dev, la
        // categoria sopra la colonna dei nomi dev.

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let col = if state.changed {
                g(EFFORT_ORANGE)
            } else {
                text_dim()
            };
            let file_name = std::path::Path::new(&state.current_file)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| state.current_file.clone());
            let label = format!("{}{}", file_name, if state.changed { " (*)" } else { "" });
            ui.colored_label(col, label)
                .on_hover_text(&state.current_file);
            ui.separator();
            ui.weak(format!("v{}", crate::VERSION));
            if let Some(v) = &state.new_version {
                let label = egui::RichText::new(format!("Nuova versione {v}")).color(warn_amber());
                if ui.button(label).on_hover_text("Apre la pagina da cui scaricarla").clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(crate::update_check::LATEST_URL));
                }
            }
        });
    });
}

// ── Header (date settimane) ─────────────────────────────────────────────────

pub(crate) fn header(ui: &mut egui::Ui, app: &App, state: &mut UiState) {
    // zoom attivo solo in vista normale
    let level = if state.compact_mode {
        0
    } else {
        state.zoom_level
    };
    let cols = columns_vec(app, level);
    // Riserva i 300px sinistri con lo stesso meccanismo della griglia (`Panel::left`),
    // così l'origine X delle colonne coincide esattamente.
    egui::Panel::left("hdr_left")
        .exact_size(LEFT_W)
        .resizable(false)
        .frame(egui::Frame::NONE.fill(bg()))
        .show(ui, |_ui| {});

    egui::ScrollArea::horizontal()
        .id_salt("header_scroll")
        .scroll_offset(Vec2::new(state.scroll_x, 0.0))
        .scroll_source(egui::scroll_area::ScrollSource::NONE)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let compact = state.compact_mode;
            let cw = col_w(compact);
            let content_w = cols_width(&cols, cw);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(content_w, ROW_H), Sense::hover());
            let mut x = rect.left();
            for c in cols.iter() {
                let colw = col_width(c, cw);
                let cell = Rect::from_min_size(egui::pos2(x, rect.top()), Vec2::new(colw, ROW_H));
                x += colw;
                let ws = match c {
                    Col::YearEnd(_) => {
                        // colonna di confine: sfondo canarino + titolo "Effort residuo"
                        ui.painter().rect_filled(cell, 0.0, g(CANARY));
                        draw_boundary_title(ui, cell);
                        continue;
                    }
                    Col::Weeks(ws) => ws,
                };
                let Some(w) = ws.first().copied() else {
                    continue;
                };
                let merged = ws.len() > 1;
                // Velatura del mese (divisa in bande se la settimana è a cavallo
                // di due mesi). Lo sfondo che ne risulta decide il colore del
                // testo, così la data resta leggibile anche con velature marcate.
                // La settimana corrente ha il bordo verde, disegnato dopo il ciclo.
                let cell_bg = paint_month_tint(ui, cell, ws);
                // etichetta = data della prima settimana del gruppo
                let txt = week_label(w);
                // Click sulla data → popup limite ore settimana per TUTTI i worker.
                let mut resp = ui
                    .interact(cell, egui::Id::unique(("hdr", w)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                // Colonna sotto il cursore (o in modifica) nella griglia.
                let hl = state.grid_hl.week == Some(w);
                if compact {
                    // colonne troppo strette per il testo → la data nel tooltip
                    if hl {
                        ui.painter().rect_filled(cell, 0.0, hi_bg());
                    }
                    resp = resp.on_hover_text(txt.clone());
                } else if hl {
                    paint_highlight(ui, cell, &txt);
                } else {
                    ui.painter().text(
                        cell.center(),
                        Align2::CENTER_CENTER,
                        &txt,
                        cell_font(),
                        contrast_text(cell_bg),
                    );
                }
                if merged {
                    // gruppo mergiato: sola lettura. Tooltip con l'intervallo di date.
                    if let Some(last) = ws.last().copied() {
                        let end = week_label(last);
                        resp.on_hover_text(format!("{txt} … {end}"));
                    }
                } else if resp.clicked() {
                    state.popup = Some(bulk_week_popup(app, w as usize, txt));
                }
            }
            // Settimana corrente: bordo verde chiuso in alto, sopra alla data e
            // all'eventuale evidenziazione della colonna puntata.
            if let Some(r) =
                week_col_rect(&cols, cw, rect.left(), rect.top(), rect.bottom(), state.this_week)
            {
                paint_this_week_border(ui, r, true, false);
            }
        });
}

// ── Cruscotto saturazione worker (Vista ▸ Saturazione worker…) ──────────────
