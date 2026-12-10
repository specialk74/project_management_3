//! Applicazione delle azioni raccolte durante il disegno (`Action`): `apply`
//! smista per area, ogni `apply_*` modifica `App` e lo stato della UI.
//!
//! Un'azione nuova va messa in **due** punti: nello smistamento di `apply` (il
//! compilatore lo pretende) e nel `match` della sua area (lo controlla il test
//! `every_action_is_handled_by_its_area`).

use super::*;

impl PjmApp {
    /// Applica un'azione passandola alla funzione della sua area.
    pub(crate) fn apply(&mut self, a: Action) {
        match a {
            Action::Undo
            | Action::Redo
            | Action::Save
            | Action::Open
            | Action::SetPowerBiExport(..) => self.apply_file(a),
            Action::OpenCompare
            | Action::CompareCopyDev { .. }
            | Action::CompareCopyProject { .. } => self.apply_compare(a),
            Action::NewProject
            | Action::CloneProject { .. }
            | Action::SetProjectName { .. }
            | Action::SetProjectTripletta { .. }
            | Action::SetProjectNotes { .. }
            | Action::SetProjectStartWeek { .. }
            | Action::SetProjectEndWeek { .. }
            | Action::MoveProjectBound { .. }
            | Action::SetProjectCategory { .. }
            | Action::SetProjectPriority { .. }
            | Action::SetProjectEnabled { .. }
            | Action::SetProjectStatus { .. }
            | Action::MoveProjectUp { .. }
            | Action::MoveProjectDown { .. }
            | Action::AddDevToProject { .. }
            | Action::DelRow { .. }
            | Action::SetDevHideEffort { .. }
            | Action::SetDevNote { .. } => self.apply_project(a),
            Action::CommitCell { .. }
            | Action::OpenCellEditor { .. }
            | Action::SetNote { .. }
            | Action::AddRow { .. }
            | Action::SetDevEffort { .. }
            | Action::SetDevDeclaredPct { .. }
            | Action::AutoFillEffort { .. }
            | Action::BulkFillEffort { .. }
            | Action::BulkClearEffort { .. }
            | Action::ClearEfforts { .. }
            | Action::MoveEffort { .. }
            | Action::SwapWorker { .. }
            | Action::RemoveWorkerEffort { .. } => self.apply_effort(a),
            Action::AddWorker(..)
            | Action::AddDev(..)
            | Action::AddCategory(..)
            | Action::AddPriority(..)
            | Action::RenameWorker { .. }
            | Action::RenameDev { .. }
            | Action::RenameCategory { .. }
            | Action::RenamePriority { .. }
            | Action::SetWorkerArchived { .. }
            | Action::SetDevHidden { .. }
            | Action::SetCategoryHidden { .. }
            | Action::SetPriorityHidden { .. }
            | Action::SetDevHiddenInTotals { .. }
            | Action::DeleteWorker(..)
            | Action::DeleteDev(..)
            | Action::DeleteCategory(..)
            | Action::DeletePriority(..) => self.apply_registry(a),
            Action::SetWorkerMaxHours { .. }
            | Action::SetWorkerGhost { .. }
            | Action::SetWorkerHiddenInFooter { .. }
            | Action::SetWorkerShownInFind { .. }
            | Action::SetWorkerDevShares { .. }
            | Action::SetWorkerWeekOverride { .. }
            | Action::SetWorkerWeekNote { .. }
            | Action::SetWorkerWeekStatus { .. }
            | Action::SetBulkWeekLimit { .. } => self.apply_worker(a),
            Action::CreateMilestone(..)
            | Action::CreateProjectMilestone { .. }
            | Action::SetMilestoneColor { .. }
            | Action::SetMilestoneKind { .. }
            | Action::SetMilestoneCategory { .. }
            | Action::DeleteMilestone { .. }
            | Action::AddProjectMilestone { .. }
            | Action::RemoveProjectMilestone { .. }
            | Action::ClearProjectMilestones { .. } => self.apply_milestone(a),
            Action::AddRule(..)
            | Action::UpdateRule(..)
            | Action::DeleteRule(..)
            | Action::ApplyRuleNow(..)
            | Action::ImportRulesText
            | Action::ImportRules(..)
            | Action::ExportRulesText
            | Action::ExportRulesLog => self.apply_rules(a),
            Action::ExportPdf
            | Action::ExportPdfSelected { .. }
            | Action::ExportPdfProject { .. }
            | Action::ExportSvgProject { .. }
            | Action::ExportTrend
            | Action::GenerateReport { .. }
            | Action::GenerateMinuta { .. }
            | Action::ExportEffortCsv { .. } => self.apply_export(a),
            Action::ExportWorkerMatrix { .. }
            | Action::ExportWorkerMatrixCsv { .. }
            | Action::ExportWorkerPies { .. }
            | Action::ExportWorkerPiesCsv { .. }
            | Action::ExportWorkerEffort { .. }
            | Action::ExportWorkerEffortCsv { .. }
            | Action::ExportDemand { .. }
            | Action::ExportDemandCsv { .. }
            | Action::ExportSaturationCsv => self.apply_view_export(a),
        }
    }

    /// File e cronologia: annulla/ripeti, salva, apri, export automatico Power BI.
    fn apply_file(&mut self, a: Action) {
        match a {
            Action::Undo | Action::Redo => {
                // Prima chiude nella cronologia le modifiche già fatte in
                // questo frame, così si annulla davvero l'ultima.
                self.record_undo();
                let undo = matches!(a, Action::Undo);
                let snap = if undo { self.ui.undo.undo() } else { self.ui.undo.redo() };
                if let Some(ron) = snap {
                    let before = self.app.clone();
                    self.restore_snapshot(&ron);
                    let c = crate::undo_diff::changes(&before, &self.app);
                    let in_grid = !(c.cells.is_empty() && c.devs.is_empty() && c.projects.is_empty());
                    if in_grid {
                        // La griglia ci va e brilla; la notifica la dà `body`.
                        self.ui.undo_flash = Some(UndoFlash {
                            cells: c.cells.iter().map(|&(p, d, w, k)| (p, d, w.0 as i32, k)).collect(),
                            drawn: HashMap::new(),
                            devs: c.devs.into_iter().collect(),
                            projects: c.projects.into_iter().collect(),
                            start: None,
                            pending: Some(undo),
                        });
                    } else {
                        let what = if undo { "Modifica annullata" } else { "Modifica ripetuta" };
                        self.ui.toast_info(if c.other {
                            format!("{what}: worker, dev, categorie, milestone o impostazioni")
                        } else {
                            what.to_string()
                        });
                    }
                }
            }
            Action::Save => {
                // Solo un salvataggio riuscito azzera "modificato": altrimenti il
                // file resterebbe segnato come allineato al disco senza esserlo.
                if self.save_to_disk() {
                    self.ui.changed = false;
                    self.sync_baseline();
                    self.ui.toast_ok(notice_now("File salvato"));
                }
            }
            Action::Open => {
                if let Some(path_buf) = rfd::FileDialog::new()
                    .add_filter("RON files", &["ron"])
                    .pick_file()
                {
                    let path = path_buf.to_string_lossy().to_string();
                    match App::load_reporting_missing(&path) {
                        Ok((loaded, missing)) => {
                            self.app = loaded;
                            self.reset_undo();
                            self.ui.current_file = path;
                            self.ui.name_buffers.clear();
                            self.ui.effort_buffers.clear();
                            self.ui.declared_buffers.clear();
                            self.ui.editing = None;
                            self.app.compute_sovra();
                            self.ui.changed = false;
                            self.sync_baseline();
                            // Validazione schema: segnala riferimenti pendenti.
                            self.ui.load_error = combine_issues(None, self.app.validate());
                            self.write_missing_settings(&missing);
                        }
                        Err(e) => {
                            self.ui.load_error = Some(format!("Impossibile aprire «{path}»:\n{e}"));
                        }
                    }
                }
            }
            Action::SetPowerBiExport(on) => {
                if self.app.powerbi_export != on {
                    self.app.powerbi_export = on;
                    self.mark_changed();
                    if on {
                        // Subito, senza aspettare il prossimo salvataggio.
                        match crate::powerbi::export(&self.app, &self.ui.current_file) {
                            Ok(_) => self.ui.toast_ok(format!(
                                "CSV per Power BI in {}",
                                crate::powerbi::folder_for(&self.ui.current_file).display()
                            )),
                            Err(e) => self.ui.toast_warn(e),
                        }
                    }
                }
            }
            _ => unreachable!("azione di un'altra area"),
        }
    }

    /// Finestra di confronto fra due file (`compare.rs`).
    fn apply_compare(&mut self, a: Action) {
        match a {
            Action::OpenCompare => {
                if let Some(path_buf) = rfd::FileDialog::new()
                    .add_filter("RON files", &["ron"])
                    .pick_file()
                {
                    let path = path_buf.to_string_lossy().to_string();
                    match App::load(&path) {
                        Ok(mut loaded) => {
                            loaded.compute_sovra();
                            let pairs = common_project_pairs(&self.app, &loaded);
                            if pairs.is_empty() {
                                self.ui.load_error = Some(format!(
                                    "Nessun progetto diverso: i progetti in comune (per \
                                     tripletta) col file «{path}» sono identici (oppure non \
                                     ce ne sono in comune)."
                                ));
                            } else {
                                self.ui.compare = Some(CompareState {
                                    other_app: loaded,
                                    other_path: path,
                                    pairs,
                                    stage: CompareStage::Select,
                                    scroll_x: 0.0,
                                    scroll_y: 0.0,
                                });
                            }
                        }
                        Err(e) => {
                            self.ui.load_error = Some(format!(
                                "Impossibile aprire «{path}» per il confronto:\n{e}"
                            ));
                        }
                    }
                }
            }
            Action::CompareCopyDev {
                off,
                par,
                dev,
                to_official,
            } => {
                let Some(cmp) = self.ui.compare.as_mut() else {
                    return;
                };
                if to_official {
                    // parallelo → ufficiale (import reale): copia il SingleDev dal
                    // progetto parallelo a quello ufficiale.
                    let src = cmp.other_app.projects.get_single_dev(par, dev).cloned();
                    copy_dev_into(&mut self.app, off, dev, src);
                    self.mark_changed();
                } else {
                    // ufficiale → parallelo (solo in memoria).
                    let src = self.app.projects.get_single_dev(off, dev).cloned();
                    copy_dev_into(&mut cmp.other_app, par, dev, src);
                    cmp.other_app.compute_sovra();
                }
            }
            Action::CompareCopyProject {
                off,
                par,
                to_official,
            } => {
                let Some(cmp) = self.ui.compare.as_mut() else {
                    return;
                };
                if to_official {
                    // parallelo → ufficiale (import reale dell'intero progetto).
                    let src = cmp.other_app.clone();
                    copy_project_into(&mut self.app, off, &src, par);
                    self.mark_changed();
                } else {
                    // ufficiale → parallelo (solo in memoria).
                    let src = self.app.clone();
                    copy_project_into(&mut cmp.other_app, par, &src, off);
                    cmp.other_app.compute_sovra();
                }
            }
            _ => unreachable!("azione di un'altra area"),
        }
    }

    /// Dati generali di un progetto: creazione, date, stato, dev presenti, ordine.
    fn apply_project(&mut self, a: Action) {
        match a {
            Action::NewProject => {
                let start = Some(WeekId(current_monday_days() as usize));
                self.app.projects.add("Nuovo Progetto", None, start);
                self.mark_changed();
            }
            Action::CloneProject { src } => {
                if let Some(new) = clone_project(&mut self.app, src) {
                    self.mark_changed();
                    self.ui.jump_to_project = Some(new);
                    let label = project_label(&self.app, new);
                    self.ui.toast_ok(format!("Progetto clonato: {label}"));
                }
            }
            Action::SetProjectName { proj, name } => {
                self.app.projects.set_project_info(proj, &name);
                self.ui.changed = true;
            }
            Action::SetProjectTripletta { proj, text } => {
                self.app.projects.set_tripletta(proj, &text);
                self.mark_changed();
            }
            Action::SetProjectNotes { proj, notes } => {
                self.app.projects.set_notes(proj, notes);
                self.mark_changed();
            }
            Action::SetProjectStartWeek { proj, date } => {
                self.app
                    .projects
                    .set_project_start_week(proj, week_from_date_str(&date));
                self.mark_changed();
            }
            Action::SetProjectEndWeek { proj, date } => {
                self.app
                    .projects
                    .set_project_end_week(proj, week_from_date_str(&date));
                self.mark_changed();
            }
            Action::MoveProjectBound { proj, bound, week } => {
                if move_project_bound(&mut self.app, proj, bound, week) {
                    self.mark_changed();
                }
            }
            Action::SetProjectCategory { proj, cat } => {
                self.app.projects.set_category(proj, cat);
                self.mark_changed();
            }
            Action::SetProjectPriority { proj, pri } => {
                if self.app.projects.get_priority(proj) != pri {
                    self.app.projects.set_priority(proj, pri);
                    self.mark_changed();
                }
            }
            Action::SetProjectEnabled { proj, enabled } => {
                // Filtro di sola visualizzazione: non persistito, non marca come
                // modificato (come il filtro per worker).
                self.app.projects.set_enable(proj, Enable(enabled));
            }
            Action::SetProjectStatus { proj, status } => {
                self.app.projects.set_status(proj, status);
                self.mark_changed();
            }
            Action::MoveProjectUp { proj } => {
                if self.app.projects.move_up(proj) {
                    self.mark_changed();
                }
            }
            Action::MoveProjectDown { proj } => {
                if self.app.projects.move_down(proj) {
                    self.mark_changed();
                }
            }
            Action::AddDevToProject { proj, dev, add } => {
                if add {
                    self.app.projects.add_dev(proj, dev);
                } else {
                    self.app.projects.del_dev(proj, dev);
                }
                self.mark_changed();
            }
            Action::DelRow { proj, dev } => {
                self.app.projects.del_row(proj, dev);
                self.mark_changed();
            }
            Action::SetDevHideEffort { proj, dev, hide } => {
                self.app.projects.set_dev_hide_effort(proj, dev, hide);
                self.mark_changed();
            }
            Action::SetDevNote { proj, dev, note } => {
                self.app.projects.set_dev_note(proj, dev, &note);
                self.mark_changed();
            }
            _ => unreachable!("azione di un'altra area"),
        }
    }

    /// Ore: celle della griglia, inserimenti e cancellazioni multiple, pianificato e % dichiarata.
    fn apply_effort(&mut self, a: Action) {
        match a {
            Action::CommitCell {
                proj,
                dev,
                week,
                rows,
                notes,
            } => {
                self.app.projects.reset_effort(proj, dev, week);
                for (text, note) in rows.iter().zip(notes.iter()) {
                    let Some((name, e)) = parse_cell(text) else {
                        continue;
                    };
                    if let Some(wid) = self.app.workers.get_id_by_name(name) {
                        self.app
                            .projects
                            .add_effort(proj, dev, week, wid, Effort(e));
                        if !note.is_empty() {
                            self.app.projects.set_note(proj, dev, week, wid, note);
                        }
                    }
                }
                self.mark_changed();
            }
            Action::OpenCellEditor {
                proj,
                dev,
                week,
                row,
            } => {
                let slots =
                    gather_slots(&self.app, proj, dev, week, row + 1, &self.ui.worker_filter);
                let (text, note, _) = &slots[row];
                self.ui.editing = Some(Editing::open(proj, dev, week, row, text, note));
            }
            Action::SetNote {
                proj,
                dev,
                week,
                worker,
                note,
            } => {
                if let Some(wid) = self.app.workers.get_id_by_name(&worker) {
                    self.app.projects.set_note(proj, dev, week, wid, &note);
                    self.mark_changed();
                }
            }
            Action::AddRow { proj, dev } => {
                if let Some(week) = self.app.projects.get_week_with_max_worker(proj, dev) {
                    self.app
                        .projects
                        .add_effort(proj, dev, week, WORKER_ID_ZERO, Effort(0));
                    self.mark_changed();
                }
            }
            Action::SetDevEffort { proj, dev, effort } => {
                self.app.projects.add_dev_effort(proj, dev, Effort(effort));
                self.mark_changed();
            }
            Action::SetDevDeclaredPct { proj, dev, pct } => {
                // Registra nello storico con la settimana corrente; marca come
                // modificato solo se lo storico è davvero cambiato.
                if self
                    .app
                    .projects
                    .set_dev_declared_pct(proj, dev, current_week_id(), pct)
                {
                    self.mark_changed();
                }
            }
            Action::AutoFillEffort { proj, dev, start, workers, hours, backward, overwrite } => {
                let today = current_week_id();
                let plan = auto_fill_plan(&self.app, proj, dev, start, &workers, hours, backward, overwrite, today);
                for (w, wid, h) in &plan.cells {
                    self.app.projects.add_effort(proj, dev, *w, *wid, Effort(*h));
                }
                if !plan.cells.is_empty() {
                    self.mark_changed();
                }
                if plan.left > 0 {
                    self.ui.toast_warn(format!(
                        "Inserimento automatico: arrivati alla {}, restano {}h non inserite.",
                        auto_fill_limit_label(&self.app, proj, backward, today),
                        plan.left
                    ));
                }
            }
            Action::BulkFillEffort {
                proj,
                dev,
                start,
                workers,
                effort,
                weeks,
                until,
                overwrite,
            } => {
                if bulk_fill_effort(&mut self.app, proj, dev, start, &workers, effort, weeks, until, overwrite) {
                    self.mark_changed();
                }
            }
            Action::BulkClearEffort { proj, dev, cells } => {
                let mut changed = false;
                for (w, wid) in cells {
                    changed |= self.app.projects.remove_worker_effort(proj, dev, w, wid);
                }
                if changed {
                    self.mark_changed();
                }
            }
            Action::ClearEfforts { proj, dev } => {
                if self.app.projects.clear_efforts(proj, dev) {
                    self.mark_changed();
                }
            }
            Action::MoveEffort {
                proj,
                moves,
                delta,
                milestones,
                resolution,
            } => {
                self.app
                    .projects
                    .move_effort(proj, &moves, delta, &milestones, resolution);
                self.mark_changed();
            }
            Action::SwapWorker { from, to, targets, start } => {
                let (cells, touched) = swap_worker(&mut self.app, from, to, &targets, start);
                let (a, b) = (
                    self.app.workers.get_name_by_id(from).to_string(),
                    self.app.workers.get_name_by_id(to).to_string(),
                );
                if cells > 0 {
                    self.mark_changed();
                    self.ui.toast_ok(format!(
                        "Scambio worker: {a} → {b}, {cells} celle in {touched} progetti dal {}.",
                        week_label(start.0 as i32)
                    ));
                } else {
                    self.ui.toast_warn(format!("Scambio worker: nessuna cella di {a} da scambiare."));
                }
            }
            Action::RemoveWorkerEffort { worker, targets, start, end } => {
                let (cells, touched) = remove_worker_cells(&mut self.app, worker, &targets, start, end);
                let name = self.app.workers.get_name_by_id(worker).to_string();
                if cells > 0 {
                    self.mark_changed();
                    self.ui.toast_ok(format!("Cancellate {cells} celle di {name} in {touched} progetti."));
                } else {
                    self.ui.toast_warn(format!("Nessuna cella di {name} da cancellare."));
                }
            }
            _ => unreachable!("azione di un'altra area"),
        }
    }

    /// Anagrafiche: worker, dev, categorie e priorità (aggiungi, rinomina, nascondi, elimina).
    fn apply_registry(&mut self, a: Action) {
        match a {
            Action::AddWorker(name) => {
                if !name.is_empty() {
                    self.app.workers.add(&name);
                    self.mark_changed();
                }
            }
            Action::AddDev(name) => {
                if !name.is_empty() {
                    self.app.devs.add(&name);
                    self.mark_changed();
                }
            }
            Action::AddCategory(name) => {
                if !name.is_empty() {
                    self.app.categories.add(&name);
                    self.mark_changed();
                }
            }
            Action::AddPriority(name) => {
                let name = name.trim();
                let others = self.app.priorities.list().into_iter().map(|(_, n)| n);
                match crate::app::check_new_name(name, others, "priorità") {
                    Ok(()) => {
                        self.app.priorities.add(name);
                        self.mark_changed();
                    }
                    Err(e) => self.ui.toast_warn(e),
                }
            }
            Action::RenameWorker { worker, name } => {
                let old = self.app.workers.get_name_by_id(worker).to_string();
                match self.app.workers.rename(worker, &name) {
                    Ok(true) => {
                        // Il filtro worker è per nome: segue il nuovo.
                        let new = self.app.workers.get_name_by_id(worker).to_string();
                        if let Some(set) = &mut self.ui.worker_filter
                            && set.remove(&old)
                        {
                            set.insert(new);
                        }
                        self.mark_changed();
                    }
                    Ok(false) => {}
                    Err(e) => self.ui.toast_warn(e),
                }
            }
            Action::RenameDev { dev, name } => match self.app.devs.rename(dev, &name) {
                Ok(true) => self.mark_changed(),
                Ok(false) => {}
                Err(e) => self.ui.toast_warn(e),
            },
            Action::RenameCategory { cat, name } => match self.app.categories.rename(cat, &name) {
                Ok(true) => self.mark_changed(),
                Ok(false) => {}
                Err(e) => self.ui.toast_warn(e),
            },
            Action::RenamePriority { pri, name } => match self.app.priorities.rename(pri, &name) {
                Ok(true) => self.mark_changed(),
                Ok(false) => {}
                Err(e) => self.ui.toast_warn(e),
            },
            Action::SetWorkerArchived { worker, archived } => {
                let a = self.app.workers.set_hidden_in_footer(worker, archived);
                let b = self.app.workers.set_shown_in_find(worker, !archived);
                if a || b {
                    self.mark_changed();
                }
            }
            Action::SetDevHidden { dev, hidden } => {
                if self.app.devs.set_hidden(dev, hidden) {
                    self.mark_changed();
                }
            }
            Action::SetCategoryHidden { cat, hidden } => {
                if self.app.categories.set_hidden(cat, hidden) {
                    self.mark_changed();
                }
            }
            Action::SetPriorityHidden { pri, hidden } => {
                if self.app.priorities.set_hidden(pri, hidden) {
                    self.mark_changed();
                }
            }
            Action::SetDevHiddenInTotals { dev, hidden } => {
                if self.app.devs.set_hidden_in_totals(dev, hidden) {
                    self.mark_changed();
                }
            }
            Action::DeleteWorker(worker) => {
                let name = self.app.workers.get_name_by_id(worker).to_string();
                if self.app.delete_worker(worker) {
                    forget_worker(&mut self.ui, worker, &name);
                    self.mark_changed();
                    self.ui.toast_ok(format!("Worker «{name}» eliminato."));
                } else {
                    self.ui.toast_warn(format!("«{name}» ha ancora delle celle: non eliminato."));
                }
            }
            Action::DeleteDev(dev) => {
                let name = self.app.devs.get(dev).map(|d| d.get_name()).unwrap_or_default();
                let used = self.app.rules.using_dev(dev);
                if self.app.delete_dev(dev) {
                    forget_dev(&mut self.ui, dev);
                    self.mark_changed();
                    self.ui.toast_ok(format!("Dev «{name}» eliminato."));
                    if !used.is_empty() {
                        self.ui.toast_warn(format!(
                            "{} regole usavano il dev «{name}»: ora sono segnalate in «Regole di automazione».",
                            used.len()
                        ));
                    }
                } else {
                    self.ui.toast_warn(format!("«{name}» è ancora in qualche progetto: non eliminato."));
                }
            }
            Action::DeleteCategory(cat) => {
                let name = self.app.categories.get_name(cat).unwrap_or_default().to_string();
                if self.app.delete_category(cat) {
                    forget_category(&mut self.ui, cat);
                    self.mark_changed();
                    self.ui.toast_ok(format!("Categoria «{name}» eliminata."));
                } else {
                    self.ui
                        .toast_warn(format!("«{name}» è ancora usata da qualche progetto: non eliminata."));
                }
            }
            Action::DeletePriority(pri) => {
                let name = self.app.priorities.get_name(pri).unwrap_or_default().to_string();
                if self.app.delete_priority(pri) {
                    forget_priority(&mut self.ui, pri);
                    self.mark_changed();
                    self.ui.toast_ok(format!("Priorità «{name}» eliminata."));
                } else {
                    self.ui
                        .toast_warn(format!("«{name}» è ancora usata da qualche progetto: non eliminata."));
                }
            }
            _ => unreachable!("azione di un'altra area"),
        }
    }

    /// Impostazioni dei worker: capacità, visibilità, quote per dev, limiti e stato delle settimane.
    fn apply_worker(&mut self, a: Action) {
        match a {
            Action::SetWorkerMaxHours { worker, hours } => {
                self.app.workers.set_max_hours(worker, hours);
                self.mark_changed();
            }
            Action::SetWorkerGhost { worker, ghost } => {
                self.app.workers.set_ghost(worker, ghost);
                self.mark_changed();
            }
            Action::SetWorkerHiddenInFooter { worker, hidden } => {
                if self.app.workers.set_hidden_in_footer(worker, hidden) {
                    self.mark_changed();
                }
            }
            Action::SetWorkerShownInFind { worker, shown } => {
                if self.app.workers.set_shown_in_find(worker, shown) {
                    self.mark_changed();
                }
            }
            Action::SetWorkerDevShares { worker, shares } => {
                if self.app.workers.set_dev_shares(worker, &shares) {
                    self.mark_changed();
                }
            }
            Action::SetWorkerWeekOverride {
                worker,
                week,
                hours,
            } => {
                self.app.workers.set_week_override(worker, week, hours);
                // Override a zero ore ⇒ settimana di ferie: attiva lo stato "Ferie".
                if hours == 0 {
                    self.app
                        .workers
                        .set_week_status(worker, week, Some(WeekStatus::Ferie));
                }
                self.mark_changed();
            }
            Action::SetWorkerWeekNote { worker, week, note } => {
                self.app.workers.set_week_note(worker, week, &note);
                self.mark_changed();
            }
            Action::SetWorkerWeekStatus {
                worker,
                week,
                status,
            } => {
                self.app.workers.set_week_status(worker, week, status);
                self.mark_changed();
            }
            Action::SetBulkWeekLimit {
                week,
                hours,
                holiday,
            } => {
                self.app.set_bulk_week(week, hours, holiday);
                self.mark_changed();
            }
            _ => unreachable!("azione di un'altra area"),
        }
    }

    /// Milestone: definizioni e collocazioni nei progetti.
    fn apply_milestone(&mut self, a: Action) {
        match a {
            Action::CreateMilestone(name, kind, categories) => {
                self.app.milestones.add_with(&name, kind, categories);
                self.mark_changed();
            }
            Action::CreateProjectMilestone {
                proj,
                week,
                name,
                categories,
            } => {
                // Tipo di default (traguardo) e colore automatico: si cambiano
                // poi dal gestore. Le categorie si scelgono qui nel menù.
                let id = self.app.milestones.add_owned(
                    &name,
                    MilestoneKind::default(),
                    categories,
                    Some(proj),
                );
                self.app.projects.add_project_milestone(proj, id, week);
                self.mark_changed();
            }
            Action::SetMilestoneColor { milestone, color } => {
                self.app.milestones.set_color(milestone, color);
                self.mark_changed();
            }
            Action::SetMilestoneKind { milestone, kind } => {
                self.app.milestones.set_kind(milestone, kind);
                self.mark_changed();
            }
            Action::SetMilestoneCategory {
                milestone,
                category,
                on,
            } => {
                self.app.milestones.set_category(milestone, category, on);
                self.mark_changed();
            }
            Action::DeleteMilestone { milestone } => {
                let used = self.app.rules.using_milestone(milestone);
                self.app.milestones.del(milestone);
                if !used.is_empty() {
                    self.ui.toast_warn(format!(
                        "Milestone eliminata: {} regole la usavano e ora sono segnalate in «Regole di automazione».",
                        used.len()
                    ));
                }
                // toglie ogni collocazione dai progetti
                self.app.projects.purge_milestone(milestone);
                self.mark_changed();
            }
            Action::AddProjectMilestone {
                proj,
                milestone,
                week,
            } => {
                self.app
                    .projects
                    .add_project_milestone(proj, milestone, week);
                self.mark_changed();
            }
            Action::RemoveProjectMilestone { proj, milestone } => {
                self.app.projects.remove_project_milestone(proj, milestone);
                self.mark_changed();
            }
            Action::ClearProjectMilestones { proj } => {
                if self.app.projects.clear_project_milestones(proj) {
                    self.mark_changed();
                }
            }
            _ => unreachable!("azione di un'altra area"),
        }
    }

    /// Regole di automazione (`rules.rs`).
    fn apply_rules(&mut self, a: Action) {
        match a {
            Action::AddRule(rule) => {
                // La nuova (o la copia) diventa la selezionata.
                self.ui.rule_selected = Some(self.app.rules.add(rule));
                self.mark_changed();
            }
            Action::UpdateRule(id, rule) => {
                if self.app.rules.update(id, rule) {
                    self.mark_changed();
                }
            }
            Action::DeleteRule(id) => {
                let name = crate::rules::rule_label(&self.app, id);
                if self.app.rules.remove(id) {
                    self.ui.rule_names.remove(&id);
                    self.mark_changed();
                    self.ui.toast_ok(format!("Regola «{name}» eliminata."));
                }
            }
            Action::ApplyRuleNow(id) => {
                let moves = crate::rules::pending_moves(&self.app, id);
                let n = crate::rules::apply_moves(&mut self.app, &moves);
                if n > 0 {
                    self.mark_changed();
                    self.ui.toast_ok(format!(
                        "Regola «{}»: ore spostate in {n} progetti.",
                        crate::rules::rule_label(&self.app, id)
                    ));
                }
            }
            Action::ImportRulesText => {
                let Some(path) = rfd::FileDialog::new().add_filter("Testo", &["txt"]).pick_file() else {
                    return;
                };
                match std::fs::read_to_string(&path) {
                    Ok(text) => self.import_rules_text(&text),
                    Err(e) => self.ui.toast_error(format!("Lettura di «{}» non riuscita: {e}", path.display())),
                }
            }
            Action::ImportRules(plan) => self.finish_import(plan),
            Action::ExportRulesText => {
                if self.app.rules.is_empty() {
                    self.ui.toast_warn("Nessuna regola da esportare.");
                } else {
                    let text = crate::rules_text::export_rules(&self.app);
                    save_export_dialog(&mut self.ui, "Testo", "txt", &dated_file_name("regole", "txt"), text);
                }
            }
            Action::ExportRulesLog => {
                let when = jiff::ZonedDateTime::now().strftime("%Y-%m-%d %H:%M").to_string();
                let text = crate::rules::diagnose(&self.app, &when);
                save_export_dialog(&mut self.ui, "Log", "txt", &dated_file_name("regole_log", "txt"), text);
            }
            _ => unreachable!("azione di un'altra area"),
        }
    }

    /// Export dal menù File: Gantt, andamento, report, minuta, CSV degli effort.
    fn apply_export(&mut self, a: Action) {
        match a {
            Action::ExportPdf => {
                // Progetti "visibili" = quelli mostrati nel corpo centrale
                // (abilitati + modalità Vista corrente). Con un solo progetto apri
                // la dialog di selezione/ordinamento dei dev; con più di uno apri
                // la dialog di selezione dei progetti; con nessuno non c'è nulla da
                // esportare.
                let eligible: Vec<ProjectId> = body_projects(
                    &self.app,
                    self.ui.project_view,
                    &ProjectFilter::from_state(&self.ui),
                );
                match eligible[..] {
                    [] => self
                        .ui
                        .toast_warn("Nessun progetto visibile: PDF non creato."),
                    [proj] => {
                        // Ripropone le ultime scelte fatte per questo progetto
                        // (in memoria); dev e milestone nuovi partono spuntati.
                        let mem = self.ui.export_project_memory.get(&proj);
                        let entries = restore_dev_entries(
                            &self.app.projects.list_devs(proj),
                            mem.map_or(&[][..], |m| &m.devs[..]),
                        );
                        // Milestone del progetto, in ordine di settimana (a parità
                        // di settimana, per id).
                        let mut milestones: Vec<(MilestoneId, WeekId, bool)> = self
                            .app
                            .projects
                            .list_project_milestones(proj)
                            .into_iter()
                            .map(|(id, w)| {
                                let on = mem
                                    .and_then(|m| m.milestones.get(&id).copied())
                                    .unwrap_or(true);
                                (id, w, on)
                            })
                            .collect();
                        milestones.sort_by_key(|(id, w, _)| (w.0, id.0));
                        // Formato per dev: quello ricordato, altrimenti l'ultimo
                        // formato scelto con «applica a tutti».
                        let formats = entries
                            .iter()
                            .map(|(d, _)| {
                                let f = mem
                                    .and_then(|m| m.formats.get(d).copied())
                                    .unwrap_or(self.ui.bar_format.into());
                                (*d, f)
                            })
                            .collect();
                        // Periodo: quello ricordato, altrimenti inizio/fine
                        // del progetto (poi non viene più toccato).
                        let range = mem
                            .and_then(|m| m.range)
                            .unwrap_or_else(|| project_export_range(&self.app, proj));
                        self.ui.pdf_export = Some(PdfExport {
                            proj,
                            entries,
                            milestones,
                            formats,
                            range,
                        });
                    }
                    _ => {
                        let mem = &self.ui.export_multi_memory;
                        let entries = eligible
                            .into_iter()
                            .map(|id| (id, mem.get(&id).copied().unwrap_or(true)))
                            .collect();
                        self.ui.pdf_multi_export = Some(PdfMultiExport { entries });
                    }
                }
            }
            Action::ExportPdfSelected { projects, scopes } => {
                // Export multi-progetto: nessuna scelta milestone per progetto
                // e asse automatico.
                let base = self.ui.export_options(None, None);
                // Un file per ambito milestone scelto (Internal e/o External).
                let items = scoped_exports(&base, &scopes, |opts| {
                    crate::pdf_export::build_pdf_selected(
                        &self.app,
                        &projects,
                        crate::pdf_export::DevBar::new(
                            self.ui.bar_format,
                            self.ui.export_dates_below,
                        ),
                        opts,
                    )
                });
                if items.is_empty() {
                    self.ui.toast_warn(
                        "Nessun progetto selezionato con inizio e fine: PDF non creato.",
                    );
                } else {
                    save_multi_export_dialog(
                        &mut self.ui,
                        "PDF",
                        "pdf",
                        &dated_file_name("progetti", "pdf"),
                        items,
                    );
                }
            }
            Action::ExportPdfProject {
                proj,
                devs,
                scopes,
                milestones,
                range,
            } => {
                let base = self.ui.export_options(Some(milestones), Some(range));
                let items = scoped_exports(&base, &scopes, |opts| {
                    crate::pdf_export::build_pdf_project_fmt(&self.app, proj, &devs, opts)
                });
                if items.is_empty() {
                    self.ui
                        .toast_warn("Progetto senza inizio/fine: PDF non creato.");
                } else {
                    save_multi_export_dialog(
                        &mut self.ui,
                        "PDF",
                        "pdf",
                        &dated_file_name("progetto", "pdf"),
                        items,
                    );
                }
            }
            Action::ExportSvgProject {
                proj,
                devs,
                scopes,
                milestones,
                range,
            } => {
                let base = self.ui.export_options(Some(milestones), Some(range));
                let items = scoped_exports(&base, &scopes, |opts| {
                    crate::pdf_export::build_svg_project_fmt(&self.app, proj, &devs, opts)
                        .map(String::into_bytes)
                });
                if items.is_empty() {
                    self.ui
                        .toast_warn("Progetto senza inizio/fine: SVG non creato.");
                } else {
                    save_multi_export_dialog(
                        &mut self.ui,
                        "SVG",
                        "svg",
                        &dated_file_name("grafico", "svg"),
                        items,
                    );
                }
            }
            Action::ExportTrend => {
                // PDF andamento nel tempo: una pagina per ogni progetto visibile
                // (abilitato + modalità Vista corrente) con dati di avanzamento.
                let visible = body_projects(
                    &self.app,
                    self.ui.project_view,
                    &ProjectFilter::from_state(&self.ui),
                );
                match crate::pdf_export::build_trend_pdf(&self.app, &visible) {
                    Some(bytes) => {
                        save_pdf_dialog(&mut self.ui, bytes, &dated_file_name("andamento", "pdf"))
                    }
                    None => self
                        .ui
                        .toast_warn("Nessun progetto con dati di avanzamento: PDF non creato."),
                }
            }
            Action::GenerateReport { projects } => {
                match crate::pdf_export::build_report_pdf(&self.app, &projects) {
                    Some(bytes) => {
                        save_pdf_dialog(&mut self.ui, bytes, &dated_file_name("report", "pdf"))
                    }
                    None => self
                        .ui
                        .toast_warn("Nessun progetto selezionato: report non creato."),
                }
            }
            Action::GenerateMinuta {
                projects,
                only_current,
                only_with_notes,
                worker_notes,
            } => {
                let md = build_minuta(
                    &self.app,
                    &projects,
                    only_current,
                    only_with_notes,
                    worker_notes,
                );
                save_md_dialog(&mut self.ui, md, &dated_file_name("minuta", "md"));
            }
            Action::ExportEffortCsv { projects, opts } => {
                let (csv, rows) = crate::effort_csv::build_effort_csv(&self.app, &projects, opts);
                if rows == 0 {
                    self.ui
                        .toast_warn("Nessuna ora nei progetti e nel periodo scelti: CSV non creato.");
                } else {
                    save_export_dialog(&mut self.ui, "CSV", "csv", &dated_file_name("effort", "csv"), csv);
                }
            }
            _ => unreachable!("azione di un'altra area"),
        }
    }

    /// Export (PDF, SVG, CSV) delle finestre di vista, con i filtri della finestra.
    fn apply_view_export(&mut self, a: Action) {
        match a {
            Action::ExportWorkerMatrix { from, to, years } => {
                // Stessi filtri e stesso ordine della finestra.
                let m = matrix_view_data(&self.app, &self.ui, from, to);
                let categories: Vec<Option<CategoryId>> =
                    self.ui.matrix_categories.iter().copied().collect();
                match crate::pdf_export::build_matrix_pdf(
                    &self.app,
                    &m,
                    from,
                    to,
                    &years,
                    &categories,
                ) {
                    Some(bytes) => {
                        save_pdf_dialog(&mut self.ui, bytes, &dated_file_name("matrice", "pdf"))
                    }
                    None => self
                        .ui
                        .toast_warn("Nessun progetto da esportare: matrice non creata."),
                }
            }
            Action::ExportWorkerMatrixCsv { from, to } => {
                let m = matrix_view_data(&self.app, &self.ui, from, to);
                let (csv, n) = crate::view_csv::matrix_csv(&self.app, &m);
                self.save_view_csv("matrice", csv, n);
            }
            Action::ExportWorkerPies {
                from,
                to,
                years,
                svg,
            } => {
                let pies = pies_view_data(&self.app, &self.ui, from, to);
                let devs: Vec<DevId> = self.ui.pies_devs.iter().copied().collect();
                let priorities: Vec<Option<PriorityId>> =
                    self.ui.pies_priorities.iter().copied().collect();
                let statuses: Vec<ProjectStatus> = self.ui.pies_statuses.iter().copied().collect();
                let categories: Vec<Option<CategoryId>> =
                    self.ui.pies_categories.iter().copied().collect();
                if svg {
                    let items: Vec<(String, Vec<u8>)> = crate::pdf_export::build_pies_svgs(
                        &self.app,
                        &pies,
                        from,
                        to,
                        &years,
                        &categories,
                        &devs,
                        &priorities,
                        &statuses,
                    )
                    .into_iter()
                    .map(|(name, svg)| (file_safe(&name), svg.into_bytes()))
                    .collect();
                    if items.is_empty() {
                        self.ui
                            .toast_warn("Nessun worker con ore nel periodo: niente da esportare.");
                    }
                    save_multi_export_dialog(
                        &mut self.ui,
                        "SVG",
                        "svg",
                        &dated_file_name("torte", "svg"),
                        items,
                    );
                } else {
                    match crate::pdf_export::build_pies_pdf(
                        &self.app,
                        &pies,
                        from,
                        to,
                        &years,
                        &categories,
                        &devs,
                        &priorities,
                        &statuses,
                    ) {
                        Some(bytes) => {
                            save_pdf_dialog(&mut self.ui, bytes, &dated_file_name("torte", "pdf"))
                        }
                        None => self
                            .ui
                            .toast_warn("Nessun worker con ore nel periodo: niente da esportare."),
                    }
                }
            }
            Action::ExportWorkerPiesCsv { from, to } => {
                let pies = pies_view_data(&self.app, &self.ui, from, to);
                // Due file: le ore (worker × dev × progetto) e, a parte, la
                // capacità e le ore libere (una riga per worker).
                let (csv, n) = crate::view_csv::pies_csv(&self.app, &pies);
                let split = crate::worker_pies::split_shown(to, current_monday_days());
                let (cap, _) = crate::view_csv::pies_capacity_csv(&pies, split);
                if n == 0 {
                    self.ui.toast_warn("Niente da esportare nella vista: CSV non creato.");
                } else {
                    save_multi_export_dialog(
                        &mut self.ui,
                        "CSV",
                        "csv",
                        &dated_file_name("torte", "csv"),
                        vec![("hours".into(), csv.into_bytes()), ("capacity".into(), cap.into_bytes())],
                    );
                }
            }
            Action::ExportWorkerEffort { from, to } => {
                let weeks = crate::worker_effort::weeks(from, to);
                let data = worker_effort_data(&self.app, &self.ui, &weeks);
                match crate::pdf_export::build_worker_effort_pdf(&data, &weeks, from, to) {
                    Some(bytes) => save_pdf_dialog(
                        &mut self.ui,
                        bytes,
                        &dated_file_name("effort_per_worker", "pdf"),
                    ),
                    None => self
                        .ui
                        .toast_warn("Nessun worker con effort nel periodo: PDF non creato."),
                }
            }
            Action::ExportWorkerEffortCsv { from, to } => {
                let weeks = crate::worker_effort::weeks(from, to);
                let data = worker_effort_data(&self.app, &self.ui, &weeks);
                let (csv, n) = crate::view_csv::worker_effort_csv(&data, &weeks);
                self.save_view_csv("effort_per_worker", csv, n);
            }
            Action::ExportDemand { from, to } => {
                let data = demand_view_data(&self.app, &self.ui, from, to);
                let ui = &self.ui;
                let years: Vec<i32> = ui.demand_years.iter().copied().collect();
                let cats: Vec<_> = ui.demand_categories.iter().copied().collect();
                let devs: Vec<_> = ui.demand_devs.iter().copied().collect();
                let pris: Vec<_> = ui.demand_priorities.iter().copied().collect();
                let statuses: Vec<_> = ui.demand_statuses.iter().copied().collect();
                match crate::pdf_export::build_demand_pdf(
                    &self.app, &data, from, to, &years, &cats, &devs, &pris, &statuses,
                ) {
                    Some(bytes) => save_pdf_dialog(&mut self.ui, bytes, &dated_file_name("domanda_per_dev", "pdf")),
                    None => self.ui.toast_warn("Nessuna domanda nel periodo: PDF non creato."),
                }
            }
            Action::ExportDemandCsv { from, to } => {
                let data = demand_view_data(&self.app, &self.ui, from, to);
                // Due file: la domanda per progetto e, a parte, la capacità per
                // dev (non appartiene a un progetto: in una pivot si sommerebbe).
                let (demand, n) = crate::view_csv::demand_csv(&self.app, &data);
                let (cap, m) = crate::view_csv::demand_capacity_csv(&self.app, &data);
                if n + m == 0 {
                    self.ui.toast_warn("Niente da esportare nella vista: CSV non creato.");
                } else {
                    save_multi_export_dialog(
                        &mut self.ui,
                        "CSV",
                        "csv",
                        &dated_file_name("domanda_capacita", "csv"),
                        vec![("demand".into(), demand.into_bytes()), ("capacity".into(), cap.into_bytes())],
                    );
                }
            }
            Action::ExportSaturationCsv => {
                let (csv, n) = saturation_export_csv(
                    &self.app,
                    self.ui.saturation_monthly,
                    self.ui.saturation_future_only,
                    self.ui.this_week,
                );
                self.save_view_csv("saturazione", csv, n);
            }
            _ => unreachable!("azione di un'altra area"),
        }
    }
}
