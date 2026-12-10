//! Il **report** del progetto Power BI (formato PBIR, quello che Power BI
//! Desktop scrive dalla versione 2025) e le **misure DAX** che le sue pagine
//! usano. Il «quando» scrivere sta in `powerbi.rs` (`write_report`,
//! `write_semantic_model`); qui solo il «cosa».
//!
//! Una pagina per vista dell'app, ognuna costruita su **una** tabella (fra le
//! tabelle non ci sono relazioni: uno slicer filtra solo i visual della sua
//! tabella):
//! - **Matrice** (`Matrice`): progetti × worker con ore e quota del worker, e
//!   le ore per dev;
//! - **Effort** (`Effort`): le stesse ore filtrabili per periodo;
//! - **Torte** (`Torte ore`, più `Torte capacità`): ciambelle per dev e per
//!   categoria e il dettaglio;
//! - **Saturazione mesi / settimane**: mappa di calore worker × periodo;
//! - **Effort per worker**: ore per settimana e tabella progetto × settimana;
//! - **Domanda e capacità** e **Domanda per progetto**.
//!
//! JSON costruito con `serde_json`; schemi: report 3.0.0, page 2.0.0,
//! visualContainer 2.3.0 (supportati da Power BI Desktop 2.150, dic. 2025).

use serde_json::{Map, Value, json};

const SCHEMAS: &str = "https://developer.microsoft.com/json-schemas/fabric/item/report";
const PAGE_W: f64 = 1280.0;
const MARGIN: f64 = 16.0;
const SLICER_H: f64 = 64.0;
const SLICER_W: f64 = 230.0;
/// Inizio dei visual sotto la riga degli slicer.
const TOP: f64 = MARGIN + SLICER_H + 12.0;
const FULL_W: f64 = PAGE_W - 2.0 * MARGIN;

/// Una misura DAX del modello, aggiunta alla sua tabella. I nomi sono unici
/// in tutto il modello (Power BI lo richiede); nei visual si mostra
/// `Measure::label` con `displayName`.
pub struct Measure {
    pub table: &'static str,
    pub name: &'static str,
    pub expr: &'static str,
    pub format: &'static str,
}

/// Le misure usate dalle pagine. Le percentuali sono frazioni (formato `0%`)
/// e, a differenza delle colonne «%» dei CSV (calcolate su tutta la griglia),
/// **seguono gli slicer**.
pub const MEASURES: [Measure; 5] = [
    // Ore della cella sul totale del worker, nei filtri scelti (come la «%»
    // delle celle della matrice nell'app).
    Measure {
        table: "Matrice",
        name: "Quota worker %",
        expr: "DIVIDE(SUM(Matrice[Hours]), CALCULATE(SUM(Matrice[Hours]), ALLSELECTED(Matrice), VALUES(Matrice[Worker])))",
        format: "0%",
    },
    Measure {
        table: "Torte ore",
        name: "Quota torte %",
        expr: "DIVIDE(SUM('Torte ore'[Hours]), CALCULATE(SUM('Torte ore'[Hours]), ALLSELECTED('Torte ore'), VALUES('Torte ore'[Worker])))",
        format: "0%",
    },
    Measure {
        table: "Torte capacità",
        name: "Occupazione %",
        expr: "DIVIDE(SUM('Torte capacità'[Hours]), SUM('Torte capacità'[Capacity]))",
        format: "0%",
    },
    Measure {
        table: "Saturazione",
        name: "Saturazione settimana %",
        expr: "DIVIDE(SUM(Saturazione[Allocated]), SUM(Saturazione[Capacity]))",
        format: "0%",
    },
    Measure {
        table: "Saturazione mesi",
        name: "Saturazione mese %",
        expr: "DIVIDE(SUM('Saturazione mesi'[Allocated]), SUM('Saturazione mesi'[Capacity]))",
        format: "0%",
    },
];

// ── Campi e letterali ───────────────────────────────────────────────────────

/// Un campo di un visual, sempre della tabella del visual.
#[derive(Clone, Copy)]
enum F {
    /// Colonna (raggruppamento).
    Col(&'static str),
    /// Somma di una colonna numerica.
    Sum(&'static str),
    /// Misura di `MEASURES`, con l'etichetta da mostrare.
    Measure(&'static str, &'static str),
}

fn source(table: &str) -> Value {
    json!({ "SourceRef": { "Entity": table } })
}

fn column(table: &str, col: &str) -> Value {
    json!({ "Column": { "Expression": source(table), "Property": col } })
}

fn field(table: &str, f: F) -> Value {
    match f {
        F::Col(c) => column(table, c),
        F::Sum(c) => json!({ "Aggregation": { "Expression": column(table, c), "Function": 0 } }),
        F::Measure(m, _) => json!({ "Measure": { "Expression": source(table), "Property": m } }),
    }
}

/// Riferimento del campo nella query (`Tabella.Colonna`, `Sum(Tabella.Colonna)`).
fn query_ref(table: &str, f: F) -> String {
    match f {
        F::Col(c) | F::Measure(c, _) => format!("{table}.{c}"),
        F::Sum(c) => format!("Sum({table}.{c})"),
    }
}

fn projection(table: &str, f: F, active: bool) -> Value {
    let mut p = Map::new();
    p.insert("field".into(), field(table, f));
    p.insert("queryRef".into(), query_ref(table, f).into());
    let native = match f {
        F::Col(c) | F::Sum(c) => c,
        F::Measure(_, label) => label,
    };
    p.insert("nativeQueryRef".into(), native.into());
    if let F::Measure(_, label) = f {
        p.insert("displayName".into(), label.into());
    }
    if active {
        p.insert("active".into(), true.into());
    }
    Value::Object(p)
}

/// Letterale di una proprietà di formattazione (`"true"`, `"'Dropdown'"`, `"12D"`).
fn lit(v: &str) -> Value {
    json!({ "expr": { "Literal": { "Value": v } } })
}

/// Testo come letterale: tra apici, l'apice raddoppiato.
fn text(s: &str) -> Value {
    lit(&format!("'{}'", s.replace('\'', "''")))
}

/// Un gruppo di proprietà senza selettore: `[{"properties": {…}}]`.
fn props(pairs: &[(&str, Value)]) -> Value {
    let map: Map<String, Value> = pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    json!([{ "properties": map }])
}

// ── Visual ──────────────────────────────────────────────────────────────────

struct Visual {
    kind: &'static str,
    table: &'static str,
    /// Titolo mostrato sopra il visual (`None` = niente titolo: gli slicer
    /// hanno già l'intestazione con il nome del campo).
    title: Option<&'static str>,
    rect: [f64; 4],
    roles: Vec<(&'static str, Vec<F>)>,
    objects: Value,
}

#[derive(Clone, Copy)]
enum Slicer {
    /// Elenco a tendina, scelta multipla.
    Dropdown,
    /// Elenco a tendina, una sola voce (un worker alla volta, come le finestre).
    Single,
    /// Intervallo di date.
    Between,
}

fn slicer(table: &'static str, col: &'static str, x: f64, w: f64, kind: Slicer) -> Visual {
    let mode = match kind {
        Slicer::Between => "'Between'",
        Slicer::Dropdown | Slicer::Single => "'Dropdown'",
    };
    let mut objects = Map::new();
    objects.insert("data".into(), props(&[("mode", lit(mode))]));
    if let Slicer::Single = kind {
        objects.insert("selection".into(), props(&[("singleSelect", lit("true"))]));
    }
    Visual {
        kind: "slicer",
        table,
        title: None,
        rect: [x, MARGIN, w, SLICER_H],
        roles: vec![("Values", vec![F::Col(col)])],
        objects: Value::Object(objects),
    }
}

/// Una riga di slicer a tendina in cima alla pagina, da sinistra.
fn slicer_row(table: &'static str, items: &[(&'static str, Slicer)]) -> Vec<Visual> {
    let mut x = MARGIN;
    items
        .iter()
        .map(|&(col, kind)| {
            let w = if let Slicer::Between = kind { 2.0 * SLICER_W } else { SLICER_W };
            let v = slicer(table, col, x, w, kind);
            x += w + 10.0;
            v
        })
        .collect()
}

/// Matrice (tabella pivot): righe, colonne, valori.
fn pivot(
    table: &'static str,
    title: &'static str,
    rect: [f64; 4],
    rows: &[&'static str],
    cols: &[&'static str],
    values: &[F],
) -> Visual {
    let mut roles = vec![("Rows", rows.iter().map(|&c| F::Col(c)).collect())];
    if !cols.is_empty() {
        roles.push(("Columns", cols.iter().map(|&c| F::Col(c)).collect()));
    }
    roles.push(("Values", values.to_vec()));
    Visual { kind: "pivotTable", table, title: Some(title), rect, roles, objects: json!({}) }
}

fn chart(
    kind: &'static str,
    table: &'static str,
    title: &'static str,
    rect: [f64; 4],
    roles: Vec<(&'static str, Vec<F>)>,
) -> Visual {
    Visual { kind, table, title: Some(title), rect, roles, objects: json!({}) }
}

/// Colore di sfondo a gradiente sulla misura `m` (saturazione: bassa =
/// arancio chiaro, 100% = verde, ≥ 130% = rosso), solo sulle celle dei valori.
fn saturation_colors(table: &str, m: F) -> Value {
    let stop = |color: &str, value: &str| {
        json!({ "color": { "Literal": { "Value": format!("'{color}'") } }, "value": { "Literal": { "Value": value } } })
    };
    let fill = json!({ "solid": { "color": { "expr": { "FillRule": {
        "Input": field(table, m),
        "FillRule": { "linearGradient3": {
            "min": stop("#FFE0B2", "0D"),
            "mid": stop("#81C784", "1D"),
            "max": stop("#E57373", "1.3D"),
            "nullColoringStrategy": { "strategy": { "Literal": { "Value": "'noColor'" } } }
        } }
    } } } } });
    json!({ "values": [{
        "properties": { "backColor": fill },
        "selector": { "data": [{ "dataViewWildcard": { "matchingOption": 1 } }], "metadata": query_ref(table, m) }
    }] })
}

/// Righe della matrice espanse fino al penultimo livello (il «+» resta solo
/// sull'ultimo), come «Espandi tutto» in Power BI.
fn expansion(table: &str, rows: &[F]) -> Value {
    let n = rows.len();
    let levels: Vec<Value> = rows
        .iter()
        .enumerate()
        .map(|(i, &f)| {
            if i + 1 < n {
                json!({ "queryRefs": [query_ref(table, f)], "identityKeys": [field(table, f)], "isPinned": true })
            } else {
                json!({ "queryRefs": [query_ref(table, f)], "isCollapsed": true, "isPinned": true })
            }
        })
        .collect();
    json!([{ "roles": ["Rows"], "levels": levels, "root": {} }])
}

fn visual_json(name: &str, v: &Visual, order: usize) -> Value {
    let mut state = Map::new();
    for (role, fields) in &v.roles {
        let active = matches!(*role, "Rows" | "Columns" | "Category") || v.kind == "slicer";
        let projections: Vec<Value> = fields.iter().map(|&f| projection(v.table, f, active)).collect();
        state.insert(role.to_string(), json!({ "projections": projections }));
    }
    let mut visual = Map::new();
    visual.insert("visualType".into(), v.kind.into());
    visual.insert("query".into(), json!({ "queryState": state }));
    if v.objects.as_object().is_some_and(|o| !o.is_empty()) {
        visual.insert("objects".into(), v.objects.clone());
    }
    if let Some((_, rows)) = v.roles.iter().find(|(r, _)| *r == "Rows")
        && rows.len() > 1
    {
        visual.insert("expansionStates".into(), expansion(v.table, rows));
    }
    if let Some(title) = v.title {
        visual.insert(
            "visualContainerObjects".into(),
            json!({ "title": props(&[("show", lit("true")), ("text", text(title))]) }),
        );
    }
    visual.insert("drillFilterOtherVisuals".into(), true.into());
    let [x, y, w, h] = v.rect;
    json!({
        "$schema": format!("{SCHEMAS}/definition/visualContainer/2.3.0/schema.json"),
        "name": name,
        "position": { "x": x, "y": y, "z": order * 1000, "height": h, "width": w, "tabOrder": order * 1000 },
        "visual": visual
    })
}

// ── Pagine ──────────────────────────────────────────────────────────────────

struct Page {
    /// Nome della cartella e identificativo (ASCII, ≤ 50 caratteri).
    id: &'static str,
    title: &'static str,
    height: f64,
    visuals: Vec<Visual>,
}

fn pages() -> Vec<Page> {
    use Slicer::*;
    let quota = F::Measure("Quota worker %", "% del worker");
    let matrice = {
        let t = "Matrice";
        let mut v = slicer_row(
            t,
            &[("Status", Dropdown), ("Category", Dropdown), ("Priority", Dropdown), ("Worker", Dropdown)],
        );
        v.push(pivot(
            t,
            "Ore per progetto e worker (tutta la griglia)",
            [MARGIN, TOP, FULL_W, 820.0],
            &["Category", "Tripletta", "Dev"],
            &["Worker"],
            &[F::Sum("Hours"), quota],
        ));
        v.push(pivot(t, "Ore per dev", [MARGIN, TOP + 836.0, FULL_W, 440.0], &["Dev"], &["Worker"], &[F::Sum("Hours"), quota]));
        Page { id: "matrice", title: "Matrice", height: TOP + 836.0 + 440.0 + MARGIN, visuals: v }
    };
    let effort = {
        let t = "Effort";
        let mut v = slicer_row(t, &[("Week", Between), ("Status", Dropdown), ("Category", Dropdown), ("Worker", Dropdown)]);
        v.push(chart(
            "columnChart",
            t,
            "Ore per settimana e dev",
            [MARGIN, TOP, FULL_W, 320.0],
            vec![("Category", vec![F::Col("Week")]), ("Series", vec![F::Col("Dev")]), ("Y", vec![F::Sum("Hours")])],
        ));
        v.push(pivot(
            t,
            "Ore per progetto, dev e worker nel periodo",
            [MARGIN, TOP + 336.0, FULL_W, 820.0],
            &["Tripletta", "Dev"],
            &["Worker"],
            &[F::Sum("Hours")],
        ));
        Page { id: "effort", title: "Effort nel tempo", height: TOP + 336.0 + 820.0 + MARGIN, visuals: v }
    };
    let torte = {
        let t = "Torte ore";
        let mut v = slicer_row(
            t,
            &[("Worker", Single), ("Status", Dropdown), ("Category", Dropdown), ("Priority", Dropdown), ("Dev", Dropdown)],
        );
        let w = (FULL_W - 2.0 * 12.0) / 3.0;
        let labels = json!({ "labels": props(&[("labelStyle", text("Category, percent of total"))]) });
        for (i, (col, title)) in [("Dev", "Ore per dev"), ("Category", "Ore per categoria")].into_iter().enumerate() {
            let mut d = chart(
                "donutChart",
                t,
                title,
                [MARGIN + i as f64 * (w + 12.0), TOP, w, 380.0],
                vec![("Category", vec![F::Col(col)]), ("Y", vec![F::Sum("Hours")])],
            );
            d.objects = labels.clone();
            v.push(d);
        }
        v.push(chart(
            "tableEx",
            "Torte capacità",
            "Capacità di tutti i worker (non segue gli slicer)",
            [MARGIN + 2.0 * (w + 12.0), TOP, w, 380.0],
            vec![(
                "Values",
                vec![
                    F::Col("Worker"),
                    F::Sum("Hours"),
                    F::Sum("Capacity"),
                    F::Measure("Occupazione %", "Occupazione"),
                    F::Sum("Free hours"),
                ],
            )],
        ));
        v.push(pivot(
            t,
            "Ore per dev, categoria e progetto",
            [MARGIN, TOP + 396.0, FULL_W, 700.0],
            &["Dev", "Category", "Tripletta"],
            &[],
            &[F::Sum("Hours"), F::Sum("Done"), F::Sum("Planned"), F::Measure("Quota torte %", "% del worker")],
        ));
        Page { id: "torte", title: "Torte dev e categorie", height: TOP + 396.0 + 700.0 + MARGIN, visuals: v }
    };
    let saturation = |id, title, t: &'static str, m: &'static str| {
        let sat = F::Measure(m, "Saturazione");
        let mut v = slicer_row(t, &[("Worker", Dropdown), ("Year", Dropdown)]);
        let mut p = pivot(t, "Saturazione per worker", [MARGIN, TOP, FULL_W, 560.0], &["Worker"], &["Period"], &[sat]);
        p.objects = saturation_colors(t, sat);
        v.push(p);
        v.push(chart(
            "lineChart",
            t,
            "Saturazione nel tempo",
            [MARGIN, TOP + 576.0, FULL_W, 360.0],
            vec![("Category", vec![F::Col("Period")]), ("Series", vec![F::Col("Worker")]), ("Y", vec![sat])],
        ));
        Page { id, title, height: TOP + 576.0 + 360.0 + MARGIN, visuals: v }
    };
    let worker_effort = {
        let t = "Effort per worker";
        let mut v = slicer_row(t, &[("Worker", Single), ("Year", Dropdown), ("Month", Dropdown), ("Dev", Dropdown)]);
        v.push(chart(
            "lineChart",
            t,
            "Ore per settimana",
            [MARGIN, TOP, FULL_W, 260.0],
            vec![("Category", vec![F::Col("Week")]), ("Y", vec![F::Sum("Hours")])],
        ));
        v.push(pivot(
            t,
            "Ore per progetto e settimana",
            [MARGIN, TOP + 276.0, FULL_W, 700.0],
            &["Project", "Dev"],
            &["Week"],
            &[F::Sum("Hours")],
        ));
        Page { id: "effort_worker", title: "Effort per worker", height: TOP + 276.0 + 700.0 + MARGIN, visuals: v }
    };
    let demand = {
        let t = "Domanda capacità";
        let mut v = slicer_row(t, &[("Dev", Dropdown), ("Year", Dropdown)]);
        v.push(chart(
            "lineStackedColumnComboChart",
            t,
            "Assegnate e da assegnare (colonne) e capacità (linea)",
            [MARGIN, TOP, FULL_W, 360.0],
            vec![
                ("Category", vec![F::Col("Period")]),
                ("Y", vec![F::Sum("Assigned"), F::Sum("To assign")]),
                ("Y2", vec![F::Sum("Capacity")]),
            ],
        ));
        v.push(pivot(
            t,
            "Domanda, capacità e scarto per dev",
            [MARGIN, TOP + 376.0, FULL_W, 520.0],
            &["Dev"],
            &["Period"],
            &[F::Sum("Demand"), F::Sum("Capacity"), F::Sum("Gap")],
        ));
        Page { id: "domanda", title: "Domanda e capacità", height: TOP + 376.0 + 520.0 + MARGIN, visuals: v }
    };
    let demand_projects = {
        let t = "Domanda";
        let mut v = slicer_row(
            t,
            &[("Dev", Dropdown), ("Status", Dropdown), ("Category", Dropdown), ("Priority", Dropdown), ("Year", Dropdown)],
        );
        v.push(pivot(
            t,
            "Domanda per dev e progetto (assegnate + da assegnare)",
            [MARGIN, TOP, FULL_W, 820.0],
            &["Dev", "Tripletta"],
            &["Period"],
            &[F::Sum("Demand")],
        ));
        Page { id: "domanda_progetti", title: "Domanda per progetto", height: TOP + 820.0 + MARGIN, visuals: v }
    };
    vec![
        matrice,
        effort,
        torte,
        saturation("saturazione_mesi", "Saturazione mesi", "Saturazione mesi", "Saturazione mese %"),
        saturation("saturazione_settimane", "Saturazione settimane", "Saturazione", "Saturazione settimana %"),
        worker_effort,
        demand,
        demand_projects,
    ]
}

fn pretty(v: &Value) -> String {
    let mut s = serde_json::to_string_pretty(v).unwrap_or_default();
    s.push('\n');
    s
}

/// I file del report (percorso relativo alla cartella dei CSV → testo):
/// `definition.pbir` (formato 4.0 = PBIR, collegato al modello accanto) e la
/// cartella `definition/` con report, versione, elenco pagine, pagine e visual.
pub fn report_files(name: &str) -> Vec<(String, String)> {
    let base = format!("{name}.Report");
    let def = format!("{base}/definition");
    let pages = pages();
    let mut files = vec![
        (
            format!("{base}/definition.pbir"),
            pretty(&json!({
                "$schema": format!("{SCHEMAS}/definitionProperties/2.0.0/schema.json"),
                "version": "4.0",
                "datasetReference": { "byPath": { "path": format!("../{name}.SemanticModel") } }
            })),
        ),
        (
            format!("{def}/report.json"),
            pretty(&json!({
                "$schema": format!("{SCHEMAS}/definition/report/3.0.0/schema.json"),
                "themeCollection": {}
            })),
        ),
        (
            format!("{def}/version.json"),
            pretty(&json!({
                "$schema": format!("{SCHEMAS}/definition/versionMetadata/1.0.0/schema.json"),
                "version": "2.0.0"
            })),
        ),
        (
            format!("{def}/pages/pages.json"),
            pretty(&json!({
                "$schema": format!("{SCHEMAS}/definition/pagesMetadata/1.0.0/schema.json"),
                "pageOrder": pages.iter().map(|p| p.id).collect::<Vec<_>>(),
                "activePageName": pages[0].id
            })),
        ),
    ];
    for page in &pages {
        let dir = format!("{def}/pages/{}", page.id);
        files.push((
            format!("{dir}/page.json"),
            pretty(&json!({
                "$schema": format!("{SCHEMAS}/definition/page/2.0.0/schema.json"),
                "name": page.id,
                "displayName": page.title,
                "displayOption": "FitToWidth",
                "height": page.height,
                "width": PAGE_W
            })),
        ));
        for (i, v) in page.visuals.iter().enumerate() {
            let name = format!("{}_{:02}", page.id, i + 1);
            files.push((format!("{dir}/visuals/{name}/visual.json"), pretty(&visual_json(&name, v, i))));
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(files: &[(String, String)], suffix: &str) -> Value {
        let (_, text) = files.iter().find(|(p, _)| p.ends_with(suffix)).unwrap_or_else(|| panic!("manca {suffix}"));
        serde_json::from_str(text).unwrap()
    }

    /// Ogni campo dei visual esiste: colonne nell'intestazione del CSV della
    /// tabella, misure in `MEASURES` sulla stessa tabella.
    #[test]
    fn every_visual_field_exists_in_its_table() {
        for page in pages() {
            for v in &page.visuals {
                let header = crate::powerbi::TABLES
                    .iter()
                    .find(|t| t.1 == v.table)
                    .unwrap_or_else(|| panic!("tabella {} sconosciuta", v.table))
                    .2;
                for (_, fields) in &v.roles {
                    for f in fields {
                        match *f {
                            F::Col(c) | F::Sum(c) => assert!(header.contains(&c), "{}: {c} non è in {}", page.id, v.table),
                            F::Measure(m, _) => assert!(
                                MEASURES.iter().any(|x| x.name == m && x.table == v.table),
                                "{}: misura {m} non è su {}",
                                page.id,
                                v.table
                            ),
                        }
                    }
                }
            }
        }
        // Nomi delle misure unici nel modello e diversi da ogni colonna.
        for (i, m) in MEASURES.iter().enumerate() {
            assert!(MEASURES[i + 1..].iter().all(|o| o.name != m.name), "misura {} doppia", m.name);
            assert!(crate::powerbi::TABLES.iter().all(|t| !t.2.contains(&m.name)), "{} è anche una colonna", m.name);
        }
    }

    #[test]
    fn report_has_the_pages_and_their_visuals() {
        let files = report_files("piano");
        let pbir = parse(&files, "piano.Report/definition.pbir");
        assert_eq!(pbir["version"], "4.0");
        assert_eq!(pbir["datasetReference"]["byPath"]["path"], "../piano.SemanticModel");
        let order = parse(&files, "pages/pages.json");
        let ids: Vec<_> = order["pageOrder"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
        assert_eq!(ids.len(), 8);
        for id in &ids {
            let page = parse(&files, &format!("pages/{id}/page.json"));
            assert_eq!(page["name"], id.as_str());
            assert!(id.len() <= 50 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
            let visuals = files.iter().filter(|(p, _)| p.contains(&format!("pages/{id}/visuals/"))).count();
            assert!(visuals >= 2, "{id}: {visuals} visual");
        }
        // La matrice: righe Categoria → Tripletta → Dev espanse, colonne
        // Worker, ore e quota del worker.
        let m = parse(&files, "pages/matrice/visuals/matrice_05/visual.json");
        let q = &m["visual"]["query"]["queryState"];
        assert_eq!(m["visual"]["visualType"], "pivotTable");
        assert_eq!(q["Rows"]["projections"][1]["queryRef"], "Matrice.Tripletta");
        assert_eq!(q["Columns"]["projections"][0]["queryRef"], "Matrice.Worker");
        assert_eq!(q["Values"]["projections"][0]["queryRef"], "Sum(Matrice.Hours)");
        assert_eq!(q["Values"]["projections"][1]["field"]["Measure"]["Property"], "Quota worker %");
        let levels = m["visual"]["expansionStates"][0]["levels"].as_array().unwrap();
        assert_eq!(levels.len(), 3);
        assert!(levels[0].get("isCollapsed").is_none() && levels[2]["isCollapsed"] == true);
        // I nomi dei visual sono unici nella pagina e uguali alla cartella.
        for (path, text) in &files {
            if path.ends_with("visual.json") {
                let v: Value = serde_json::from_str(text).unwrap();
                let folder = path.rsplit('/').nth(1).unwrap();
                assert_eq!(v["name"], folder);
            }
        }
    }

    #[test]
    fn text_literals_double_the_apostrophe() {
        assert_eq!(text("l'ora")["expr"]["Literal"]["Value"], "'l''ora'");
    }
}
