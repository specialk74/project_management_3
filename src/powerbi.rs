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
//!
//! Nella stessa cartella c'è anche il **modello** per Power BI Desktop, un
//! progetto `.pbip` (vedi `write_model`): un modello semantico (`model.bim`)
//! con una tabella per CSV, i tipi delle colonne e il parametro
//! `CartellaCsv`, più un report vuoto. Ogni file del modello viene creato
//! **solo se non esiste**: dopo, è di Power BI (che lo riscrive salvando).

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::app::App;
use crate::date_utils::dates::current_monday_days;
use crate::project_utils::project::ProjectStatus;
use crate::single_dev_utils::single_dev::WeekId;


/// Ogni CSV: nome del file, nome della tabella nel modello Power BI e
/// intestazione (le colonne, per dare a ciascuna il suo tipo).
pub const TABLES: [(&str, &str, &[&str]); 9] = [
    ("effort.csv", "Effort", &crate::effort_csv::HEADER),
    ("matrice.csv", "Matrice", &crate::view_csv::MATRIX_HEADER),
    ("torte_ore.csv", "Torte ore", &crate::view_csv::PIES_HEADER),
    ("torte_capacita.csv", "Torte capacità", &crate::view_csv::PIES_CAPACITY_HEADER),
    ("effort_per_worker.csv", "Effort per worker", &crate::view_csv::WORKER_EFFORT_HEADER),
    ("saturazione.csv", "Saturazione", &crate::view_csv::SATURATION_HEADER),
    ("saturazione_mesi.csv", "Saturazione mesi", &crate::view_csv::SATURATION_HEADER),
    ("domanda.csv", "Domanda", &crate::view_csv::DEMAND_HEADER),
    ("domanda_capacita.csv", "Domanda capacità", &crate::view_csv::DEMAND_CAPACITY_HEADER),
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

/// Contenuto di ogni CSV di `TABLES`, nello stesso ordine. `now` = lunedì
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
    TABLES.iter().map(|t| t.0).zip(contents).collect()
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
    write_model(&dir, &model_name(data_file))?;
    Ok(changed)
}

// ── Modello per Power BI Desktop (progetto .pbip) ───────────────────────────

/// Nome del progetto Power BI: quello del file dati (`workers.ron` →
/// `workers.pbip`, `workers.SemanticModel`, `workers.Report`).
fn model_name(data_file: &str) -> String {
    Path::new(data_file)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "workers".into())
}

/// Tipo di una colonna nel modello: `(dataType TMSL, tipo M, summarizeBy)`.
/// Le colonne numeriche si sommano, tranne percentuali, anno e mese.
fn column_type(name: &str) -> (&'static str, &'static str, &'static str) {
    match name {
        "Week" => ("dateTime", "type date", "none"),
        "Year" | "Month" => ("int64", "Int64.Type", "none"),
        "Worker share %" | "Used %" | "Saturation %" => ("double", "type number", "none"),
        "Hours" | "Done" | "Planned" | "Capacity" | "Future capacity" | "Free hours" | "Assigned"
        | "To assign" | "Demand" | "Gap" | "Allocated" | "Over" => ("double", "type number", "sum"),
        _ => ("string", "type text", "none"),
    }
}

/// Stringa JSON (con le virgolette).
fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Stringa M (le virgolette si raddoppiano).
fn m_str(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

/// Query M che carica un CSV: separatore `;`, UTF-8, intestazioni, tipi con
/// le impostazioni italiane (virgola decimale). Una riga per elemento, come
/// `model.bim` scrive le espressioni.
fn table_query(file: &str, header: &[&str]) -> Vec<String> {
    let types: Vec<String> =
        header.iter().map(|c| format!("{{{}, {}}}", m_str(c), column_type(c).1)).collect();
    vec![
        "let".into(),
        format!(
            "    Origine = Csv.Document(File.Contents(CartellaCsv & {}), [Delimiter=\";\", Encoding=65001, QuoteStyle=QuoteStyle.Csv]),",
            m_str(file)
        ),
        "    Intestazioni = Table.PromoteHeaders(Origine, [PromoteAllScalars=true]),".into(),
        format!("    Tipi = Table.TransformColumnTypes(Intestazioni, {{{}}}, \"it-IT\")", types.join(", ")),
        "in".into(),
        "    Tipi".into(),
    ]
}

/// `model.bim`: una tabella per CSV (colonne tipizzate, partizione M in
/// import) e il parametro `CartellaCsv` = cartella dei CSV (assoluta, con il
/// separatore finale). Se la cartella si sposta: Trasforma dati ▸ Modifica
/// parametri.
fn model_bim(csv_dir: &str) -> String {
    let mut tables = Vec::new();
    for (file, table, header) in TABLES {
        let columns: Vec<String> = header
            .iter()
            .map(|c| {
                let (data_type, _, summarize) = column_type(c);
                let date = if data_type == "dateTime" {
                    ",\r\n            \"formatString\": \"Short Date\",\r\n            \"annotations\": [ { \"name\": \"UnderlyingDateTimeDataType\", \"value\": \"Date\" } ]"
                } else {
                    ""
                };
                format!(
                    "          {{\r\n            \"name\": {},\r\n            \"dataType\": \"{data_type}\",\r\n            \"sourceColumn\": {},\r\n            \"summarizeBy\": \"{summarize}\"{date}\r\n          }}",
                    json_str(c),
                    json_str(c)
                )
            })
            .collect();
        let query: Vec<String> = table_query(file, header).iter().map(|l| format!("                {}", json_str(l))).collect();
        tables.push(format!(
            "      {{\r\n        \"name\": {name},\r\n        \"columns\": [\r\n{cols}\r\n        ],\r\n        \"partitions\": [\r\n          {{\r\n            \"name\": {name},\r\n            \"mode\": \"import\",\r\n            \"source\": {{\r\n              \"type\": \"m\",\r\n              \"expression\": [\r\n{query}\r\n              ]\r\n            }}\r\n          }}\r\n        ],\r\n        \"annotations\": [ {{ \"name\": \"PBI_ResultType\", \"value\": \"Table\" }} ]\r\n      }}",
            name = json_str(table),
            cols = columns.join(",\r\n"),
            query = query.join(",\r\n"),
        ));
    }
    let param = format!(
        "{} meta [IsParameterQuery=true, Type=\"Text\", IsParameterQueryRequired=true]",
        m_str(csv_dir)
    );
    let order: Vec<String> =
        std::iter::once("CartellaCsv").chain(TABLES.iter().map(|t| t.1)).map(json_str).collect();
    format!(
        "{{\r\n  \"compatibilityLevel\": 1550,\r\n  \"model\": {{\r\n    \"culture\": \"it-IT\",\r\n    \"dataAccessOptions\": {{ \"legacyRedirects\": true, \"returnErrorValuesAsNull\": true }},\r\n    \"defaultPowerBIDataSourceVersion\": \"powerBI_V3\",\r\n    \"sourceQueryCulture\": \"it-IT\",\r\n    \"tables\": [\r\n{tables}\r\n    ],\r\n    \"expressions\": [\r\n      {{\r\n        \"name\": \"CartellaCsv\",\r\n        \"kind\": \"m\",\r\n        \"expression\": {param},\r\n        \"annotations\": [ {{ \"name\": \"PBI_ResultType\", \"value\": \"Text\" }} ]\r\n      }}\r\n    ],\r\n    \"annotations\": [\r\n      {{ \"name\": \"PBI_QueryOrder\", \"value\": {order} }},\r\n      {{ \"name\": \"__PBI_TimeIntelligenceEnabled\", \"value\": \"0\" }}\r\n    ]\r\n  }}\r\n}}\r\n",
        tables = tables.join(",\r\n"),
        param = json_str(&param),
        order = json_str(&format!("[{}]", order.join(","))),
    )
}

/// I file del progetto `.pbip` (percorso relativo alla cartella → testo).
fn model_files(name: &str, csv_dir: &str) -> Vec<(String, String)> {
    let report = format!("{name}.Report");
    let model = format!("{name}.SemanticModel");
    // Report vuoto (una pagina) nel formato «PBIR-Legacy»: Power BI Desktop lo
    // converte da sé al formato nuovo al primo salvataggio.
    let config = json_str(r#"{"version":"5.37","themeCollection":{},"activeSectionIndex":0}"#);
    vec![
        (
            format!("{name}.pbip"),
            format!(
                "{{\r\n  \"$schema\": \"https://developer.microsoft.com/json-schemas/fabric/pbip/pbipProperties/1.0.0/schema.json\",\r\n  \"version\": \"1.0\",\r\n  \"artifacts\": [ {{ \"report\": {{ \"path\": {} }} }} ],\r\n  \"settings\": {{ \"enableAutoRecovery\": true }}\r\n}}\r\n",
                json_str(&report)
            ),
        ),
        (
            format!("{report}/definition.pbir"),
            format!(
                "{{\r\n  \"version\": \"1.0\",\r\n  \"datasetReference\": {{\r\n    \"byPath\": {{ \"path\": {} }},\r\n    \"byConnection\": null\r\n  }}\r\n}}\r\n",
                json_str(&format!("../{model}"))
            ),
        ),
        (
            format!("{report}/report.json"),
            format!(
                "{{\r\n  \"config\": {config},\r\n  \"layoutOptimization\": 0,\r\n  \"sections\": [\r\n    {{\r\n      \"config\": \"{{}}\",\r\n      \"displayName\": \"Pagina 1\",\r\n      \"displayOption\": 1,\r\n      \"filters\": \"[]\",\r\n      \"height\": 720.0,\r\n      \"name\": \"ReportSection\",\r\n      \"visualContainers\": [],\r\n      \"width\": 1280.0\r\n    }}\r\n  ]\r\n}}\r\n"
            ),
        ),
        (
            format!("{model}/definition.pbism"),
            "{\r\n  \"version\": \"1.0\",\r\n  \"settings\": {}\r\n}\r\n".to_string(),
        ),
        (format!("{model}/model.bim"), model_bim(csv_dir)),
    ]
}

/// Crea i file del progetto Power BI che **mancano** in `dir` (quelli già
/// presenti, magari salvati da Power BI Desktop, non si toccano).
fn write_model(dir: &Path, name: &str) -> Result<(), String> {
    let abs = std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf());
    let mut csv_dir = abs.to_string_lossy().into_owned();
    if !csv_dir.ends_with(std::path::MAIN_SEPARATOR) {
        csv_dir.push(std::path::MAIN_SEPARATOR);
    }
    for (rel, text) in model_files(name, &csv_dir) {
        let path = dir.join(&rel);
        if path.exists() {
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Power BI: cartella '{}' non creata: {e}", parent.display()))?;
        }
        write_if_changed(&path, text.as_bytes())
            .map_err(|e| format!("Power BI: '{}' non scritto: {e}", path.display()))?;
    }
    Ok(())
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

    /// Tipi delle colonne: date, interi, numeri sommabili e percentuali no.
    #[test]
    fn columns_get_their_power_bi_type() {
        assert_eq!(column_type("Week").0, "dateTime");
        assert_eq!(column_type("Year"), ("int64", "Int64.Type", "none"));
        assert_eq!(column_type("Hours"), ("double", "type number", "sum"));
        assert_eq!(column_type("Saturation %").2, "none");
        assert_eq!(column_type("Worker").0, "string");
        assert_eq!(json_str("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(m_str("C:\\x\"y"), "\"C:\\x\"\"y\"");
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
        for (name, _, _) in TABLES {
            let text = fs::read_to_string(out.join(name)).unwrap();
            assert!(text.starts_with('\u{FEFF}'), "{name}: manca il BOM");
            assert!(text.contains("\r\n"), "{name}: manca l'intestazione");
        }
        assert_eq!(first, TABLES.len(), "la prima volta si scrivono tutti");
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

        // Il modello Power BI c'è, con una tabella per CSV e il parametro
        // della cartella; un file già presente (salvato da Power BI) resta com'è.
        for f in [
            "piano.pbip",
            "piano.Report/definition.pbir",
            "piano.Report/report.json",
            "piano.SemanticModel/definition.pbism",
            "piano.SemanticModel/model.bim",
        ] {
            assert!(out.join(f).exists(), "manca {f}");
        }
        let bim = fs::read_to_string(out.join("piano.SemanticModel/model.bim")).unwrap();
        for (file, table, _) in TABLES {
            assert!(bim.contains(&format!("\"name\": \"{table}\"")), "tabella {table}");
            assert!(bim.contains(file), "query di {file}");
        }
        assert!(bim.contains("CartellaCsv") && bim.contains("piano_powerbi"));
        let pbir = fs::read_to_string(out.join("piano.Report/definition.pbir")).unwrap();
        assert!(pbir.contains("\"../piano.SemanticModel\""));
        fs::write(out.join("piano.Report/report.json"), "salvato da Power BI").unwrap();
        fs::remove_file(out.join("piano.pbip")).unwrap();
        export_at(&app, data, now).unwrap();
        assert_eq!(fs::read_to_string(out.join("piano.Report/report.json")).unwrap(), "salvato da Power BI");
        assert!(out.join("piano.pbip").exists(), "un file mancante si ricrea");
        let _ = fs::remove_dir_all(&dir);
    }
}
