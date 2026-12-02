//! Export automatico per Power BI (File ▸ «Esporta per Power BI a ogni
//! salvataggio»): a ogni salvataggio riuscito i CSV delle viste vengono
//! riscritti, sempre con lo **stesso nome**, nella cartella
//! `<nome del file>_powerbi` accanto al `.ron`. Così in Power BI si collega una
//! volta sola il file (o la cartella) e basta «Aggiorna».
//!
//! Regole fisse, indipendenti dai filtri delle finestre (che sono di sessione):
//! - periodo = l'intera griglia (`start_week` → fine di `end_week`);
//! - tutti i progetti di ogni stato (lo stato è una colonna, si filtra in
//!   Power BI), tranne la domanda: solo Attivi + On-Hold, come la finestra,
//!   perché il residuo di un progetto chiuso non è domanda;
//! - i worker delle viste sono quelli «Elenchi» (come nelle finestre).
//!
//! I CSV sono quelli di «Esporta CSV…» (stesse colonne, `;`, BOM, CRLF); un
//! file viene riscritto solo se il contenuto cambia (niente sincronizzazioni
//! OneDrive/SharePoint inutili), in modo atomico (file temporaneo + rinomina).

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::app::App;
use crate::date_utils::dates::current_monday_days;
use crate::project_utils::project::ProjectStatus;
use crate::single_dev_utils::single_dev::WeekId;

/// I file prodotti, nell'ordine in cui sono scritti (nome fisso → contenuto).
pub const FILES: [&str; 9] = [
    "effort.csv",
    "matrice.csv",
    "torte_ore.csv",
    "torte_capacita.csv",
    "effort_per_worker.csv",
    "saturazione.csv",
    "saturazione_mesi.csv",
    "domanda.csv",
    "domanda_capacita.csv",
];

/// Cartella dei CSV per il file dati `data_file`: `<cartella>/<nome>_powerbi`.
pub fn folder_for(data_file: &str) -> PathBuf {
    let path = Path::new(data_file);
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "workers".into());
    dir.join(format!("{stem}_powerbi"))
}

/// Periodo dell'export: tutta la griglia, in giorni (`to` = domenica
/// dell'ultima settimana).
fn grid_period(app: &App) -> (i32, i32) {
    (app.start_week.0 as i32, app.end_week.0 as i32 + 6)
}

/// Contenuto di ogni file di `FILES`, nello stesso ordine. `now` = lunedì
/// della settimana corrente (giorni).
pub fn build_files(app: &App, now: i32) -> Vec<(&'static str, String)> {
    let (from, to) = grid_period(app);
    let none_cat = BTreeSet::new();
    let none_status = BTreeSet::new();
    let none_pri = BTreeSet::new();
    let none_dev = BTreeSet::new();
    let workers: HashSet<_> = crate::ui::matrix_candidates(app).into_iter().map(|(id, _)| id).collect();
    let projects: Vec<_> = app.projects.list().into_iter().map(|(id, _)| id).collect();

    let (effort, _) = crate::effort_csv::build_effort_csv(
        app,
        &projects,
        crate::effort_csv::CsvOptions { range: None, zero: false },
    );
    let matrix =
        crate::worker_matrix::build_filtered(app, &workers, from, to, &none_cat, &none_status, &none_pri);
    let (matrix, _) = crate::view_csv::matrix_csv(app, &matrix);
    let pies = crate::worker_pies::build_filtered(
        app,
        &workers,
        from,
        to,
        &none_cat,
        &none_dev,
        &none_pri,
        &none_status,
        now,
    );
    let (pies_hours, _) = crate::view_csv::pies_csv(app, &pies);
    let split = crate::worker_pies::split_shown(to, now);
    let (pies_cap, _) = crate::view_csv::pies_capacity_csv(&pies, split);
    let weeks = crate::worker_effort::weeks(from, to);
    let we = crate::worker_effort::build(app, &projects, &weeks);
    let (we, _) = crate::view_csv::worker_effort_csv(&we, &weeks);
    let this_week = now;
    let (sat_weeks, _) = crate::ui::saturation_export_csv(app, false, false, this_week);
    let (sat_months, _) = crate::ui::saturation_export_csv(app, true, false, this_week);
    let open: BTreeSet<ProjectStatus> = [ProjectStatus::Active, ProjectStatus::OnHold].into();
    let demand =
        crate::demand::build(app, from, to, WeekId(now as usize), &none_cat, &open, &none_pri, &none_dev);
    let (demand_csv, _) = crate::view_csv::demand_csv(app, &demand);
    let (demand_cap, _) = crate::view_csv::demand_capacity_csv(app, &demand);

    let contents = [effort, matrix, pies_hours, pies_cap, we, sat_weeks, sat_months, demand_csv, demand_cap];
    FILES.into_iter().zip(contents).collect()
}

/// Scrive `bytes` in `path` solo se il contenuto è diverso, in modo atomico.
/// Ritorna `true` se ha scritto.
fn write_if_changed(path: &Path, bytes: &[u8]) -> std::io::Result<bool> {
    if fs::read(path).is_ok_and(|old| old == bytes) {
        return Ok(false);
    }
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })?;
    Ok(true)
}

/// Rigenera i CSV per Power BI accanto a `data_file`. Ritorna quanti file
/// sono cambiati, o un messaggio d'errore (cartella non creabile, file
/// bloccato, …).
pub fn export(app: &App, data_file: &str) -> Result<usize, String> {
    export_at(app, data_file, current_monday_days())
}

fn export_at(app: &App, data_file: &str, now: i32) -> Result<usize, String> {
    let dir = folder_for(data_file);
    fs::create_dir_all(&dir).map_err(|e| format!("Power BI: cartella '{}' non creata: {e}", dir.display()))?;
    let mut changed = 0;
    for (name, text) in build_files(app, now) {
        let path = dir.join(name);
        if write_if_changed(&path, text.as_bytes())
            .map_err(|e| format!("Power BI: '{}' non scritto: {e}", path.display()))?
        {
            changed += 1;
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mario 10h Frontend questa settimana e la prossima su ABC.
    fn sample_app() -> App {
        use crate::single_effort_utils::single_effort::Effort;
        let mut app = App::new();
        let mario = app.workers.add("Mario");
        let fe = app.devs.add("Frontend");
        let p = app.projects.add("Portale", Some("ABC"), None);
        app.projects.add_dev(p, fe);
        let now = current_monday_days();
        for i in 0..2 {
            app.projects.add_effort(p, fe, WeekId((now + 7 * i) as usize), mario, Effort(10));
        }
        app.compute_sovra();
        app
    }

    #[test]
    fn folder_sits_beside_the_data_file_with_its_name() {
        assert_eq!(folder_for("/a/b/workers.ron"), PathBuf::from("/a/b/workers_powerbi"));
        assert_eq!(folder_for("dati.ron"), PathBuf::from("./dati_powerbi"));
    }

    #[test]
    fn export_writes_every_file_with_a_fixed_name_and_only_when_it_changes() {
        let app = sample_app();
        let dir = std::env::temp_dir().join(format!("pjm_powerbi_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let data = dir.join("piano.ron");
        let data = data.to_str().unwrap();
        let now = current_monday_days();

        let first = export_at(&app, data, now).unwrap();
        let out = dir.join("piano_powerbi");
        for name in FILES {
            let text = fs::read_to_string(out.join(name)).unwrap();
            assert!(text.starts_with('\u{FEFF}'), "{name}: manca il BOM");
            assert!(text.contains("\r\n"), "{name}: manca l'intestazione");
        }
        assert_eq!(first, FILES.len(), "la prima volta si scrivono tutti");
        // Dati invariati: nessun file riscritto (nessuna sincronizzazione inutile).
        assert_eq!(export_at(&app, data, now).unwrap(), 0);
        // Nessun file temporaneo lasciato in giro.
        let leftovers: Vec<_> = fs::read_dir(&out)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        let _ = fs::remove_dir_all(&dir);
    }
}
