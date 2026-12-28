use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io::Write, path::Path};

use crate::{
    categories::{Categories, CategoryId},
    priorities::{Priorities, PriorityId},
    date_utils::dates::get_default_weeks,
    dev_utils::{dev::DevId, devs::Devs},
    milestones::Milestones,
    rules::Rules,
    project_utils::projects::Projects,
    single_dev_utils::single_dev::WeekId,
    single_effort_utils::single_effort::Effort,
    ui_style::{
        MONTH_COLORS_DEFAULT, MONTH_TINT_PCT_DEFAULT, hex_rgb_string,
        parse_hex_rgb,
    },
    workers_utils::{
        worker::{DEFAULT_MAX_HOURS, WeekStatus, WorkerId},
        workers::Workers,
    },
};

pub const SAVE_PATH: &str = "workers.ron";

/// Quante versioni precedenti del file conservare come backup a rotazione.
pub const BACKUP_COUNT: usize = 5;

fn default_projects() -> Projects {
    Projects::new()
}


/// Intensità di default della velatura dei mesi (percentuale).
/// Smussatura degli angoli dei rettangoli nel PDF/SVG (barre effort e celle dei
/// mesi), in percentuale del raggio massimo. Solo file, come i colori.
/// Controllo di un nuovo nome (già senza spazi ai lati) di worker, dev o
/// categoria: non vuoto, senza `|` (separa nome e ore nelle celle) e diverso,
/// senza badare a maiuscole, da quelli in `others`. `what` = «worker» / «dev» /
/// «categoria» per il messaggio d'errore.
pub fn check_new_name(
    name: &str,
    others: impl IntoIterator<Item = String>,
    what: &str,
) -> Result<(), String> {
    if name.is_empty() {
        return Err(format!("Il nome del {what} non può essere vuoto."));
    }
    if name.contains('|') {
        return Err(format!("Il nome del {what} non può contenere «|»."));
    }
    let lower = name.to_lowercase();
    if others.into_iter().any(|n| n.trim().to_lowercase() == lower) {
        return Err(format!("Esiste già un {what} «{name}»."));
    }
    Ok(())
}

fn default_true() -> bool {
    true
}

fn is_true(b: &bool) -> bool {
    *b
}

pub fn default_corner_pct() -> i32 {
    crate::pdf_export::CORNER_PCT_DEFAULT
}

pub fn default_month_tint_pct() -> i32 {
    MONTH_TINT_PCT_DEFAULT
}

/// Palette di default dei 12 mesi (gennaio → dicembre), nella forma scritta nel
/// file (`["#RRGGBB", …]`).
pub fn default_month_colors() -> Vec<String> {
    MONTH_COLORS_DEFAULT
        .iter()
        .map(|c| hex_rgb_string(*c))
        .collect()
}

#[derive(Serialize, Deserialize, Clone)]
pub struct App {
    pub start_week: WeekId,
    // (Il vecchio campo `week_color`, colore della velatura della settimana
    // corrente, non esiste più: ora è un bordo verde fisso. Nei file vecchi è
    // ignorato e sparisce al primo salvataggio.)
    /// Colori di sfondo delle date, uno per mese: `["#RRGGBB", …]` da gennaio a
    /// dicembre. Si cambiano **solo** editando il file (sempre scritti); le
    /// voci mancanti o non valide usano il colore di default di quel mese.
    #[serde(default = "default_month_colors")]
    pub month_colors: Vec<String>,
    /// Intensità della velatura dei mesi sulle righe delle date, in percentuale
    /// (0 = invisibile, 100 = colore pieno). Solo file, sempre scritto; valori
    /// fuori intervallo vengono riportati nei limiti e segnalati.
    #[serde(default = "default_month_tint_pct")]
    pub month_tint_pct: i32,
    /// Smussatura degli angoli nell'export PDF/SVG, in percentuale: 0 = spigolo
    /// vivo, 100 = raggio massimo (estremi semicircolari). Riguarda le barre
    /// dell'effort e le celle della banda dei mesi. Stesse regole degli altri
    /// parametri "solo file": sempre scritto, valori fuori 0–100 riportati nei
    /// limiti e segnalati da `validate`.
    #[serde(default = "default_corner_pct")]
    pub corner_pct: i32,
    /// File ▸ «Esporta per Power BI a ogni salvataggio» (vedi `powerbi.rs`).
    /// Acceso di default: nel file compare solo `powerbi_export: false`.
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub powerbi_export: bool,
    #[serde(skip)]
    pub end_week: WeekId,
    #[serde(skip)]
    pub n_week: WeekId,
    pub workers: Workers,
    pub devs: Devs,
    #[serde(default = "default_projects")]
    pub projects: Projects,
    #[serde(default)]
    pub categories: Categories,
    /// Priorità dei progetti (elenco libero). Un file che non le ha parte da
    /// Must / Should / Could.
    #[serde(default = "Priorities::with_defaults")]
    pub priorities: Priorities,
    #[serde(default)]
    pub milestones: Milestones,
    #[serde(default)]
    pub holidays: Vec<WeekId>,
    /// Regole di automazione (milestone posizionate rispetto a un'ancora),
    /// vedi `rules.rs`. Non scritte se non ce ne sono.
    #[serde(default, skip_serializing_if = "Rules::is_empty")]
    pub rules: Rules,
    #[serde(skip)]
    pub sovra: HashMap<(WeekId, WorkerId), Effort>,
}

impl App {
    pub fn new() -> Self {
        let (n_week, start, end) = get_default_weeks(None);
        Self {
            start_week: WeekId(start as usize),
            month_colors: default_month_colors(),
            month_tint_pct: default_month_tint_pct(),
            corner_pct: default_corner_pct(),
            powerbi_export: true,
            end_week: WeekId(end as usize),
            n_week: WeekId(n_week as usize),
            workers: Workers::new(),
            devs: Devs::new(),
            projects: Projects::new(),
            categories: Categories::new(),
            priorities: Priorities::with_defaults(),
            rules: Rules::default(),
            milestones: Milestones::new(),
            holidays: Vec::new(),
            sovra: HashMap::new(),
        }
    }

    /// Salva su `path` (backup a rotazione + scrittura atomica). Ritorna il
    /// messaggio d'errore da mostrare all'utente se qualcosa va storto: il
    /// chiamante lo riporta come notifica in-app, invece di perderlo su stderr.
    pub fn save(&self, path: &str) -> Result<(), String> {
        let content = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default())
            .map_err(|e| format!("Serializzazione RON fallita: {e}"))?;
        // Prima di sovrascrivere, conserva la versione attuale come backup.
        Self::rotate_backups(path, BACKUP_COUNT);
        Self::write_atomic(path, content.as_bytes())
            .map_err(|e| format!("Errore salvataggio '{path}': {e}"))
    }

    /// Backup a rotazione: `<path>.bak1` (più recente) … `<path>.bakN` (più
    /// vecchio). Sposta bak(i) → bak(i+1), elimina il più vecchio e copia il file
    /// corrente in bak1. Best-effort: gli errori non bloccano mai il salvataggio.
    fn rotate_backups(path: &str, keep: usize) {
        if keep == 0 || !Path::new(path).exists() {
            return;
        }
        let name = |i: usize| format!("{path}.bak{i}");
        let _ = fs::remove_file(name(keep));
        for i in (1..keep).rev() {
            let _ = fs::rename(name(i), name(i + 1));
        }
        let _ = fs::copy(path, name(1));
    }

    /// Uso di un worker nei progetti: `(celle, progetti)`, contando ogni cella
    /// in cui è assegnato (anche a effort 0). Un worker con celle non si può
    /// eliminare (vedi `delete_worker`).
    pub fn worker_usage(&self, worker: WorkerId) -> (usize, usize) {
        self.workers_usage().get(&worker).copied().unwrap_or((0, 0))
    }

    /// `worker_usage` di tutti i worker con almeno una cella, in un solo
    /// passaggio sui progetti (la finestra «Worker, dev e categorie» lo chiede
    /// a ogni frame).
    pub fn workers_usage(&self) -> HashMap<WorkerId, (usize, usize)> {
        let mut out: HashMap<WorkerId, (usize, usize)> = HashMap::new();
        for (proj, _) in self.projects.list() {
            let mut in_proj = std::collections::HashSet::new();
            for dev in self.projects.list_devs(proj) {
                let Some(sd) = self.projects.get_single_dev(proj, dev) else {
                    continue;
                };
                for wk in sd.get_weeks() {
                    for w in sd.get_all(wk).into_iter().flat_map(|e| e.worker_id.keys()) {
                        out.entry(*w).or_default().0 += 1;
                        in_proj.insert(*w);
                    }
                }
            }
            for w in in_proj {
                out.entry(w).or_default().1 += 1;
            }
        }
        out
    }

    /// Progetti in cui c'è il dev (anche senza effort).
    pub fn dev_usage(&self, dev: DevId) -> usize {
        self.projects
            .list()
            .into_iter()
            .filter(|(p, _)| self.projects.list_devs(*p).contains(&dev))
            .count()
    }

    /// Progetti con questa categoria.
    pub fn category_usage(&self, cat: CategoryId) -> usize {
        self.projects
            .list()
            .into_iter()
            .filter(|(p, _)| self.projects.get_category(*p) == Some(cat))
            .count()
    }

    /// Progetti con questa priorità.
    pub fn priority_usage(&self, pri: PriorityId) -> usize {
        self.projects
            .list()
            .into_iter()
            .filter(|(p, _)| self.projects.get_priority(*p) == Some(pri))
            .count()
    }

    /// Elimina il worker **solo se non ha celle** in nessun progetto; con lui
    /// spariscono i suoi dati propri (ore max, limiti, note e stato delle
    /// settimane) e le sue voci rimaste in `sovra`. Ritorna `true` se l'ha
    /// eliminato.
    pub fn delete_worker(&mut self, worker: WorkerId) -> bool {
        if self.worker_usage(worker).0 > 0 || !self.workers.del(worker) {
            return false;
        }
        self.sovra.retain(|(_, w), _| *w != worker);
        true
    }

    /// Elimina il dev **solo se non è in nessun progetto**.
    /// Elimina il dev **solo se nessun progetto lo usa**; se lo elimina,
    /// lo toglie anche dalle quote dei worker.
    pub fn delete_dev(&mut self, dev: DevId) -> bool {
        let done = self.dev_usage(dev) == 0 && self.devs.del(dev);
        if done {
            self.workers.remove_dev_shares(dev);
        }
        done
    }

    /// Elimina la categoria **solo se nessun progetto la usa**.
    pub fn delete_category(&mut self, cat: CategoryId) -> bool {
        self.category_usage(cat) == 0 && self.categories.del(cat)
    }

    /// Elimina la priorità **solo se nessun progetto la usa**.
    pub fn delete_priority(&mut self, pri: PriorityId) -> bool {
        self.priority_usage(pri) == 0 && self.priorities.del(pri)
    }

    /// Controlli di coerenza "leggeri" da eseguire dopo il caricamento: segnala i
    /// riferimenti pendenti (categoria / dev / milestone che non esistono). Non
    /// blocca il caricamento: serve a dare un messaggio chiaro invece di stati
    /// incoerenti silenziosi. Ritorna la lista (eventualmente vuota) dei problemi.
    pub fn validate(&self) -> Vec<String> {
        use std::collections::HashSet;
        const MAX: usize = 20;
        let dev_ids: HashSet<_> = self.devs.list().into_iter().map(|(id, _)| id).collect();
        let ms_ids: HashSet<_> = self
            .milestones
            .list()
            .into_iter()
            .map(|(id, _, _)| id)
            .collect();
        let mut issues = Vec::new();
        if !(0..=100).contains(&self.corner_pct) {
            issues.push(format!(
                "Smussatura degli angoli {}%: fuori dall'intervallo 0–100 (uso {}%).",
                self.corner_pct,
                self.corner_pct.clamp(0, 100)
            ));
        }
        if !(0..=100).contains(&self.month_tint_pct) {
            issues.push(format!(
                "Intensità dei colori dei mesi {}%: fuori dall'intervallo 0–100 (uso {}%).",
                self.month_tint_pct,
                self.month_tint_pct.clamp(0, 100)
            ));
        }
        if self.month_colors.len() != 12 {
            issues.push(format!(
                "Colori dei mesi: {} valori invece di 12 (per i mesi mancanti uso il default).",
                self.month_colors.len()
            ));
        }
        for (i, c) in self.month_colors.iter().enumerate().take(12) {
            if parse_hex_rgb(c).is_none() {
                issues.push(format!(
                    "Colore del mese {} «{c}» non valido: atteso \"#RRGGBB\" (uso {}).",
                    i + 1,
                    hex_rgb_string(MONTH_COLORS_DEFAULT[i])
                ));
            }
        }
        // Quote per dev dei worker: dev esistenti, somma al massimo 100%.
        for (wid, wname) in self.workers.list() {
            let shares = self.workers.dev_shares(wid);
            if shares.iter().any(|(d, _)| !dev_ids.contains(d)) {
                issues.push(format!("Worker «{wname}»: quota su un dev sconosciuto."));
            }
            let sum: u32 = shares.iter().map(|(_, p)| p).sum();
            if sum > 100 {
                issues.push(format!("Worker «{wname}»: quote dei dev al {sum}%, oltre il 100%."));
            }
        }
        for (pid, pname) in self.projects.list() {
            if issues.len() >= MAX {
                break;
            }
            if let Some(cat) = self.projects.get_category(pid)
                && self.categories.get_name(cat).is_none()
            {
                issues.push(format!("Progetto «{pname}»: categoria inesistente."));
            }
            if let Some(pri) = self.projects.get_priority(pid)
                && self.priorities.get_name(pri).is_none()
            {
                issues.push(format!("Progetto «{pname}»: priorità inesistente."));
            }
            for d in self.projects.list_devs(pid) {
                if !dev_ids.contains(&d) {
                    issues.push(format!("Progetto «{pname}»: dev sconosciuto (id {}).", d.0));
                }
            }
            for (mid, _) in self.projects.list_project_milestones(pid) {
                if !ms_ids.contains(&mid) {
                    issues.push(format!(
                        "Progetto «{pname}»: milestone inesistente (id {}).",
                        mid.0
                    ));
                } else if !self.milestones.available_for(mid, pid) {
                    // Milestone personalizzata di un ALTRO progetto: non
                    // dovrebbe essere collocata qui.
                    let mname = self.milestones.get_name(mid).unwrap_or("?");
                    issues.push(format!(
                        "Progetto «{pname}»: la milestone «{mname}» appartiene a un altro progetto."
                    ));
                }
            }
        }
        for (rid, _) in self.rules.list() {
            let st = crate::rules::status(self, rid);
            if !st.missing.is_empty() {
                let name = crate::rules::rule_label(self, rid);
                issues.push(format!("Regola «{name}»: {} inesistente.", st.missing.join(", ")));
            }
        }
        if issues.len() > MAX {
            issues.truncate(MAX);
            issues.push("… (altri problemi non elencati)".to_string());
        }
        issues
    }

    /// Scrittura **atomica**: scrive su un file temporaneo nella stessa cartella,
    /// forza il flush su disco (`fsync`) e poi rinomina sul nome finale. Il
    /// `rename` sullo stesso filesystem è atomico, quindi il file finale è sempre
    /// completo: se due salvataggi si sovrappongono (es. cartella condivisa) non
    /// si ottiene mai un file scritto a metà. Il temporaneo include il PID per non
    /// collidere tra istanze/colleghi diversi.
    fn write_atomic(path: &str, bytes: &[u8]) -> std::io::Result<()> {
        let final_path = Path::new(path);
        let dir = final_path
            .parent()
            .filter(|d| !d.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let stem = final_path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| SAVE_PATH.to_string());
        let tmp = dir.join(format!(".{stem}.{}.tmp", std::process::id()));

        // Scrivi tutto il contenuto e forzalo su disco prima di rinominare.
        {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(bytes)?;
            f.sync_all()?;
        }
        // Rimpiazzo atomico del file finale (rename sostituisce anche su Windows).
        match fs::rename(&tmp, final_path) {
            Ok(()) => Ok(()),
            Err(e) => {
                let _ = fs::remove_file(&tmp); // niente temporanei orfani
                Err(e)
            }
        }
    }

    pub fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        Self::load_reporting_missing(path).map(|(app, _)| app)
    }

    /// Come `load`, ma riporta anche i parametri "solo file" assenti nel file
    /// (vedi `missing_file_settings`): il chiamante li riscrive subito su disco,
    /// così compaiono nel `.ron` pronti da modificare.
    pub fn load_reporting_missing(
        path: &str,
    ) -> Result<(Self, Vec<&'static str>), Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let app = Self::from_ron_str(&content)?;
        Ok((app, Self::missing_file_settings(&content)))
    }

    /// Parametri "solo file" (nessuna UI per cambiarli:
    /// `month_colors`, `month_tint_pct`, `corner_pct`) che mancano nel testo RON.
    /// Un file scritto prima che il campo esistesse lo carica col default ma non
    /// lo contiene finché non viene risalvato.
    pub fn missing_file_settings(ron: &str) -> Vec<&'static str> {
        const KEYS: [&str; 3] = ["month_colors", "month_tint_pct", "corner_pct"];
        KEYS.into_iter()
            .filter(|key| {
                !ron.lines().any(|l| {
                    l.trim_start()
                        .strip_prefix(key)
                        .is_some_and(|rest| rest.trim_start().starts_with(':'))
                })
            })
            .collect()
    }

    /// Colori dei 12 mesi come 0xRRGGBB (gennaio in posizione 0). Ogni voce
    /// mancante o scritta male ricade sul default di quel mese, così una lista
    /// incompleta non fa perdere i colori degli altri mesi.
    pub fn month_colors_rgb(&self) -> [u32; 12] {
        let mut out = MONTH_COLORS_DEFAULT;
        for (i, slot) in out.iter_mut().enumerate() {
            if let Some(rgb) = self.month_colors.get(i).and_then(|s| parse_hex_rgb(s)) {
                *slot = rgb;
            }
        }
        out
    }

    /// Serializza lo stato in stringa RON (stesso formato di `save`). Usato per
    /// lo snapshot "base" del rilevamento modifiche esterne.
    pub fn to_ron_string(&self) -> String {
        ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default()).unwrap_or_default()
    }

    /// Costruisce un `App` da una stringa RON, ricalcolando i campi derivati
    /// (range settimane, `enable` = tutti visibili).
    pub fn from_ron_str(s: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut app: App = ron::from_str(s)?;
        app.recompute_week_range();
        // `enable` è un filtro transitorio non persistito: tutti visibili.
        app.projects.reset_enable();
        Ok(app)
    }

    /// `true` se tutti i worker non in «Malattia» quella settimana sono in
    /// «Ferie» (e ce n'è almeno uno): stato iniziale della spunta «ferie» del
    /// limite settimana in bulk.
    pub fn all_on_holiday(&self, week: usize) -> bool {
        let mut any = false;
        for (wid, _) in self.workers.list() {
            match self.workers.get_week_status(wid, week) {
                Some(WeekStatus::Malattia) => {}
                Some(WeekStatus::Ferie) => any = true,
                None => return false,
            }
        }
        any
    }

    /// Limite settimana in bulk con la scelta sulle ferie:
    /// - `Some(true)`: dopo il limite, ogni worker non in «Malattia» va in
    ///   «Ferie»; le ore restano quelle del limite inserito;
    /// - `Some(false)`: prima del limite, a chi era in «Ferie» si toglie lo stato
    ///   e si ripristina il massimo globale (altrimenti il limite, che prende il
    ///   minimo con l'attuale, lo lascerebbe al valore ridotto delle ferie);
    /// - `None`: solo il limite (stati invariati).
    pub fn set_bulk_week(&mut self, week: usize, hours: u32, holiday: Option<bool>) {
        let worker_ids: Vec<_> = self.workers.list().iter().map(|(id, _)| *id).collect();
        if holiday == Some(false) {
            for &wid in &worker_ids {
                if self.workers.get_week_status(wid, week) == Some(WeekStatus::Ferie) {
                    self.workers.set_week_status(wid, week, None);
                    let global_max = self.workers.get_max_hours(wid);
                    self.workers.set_week_override(wid, week, global_max);
                }
            }
        }
        self.set_bulk_week_limit(week, hours);
        if holiday == Some(true) {
            for &wid in &worker_ids {
                if self.workers.get_week_status(wid, week) != Some(WeekStatus::Malattia) {
                    self.workers.set_week_status(wid, week, Some(WeekStatus::Ferie));
                }
            }
        }
    }

    /// Applies a bulk week limit to all workers: min(hours, effective_current) wins.
    /// If hours >= 40, removes the week override for every worker (reset).
    pub fn set_bulk_week_limit(&mut self, week: usize, hours: u32) {
        let worker_ids: Vec<_> = self.workers.list().iter().map(|(id, _)| *id).collect();
        if hours >= DEFAULT_MAX_HOURS {
            for wid in worker_ids {
                let global_max = self.workers.get_max_hours(wid);
                self.workers.set_week_override(wid, week, global_max);
            }
        } else {
            for wid in worker_ids {
                let current_eff = self.workers.get_effective_max_hours(wid, week);
                let new_val = hours.min(current_eff);
                self.workers.set_week_override(wid, week, new_val);
            }
        }
    }

    /// Recomputes the grid week range from project start weeks (or falls back to
    /// the existing app.start_week for backward compatibility with old save files).
    pub fn recompute_week_range(&mut self) {
        let min_start = self
            .projects
            .min_start_week()
            .map(|w| w.0 as i32)
            .or(Some(self.start_week.0 as i32));
        let (n_week, start_week, end_week) = get_default_weeks(min_start);
        self.n_week = WeekId(n_week as usize);
        self.start_week = WeekId(start_week as usize);
        self.end_week = WeekId(end_week as usize);
    }

    pub fn compute_sovra(&mut self) {
        self.sovra.clear();
        let projects = self.projects.list();
        let devs = self.devs.list();
        for (proj_id, _) in &projects {
            for (dev_id, _) in &devs {
                if let Some(sd) = self.projects.get_single_dev(*proj_id, *dev_id) {
                    for week in sd.get_weeks() {
                        if let Some(sew) = sd.get_all(week) {
                            for (worker_id, single_effort) in &sew.worker_id {
                                let e = self.sovra.entry((week, *worker_id)).or_insert(Effort(0));
                                e.0 += single_effort.get_effort().0;
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nomi nuovi: non vuoti, senza «|», diversi (senza badare a maiuscole)
    /// dagli altri dello stesso tipo; rinominare a sé stessi non cambia nulla.
    #[test]
    fn rename_checks_empty_pipe_and_duplicates() {
        let mut app = App::new();
        let mario = app.workers.add("Mario");
        app.workers.add("Luigi");
        assert!(app.workers.rename(mario, "  ").is_err());
        assert!(app.workers.rename(mario, "Ma|rio").is_err());
        assert!(app.workers.rename(mario, "luigi").unwrap_err().contains("luigi"));
        assert!(app.workers.rename(mario, "LUIGI").is_err(), "duplicato");
        assert_eq!(app.workers.rename(mario, "Mario"), Ok(false));
        assert_eq!(app.workers.rename(mario, "  Mario Rossi "), Ok(true));
        assert_eq!(app.workers.get_name_by_id(mario), "Mario Rossi");

        let fe = app.devs.add("Frontend");
        app.devs.add("Backend");
        assert!(app.devs.rename(fe, "backend").is_err());
        assert_eq!(app.devs.rename(fe, "Front-end"), Ok(true));
        assert_eq!(app.devs.get(fe).unwrap().get_name(), "Front-end");

        let ca = app.categories.add("Cliente A");
        app.categories.add("Cliente B");
        assert!(app.categories.rename(ca, "cliente b").is_err());
        assert_eq!(app.categories.rename(ca, "Cliente Alfa"), Ok(true));
        assert_eq!(app.categories.get_name(ca), Some("Cliente Alfa"));
    }

    /// Uso ed eliminazione: un worker con celle (anche a effort 0), un dev in
    /// un progetto e una categoria usata non si eliminano; liberati sì, e del
    /// worker spariscono anche le voci in `sovra`.
    #[test]
    fn delete_only_what_is_not_used() {
        let mut app = App::new();
        let mario = app.workers.add("Mario");
        let anna = app.workers.add("Anna");
        let fe = app.devs.add("Frontend");
        let be = app.devs.add("Backend");
        let ca = app.categories.add("Cliente A");
        let cb = app.categories.add("Cliente B");
        let p = app.projects.add("x", Some("P1"), None);
        let q = app.projects.add("y", Some("P2"), None);
        app.projects.set_category(p, Some(ca));
        app.projects.add_dev(p, fe);
        app.projects.add_dev(q, fe);
        app.projects.add_effort(p, fe, WeekId(700), mario, Effort(8));
        app.projects.add_effort(p, fe, WeekId(707), mario, Effort(0));
        app.projects.add_effort(q, fe, WeekId(700), mario, Effort(4));
        app.sovra.insert((WeekId(700), anna), Effort(3));

        assert_eq!(app.worker_usage(mario), (3, 2), "3 celle (una a 0) in 2 progetti");
        assert_eq!(app.worker_usage(anna), (0, 0));
        assert_eq!(app.dev_usage(fe), 2);
        assert_eq!(app.dev_usage(be), 0);
        assert_eq!(app.category_usage(ca), 1);
        assert_eq!(app.category_usage(cb), 0);

        assert!(!app.delete_worker(mario), "ha celle");
        assert!(!app.delete_dev(fe), "è nei progetti");
        assert!(!app.delete_category(ca), "è usata");
        assert!(app.workers.get_id_by_name("Mario").is_some());

        assert!(app.delete_worker(anna));
        assert!(app.workers.get_id_by_name("Anna").is_none());
        assert!(app.sovra.keys().all(|(_, w)| *w != anna), "via anche da sovra");
        assert!(app.delete_dev(be));
        assert!(app.devs.get(be).is_none());
        assert!(app.delete_category(cb));
        assert_eq!(app.categories.get_name(cb), None);
        assert!(!app.delete_worker(anna), "già eliminato");
        assert!(app.validate().is_empty());
    }

    /// Nascosti: dev e categorie finiscono nel file solo se nascosti, e lo
    /// restano dopo il ricaricamento; il worker nascosto è footer + elenchi
    /// spenti insieme.
    #[test]
    fn hidden_devs_categories_and_workers_round_trip() {
        let mut app = App::new();
        let mario = app.workers.add("Mario");
        let fe = app.devs.add("Frontend");
        let ca = app.categories.add("Cliente A");
        let before = app.to_ron_string();
        assert!(!before.contains("hidden"), "niente campo quando non nascosti");
        assert!(app.devs.set_hidden(fe, true));
        assert!(!app.devs.set_hidden(fe, true), "già nascosto");
        assert!(app.categories.set_hidden(ca, true));
        assert!(!app.categories.set_hidden(cb_missing(), true), "categoria inesistente");
        app.workers.set_hidden_in_footer(mario, true);
        assert!(!app.workers.is_archived(mario), "solo footer: non archiviato");
        app.workers.set_shown_in_find(mario, false);
        assert!(app.workers.is_archived(mario));
        let back = App::from_ron_str(&app.to_ron_string()).unwrap();
        assert!(back.devs.is_hidden(fe) && back.categories.is_hidden(ca));
        assert_eq!(back.devs.list_visible(), vec![]);
        assert!(back.workers.is_archived(mario));
        app.devs.set_hidden(fe, false);
        app.categories.set_hidden(ca, false);
        app.workers.set_hidden_in_footer(mario, false);
        app.workers.set_shown_in_find(mario, true);
        assert_eq!(app.to_ron_string(), before, "rimostrati: file come prima");
    }

    fn cb_missing() -> CategoryId {
        CategoryId(999)
    }

    #[test]
    fn bulk_week_holiday_keeps_the_typed_hours_and_spares_sick_workers() {
        let mut app = App::new();
        let a = app.workers.add("Alice");
        let b = app.workers.add("Bob");
        let c = app.workers.add("Carla");
        app.workers.set_max_hours(b, 30);
        let week = 20000;
        app.workers.set_week_status(c, week, Some(WeekStatus::Malattia));
        app.workers.set_week_override(c, week, 20);
        assert!(!app.all_on_holiday(week));

        app.set_bulk_week(week, 32, Some(true));
        for (w, h) in [(a, 32), (b, 30)] {
            assert_eq!(app.workers.get_week_status(w, week), Some(WeekStatus::Ferie));
            assert_eq!(app.workers.get_effective_max_hours(w, week), h, "il limite inserito resta");
        }
        assert_eq!(app.workers.get_week_status(c, week), Some(WeekStatus::Malattia));
        assert_eq!(app.workers.get_effective_max_hours(c, week), 20, "min(32, 20)");
        assert!(app.all_on_holiday(week));
        assert_eq!(app.workers.get_week_status(a, week + 7), None, "altre settimane invariate");

        // Togliere le ferie ripristina le ore prima del limite (anche da 0 ore,
        // come quando un worker è andato in ferie col suo override a 0).
        app.workers.set_week_override(a, week, 0);
        app.set_bulk_week(week, 35, Some(false));
        assert_eq!(app.workers.get_week_status(a, week), None);
        assert_eq!(app.workers.get_effective_max_hours(a, week), 35);
        assert_eq!(app.workers.get_effective_max_hours(b, week), 30, "min(35, max 30)");
        assert_eq!(app.workers.get_week_status(c, week), Some(WeekStatus::Malattia));
        assert!(!app.all_on_holiday(week));

        // `None`: solo il limite, stati invariati.
        app.workers.set_week_status(a, week, Some(WeekStatus::Ferie));
        app.set_bulk_week(week, DEFAULT_MAX_HOURS, None);
        assert_eq!(app.workers.get_week_status(a, week), Some(WeekStatus::Ferie));
    }

    #[test]
    fn project_milestone_survives_ron_round_trip_and_stays_private() {
        use crate::milestones::MilestoneKind;

        let mut app = App::new();
        let p1 = app.projects.add("Uno", Some("AAA"), Some(WeekId(20000)));
        let p2 = app.projects.add("Due", Some("BBB"), Some(WeekId(20000)));
        let globale = app.milestones.add("Globale");
        let solo_p1 =
            app.milestones
                .add_owned("Solo Uno", MilestoneKind::Goal, Vec::new(), Some(p1));
        app.projects.add_project_milestone(p1, solo_p1, WeekId(20014));
        app.projects.add_project_milestone(p2, globale, WeekId(20014));

        let reloaded = App::from_ron_str(&app.to_ron_string()).expect("RON valido");
        assert_eq!(reloaded.milestones.owner(solo_p1), Some(p1));
        assert!(!reloaded.milestones.available_for(solo_p1, p2));
        let p2_ids: Vec<_> = reloaded
            .milestones
            .list_for_project(p2)
            .into_iter()
            .map(|(id, _, _)| id)
            .collect();
        assert_eq!(p2_ids, vec![globale]);
        // File coerente: nessuna segnalazione.
        assert!(reloaded.validate().is_empty(), "{:?}", reloaded.validate());
    }

    #[test]
    fn validate_reports_a_milestone_placed_in_the_wrong_project() {
        use crate::milestones::MilestoneKind;

        let mut app = App::new();
        let p1 = app.projects.add("Uno", Some("AAA"), None);
        let p2 = app.projects.add("Due", Some("BBB"), None);
        let solo_p1 =
            app.milestones
                .add_owned("Solo Uno", MilestoneKind::Goal, Vec::new(), Some(p1));
        // Collocazione anomala (il menù non la permette, un file modificato a
        // mano sì): va segnalata nella finestra "Problema nel file".
        app.projects.add_project_milestone(p2, solo_p1, WeekId(20014));

        let issues = app.validate();
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert!(issues[0].contains("appartiene a un altro progetto"), "{issues:?}");
    }

    #[test]
    fn declared_history_survives_ron_round_trip() {
        let mut app = App::new();
        let pid = app.projects.add("Prog", Some("ABC"), None);
        let dev = app.devs.add("Frontend");
        // Due settimane distinte → due voci nello storico, con data e valore.
        app.projects.set_dev_declared_pct(pid, dev, WeekId(700), 40);
        app.projects.set_dev_declared_pct(pid, dev, WeekId(707), 55);

        let reloaded = App::from_ron_str(&app.to_ron_string()).expect("RON valido");
        let sd = reloaded.projects.get_single_dev(pid, dev).unwrap();
        assert_eq!(sd.declared_pct(), 55, "valore corrente = ultima voce");
        let hist = sd.declared_history();
        assert_eq!(hist.len(), 2, "lo storico con le date deve persistere");
        assert_eq!((hist[0].week, hist[0].pct), (WeekId(700), 40));
        assert_eq!((hist[1].week, hist[1].pct), (WeekId(707), 55));
    }

    #[test]
    fn atomic_save_round_trip_and_no_orphan_tmp() {
        let mut path = std::env::temp_dir();
        path.push(format!("pjm_atomic_{}.ron", std::process::id()));
        let path_str = path.to_string_lossy().to_string();

        let app = App::new();
        app.save(&path_str).expect("il salvataggio deve riuscire");

        // Il file finale esiste, è completo e ricaricabile identico.
        let reloaded = App::load(&path_str).expect("il file salvato deve essere leggibile");
        assert_eq!(app.to_ron_string(), reloaded.to_ron_string());

        // Nessun file temporaneo orfano accanto al file finale.
        let tmp = std::env::temp_dir().join(format!(
            ".pjm_atomic_{}.ron.{}.tmp",
            std::process::id(),
            std::process::id()
        ));
        assert!(!tmp.exists(), "il temporaneo deve essere stato rinominato");

        let _ = fs::remove_file(&path_str);
    }

    #[test]
    fn backup_rotation_keeps_previous_version() {
        let mut path = std::env::temp_dir();
        path.push(format!("pjm_bak_{}.ron", std::process::id()));
        let p = path.to_string_lossy().to_string();
        let _ = fs::remove_file(&p);

        let mut app = App::new();
        // primo salvataggio: il file non esisteva → nessun backup
        app.save(&p).expect("il salvataggio deve riuscire");
        let first = fs::read_to_string(&p).unwrap();
        let bak1 = format!("{p}.bak1");
        assert!(
            !Path::new(&bak1).exists(),
            "nessun backup al primo salvataggio"
        );

        app.workers.add("mario");
        // ora il file esisteva → bak1 = versione precedente
        app.save(&p).expect("il salvataggio deve riuscire");
        assert!(Path::new(&bak1).exists());
        assert_eq!(fs::read_to_string(&bak1).unwrap(), first);

        let _ = fs::remove_file(&p);
        for i in 1..=BACKUP_COUNT {
            let _ = fs::remove_file(format!("{p}.bak{i}"));
        }
    }

    #[test]
    fn validate_clean_app_has_no_issues() {
        let app = App::new();
        assert!(app.validate().is_empty());
    }

    /// Il vecchio campo `week_color` (velatura della settimana corrente, ora
    /// un bordo verde fisso) non si scrive più; un file che lo contiene si
    /// carica lo stesso, senza segnalazioni.
    #[test]
    fn old_week_color_field_is_ignored() {
        // Su Windows `ron` va a capo con `\r\n`.
        let ron = App::new().to_ron_string().replace("\r\n", "\n");
        assert!(!ron.contains("week_color"), "non più scritto");
        let old = ron.replacen("(\n", "(\n    week_color: \"#CCFF00\",\n", 1);
        assert!(old.contains("week_color"), "{}", &old[..80.min(old.len())]);
        let app = App::from_ron_str(&old).expect("il RON vecchio deve caricarsi");
        assert!(app.validate().is_empty());
        assert!(App::missing_file_settings(&old).is_empty());
    }

    /// Priorità: un file nuovo o scritto prima delle priorità parte da Must /
    /// Should / Could; quella del progetto resta nel file solo se c'è; una in
    /// uso non si elimina; una inesistente è segnalata da `validate`.
    #[test]
    fn priorities_default_round_trip_usage_and_validate() {
        let names = |app: &App| app.priorities.list().into_iter().map(|(_, n)| n).collect::<Vec<_>>();
        let mut app = App::new();
        assert_eq!(names(&app), ["Must", "Should", "Could"]);
        // Su Windows `ron` va a capo con `\r\n`.
        let ron = app.to_ron_string().replace("\r\n", "\n");
        let start = ron.find("    priorities: (").expect("campo priorities");
        let end = start + ron[start..].find("\n    ),\n").unwrap() + "\n    ),\n".len();
        let old = format!("{}{}", &ron[..start], &ron[end..]);
        assert!(!old.contains("priorities"));
        let loaded = App::from_ron_str(&old).expect("il RON vecchio deve caricarsi");
        assert_eq!(names(&loaded), ["Must", "Should", "Could"], "valori proposti");

        let must = app.priorities.list()[0].0;
        let could = app.priorities.list()[2].0;
        let p = app.projects.add("x", Some("ABC"), None);
        assert!(!app.to_ron_string().contains("priority:"), "niente campo senza priorità");
        app.projects.set_priority(p, Some(must));
        let back = App::from_ron_str(&app.to_ron_string()).unwrap();
        assert_eq!(back.projects.get_priority(p), Some(must));
        assert_eq!((app.priority_usage(must), app.priority_usage(could)), (1, 0));
        assert!(!app.delete_priority(must), "è usata");
        assert!(app.delete_priority(could));
        assert_eq!(names(&app), ["Must", "Should"]);
        assert!(app.priorities.rename(must, "should").is_err(), "nome già usato");
        assert!(app.validate().is_empty());
        app.projects.set_priority(p, Some(crate::priorities::PriorityId(99)));
        assert!(app.validate().iter().any(|i| i.contains("priorità inesistente")));
    }

    /// Anche i 12 colori dei mesi sono sempre nel file, pronti da editare.
    #[test]
    fn month_colors_are_always_written_even_when_default() {
        let app = App::new();
        assert_eq!(app.month_colors.len(), 12);
        assert_eq!(app.month_colors[0], "#FF0000");
        let ron = app.to_ron_string();
        assert!(ron.contains("month_colors"), "campo month_colors mancante");
        for c in &app.month_colors {
            assert!(ron.contains(c.as_str()), "colore {c} non serializzato");
        }
        assert_eq!(app.month_colors_rgb(), MONTH_COLORS_DEFAULT);
    }

    /// Anche l'intensità della velatura è nel file e si legge da lì.
    #[test]
    fn month_tint_pct_is_written_and_read_back() {
        let app = App::new();
        assert_eq!(app.month_tint_pct, MONTH_TINT_PCT_DEFAULT);
        let ron = app.to_ron_string();
        assert!(
            ron.contains(&format!("month_tint_pct: {MONTH_TINT_PCT_DEFAULT}")),
            "campo month_tint_pct mancante"
        );

        let ron = ron.replacen(
            &format!("month_tint_pct: {MONTH_TINT_PCT_DEFAULT}"),
            "month_tint_pct: 85",
            1,
        );
        let app = App::from_ron_str(&ron).expect("il RON deve caricarsi");
        assert_eq!(app.month_tint_pct, 85);
        assert!(app.validate().is_empty());
    }

    /// L'export per Power BI è acceso di default e nel file compare solo
    /// quando è spento; i file vecchi (senza il campo) lo hanno acceso.
    #[test]
    fn powerbi_export_defaults_on_and_is_written_only_when_off() {
        let mut app = App::new();
        assert!(app.powerbi_export);
        let ron = app.to_ron_string();
        assert!(!ron.contains("powerbi_export"), "acceso: non scritto");
        assert!(App::from_ron_str(&ron).unwrap().powerbi_export, "file senza campo: acceso");
        app.powerbi_export = false;
        let ron = app.to_ron_string();
        assert!(ron.contains("powerbi_export: false"));
        assert!(!App::from_ron_str(&ron).unwrap().powerbi_export);
    }

    /// La smussatura degli angoli dell'export vive nel file: scritta sempre,
    /// riletta al riavvio e usata così com'è.
    #[test]
    fn corner_pct_is_written_and_read_back() {
        use crate::pdf_export::CORNER_PCT_DEFAULT;

        let app = App::new();
        assert_eq!(app.corner_pct, CORNER_PCT_DEFAULT);
        let ron = app.to_ron_string();
        assert!(
            ron.contains(&format!("corner_pct: {CORNER_PCT_DEFAULT}")),
            "campo corner_pct mancante"
        );

        let ron = ron.replacen(
            &format!("corner_pct: {CORNER_PCT_DEFAULT}"),
            "corner_pct: 0",
            1,
        );
        let app = App::from_ron_str(&ron).expect("il RON deve caricarsi");
        assert_eq!(app.corner_pct, 0);
        assert!(app.validate().is_empty());
    }

    /// Un file senza `corner_pct` viene riconosciuto: al caricamento si risalva.
    #[test]
    fn missing_file_settings_detects_absent_corner_pct() {
        let ron = App::new().to_ron_string();
        assert!(App::missing_file_settings(&ron).is_empty());
        let without: String = ron
            .lines()
            .filter(|l| !l.trim_start().starts_with("corner_pct:"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(App::missing_file_settings(&without), vec!["corner_pct"]);
        let app = App::from_ron_str(&without).expect("il RON deve caricarsi");
        assert!(App::missing_file_settings(&app.to_ron_string()).is_empty());
    }

    /// I file scritti prima della smussatura si rileggono col valore di default.
    #[test]
    fn old_files_without_corner_pct_use_the_default() {
        use crate::pdf_export::CORNER_PCT_DEFAULT;

        let ron = App::new().to_ron_string();
        let without: String = ron
            .lines()
            .filter(|l| !l.trim_start().starts_with("corner_pct:"))
            .collect::<Vec<_>>()
            .join("\n");
        let app = App::from_ron_str(&without).expect("il RON deve caricarsi");
        assert_eq!(app.corner_pct, CORNER_PCT_DEFAULT);
    }

    #[test]
    fn out_of_range_corner_pct_is_reported() {
        let mut app = App::new();
        app.corner_pct = -5;
        let issues = app.validate();
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert!(issues[0].contains("Smussatura"), "{issues:?}");
    }

    /// Percentuale fuori scala: si usa il valore riportato nei limiti e lo si segnala.
    #[test]
    fn out_of_range_month_tint_pct_is_reported() {
        let mut app = App::new();
        app.month_tint_pct = 150;
        let issues = app.validate();
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert!(issues[0].contains("100%"), "{issues:?}");
    }

    /// I colori dei mesi scritti nel file sono quelli usati dalla GUI.
    #[test]
    fn month_colors_come_from_the_file() {
        let ron = App::new()
            .to_ron_string()
            .replacen("\"#FF0000\"", "\"#123456\"", 1);
        let app = App::from_ron_str(&ron).expect("il RON deve caricarsi");
        assert_eq!(app.month_colors_rgb()[0], 0x123456);
        // gli altri mesi restano quelli scritti nel file (i default)
        assert_eq!(app.month_colors_rgb()[1], MONTH_COLORS_DEFAULT[1]);
        assert!(app.validate().is_empty());
    }

    /// Lista incompleta o voce sbagliata: gli altri mesi non si perdono, il
    /// mese problematico ricade sul default ed è segnalato.
    #[test]
    fn partial_or_invalid_month_colors_fall_back_per_month() {
        let mut app = App::new();
        app.month_colors = vec!["#000000".into(), "boh".into()];
        let rgb = app.month_colors_rgb();
        assert_eq!(rgb[0], 0x000000);
        assert_eq!(rgb[1], MONTH_COLORS_DEFAULT[1]); // non valido → default
        assert_eq!(rgb[11], MONTH_COLORS_DEFAULT[11]); // mancante → default
        let issues = app.validate();
        assert_eq!(issues.len(), 2, "{issues:?}");
        assert!(issues[0].contains("2 valori invece di 12"), "{issues:?}");
        assert!(issues[1].contains("mese 2"), "{issues:?}");
    }

    /// File vecchi (senza il campo) restano caricabili: vale la palette di default.
    #[test]
    fn missing_month_colors_fall_back_to_default() {
        let ron = App::new().to_ron_string();
        // rimuove l'intera lista month_colors dal RON
        let start = ron.find("    month_colors:").expect("campo presente");
        let end = ron[start..].find("],").expect("fine lista") + start + 3;
        let ron = format!("{}{}", &ron[..start], &ron[end..]);
        let app = App::from_ron_str(&ron).expect("il RON deve caricarsi");
        assert_eq!(app.month_colors_rgb(), MONTH_COLORS_DEFAULT);
        assert!(app.validate().is_empty());
    }

}
