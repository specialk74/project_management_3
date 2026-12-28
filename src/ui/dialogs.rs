//! (estratto da `ui.rs` — vedi miglioramento #16)

use super::*;

pub(crate) fn note_editor_window(
    ctx: &egui::Context,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    if state.note_editor.is_none() {
        return;
    }
    // Prima comparsa: dà il focus al campo nota.
    let just_opened = !state.note_editor_was_open;
    state.note_editor_was_open = true;
    let ne = state.note_editor.as_mut().unwrap();
    let title = match &ne.target {
        NoteTarget::Effort { worker, .. } => format!("Nota: {}", worker),
        NoteTarget::Dev { .. } => "Nota Dev".to_string(),
        NoteTarget::WorkerWeek { name, .. } => format!("Nota: {}", name),
    };
    let mut open = true;
    let mut save = false;
    let mut cancel = false;

    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            let te = ui.add(
                egui::TextEdit::multiline(&mut ne.text)
                    .desired_rows(4)
                    .desired_width(320.0)
                    .font(cell_font()),
            );
            if just_opened {
                te.request_focus();
            }
            ui.horizontal(|ui| {
                if ui.button("Salva").clicked() {
                    save = true;
                }
                if ui.button("Annulla").clicked() {
                    cancel = true;
                }
            });
        });

    if save {
        let action = match &ne.target {
            NoteTarget::Effort {
                proj,
                dev,
                week,
                worker,
            } => Action::SetNote {
                proj: *proj,
                dev: *dev,
                week: WeekId(*week as usize),
                worker: worker.clone(),
                note: ne.text.clone(),
            },
            NoteTarget::Dev { proj, dev } => Action::SetDevNote {
                proj: *proj,
                dev: *dev,
                note: ne.text.clone(),
            },
            NoteTarget::WorkerWeek { worker, week, .. } => Action::SetWorkerWeekNote {
                worker: *worker,
                week: *week,
                note: ne.text.clone(),
            },
        };
        actions.push(action);
    }
    if save || cancel || !open {
        state.note_editor = None;
        state.note_editor_was_open = false;
    }
}

// ── Inserimento multiplo (tasto destro su cella vuota) ──────────────────────

/// Intervallo di settimane scelto in «Aggiungi efforts» / «Cancella
/// effort» (dalla settimana cliccata): numero di settimane, oppure fino a
/// fine progetto, oppure fino a una milestone.
pub(crate) struct FillRange {
    /// Settimane di calendario fino alla fine del progetto (o della griglia).
    pub available: usize,
    /// Il progetto ha una data di fine («Fino a fine progetto»).
    pub has_end: bool,
    /// Milestone proponibili per «Fino a milestone».
    pub milestones: Vec<(MilestoneId, WeekId)>,
    /// Settimana della milestone scelta.
    pub until: Option<WeekId>,
    /// Numero di settimane (di calendario), se valido.
    pub weeks: Option<usize>,
}

/// Calcola il `FillRange` di `bf`, azzerando le scelte non più valide
/// (fine progetto senza data, milestone non più in elenco).
pub(crate) fn fill_range(app: &App, bf: &mut BulkFill) -> FillRange {
    let (end, _) = fill_limit(app, bf.proj);
    let available = ((end.0 as i64 - bf.week as i64) / WEEK_STEP as i64 + 1).max(0) as usize;
    // «Fino a fine progetto» solo se il progetto ha una data di fine.
    let has_end = app.projects.get_project_end_week(bf.proj).is_some();
    if !has_end {
        bf.to_end = false;
    }
    // «Fino a milestone»: le milestone del progetto da qui alla fine; una
    // scelta che non è più in elenco si azzera.
    let milestones = bulk_fill_milestones(app, bf.proj, WeekId(bf.week as usize));
    if bf.to_milestone.is_some_and(|m| !milestones.iter().any(|(id, _)| *id == m)) {
        bf.to_milestone = None;
    }
    let until: Option<WeekId> =
        bf.to_milestone.and_then(|m| milestones.iter().find(|(id, _)| *id == m).map(|(_, w)| *w));
    // Con «Fino a fine progetto» / «Fino a milestone»: tutte le settimane
    // fino alla fine / alla milestone (le settimane piene saltate
    // dall'inserimento non la spostano, `bulk_fill_weeks` si ferma comunque lì).
    let weeks = if let Some(u) = until {
        Some((u.0 as i64 - bf.week as i64) / WEEK_STEP as i64 + 1).filter(|n| *n > 0).map(|n| n as usize)
    } else if bf.to_end {
        Some(available).filter(|n| *n > 0)
    } else {
        bf.weeks_text.trim().parse::<usize>().ok().filter(|n| *n > 0)
    };
    FillRange { available, has_end, milestones, until, weeks }
}

/// Campi dell'intervallo (settimane, «oppure fino al», «Fino a fine
/// progetto», «Fino a milestone») e i loro errori. `clearing` = finestra
/// «Cancella effort» (testi e id diversi). Ritorna `true` se la fine è
/// fissata (fine progetto o milestone).
fn fill_range_ui(ui: &mut egui::Ui, app: &App, bf: &mut BulkFill, range: &FillRange, clearing: bool, submit: &mut bool) -> bool {
    let (until, weeks, has_end) = (range.until, range.weeks, range.has_end);
    let milestones = &range.milestones;
    let salt = if clearing { "bulk_clear" } else { "bulk_fill" };
    let skip = if clearing { "" } else { ", saltando le sue ferie" };
    let fixed_end = bf.to_end || until.is_some();
    ui.add_enabled_ui(!fixed_end, |ui| {
        ui.horizontal(|ui| {
            ui.label("Per quante settimane:");
            let r = ui.add(egui::TextEdit::singleline(&mut bf.weeks_text).desired_width(50.0));
            *submit |= r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        });
        // Oppure la data di fine: collegata al numero di settimane (la
        // settimana che contiene la data scelta è l'ultima, inclusa).
        ui.horizontal(|ui| {
            ui.label("oppure fino al:");
            let shown = bulk_fill_last_week(bf.week, weeks.unwrap_or(1));
            let mut date = days_to_local(shown);
            let r = ui.add(
                egui_extras::DatePickerButton::new(&mut date)
                    .id_salt(if clearing { "bulk_clear_end" } else { "bulk_fill_end" })
                    .format("%Y-%m-%d"),
            );
            if r.changed() {
                bf.weeks_text = weeks_until(bf.week, local_to_days(&date)).to_string();
            }
        })
        .response
        .on_hover_text(
            "Ultima settimana (inclusa): il numero di settimane si aggiorna da solo.",
        );
    });
    // Oppure tutte le settimane fino alla fine del progetto.
    ui.add_enabled(has_end, egui::Checkbox::new(&mut bf.to_end, "Fino a fine progetto"))
        .on_hover_text(format!(
            "Ogni worker scelto in tutte le settimane fino alla fine del progetto (inclusa){skip}."
        ))
        .on_disabled_hover_text("Il progetto non ha una data di fine.");
    if bf.to_end {
        bf.to_milestone = None;
    }
    // Oppure fino a una milestone del progetto (inclusa).
    ui.add_enabled_ui(!milestones.is_empty(), |ui| {
        ui.horizontal(|ui| {
            ui.label("Fino a milestone:");
            let ms_label = |m: MilestoneId, w: WeekId| {
                format!("{} — {}", app.milestones.get_name(m).unwrap_or("?"), week_label(w.0 as i32))
            };
            let selected = match until.zip(bf.to_milestone) {
                Some((w, m)) => ms_label(m, w),
                None => "—".to_string(),
            };
            let before = bf.to_milestone;
            egui::ComboBox::from_id_salt((salt, "milestone"))
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut bf.to_milestone, None, "—");
                    for (m, w) in milestones {
                        let color = app
                            .milestones
                            .get_color(*m)
                            .map(|c| rule_ref_text(from_hex(c)))
                            .unwrap_or_else(text);
                        ui.selectable_value(
                            &mut bf.to_milestone,
                            Some(*m),
                            egui::RichText::new(ms_label(*m, *w)).color(color),
                        );
                    }
                });
            if bf.to_milestone.is_some() && bf.to_milestone != before {
                bf.to_end = false;
            }
        })
        .response
        .on_hover_text(format!(
            "Ogni worker scelto in tutte le settimane fino a quella della milestone (inclusa){skip}."
        ))
        .on_disabled_hover_text("Nessuna milestone del progetto da questa settimana in avanti.");
    });

    if until.is_none() && bf.to_end && weeks.is_none() {
        ui.colored_label(Color32::RED, "La settimana di partenza è dopo la fine del progetto.");
    } else if !fixed_end && weeks.is_none() && !bf.weeks_text.trim().is_empty() {
        let msg = if bf.weeks_text.trim().parse::<i64>().is_ok_and(|n| n <= 0) {
            "La data di fine è prima della settimana di inizio."
        } else {
            "Settimane non valide (almeno 1)."
        };
        ui.colored_label(Color32::RED, msg);
    }
    fixed_end
}

/// Dialog dell'inserimento multiplo: elenco worker con spunta (gli stessi del
/// filtro, cioè `show_in_find`), ore settimanali e numero di settimane. Con OK
/// scrive l'effort a tutti i worker selezionati per N settimane consecutive a
/// partire dalla settimana della cella cliccata (inclusa), **sovrascrivendo**
/// eventuali valori già presenti. Le settimane oltre la fine del progetto
/// (o della griglia, `fill_limit`) vengono scartate: il conteggio effettivo è
/// mostrato nella dialog.
pub(crate) fn bulk_fill_window(
    ctx: &egui::Context,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    // Durante la domanda «Sovrascrivere?» la finestra resta in attesa.
    if state.bulk_fill.is_none() || state.fill_overwrite.is_some() {
        return;
    }
    let bf = state.bulk_fill.as_mut().unwrap();
    let just_opened = !std::mem::replace(&mut bf.opened, true);
    let dev_label = dev_name(app, bf.dev);
    let start_label = week_label(bf.week);

    let listed = bulk_fill_listed(app, &bf.search);

    let limit = fill_limit_label(app, bf.proj);
    let range = fill_range(app, bf);
    let (available, until, weeks) = (range.available, range.until, range.weeks);
    let effort = bf.effort_text.trim().parse::<usize>().ok();
    // Settimane in cui si scrive, per worker scelto: saltano quelle senza ore
    // libere (la fine scivola avanti) e si fermano alla fine del progetto (o della griglia).
    let mut chosen: Vec<WorkerId> = bf.selected.iter().copied().collect();
    app.workers.sort_by_name(&mut chosen);
    let plans: Vec<(WorkerId, Vec<WeekId>)> = weeks
        .map(|n| chosen.iter().map(|w| (*w, bulk_fill_weeks(app, bf.proj, bf.dev, *w, WeekId(bf.week as usize), n, until))).collect())
        .unwrap_or_default();
    let effective = weeks.map(|n| n.min(available)).unwrap_or(0);

    let mut open = true;
    let mut confirm = false;
    let mut cancel = false;

    egui::Window::new("Inserimento multiplo")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.label(
                egui::RichText::new(format!("{} — dalla settimana {}", dev_label, start_label))
                    .color(text_dim()),
            );
            ui.separator();

            // ── Worker ──
            bulk_fill_workers(ui, bf, &listed, just_opened);

            ui.separator();

            // ── Ore e settimane ──
            let mut submit = false;
            ui.horizontal(|ui| {
                ui.label("Ore a settimana:");
                let r = ui.add(
                    egui::TextEdit::singleline(&mut bf.effort_text)
                        .desired_width(50.0)
                        .hint_text("es. 8"),
                );
                submit |= r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            });
            let fixed_end = fill_range_ui(ui, app, bf, &range, false, &mut submit);

            // Riepilogo / avvisi.
            if effort.is_none() && !bf.effort_text.trim().is_empty() {
                ui.colored_label(Color32::RED, "Ore non valide (numero intero).");
            }
            if let (Some(e), Some(n)) = (effort, weeks) {
                // Fine: l'ultima settimana scritta (la più lontana, se le
                // settimane piene allungano qualcuno).
                let last = plans
                    .iter()
                    .filter_map(|(_, ws)| ws.last().map(|w| w.0 as i32))
                    .max()
                    .unwrap_or_else(|| bulk_fill_last_week(bf.week, effective));
                ui.label(format!(
                    "{} worker × {} h × {} settimane ({} → {})",
                    bf.selected.len(),
                    e,
                    n,
                    start_label,
                    week_label(last)
                ));
                // Per worker: settimane piene saltate e settimane mancanti a fine griglia.
                fill_notes_scroll(ui, "bulk_fill_notes", |ui| {
                    for (w, ws) in &plans {
                        let name = app.workers.get_name_by_id(*w);
                        let end = ws.last().map(|x| x.0).unwrap_or(bf.week as usize);
                        let skipped: Vec<String> = (0..)
                            .map(|i| bf.week as usize + i * WEEK_STEP)
                            .take_while(|d| *d <= end)
                            .filter(|d| !ws.contains(&WeekId(*d)))
                            .map(|d| week_label(d as i32))
                            .collect();
                        if !skipped.is_empty() {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{name}: nessuna ora libera il {} (saltate) → fino al {}",
                                    skipped.join(", "),
                                    week_label(end as i32)
                                ))
                                .color(info_blue()),
                            );
                        }
                        // Con «Fino a fine progetto/milestone» è la fine voluta: nessun avviso.
                        if ws.len() < n && !fixed_end {
                            ui.colored_label(
                                Color32::RED,
                                format!(
                                    "{name}: solo {} settimane disponibili fino alla {limit}.",
                                    ws.len()
                                ),
                            );
                        }
                    }
                });
            }

            if effort.is_some() {
                let n = bulk_fill_occupied(app, bf.proj, bf.dev, &plans).len();
                if n > 0 {
                    ui.label(egui::RichText::new(occupied_note(n)).color(info_blue()));
                }
            }
            let valid = !bf.selected.is_empty()
                && effort.is_some()
                && plans.iter().any(|(_, ws)| !ws.is_empty());
            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(valid, egui::Button::new("Inserisci"))
                    .clicked()
                {
                    confirm = true;
                }
                if ui.button("Annulla").clicked() {
                    cancel = true;
                }
            });
            if submit && valid {
                confirm = true;
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                cancel = true;
            }
        });

    let mut asked = false;
    if confirm {
        let (proj, dev, week) = (bf.proj, bf.dev, bf.week);
        let action = |overwrite| Action::BulkFillEffort {
            proj,
            dev,
            start: WeekId(week as usize),
            workers: chosen.clone(),
            effort: Effort(effort.unwrap_or(0)),
            weeks: weeks.unwrap_or(0),
            until,
            overwrite,
        };
        // Celle già occupate: si chiede prima se sovrascriverle.
        let occupied = bulk_fill_occupied(app, proj, dev, &plans);
        if occupied.is_empty() {
            actions.push(action(true));
        } else {
            state.fill_overwrite = Some(FillOverwrite { occupied, overwrite: action(true), keep: action(false) });
            asked = true;
        }
    }
    if (confirm && !asked) || cancel || !open {
        state.bulk_fill = None;
    }
}

/// «Cancella effort…» (fascia milestone): i worker che hanno effort nel dev
/// da qui in avanti (tutti spuntati all'apertura) e l'intervallo come in
/// «Aggiungi efforts» (settimane di calendario, senza saltare le ferie).
/// «Cancella…» apre la conferma con l'elenco delle celle
/// (`bulk_clear_confirm_window`); finché è aperta questa finestra attende.
pub(crate) fn bulk_clear_window(ctx: &egui::Context, app: &App, state: &mut UiState) {
    if state.bulk_clear.is_none() || state.confirm_bulk_clear.is_some() {
        return;
    }
    let bf = state.bulk_clear.as_mut().unwrap();
    let just_opened = !std::mem::replace(&mut bf.opened, true);
    let start = WeekId(bf.week as usize);
    // Con «Cancella tutto» contano tutte le settimane del dev.
    let with_cells = bulk_clear_workers(app, bf.proj, bf.dev, if bf.all { WeekId(0) } else { start });
    if just_opened {
        bf.selected = with_cells.iter().copied().collect();
    }
    let q = bf.search.trim().to_lowercase();
    let listed: Vec<(WorkerId, String)> = with_cells
        .iter()
        .map(|w| (*w, app.workers.get_name_by_id(*w).to_string()))
        .filter(|(_, n)| search_matches(&q, n))
        .collect();
    let range = fill_range(app, bf);
    let chosen: Vec<WorkerId> = with_cells.iter().copied().filter(|w| bf.selected.contains(w)).collect();
    let cells = if bf.all {
        bulk_clear_all_cells(app, bf.proj, bf.dev, &chosen)
    } else {
        range.weeks.map(|n| bulk_clear_cells(app, bf.proj, bf.dev, start, n, range.until, &chosen)).unwrap_or_default()
    };
    let all_before = bf.all;

    let mut open = true;
    let mut confirm = false;
    let mut cancel = false;
    egui::Window::new("Cancella effort")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            let from = if bf.all { "tutte le settimane".to_string() } else { format!("dalla settimana {}", week_label(bf.week)) };
            ui.label(egui::RichText::new(format!("{} — {from}", dev_name(app, bf.dev))).color(text_dim()));
            ui.separator();
            bulk_fill_workers(ui, bf, &listed, just_opened);
            ui.separator();
            let mut submit = false;
            let all = bf.all;
            ui.add_enabled_ui(!all, |ui| fill_range_ui(ui, app, bf, &range, true, &mut submit));
            ui.checkbox(&mut bf.all, "Cancella tutto")
                .on_hover_text(
                    "Tutti gli effort dei worker scelti in tutte le settimane del dev, anche prima \
                     della settimana cliccata e oltre la fine del progetto.",
                );
            match (cells.first(), cells.last()) {
                (Some((first, ..)), Some((last, ..))) => {
                    ui.label(format!(
                        "{} celle da cancellare ({} → {}).",
                        cells.len(),
                        week_label(first.0 as i32),
                        week_label(last.0 as i32)
                    ));
                }
                _ if range.weeks.is_some() => {
                    ui.label(egui::RichText::new("Nessun effort da cancellare.").color(text_dim()));
                }
                _ => {}
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui.add_enabled(!cells.is_empty(), egui::Button::new("Cancella…")).clicked() {
                    confirm = true;
                }
                if ui.button("Annulla").clicked() {
                    cancel = true;
                }
            });
            if submit && !cells.is_empty() {
                confirm = true;
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                cancel = true;
            }
        });
    // Spuntando «Cancella tutto» si spuntano anche i worker che hanno effort
    // solo prima della settimana cliccata.
    if bf.all && !all_before {
        bf.selected.extend(bulk_clear_workers(app, bf.proj, bf.dev, WeekId(0)));
    }
    if confirm {
        state.confirm_bulk_clear = Some(BulkClear { proj: bf.proj, dev: bf.dev, cells });
    }
    if cancel || !open {
        state.bulk_clear = None;
    }
}

/// Conferma di «Cancella effort»: elenca le celle (worker, settimana, ore).
/// «Sì, cancella» le toglie (`Action::BulkClearEffort`) e chiude anche la
/// finestra; «Annulla» torna alla finestra.
pub(crate) fn bulk_clear_confirm_window(ctx: &egui::Context, app: &App, state: &mut UiState, actions: &mut Vec<Action>) {
    let Some(bc) = state.confirm_bulk_clear.as_ref() else {
        return;
    };
    const MAX_LINES: usize = 12;
    let answer = confirm_window(ctx, "Cancellare gli effort?", "Sì, cancella", |ui| {
        let n = bc.cells.len();
        ui.label(if n == 1 {
            "Verrà cancellata questa cella (ore e nota):".to_string()
        } else {
            format!("Verranno cancellate queste {n} celle (ore e note):")
        });
        for (w, wid, h) in bc.cells.iter().take(MAX_LINES) {
            ui.label(
                egui::RichText::new(format!("{} — {}: {h}h", app.workers.get_name_by_id(*wid), week_label(w.0 as i32)))
                    .color(text_dim()),
            );
        }
        if n > MAX_LINES {
            ui.label(egui::RichText::new(format!("… e altre {}", n - MAX_LINES)).color(text_dim()));
        }
        ui.separator();
    });
    let answer = answer.or_else(|| ctx.input(|i| i.key_pressed(egui::Key::Escape)).then_some(false));
    let Some(yes) = answer else {
        return;
    };
    let bc = state.confirm_bulk_clear.take().unwrap();
    if yes {
        actions.push(Action::BulkClearEffort {
            proj: bc.proj,
            dev: bc.dev,
            cells: bc.cells.iter().map(|(w, wid, _)| (*w, *wid)).collect(),
        });
        state.bulk_clear = None;
    }
}

/// Riga informativa degli inserimenti: `n` celle già occupate.
fn occupied_note(n: usize) -> String {
    if n == 1 {
        "1 cella ha già un effort: Inserisci chiederà se sovrascriverla.".to_string()
    } else {
        format!("{n} celle hanno già un effort: Inserisci chiederà se sovrascriverle.")
    }
}

/// «Aggiungi efforts» / «Aggiungi automatic effort» su celle già occupate:
/// elenca le celle (worker, settimana, ore attuali) e chiede se
/// sovrascriverle. «Sovrascrivi» e «Mantieni» (le celle occupate restano
/// come sono) inseriscono e chiudono anche la finestra dell'inserimento;
/// «Annulla» torna alla finestra.
pub(crate) fn fill_overwrite_window(ctx: &egui::Context, app: &App, state: &mut UiState, actions: &mut Vec<Action>) {
    let Some(fo) = state.fill_overwrite.as_ref() else {
        return;
    };
    const MAX_LINES: usize = 12;
    let mut choice: Option<Option<bool>> = None; // Some(Some(sovrascrivi?)) / Some(None) = annulla
    let mut open = true;
    egui::Window::new("Sovrascrivere gli effort?")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            let n = fo.occupied.len();
            ui.label(if n == 1 {
                "Questa cella ha già un effort:".to_string()
            } else {
                format!("Queste {n} celle hanno già un effort:")
            });
            for (w, wid, h) in fo.occupied.iter().take(MAX_LINES) {
                ui.label(
                    egui::RichText::new(format!(
                        "{} — {}: {h}h",
                        app.workers.get_name_by_id(*wid),
                        week_label(w.0 as i32)
                    ))
                    .color(text_dim()),
                );
            }
            if n > MAX_LINES {
                ui.label(egui::RichText::new(format!("… e altre {}", n - MAX_LINES)).color(text_dim()));
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("Sovrascrivi").on_hover_text("Le celle prendono il nuovo valore.").clicked() {
                    choice = Some(Some(true));
                }
                if ui.button("Mantieni").on_hover_text("Le celle già occupate restano come sono.").clicked() {
                    choice = Some(Some(false));
                }
                if ui.button("Annulla").on_hover_text("Torna alla finestra dell'inserimento.").clicked() {
                    choice = Some(None);
                }
            });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                choice = Some(None);
            }
        });
    if !open {
        choice = Some(None);
    }
    let Some(choice) = choice else {
        return;
    };
    let fo = state.fill_overwrite.take().unwrap();
    if let Some(overwrite) = choice {
        actions.push(if overwrite { fo.overwrite } else { fo.keep });
        state.bulk_fill = None;
        state.auto_fill = None;
    }
}

/// Worker elencabili nelle dialog di inserimento (come la dialog dei
/// filtri: «Elenchi» accesa), filtrati dalla ricerca.
fn bulk_fill_listed(app: &App, search: &str) -> Vec<(WorkerId, String)> {
    let q = search.trim().to_lowercase();
    app.workers
        .list()
        .into_iter()
        .filter(|(id, _)| app.workers.is_shown_in_find(*id))
        .filter(|(_, n)| search_matches(&q, n))
        .collect()
}

/// Ricerca, Select All ed elenco con spunta dei worker (inserimento
/// multiplo e automatico).
fn bulk_fill_workers(ui: &mut egui::Ui, bf: &mut BulkFill, listed: &[(WorkerId, String)], just_opened: bool) {
    let sf = ui.add(egui::TextEdit::singleline(&mut bf.search).hint_text("Cerca worker…").desired_width(240.0));
    if just_opened {
        sf.request_focus();
    }
    let currently_all = !listed.is_empty() && listed.iter().all(|(id, _)| bf.selected.contains(id));
    if let Some(all) = select_all_checkbox(ui, currently_all) {
        for (id, _) in listed {
            if all {
                bf.selected.insert(*id);
            } else {
                bf.selected.remove(id);
            }
        }
    }
    egui::ScrollArea::vertical().scroll_source(drag_scroll()).max_height(220.0).show(ui, |ui| {
        ui.set_min_width(240.0);
        if listed.is_empty() {
            ui.label("(nessun worker)");
        }
        for (id, name) in listed {
            let mut sel = bf.selected.contains(id);
            if ui.checkbox(&mut sel, name).changed() {
                if sel {
                    bf.selected.insert(*id);
                } else {
                    bf.selected.remove(id);
                }
            }
        }
    });
}

/// «Aggiungi automatic effort…»: worker e ore a settimana; il sistema
/// distribuisce le ore che mancano al pianificato del dev
/// (`auto_fill_plan`). Riepilogo dal vivo: quanto c'è da distribuire, fin
/// dove arriva, cosa resta fuori a fine griglia.
pub(crate) fn auto_fill_window(ctx: &egui::Context, app: &App, state: &mut UiState, actions: &mut Vec<Action>) {
    if state.auto_fill.is_none() || state.fill_overwrite.is_some() {
        return;
    }
    let bf = state.auto_fill.as_mut().unwrap();
    let just_opened = !std::mem::replace(&mut bf.opened, true);
    let dev_label = dev_name(app, bf.dev);
    let start_label = week_label(bf.week);
    let listed = bulk_fill_listed(app, &bf.search);
    // Adattivo: nessun tetto, ogni worker prende tutta la sua capacità libera.
    let hours = if bf.adaptive {
        Some(AUTO_FILL_ADAPTIVE)
    } else {
        bf.effort_text.trim().parse::<usize>().ok().filter(|h| *h > 0)
    };
    // Worker scelti nell'ordine dell'elenco: è l'ordine in cui si riempie
    // l'ultima settimana.
    let chosen: Vec<WorkerId> =
        app.workers.list().into_iter().map(|(id, _)| id).filter(|id| bf.selected.contains(id)).collect();
    // Il riepilogo mostra il piano che sovrascrive: è quello che verrebbe
    // chiesto; con «Mantieni» le celle occupate si saltano.
    let today = current_week_id();
    let plan = auto_fill_plan(
        app,
        bf.proj,
        bf.dev,
        WeekId(bf.week as usize),
        &chosen,
        hours.unwrap_or(0),
        bf.backward,
        true,
        today,
    );
    let limit = auto_fill_limit_label(app, bf.proj, bf.backward, today);

    let mut open = true;
    let mut confirm = false;
    let mut cancel = false;
    egui::Window::new("Inserimento automatico")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.label(egui::RichText::new(format!("{dev_label} — dalla settimana {start_label}")).color(text_dim()));
            ui.label(format!(
                "Effort pianificato {}h, già inserite {}h: da distribuire {}h.",
                plan.planned,
                plan.allocated,
                plan.to_place()
            ));
            ui.separator();
            bulk_fill_workers(ui, bf, &listed, just_opened);
            ui.separator();
            let mut submit = false;
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!bf.adaptive, |ui| {
                    ui.label("Ore a settimana (massimo):");
                    let r =
                        ui.add(egui::TextEdit::singleline(&mut bf.effort_text).desired_width(50.0).hint_text("es. 8"));
                    submit |= r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                });
                ui.checkbox(&mut bf.adaptive, "Adattivo").on_hover_text(
                    "Ogni settimana ogni worker riceve tutta la sua capacità libera: ore massime della \
                     settimana meno quelle che ha già sugli altri progetti.",
                );
            });
            ui.horizontal(|ui| {
                ui.label("Direzione:");
                ui.radio_value(&mut bf.backward, false, "In avanti")
                    .on_hover_text("Dalla settimana cliccata verso la fine del progetto.");
                ui.radio_value(&mut bf.backward, true, "All'indietro")
                    .on_hover_text(
                        "Dalla settimana cliccata verso l'inizio del progetto, ma mai prima della settimana corrente.",
                    );
            });
            if !bf.adaptive && hours.is_none() && !bf.effort_text.trim().is_empty() {
                ui.colored_label(Color32::RED, "Ore non valide (numero intero, almeno 1).");
            }
            if plan.to_place() == 0 {
                ui.colored_label(Color32::RED, "Niente da distribuire: le ore inserite coprono già il pianificato.");
            } else if hours.is_some() && !chosen.is_empty() {
                let placed: usize = plan.cells.iter().map(|(_, _, h)| h).sum();
                match (plan.cells.first(), plan.cells.last()) {
                    (Some((first, ..)), Some((last, ..))) => {
                        ui.label(format!(
                            "{placed}h in {} settimane ({} → {}), entro la capacità dei worker.",
                            plan.weeks(),
                            week_label(first.0 as i32),
                            week_label(last.0 as i32)
                        ));
                    }
                    _ => {
                        ui.colored_label(
                            Color32::RED,
                            format!("Nessuna settimana libera fino alla {limit}."),
                        );
                    }
                }
                fill_notes_scroll(ui, "auto_fill_notes", |ui| {
                    for w in &chosen {
                        let (n, h) = plan
                            .cells
                            .iter()
                            .filter(|(_, x, _)| x == w)
                            .fold((0, 0), |(n, t), (_, _, h)| (n + 1, t + h));
                        ui.label(
                            egui::RichText::new(format!("{}: {h}h in {n} settimane", app.workers.get_name_by_id(*w)))
                                .color(text_dim()),
                        );
                    }
                });
                if !plan.overwritten.is_empty() {
                    ui.label(
                        egui::RichText::new(occupied_note(plan.overwritten.len())).color(info_blue()),
                    );
                }
                if plan.left > 0 {
                    ui.colored_label(
                        Color32::RED,
                        format!(
                            "Arrivati alla {limit}: restano {}h non inserite.",
                            plan.left
                        ),
                    );
                }
            }
            let valid = !plan.cells.is_empty();
            ui.separator();
            ui.horizontal(|ui| {
                if ui.add_enabled(valid, egui::Button::new("Inserisci")).clicked() {
                    confirm = true;
                }
                if ui.button("Annulla").clicked() {
                    cancel = true;
                }
            });
            if submit && valid {
                confirm = true;
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                cancel = true;
            }
        });
    let mut asked = false;
    if confirm {
        let (proj, dev, week, backward) = (bf.proj, bf.dev, bf.week, bf.backward);
        let action = |overwrite| Action::AutoFillEffort {
            proj,
            dev,
            start: WeekId(week as usize),
            workers: chosen.clone(),
            hours: hours.unwrap_or(0),
            backward,
            overwrite,
        };
        if plan.overwritten.is_empty() {
            actions.push(action(true));
        } else {
            state.fill_overwrite =
                Some(FillOverwrite { occupied: plan.overwritten.clone(), overwrite: action(true), keep: action(false) });
            asked = true;
        }
    }
    if (confirm && !asked) || cancel || !open {
        state.auto_fill = None;
    }
}

/// Altezza massima dell'elenco per worker sotto il riepilogo delle finestre
/// di inserimento: oltre si scorre, così «Inserisci» / «Annulla» restano
/// sempre dentro lo schermo anche con molti worker scelti.
pub(crate) const FILL_NOTES_MAX_H: f32 = 140.0;

/// Elenco per worker (ferie saltate, settimane mancanti, ore per worker) delle
/// finestre «Inserimento multiplo» e «Inserimento automatico», in uno scroll
/// verticale alto al massimo `FILL_NOTES_MAX_H`.
fn fill_notes_scroll(ui: &mut egui::Ui, salt: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::ScrollArea::vertical()
        .id_salt(salt)
        .scroll_source(drag_scroll())
        .max_height(FILL_NOTES_MAX_H)
        .show(ui, add);
}

/// Lunedì dell'ultima settimana di un inserimento di `weeks` settimane che
/// parte dalla settimana `start` (inclusa); con 0 settimane resta `start`.
pub(crate) fn bulk_fill_last_week(start: i32, weeks: usize) -> i32 {
    start + (weeks.saturating_sub(1) * WEEK_STEP) as i32
}

/// Settimane da `start` (un lunedì, inclusa) fino a quella che contiene `day`
/// (inclusa). ≤ 0 se `day` cade prima di `start`.
pub(crate) fn weeks_until(start: i32, day: i32) -> i64 {
    weeks_to_date(start.max(0) as usize, day) + 1
}

// ── Gestione dev del progetto (+Dev / −Dev) ─────────────────────────────────

pub(crate) fn dev_manage_window(
    ctx: &egui::Context,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    let Some(proj) = state.dev_manage else {
        return;
    };
    let in_proj = app.projects.list_devs(proj);
    // Dev che una regola «Aggiungi dev» vuole nel progetto: non si tolgono
    // (la regola li rimetterebbe subito).
    let required = crate::rules::required_devs(app, proj);
    let mut open = true;
    let mut close = false;

    egui::Window::new("Dev del progetto")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            // I dev nascosti non si propongono; restano se già nel progetto,
            // così si possono ancora togliere.
            for (dev, name) in app.devs.list() {
                let is_in = in_proj.contains(&dev);
                if !is_in && app.devs.is_hidden(dev) {
                    continue;
                }
                let col = dev_color(app, dev);
                let txt_col = if is_in {
                    dev_text_color(app, dev)
                } else {
                    Color32::from_gray(0x88)
                };
                let fill = if is_in { col } else { Color32::TRANSPARENT };
                let rule = required.get(&dev).filter(|_| is_in);
                let resp = ui.add_enabled(
                    rule.is_none(),
                    egui::Button::new(egui::RichText::new(&name).color(txt_col).monospace())
                        .fill(fill)
                        .min_size(Vec2::new(160.0, 18.0)),
                );
                let resp = match rule {
                    Some(r) => resp.on_disabled_hover_text(format!(
                        "Richiesto dalla regola «{}»: non si toglie finché la regola vale.",
                        crate::rules::rule_label(app, *r)
                    )),
                    None => resp,
                };
                if resp.clicked() {
                    if is_in {
                        let has_data = app
                            .projects
                            .get_single_dev(proj, dev)
                            .map(|sd| sd.planned_effort().0 > 0 || !sd.get_weeks().is_empty())
                            .unwrap_or(false);
                        if has_data {
                            state.confirm_del_dev = Some((proj, dev));
                            close = true;
                        } else {
                            actions.push(Action::AddDevToProject {
                                proj,
                                dev,
                                add: false,
                            });
                        }
                    } else {
                        actions.push(Action::AddDevToProject {
                            proj,
                            dev,
                            add: true,
                        });
                    }
                }
            }
        });

    if close || !open {
        state.dev_manage = None;
    }
}

pub(crate) fn confirm_del_dev_window(
    ctx: &egui::Context,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    let Some((proj, dev)) = state.confirm_del_dev else {
        return;
    };
    let answer = confirm_window(ctx, "Conferma rimozione", "Sì, rimuovi", |ui| {
        ui.label("Questo dev ha già dati inseriti.\nRimuovere comunque?");
    });
    if let Some(ok) = answer {
        if ok {
            actions.push(Action::AddDevToProject {
                proj,
                dev,
                add: false,
            });
        }
        state.confirm_del_dev = None;
    }
}

/// Conferma di «Cancella gli effort» (menù del nome dev): svuota le celle della
/// griglia del dev, o di tutti i dev del progetto. L'effort pianificato resta.
pub(crate) fn clear_efforts_window(
    ctx: &egui::Context,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    let Some(req) = state.confirm_clear_efforts else {
        return;
    };
    let project = project_label(app, req.proj);
    let what = match req.dev {
        Some(d) => format!("del dev «{}» nel progetto «{project}»", dev_name(app, d)),
        None => format!("di tutti i dev del progetto «{project}»"),
    };

    let answer = confirm_window(ctx, "Cancella gli effort", "Sì, cancella", |ui| {
        ui.label(format!(
            "Cancellare tutti gli effort {what}?\n\
             Le celle della griglia (worker, ore e note di cella) verranno svuotate;\n\
             l'effort pianificato resta invariato."
        ));
    });
    if let Some(ok) = answer {
        if ok {
            actions.push(Action::ClearEfforts {
                proj: req.proj,
                dev: req.dev,
            });
        }
        state.confirm_clear_efforts = None;
    }
}

/// Conferma di «Cancella tutte le milestone» (sottomenù milestone della
/// griglia): toglie dal progetto tutte le milestone collocate, globali e
/// proprie. Le definizioni restano (si possono ricollocare).
pub(crate) fn clear_milestones_window(
    ctx: &egui::Context,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    let Some(proj) = state.confirm_clear_milestones else {
        return;
    };
    let mut placed = app.projects.list_project_milestones(proj);
    placed.sort_by_key(|(id, w)| (*w, *id));

    let answer = confirm_window(ctx, "Cancella tutte le milestone", "Sì, cancella", |ui| {
        ui.label(format!(
            "Togliere dal progetto «{}» tutte le milestone ({})?",
            project_label(app, proj),
            placed.len()
        ));
        egui::ScrollArea::vertical()
            .scroll_source(drag_scroll())
            .max_height(300.0)
            .show(ui, |ui| {
                for (id, week) in &placed {
                    let name = app.milestones.get_name(*id).unwrap_or_default();
                    let icon = app.milestones.get_kind(*id).icon();
                    let date = week_label(week.0 as i32);
                    ui.label(format!("• {icon} {name} — {date}"));
                }
            });
        ui.label(
            "Le milestone restano definite e si possono ricollocare;\n\
             vengono solo tolte da questo progetto.",
        );
    });
    if let Some(ok) = answer {
        if ok {
            actions.push(Action::ClearProjectMilestones { proj });
        }
        state.confirm_clear_milestones = None;
    }
}

/// Conferma di «Sposta inizio/fine progetto qua» quando nel nuovo periodo non
/// entrerebbero effort o milestone già inseriti: li elenca e chiede se
/// cancellarli. «Annulla» (o la chiusura) lascia tutto com'era.
pub(crate) fn bound_move_window(
    ctx: &egui::Context,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    let Some(bm) = state.bound_move.as_ref() else {
        return;
    };
    let fmt = |w: WeekId| week_label(w.0 as i32);
    let what = match bm.bound {
        ProjectBound::Start => "l'inizio",
        ProjectBound::End => "la fine",
    };

    // Effort raggruppati per dev: settimane, ore e intervallo.
    let mut per_dev: Vec<(DevId, Vec<WeekId>)> = Vec::new();
    for (dev, w) in &bm.loss.efforts {
        match per_dev.iter_mut().find(|(d, _)| d == dev) {
            Some((_, ws)) => ws.push(*w),
            None => per_dev.push((*dev, vec![*w])),
        }
    }

    let answer = confirm_window(ctx, "Conferma spostamento", "Cancella e sposta", |ui| {
        ui.label(format!(
            "Spostando {what} di {} alla settimana {} resterebbero fuori dal \
             progetto i dati qui sotto.",
            project_label(app, bm.proj),
            fmt(bm.week)
        ));
        ui.label("Vuoi cancellarli e spostare la data?");
        ui.separator();
        egui::ScrollArea::vertical().scroll_source(drag_scroll()).max_height(260.0).show(ui, |ui| {
            if !per_dev.is_empty() {
                ui.label(egui::RichText::new("Effort").strong());
                for (dev, ws) in &per_dev {
                    let hours: usize = app
                        .projects
                        .get_single_dev(bm.proj, *dev)
                        .map(|sd| ws.iter().map(|w| sd.get_effort_by_week(*w).0).sum())
                        .unwrap_or(0);
                    let first = ws.iter().min().copied().unwrap_or(bm.week);
                    let last = ws.iter().max().copied().unwrap_or(bm.week);
                    let range = if first == last {
                        fmt(first)
                    } else {
                        format!("{} … {}", fmt(first), fmt(last))
                    };
                    ui.label(
                        egui::RichText::new(format!(
                            "≡  {}: {} settiman{}, {hours} h ({range})",
                            dev_name(app, *dev),
                            ws.len(),
                            if ws.len() == 1 { "a" } else { "e" },
                        ))
                        .color(dev_color(app, *dev)),
                    );
                }
            }
            if !bm.loss.milestones.is_empty() {
                ui.label(egui::RichText::new("Milestone").strong());
                for (id, w) in &bm.loss.milestones {
                    let name = app.milestones.get_name(*id).unwrap_or("?");
                    let icon = app.milestones.get_kind(*id).icon();
                    ui.label(
                        egui::RichText::new(format!("{icon} {name}  —  {}", fmt(*w))).color(
                            u32_to_color(app.milestones.get_color(*id).unwrap_or(0x808080)),
                        ),
                    );
                }
            }
        });
        ui.separator();
    });
    if let Some(ok) = answer {
        if ok {
            actions.push(Action::MoveProjectBound {
                proj: bm.proj,
                bound: bm.bound,
                week: bm.week,
            });
        }
        state.bound_move = None;
    }
}

// ── Utility comuni alle finestre ────────────────────────────────────────────

/// Finestra di conferma centrata e non ridimensionabile: `body` disegna il
/// contenuto, sotto vanno i pulsanti `ok_label` e «Annulla». Ritorna
/// `Some(true)` se confermata, `Some(false)` se annullata o chiusa con la ✕,
/// `None` finché resta aperta in attesa di una scelta.
pub(crate) fn confirm_window(
    ctx: &egui::Context,
    title: &str,
    ok_label: &str,
    body: impl FnOnce(&mut egui::Ui),
) -> Option<bool> {
    let mut open = true;
    let mut answer = None;
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            body(ui);
            ui.horizontal(|ui| {
                if ui.button(ok_label).clicked() {
                    answer = Some(true);
                }
                if ui.button("Annulla").clicked() {
                    answer = Some(false);
                }
            });
        });
    if !open {
        answer = Some(false);
    }
    answer
}

/// Larghezza (in punti) del titolo della finestra, più lo spazio per il
/// pulsante di chiusura, così da poter dare al contenuto una larghezza minima
/// pari almeno a quella della barra del titolo.
pub(crate) fn title_width(ui: &egui::Ui, title: &str) -> f32 {
    let font_id = egui::TextStyle::Heading.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(title.to_owned(), font_id, egui::Color32::WHITE);
    galley.size().x + 36.0
}

// ── Gestione milestone (Milestone ▼) ────────────────────────────────────────

/// Colore `u32` 0xRRGGBB → `Color32` grezzo (senza filtro B/N, per l'editing).
pub(crate) fn u32_to_color(rgb: u32) -> Color32 {
    Color32::from_rgb(
        ((rgb >> 16) & 0xFF) as u8,
        ((rgb >> 8) & 0xFF) as u8,
        (rgb & 0xFF) as u8,
    )
}

pub(crate) fn color_to_u32(c: Color32) -> u32 {
    ((c.r() as u32) << 16) | ((c.g() as u32) << 8) | (c.b() as u32)
}

pub(crate) fn milestone_manager_window(
    ctx: &egui::Context,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    if !state.show_milestone_manager {
        return;
    }
    let milestones = app.milestones.list();
    let mut open = true;
    let just_opened = state.milestone_manager_just_opened;
    state.milestone_manager_just_opened = false;

    let resp = egui::Window::new("Milestone")
        .collapsible(false)
        .resizable(false)
        .default_pos(egui::pos2(120.0, 40.0))
        .open(&mut open)
        .show(ctx, |ui| {
            ui.set_min_width(title_width(ui, "Milestone").max(220.0));
            if milestones.is_empty() {
                ui.label(
                    "Nessuna milestone. Creane una dalla toolbar (di sistema) o dal menù \
                     della griglia di un progetto (solo di quel progetto).",
                );
            }
            egui::ScrollArea::vertical()
                .scroll_source(drag_scroll())
                .max_height(400.0)
                .show(ui, |ui| {
                    // Griglia: ogni colonna è larga quanto il suo contenuto più
                    // lungo, così i nomi lunghi spostano Int/Ext/tipo/🗑 a destra
                    // per tutte le righe invece di finirci sotto.
                    egui::Grid::new("milestone_manager_grid")
                        .num_columns(5)
                        .spacing([8.0, 4.0])
                        .show(ui, |ui| {
                            for (id, name, color) in &milestones {
                                let mut col = u32_to_color(*color);
                                if ui.color_edit_button_srgba(&mut col).changed() {
                                    actions.push(Action::SetMilestoneColor {
                                        milestone: *id,
                                        color: color_to_u32(col),
                                    });
                                }
                                ui.horizontal(|ui| {
                                    ui.label(name);
                                    // Milestone personalizzata: accanto al nome il
                                    // progetto a cui appartiene (non compare altrove).
                                    if let Some(owner) = app.milestones.owner(*id) {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "· {}",
                                                project_label(app, owner)
                                            ))
                                            .small()
                                            .color(text_dim()),
                                        )
                                        .on_hover_text(
                                            "Milestone disponibile solo in questo progetto",
                                        );
                                    }
                                });
                                // Categorie di stampa (Int / Ext): decidono
                                // in quale PDF la milestone viene disegnata.
                                let cats = app.milestones.get_categories(*id);
                                if let Some((category, on)) =
                                    milestone_categories_toggles(ui, &cats)
                                {
                                    actions.push(Action::SetMilestoneCategory {
                                        milestone: *id,
                                        category,
                                        on,
                                    });
                                }
                                // Tipo modificabile anche dopo l'inserimento:
                                // il tipo è della milestone, quindi il cambio
                                // vale in tutti i progetti in cui è collocata.
                                let mut kind = app.milestones.get_kind(*id);
                                if milestone_kind_combo(ui, "", id.0, &mut kind) {
                                    actions.push(Action::SetMilestoneKind {
                                        milestone: *id,
                                        kind,
                                    });
                                }
                                if ui.button("🗑").on_hover_text("Elimina milestone").clicked() {
                                    // Usata da una regola: prima si chiede.
                                    if app.rules.using_milestone(*id).is_empty() {
                                        actions.push(Action::DeleteMilestone { milestone: *id });
                                    } else {
                                        state.confirm_delete_milestone = Some(*id);
                                    }
                                }
                                ui.end_row();
                            }
                        });
                });
        });

    let clicked_outside = resp
        .map(|r| r.response.clicked_elsewhere())
        .unwrap_or(false);
    // niente auto-chiusura al click-fuori: il color picker apre popup esterni.
    if !open {
        state.show_milestone_manager = false;
    }
    let _ = (just_opened, clicked_outside);
}

// ── Stato dei progetti (Filtri ▸ Stato progetti…) ───────────────────────────

pub(crate) fn closed_filter_window(
    ctx: &egui::Context,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    if !state.show_closed_filter {
        return;
    }
    // tutti i progetti, ordinati alfabeticamente per etichetta, ognuno con la
    // combo del suo stato: Attivo / On-Hold / Closed (on-hold = chiuso con
    // un'etichetta diversa)
    let mut projects: Vec<(ProjectId, String)> = app
        .projects
        .list_full()
        .into_iter()
        .map(|(id, name, _)| {
            let trip = app.projects.get_tripletta(id);
            let label = if trip.is_empty() { name } else { trip };
            (id, label)
        })
        .collect();
    projects.sort_by_key(|a| a.1.to_lowercase());

    let mut open = true;
    let just_opened = state.closed_filter_just_opened;
    state.closed_filter_just_opened = false;

    let mut window = egui::Window::new("Stato progetti")
        .collapsible(false)
        .resizable(false)
        .open(&mut open);
    // all'apertura ancora la finestra sotto il pulsante "Closed ▼";
    // dopo resta trascinabile dall'utente
    window = if just_opened {
        window.current_pos(state.closed_btn_pos)
    } else {
        window.default_pos(state.closed_btn_pos)
    };
    #[cfg(test)]
    {
        state.status_combo_rects.clear();
        state.status_item_rects.clear();
    }
    let resp = window.show(ctx, |ui| {
        let min_w = title_width(ui, "Stato progetti");
        let rows_key = egui::Id::unique("project_status_rows");
        egui::ScrollArea::vertical()
            .scroll_source(drag_scroll())
            .max_height(project_list_max_height(ui, rows_key))
            .show(ui, |ui| {
                ui.set_min_width(min_w);
                let top = ui.cursor().top();
                egui::Grid::new("project_status_grid")
                    .num_columns(2)
                    .spacing(egui::vec2(12.0, 4.0))
                    .show(ui, |ui| {
                        for (id, label) in &projects {
                            ui.label(label);
                            let current = app.projects.status(*id);
                            let mut status = current;
                            let _combo = egui::ComboBox::from_id_salt(("project_status", id.0))
                                .selected_text(status.label())
                                .width(90.0)
                                .show_ui(ui, |ui| {
                                    for s in ProjectStatus::ALL {
                                        let _r = ui.selectable_value(&mut status, s, s.label());
                                        #[cfg(test)]
                                        state.status_item_rects.push(_r.rect);
                                    }
                                });
                            #[cfg(test)]
                            state.status_combo_rects.push(_combo.response.rect);
                            if status != current {
                                actions.push(Action::SetProjectStatus { proj: *id, status });
                            }
                            ui.end_row();
                        }
                    });
                remember_project_rows(ui, rows_key, top, projects.len());
            });
    });

    // click fuori dalla finestra → chiudi (ma non nello stesso frame
    // dell'apertura). Il menu di una combo è un livello a sé: un click su una sua
    // voce risulterebbe "fuori", quindi con un popup aperto non si chiude.
    let clicked_outside = resp
        .map(|r| r.response.clicked_elsewhere())
        .unwrap_or(false);
    let popup_open = egui::Popup::is_any_open(ctx);
    let popup_recent = popup_open || state.closed_filter_popup_was_open;
    state.closed_filter_popup_was_open = popup_open;
    if !open || (!just_opened && clicked_outside && !popup_recent) {
        state.show_closed_filter = false;
    }
}

// ── Clona progetto (Aggiungi ▸ Clona progetto…) ─────────────────────────────

/// Finestra «Clona progetto»: elenco di **tutti** i progetti (anche chiusi),
/// mostrati con la sola tripletta, con ricerca. «Clona» lancia
/// `Action::CloneProject`: la copia prende la tripletta dell'originale più
/// «Copia» (vedi `clone_tripletta`) e lo stesso nome.
pub(crate) fn clone_project_window(
    ctx: &egui::Context,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    let Some(cp) = state.clone_project.as_mut() else {
        return;
    };
    let q = cp.search.trim().to_lowercase();
    let listed: Vec<ProjectId> = app
        .projects
        .list_full()
        .into_iter()
        .map(|(id, _, _)| id)
        .filter(|id| search_matches(&q, &project_label(app, *id)))
        .collect();
    let rows_key = egui::Id::unique("clone_project_rows");
    let mut open = true;
    let mut confirm = false;
    let mut cancel = false;

    egui::Window::new("Clona progetto")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.set_max_width(420.0);
            ui.label(
                "Scegli il progetto da copiare: la copia include dev, effort, note, \
                 % dichiarate, date, categoria e milestone, ed è sempre attiva.",
            );
            ui.add(
                egui::TextEdit::singleline(&mut cp.search)
                    .hint_text("Cerca tripletta…")
                    .desired_width(320.0),
            );
            egui::ScrollArea::vertical()
                .scroll_source(drag_scroll())
                .max_height(project_list_max_height(ui, rows_key))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let top = ui.cursor().top();
                    if listed.is_empty() {
                        ui.label("(nessun progetto)");
                    }
                    for id in &listed {
                        // Solo la tripletta (senza tripletta: il nome, per non
                        // lasciare una riga vuota).
                        let text = project_label(app, *id);
                        if ui.selectable_label(cp.src == Some(*id), text).clicked() {
                            cp.src = Some(*id);
                        }
                    }
                    remember_project_rows(ui, rows_key, top, listed.len());
                });
            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(cp.src.is_some(), egui::Button::new("Clona"))
                    .clicked()
                {
                    confirm = true;
                }
                if ui.button("Annulla").clicked() {
                    cancel = true;
                }
            });
        });

    if confirm && let Some(src) = cp.src {
        actions.push(Action::CloneProject { src });
    }
    if confirm || cancel || !open {
        state.clone_project = None;
    }
}

// ── Dev nei totali del footer (Filtri ▸ Dev nei totali…) ────────────────────

/// Elenca **tutti** i dev con una spunta: tolta, il dev sparisce dai totali in
/// basso a sinistra del footer (riga e somma «Totale») ma resta ovunque
/// altrove. È l'unico punto da cui rimettere un dev già nascosto.
pub(crate) fn dev_totals_window(
    ctx: &egui::Context,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    if !state.show_dev_totals {
        return;
    }
    let devs = app.devs.list();
    let mut open = true;
    let just_opened = state.dev_totals_just_opened;
    state.dev_totals_just_opened = false;

    let resp = egui::Window::new("Dev nei totali")
        .collapsible(false)
        .resizable(false)
        .default_pos(egui::pos2(160.0, 40.0))
        .open(&mut open)
        .show(ctx, |ui| {
            ui.set_min_width(title_width(ui, "Dev nei totali").max(240.0));
            ui.label(
                "Togli la spunta per escludere un dev dai totali in basso a sinistra \
                 del footer: la sua riga sparisce e le sue ore non entrano nel \
                 «Totale». Resta visibile in tutto il resto del programma.",
            );
            ui.add_space(4.0);
            ui.separator();
            if devs.is_empty() {
                ui.label("Nessun dev.");
            }
            let currently_all = devs
                .iter()
                .all(|(id, _)| !app.devs.is_hidden_in_totals(*id));
            if !devs.is_empty()
                && let Some(all) = select_all_checkbox(ui, currently_all)
            {
                for (id, _) in &devs {
                    actions.push(Action::SetDevHiddenInTotals {
                        dev: *id,
                        hidden: !all,
                    });
                }
            }
            egui::ScrollArea::vertical()
                .scroll_source(drag_scroll())
                .max_height(400.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    for (id, name) in &devs {
                        let mut on = !app.devs.is_hidden_in_totals(*id);
                        let text = egui::RichText::new(name).color(dev_color(app, *id));
                        if ui.checkbox(&mut on, text).changed() {
                            actions.push(Action::SetDevHiddenInTotals {
                                dev: *id,
                                hidden: !on,
                            });
                        }
                    }
                });
        });

    // click fuori dalla finestra → chiudi (ma non nello stesso frame dell'apertura)
    let clicked_outside = resp
        .map(|r| r.response.clicked_elsewhere())
        .unwrap_or(false);
    if !open || (!just_opened && clicked_outside) {
        state.show_dev_totals = false;
    }
}

// ── Worker: visibilità e ghost (Filtri ▸ Worker (visibilità e ghost)…) ──────

/// Elenca **tutti** i worker con tre spunte: **Footer** (la riga nel footer,
/// `hide_in_footer`), **Elenchi** (la presenza negli elenchi di scelta —
/// filtri, matrice, inserimento multiplo, saturazione —, `show_in_find`) e
/// **Ghost** (`Worker.ghost`, anomalia). Ricerca per nome; Footer ed Elenchi
/// hanno il loro Select All sui worker elencati, Ghost no (marcare tutti come
/// anomalia non ha senso). È l'unico punto sempre raggiungibile per il ghost,
/// anche per i worker nascosti nel footer. Le scelte sono salvate nel file.
/// Con Footer ed Elenchi spenti (`is_archived`) il nome è seguito da «(nascosto)».
pub(crate) fn worker_visibility_window(
    ctx: &egui::Context,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    if !state.show_worker_visibility {
        return;
    }
    let mut open = true;
    let just_opened = state.worker_visibility_just_opened;
    state.worker_visibility_just_opened = false;
    let q = state.worker_visibility_search.trim().to_lowercase();
    let listed: Vec<(WorkerId, String)> = app
        .workers
        .list()
        .into_iter()
        .filter(|(_, n)| search_matches(&q, n))
        .collect();

    let resp = egui::Window::new("Worker")
        .collapsible(false)
        .resizable(false)
        .default_pos(egui::pos2(160.0, 40.0))
        .open(&mut open)
        .show(ctx, |ui| {
            ui.set_max_width(380.0);
            ui.label(
                "Footer: la riga del worker in fondo alla finestra. Elenchi: il \
                 worker compare nei filtri, nella matrice, nell'inserimento \
                 multiplo e nella saturazione. Ghost: se inserito negli effort di \
                 un dev viene evidenziato come anomalia (cella viola, nome dev \
                 lampeggiante, barra/linea rossa negli export).",
            );
            ui.add_space(4.0);
            let sf = ui.add(
                egui::TextEdit::singleline(&mut state.worker_visibility_search)
                    .hint_text("Cerca worker…")
                    .desired_width(240.0),
            );
            if just_opened {
                sf.request_focus();
            }
            ui.separator();
            if listed.is_empty() {
                ui.label("(nessun worker)");
                return;
            }
            egui::ScrollArea::vertical()
                .scroll_source(drag_scroll())
                .max_height(400.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    egui::Grid::new("worker_visibility_grid")
                        .striped(true)
                        .show(ui, |ui| {
                            // Intestazione: Select All per Footer ed Elenchi.
                            ui.label(egui::RichText::new("Worker").strong());
                            let all_footer = listed
                                .iter()
                                .all(|(id, _)| !app.workers.is_hidden_in_footer(*id));
                            let mut f = all_footer;
                            if ui.checkbox(&mut f, "Footer").changed() {
                                for (id, _) in &listed {
                                    actions.push(Action::SetWorkerHiddenInFooter {
                                        worker: *id,
                                        hidden: !f,
                                    });
                                }
                            }
                            let all_lists =
                                listed.iter().all(|(id, _)| app.workers.is_shown_in_find(*id));
                            let mut l = all_lists;
                            if ui.checkbox(&mut l, "Elenchi").changed() {
                                for (id, _) in &listed {
                                    actions.push(Action::SetWorkerShownInFind {
                                        worker: *id,
                                        shown: l,
                                    });
                                }
                            }
                            ui.label(egui::RichText::new("Ghost").strong());
                            ui.end_row();

                            for (id, name) in &listed {
                                ui.horizontal(|ui| {
                                    ui.label(name);
                                    if app.workers.is_archived(*id) {
                                        ui.weak("(nascosto)").on_hover_text(
                                            "Footer ed Elenchi spenti: come la spunta \
                                             «Nascosto» di Aggiungi ▸ Worker, dev e \
                                             categorie… Se ha ore dalla settimana corrente \
                                             in poi, il nome del dev e le sue celle \
                                             lampeggiano in rosso.",
                                        );
                                    }
                                });
                                let mut in_footer = !app.workers.is_hidden_in_footer(*id);
                                if ui.checkbox(&mut in_footer, "").changed() {
                                    actions.push(Action::SetWorkerHiddenInFooter {
                                        worker: *id,
                                        hidden: !in_footer,
                                    });
                                }
                                let mut in_lists = app.workers.is_shown_in_find(*id);
                                if ui.checkbox(&mut in_lists, "").changed() {
                                    actions.push(Action::SetWorkerShownInFind {
                                        worker: *id,
                                        shown: in_lists,
                                    });
                                }
                                let mut ghost = app.workers.is_ghost(*id);
                                if ui.checkbox(&mut ghost, "").changed() {
                                    actions.push(Action::SetWorkerGhost {
                                        worker: *id,
                                        ghost,
                                    });
                                }
                                ui.end_row();
                            }
                        });
                });
        });

    // click fuori dalla finestra → chiudi (ma non nello stesso frame dell'apertura)
    let clicked_outside = resp
        .map(|r| r.response.clicked_elsewhere())
        .unwrap_or(false);
    if !open || (!just_opened && clicked_outside) {
        state.show_worker_visibility = false;
        state.worker_visibility_search.clear();
    }
}

// ── Flusso "Sposta" effort (blocco / devs) ──────────────────────────────────

/// Intervallo [min, max] di settimana coperto da un insieme di spostamenti.
pub(crate) fn moves_span(moves: &[(DevId, Vec<WeekId>)]) -> Option<(usize, usize)> {
    let mut lo = usize::MAX;
    let mut hi = usize::MIN;
    for (_, ws) in moves {
        for w in ws {
            lo = lo.min(w.0);
            hi = hi.max(w.0);
        }
    }
    (lo <= hi).then_some((lo, hi))
}

/// Costruisce il passo "Params": numero settimane vuoto e milestone del
/// progetto, pre-selezionando quelle che cadono nell'intervallo spostato.
pub(crate) fn make_move_params(
    app: &App,
    proj: ProjectId,
    moves: Vec<(DevId, Vec<WeekId>)>,
) -> MoveDialog {
    let span = moves_span(&moves);
    let milestones = app
        .projects
        .list_project_milestones(proj)
        .into_iter()
        .map(|(id, w)| {
            let name = app.milestones.get_name(id).unwrap_or("?").to_string();
            let inside = span.is_some_and(|(lo, hi)| w.0 >= lo && w.0 <= hi);
            (id, name, inside)
        })
        .collect();
    MoveDialog::Params {
        proj,
        moves,
        weeks_text: String::new(),
        milestones,
        from: None,
    }
}

/// Passo "Params" di «Sposta efforts»: come `make_move_params`, più le date di
/// inizio e fine del gruppo collegate al numero di settimane. All'apertura la
/// fine del gruppo va nella settimana cliccata (`week`).
pub(crate) fn make_move_devs_params(
    app: &App,
    proj: ProjectId,
    moves: Vec<(DevId, Vec<WeekId>)>,
    week: WeekId,
) -> MoveDialog {
    let mut params = make_move_params(app, proj, moves);
    if let MoveDialog::Params {
        moves,
        weeks_text,
        from,
        ..
    } = &mut params
        && let Some((first, last)) = moves_span(moves)
    {
        let delta = weeks_to_date(last, week.0 as i32);
        *weeks_text = delta.to_string();
        *from = Some(MoveFrom { first, last, delta });
    }
    params
}

/// Settimane di cui spostare la settimana `from` (un lunedì) perché finisca
/// in quella che contiene `day`.
pub(crate) fn weeks_to_date(from: usize, day: i32) -> i64 {
    let monday = local_to_days(&primo_giorno_settimana_corrente(&days_to_local(day)));
    (monday as i64 - from as i64).div_euclid(WEEK_STEP as i64)
}

/// Settimana `w` spostata di `delta` settimane, in giorni.
fn shifted_day(w: usize, delta: i64) -> i32 {
    (w as i64 + delta * WEEK_STEP as i64) as i32
}

pub(crate) fn move_dialog_window(
    ctx: &egui::Context,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    if state.move_dialog.is_none() {
        return;
    }
    let just_opened = !state.move_dialog_was_open;
    state.move_dialog_was_open = true;

    let mut open = true; // pulsante [x] della finestra
    let mut close = false; // termina l'intero flusso
    let mut next: Option<MoveDialog> = None; // passa allo step successivo

    match state.move_dialog.as_mut().unwrap() {
        MoveDialog::SelectDevs {
            proj,
            candidates,
            selected,
            week,
        } => {
            egui::Window::new("Sposta efforts")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label("Seleziona i dev da spostare:");
                    ui.add_space(4.0);
                    let currently_all = candidates.iter().all(|(id, _)| selected.contains(id));
                    if let Some(v) = select_all_checkbox(ui, currently_all) {
                        if v {
                            for (id, _) in candidates.iter() {
                                selected.insert(*id);
                            }
                        } else {
                            selected.clear();
                        }
                    }
                    for (id, name) in candidates.iter() {
                        let mut on = selected.contains(id);
                        if ui.checkbox(&mut on, name).changed() {
                            if on {
                                selected.insert(*id);
                            } else {
                                selected.remove(id);
                            }
                        }
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        let any = !selected.is_empty();
                        if ui.add_enabled(any, egui::Button::new("Avanti")).clicked() {
                            let mut moves: Vec<(DevId, Vec<WeekId>)> = Vec::new();
                            for (d, _) in candidates.iter() {
                                if selected.contains(d) {
                                    let ws = app.projects.dev_effort_weeks(*proj, *d);
                                    if !ws.is_empty() {
                                        moves.push((*d, ws));
                                    }
                                }
                            }
                            next = Some(make_move_devs_params(app, *proj, moves, *week));
                        }
                        if ui.button("Annulla").clicked() {
                            close = true;
                        }
                    });
                });
        }
        MoveDialog::Params {
            proj,
            moves,
            weeks_text,
            milestones,
            from,
        } => {
            egui::Window::new("Sposta effort")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label("Di quante settimane spostare?");
                    ui.weak("(+ verso destra, − verso sinistra)");
                    let le = ui.add(
                        egui::TextEdit::singleline(weeks_text)
                            .desired_width(80.0)
                            .hint_text("es. 2 o -3"),
                    );
                    if just_opened {
                        le.request_focus();
                        // Già compilato («Sposta efforts»): tutto selezionato, così
                        // digitando si sostituisce invece di accodare.
                        if let Some(mut st) = egui::TextEdit::load_state(ui.ctx(), le.id) {
                            let all = egui::text::CCursorRange::two(
                                egui::text::CCursor::new(0),
                                egui::text::CCursor::new(weeks_text.chars().count()),
                            );
                            st.cursor.set_char_range(Some(all));
                            st.store(ui.ctx(), le.id);
                        }
                    }
                    let entered = le.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                    // «Sposta efforts»: inizio e fine del gruppo dopo lo spostamento,
                    // collegate al numero di settimane (il gruppo si sposta intero).
                    if let Some(f) = from.as_mut() {
                        if le.changed()
                            && let Ok(n) = weeks_text.trim().parse::<i64>()
                        {
                            f.delta = n;
                        }
                        ui.add_space(4.0);
                        let mut picked = None;
                        egui::Grid::new("move_devs_dates").show(ui, |ui| {
                            for (label, salt, w) in [
                                ("Sposta inizio qua", "move_devs_start", f.first),
                                ("Sposta fine qua", "move_devs_end", f.last),
                            ] {
                                ui.label(label);
                                let mut date = days_to_local(shifted_day(w, f.delta));
                                let r = ui.add(
                                    egui_extras::DatePickerButton::new(&mut date)
                                        .id_salt(salt)
                                        .format("%Y-%m-%d"),
                                );
                                if r.changed() {
                                    picked = Some(weeks_to_date(w, local_to_days(&date)));
                                }
                                ui.end_row();
                            }
                        })
                        .response
                        .on_hover_text(
                            "Settimana in cui inizia (o finisce) il gruppo dei dev dopo lo \
                             spostamento: i dev si spostano tutti dello stesso numero di \
                             settimane.",
                        );
                        if let Some(n) = picked {
                            f.delta = n;
                            *weeks_text = n.to_string();
                        }
                    }

                    if !milestones.is_empty() {
                        ui.separator();
                        ui.label("Milestone da spostare insieme:");
                        let currently_all = milestones.iter().all(|(_, _, s)| *s);
                        if let Some(v) = select_all_checkbox(ui, currently_all) {
                            for (_, _, s) in milestones.iter_mut() {
                                *s = v;
                            }
                        }
                        for (_, name, sel) in milestones.iter_mut() {
                            ui.checkbox(sel, name.as_str());
                        }
                    }

                    ui.separator();
                    ui.horizontal(|ui| {
                        let confirm = ui.button("Sposta").clicked() || entered;
                        if confirm
                            && let Ok(n) = weeks_text.trim().parse::<i64>()
                        {
                            if n == 0 {
                                close = true;
                            } else {
                                let sel_ms: Vec<MilestoneId> = milestones
                                    .iter()
                                    .filter(|(_, _, s)| *s)
                                    .map(|(id, _, _)| *id)
                                    .collect();
                                match app.projects.move_overflow_side(*proj, moves, n) {
                                    Some(end_side) => {
                                        next = Some(MoveDialog::Overflow {
                                            proj: *proj,
                                            moves: moves.clone(),
                                            delta: n,
                                            milestones: sel_ms,
                                            end_side,
                                        });
                                    }
                                    None => {
                                        actions.push(Action::MoveEffort {
                                            proj: *proj,
                                            moves: moves.clone(),
                                            delta: n,
                                            milestones: sel_ms,
                                            resolution: OverflowResolution::None,
                                        });
                                        close = true;
                                    }
                                }
                            }
                        }
                        if ui.button("Annulla").clicked() {
                            close = true;
                        }
                    });
                });
        }
        MoveDialog::Overflow {
            proj,
            moves,
            delta,
            milestones,
            end_side,
        } => {
            egui::Window::new("Sforamento confine")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.label(if *end_side {
                        "L'effort spostato supera la fine del progetto."
                    } else {
                        "L'effort spostato supera l'inizio del progetto."
                    });
                    ui.add_space(6.0);
                    let push = |actions: &mut Vec<Action>, resolution| {
                        actions.push(Action::MoveEffort {
                            proj: *proj,
                            moves: moves.clone(),
                            delta: *delta,
                            milestones: milestones.clone(),
                            resolution,
                        });
                    };
                    ui.horizontal(|ui| {
                        let move_lbl = if *end_side {
                            "Sposta la fine del progetto"
                        } else {
                            "Sposta l'inizio del progetto"
                        };
                        if ui.button(move_lbl).clicked() {
                            push(actions, OverflowResolution::MoveBoundary);
                            close = true;
                        }
                        let lose_lbl = if *end_side {
                            "Perdi le settimane oltre la fine"
                        } else {
                            "Perdi le settimane prima dell'inizio"
                        };
                        if ui.button(lose_lbl).clicked() {
                            push(actions, OverflowResolution::Truncate);
                            close = true;
                        }
                        if ui.button("Annulla").clicked() {
                            close = true;
                        }
                    });
                });
        }
    }

    if let Some(n) = next {
        state.move_dialog = Some(n);
        state.move_dialog_was_open = false; // rifocalizza lo step successivo
    } else if close || !open {
        state.move_dialog = None;
        state.move_dialog_was_open = false;
    }
}

// ── Popup di modifica (tripletta / inizio / fine / categoria / priorità) ───────────────

pub(crate) fn popup_window(
    ctx: &egui::Context,
    app: &App,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    if state.popup.is_none() {
        return;
    }
    // Prima comparsa della finestra: dà il focus al campo di testo.
    let just_opened = !state.popup_was_open;
    state.popup_was_open = true;
    let popup = state.popup.as_mut().unwrap();
    let mut open = true;
    let mut close = false;

    match popup {
        Popup::Tripletta { proj, text } => {
            egui::Window::new("Tripletta")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut open)
                .show(ctx, |ui| {
                    let le = ui.add(
                        egui::TextEdit::singleline(text)
                            .desired_width(220.0)
                            .font(cell_font()),
                    );
                    if just_opened {
                        le.request_focus();
                    }
                    let entered = le.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    ui.horizontal(|ui| {
                        if ui.button("OK").clicked() || entered {
                            actions.push(Action::SetProjectTripletta {
                                proj: *proj,
                                text: text.clone(),
                            });
                            close = true;
                        }
                        if ui.button("Annulla").clicked() {
                            close = true;
                        }
                    });
                });
        }
        Popup::ProjectNotes {
            proj,
            weeks,
            current,
        } => {
            let title = format!("Note progetto: {}", app.projects.get_tripletta(*proj));
            egui::Window::new(title)
                .collapsible(false)
                .resizable(true)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut open)
                .show(ctx, |ui| {
                    // Cap in altezza + scroll: con tante settimane l'elenco
                    // scorre invece di far crescere la finestra oltre lo schermo.
                    let max_h = (ui.ctx().content_rect().height() - 160.0).max(200.0);
                    egui::ScrollArea::vertical()
                        .scroll_source(drag_scroll())
                        .max_height(max_h.min(480.0))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for (i, (week, text)) in weeks.iter_mut().enumerate() {
                                let label = week_label(week.0 as i32);
                                let is_current = *week == *current;
                                if i > 0 {
                                    ui.add_space(8.0);
                                }
                                if is_current {
                                    // Settimana corrente: intestazione evidenziata
                                    // e nota modificabile.
                                    ui.colored_label(g(EFFORT_ORANGE), format!("--- {label} ---"));
                                    let te = ui.add(
                                        egui::TextEdit::multiline(text)
                                            .desired_rows(3)
                                            .desired_width(420.0)
                                            .font(cell_font()),
                                    );
                                    if just_opened {
                                        te.request_focus();
                                    }
                                } else {
                                    // Settimane passate: sola lettura, solo testo.
                                    ui.label(format!("--- {label} ---"));
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(text.as_str()).font(cell_font()),
                                        )
                                        .wrap(),
                                    );
                                }
                            }
                        });
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Salva").clicked() {
                            // Scarta le voci vuote: una settimana viene salvata
                            // solo se contiene testo.
                            let map: HashMap<WeekId, String> = weeks
                                .iter()
                                .filter(|(_, t)| !t.trim().is_empty())
                                .map(|(w, t)| (*w, t.clone()))
                                .collect();
                            actions.push(Action::SetProjectNotes {
                                proj: *proj,
                                notes: map,
                            });
                            close = true;
                        }
                        if ui.button("Annulla").clicked() {
                            close = true;
                        }
                    });
                });
        }
        Popup::Start { proj, text } => {
            date_popup_window(
                ctx,
                "Data inizio (yy-mm-dd)",
                text,
                &mut open,
                &mut close,
                just_opened,
                |date| {
                    actions.push(Action::SetProjectStartWeek { proj: *proj, date });
                },
            );
        }
        Popup::End { proj, text } => {
            date_popup_window(
                ctx,
                "Data fine (yy-mm-dd)",
                text,
                &mut open,
                &mut close,
                just_opened,
                |date| {
                    actions.push(Action::SetProjectEndWeek { proj: *proj, date });
                },
            );
        }
        Popup::Category { proj } => {
            egui::Window::new("Categoria")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut open)
                .show(ctx, |ui| {
                    if ui.button("— Nessuna").clicked() {
                        actions.push(Action::SetProjectCategory {
                            proj: *proj,
                            cat: None,
                        });
                        close = true;
                    }
                    // Le categorie nascoste non si propongono (tranne quella
                    // che il progetto ha già).
                    let current = app.projects.get_category(*proj);
                    for (id, name) in app.categories.list() {
                        if app.categories.is_hidden(id) && current != Some(id) {
                            continue;
                        }
                        if ui.button(name).clicked() {
                            actions.push(Action::SetProjectCategory {
                                proj: *proj,
                                cat: Some(id),
                            });
                            close = true;
                        }
                    }
                });
        }
        Popup::Priority { proj } => {
            egui::Window::new("Priorità")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .open(&mut open)
                .show(ctx, |ui| {
                    if ui.button("— Nessuna").clicked() {
                        actions.push(Action::SetProjectPriority {
                            proj: *proj,
                            pri: None,
                        });
                        close = true;
                    }
                    // Le priorità nascoste non si propongono (tranne quella
                    // che il progetto ha già).
                    let current = app.projects.get_priority(*proj);
                    for (id, name) in app.priorities.list() {
                        if app.priorities.is_hidden(id) && current != Some(id) {
                            continue;
                        }
                        if ui.button(name).clicked() {
                            actions.push(Action::SetProjectPriority {
                                proj: *proj,
                                pri: Some(id),
                            });
                            close = true;
                        }
                    }
                });
        }
        Popup::WorkerMax { worker, name, text } => {
            hours_popup_window(
                ctx,
                &format!("Ore max: {name}"),
                text,
                &mut open,
                &mut close,
                just_opened,
                |hours| {
                    actions.push(Action::SetWorkerMaxHours {
                        worker: *worker,
                        hours,
                    });
                },
                DEFAULT_MAX_HOURS,
            );
        }
        Popup::WorkerWeekMax {
            worker,
            name,
            week,
            text,
        } => {
            // "Default" = max globale del worker (azzera l'override per la settimana).
            let global_max = app.workers.get_max_hours(*worker);
            hours_popup_window(
                ctx,
                &format!("Override settimana - {name}"),
                text,
                &mut open,
                &mut close,
                just_opened,
                |hours| {
                    actions.push(Action::SetWorkerWeekOverride {
                        worker: *worker,
                        week: *week,
                        hours,
                    });
                },
                global_max,
            );
        }
        Popup::BulkWeekMax {
            week,
            date,
            text,
            holiday,
            holiday_initial,
        } => {
            // "Default" = 40 → azzera l'override per tutti i worker su questa settimana.
            // La spunta ferie vale per tutti i pulsanti di conferma (non Annulla):
            // accesa ⇒ ferie, con le ore inserite (chi è in malattia resta in malattia);
            // spenta dopo essere partita accesa ⇒ ferie tolte; altrimenti invariato.
            let choice = if *holiday || *holiday_initial {
                Some(*holiday)
            } else {
                None
            };
            hours_popup_window_with(
                ctx,
                &format!("Limite settimana (tutti) - {date}"),
                text,
                &mut open,
                &mut close,
                just_opened,
                |hours| {
                    actions.push(Action::SetBulkWeekLimit {
                        week: *week,
                        hours,
                        holiday: choice,
                    });
                },
                DEFAULT_MAX_HOURS,
                |ui| {
                    ui.checkbox(holiday, "Metti tutti i worker in ferie")
                        .on_hover_text(
                            "Stato «Ferie» per la settimana a tutti i worker, tranne \
                             quelli in «Malattia»; le ore sono quelle inserite. Togliendo la spunta \
                             (se tutti erano in ferie) le ferie vengono rimosse.",
                        );
                },
            );
        }
    }

    if close || !open {
        state.popup = None;
        state.popup_was_open = false;
    }
}

/// Finestra con campo data + OK / Rimuovi / Annulla. `on_confirm` riceve la stringa
/// data ("" = rimuovi).
pub(crate) fn date_popup_window(
    ctx: &egui::Context,
    title: &str,
    text: &mut String,
    open: &mut bool,
    close: &mut bool,
    just_opened: bool,
    mut on_confirm: impl FnMut(String),
) {
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(open)
        .show(ctx, |ui| {
            let _ = just_opened;
            // Selezione col mouse: il calendario è inizializzato con la data
            // corrente del campo (o con oggi, se non impostata). Quando l'utente
            // sceglie un giorno, la stringa `text` viene aggiornata.
            let mut date = parse_ymd(text).unwrap_or_else(today);
            let picked = ui.add(
                egui_extras::DatePickerButton::new(&mut date)
                    .id_salt(title)
                    .format("%Y-%m-%d"),
            );
            if picked.changed() {
                *text = date.to_string();
            }
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    on_confirm(text.clone());
                    *close = true;
                }
                if ui.button("Rimuovi").clicked() {
                    on_confirm(String::new());
                    *close = true;
                }
                if ui.button("Annulla").clicked() {
                    *close = true;
                }
            });
        });
}

/// Finestra con campo numerico (ore max) + OK / Default / Annulla.
/// `on_confirm` riceve le ore (u32); il pulsante "Default" conferma `default_hours`,
/// che azzera l'override/limite (vedi `Worker::set_max_hours` / `set_week_override`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn hours_popup_window(
    ctx: &egui::Context,
    title: &str,
    text: &mut String,
    open: &mut bool,
    close: &mut bool,
    just_opened: bool,
    on_confirm: impl FnMut(u32),
    default_hours: u32,
) {
    hours_popup_window_with(
        ctx,
        title,
        text,
        open,
        close,
        just_opened,
        on_confirm,
        default_hours,
        |_| {},
    );
}

/// Come `hours_popup_window`, con `extra` disegnato tra il campo e i pulsanti
/// (letto prima della conferma, quindi i valori scelti valgono per i pulsanti).
#[allow(clippy::too_many_arguments)]
pub(crate) fn hours_popup_window_with(
    ctx: &egui::Context,
    title: &str,
    text: &mut String,
    open: &mut bool,
    close: &mut bool,
    just_opened: bool,
    mut on_confirm: impl FnMut(u32),
    default_hours: u32,
    extra: impl FnOnce(&mut egui::Ui),
) {
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .open(open)
        .show(ctx, |ui| {
            let le = ui.add(
                egui::TextEdit::singleline(text)
                    .desired_width(120.0)
                    .font(cell_font()),
            );
            if just_opened {
                le.request_focus();
            }
            let entered = le.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            extra(ui);
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() || entered {
                    if let Ok(hours) = text.trim().parse::<u32>() {
                        on_confirm(hours);
                    }
                    *close = true;
                }
                if ui.button("Default").clicked() {
                    on_confirm(default_hours);
                    *close = true;
                }
                if ui.button("Zero").clicked() {
                    on_confirm(0);
                    *close = true;
                }
                if ui.button("Annulla").clicked() {
                    *close = true;
                }
            });
        });
}
