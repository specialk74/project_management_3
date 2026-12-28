use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{
    single_effort_utils::{single_effort::Effort, single_effort_week::SingleEffortWeek},
    workers_utils::worker::{WORKER_ID_ZERO, WorkerId},
};

#[derive(
    Serialize, Deserialize, Hash, PartialEq, Eq, Clone, Copy, PartialOrd, Ord, Debug, Default,
)]
pub struct WeekId(pub usize);

/// Un `WeekId` è in realtà un numero di giorno assoluto; settimane consecutive
/// distano 7 (vedi `weeks_vec`, che genera le colonne con `step_by(7)`). Serve
/// per riconoscere le settimane adiacenti e per convertire "n settimane" in
/// giorni negli spostamenti di effort.
pub const WEEK_STEP: usize = 7;

fn is_false(b: &bool) -> bool {
    !*b
}

/// Una voce dello storico della percentuale dichiarata dallo sviluppatore:
/// il valore `pct` e la **settimana** in cui è stato registrato (`WeekId`, come
/// per la griglia). Lo storico serve per l'andamento nel tempo (una voce per
/// settimana, l'ultimo valore).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct DeclaredPoint {
    pub week: WeekId,
    pub pct: u8,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct SingleDev {
    weeks: HashMap<WeekId, SingleEffortWeek>,
    effort: Effort,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    hide_effort: bool,
    /// Storico della percentuale dichiarata dallo sviluppatore: `(settimana,
    /// valore)` ordinato per settimana, una voce per settimana (l'ultima è il
    /// valore corrente). Vuoto = mai dichiarata (corrente = 0).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    declared_history: Vec<DeclaredPoint>,
}

impl SingleDev {
    pub fn new() -> Self {
        Self {
            weeks: HashMap::new(),
            effort: Effort(0),
            note: None,
            hide_effort: false,
            declared_history: Vec::new(),
        }
    }

    pub fn del_row(&mut self) {
        self.weeks.iter_mut().for_each(|(_, s)| s.remove_zero());
    }

    pub fn get_week_with_max_worker(&self) -> Option<WeekId> {
        if self.weeks.values().any(|s| s.has_worker_zero()) {
            return None;
        }

        self.weeks
            .iter()
            .max_by_key(|(_, s)| s.num_workers())
            .map(|(week, _)| *week)
    }

    pub fn reset_effort(&mut self, week: WeekId) {
        self.weeks.remove(&week);
    }

    /// Toglie la cella di `worker` in `week` (ore, anche 0, e nota); se la
    /// settimana resta senza worker sparisce. Ritorna `true` se c'era.
    pub fn remove_worker(&mut self, week: WeekId, worker: WorkerId) -> bool {
        let Some(sew) = self.weeks.get_mut(&week) else {
            return false;
        };
        let had = sew.worker_id.remove(&worker).is_some();
        if sew.worker_id.is_empty() {
            self.weeks.remove(&week);
        }
        had
    }

    /// `true` se in griglia c'è almeno una cella (anche a effort 0).
    pub fn has_cells(&self) -> bool {
        !self.weeks.is_empty()
    }

    /// Svuota tutte le celle della griglia (assegnazioni, ore e note di cella).
    /// Effort pianificato, nota dev e storico della % dichiarata restano.
    /// Ritorna `true` se c'era qualcosa da cancellare.
    pub fn clear_efforts(&mut self) -> bool {
        let had = self.has_cells();
        self.weeks.clear();
        had
    }

    pub fn set_effort(&mut self, effort: Effort) {
        self.effort = effort;
    }

    pub fn max_num_efforts(&self) -> usize {
        let mut max = 0;
        for s in self.weeks.values() {
            if s.num_workers() > max {
                max = s.num_workers();
            }
        }
        max
    }

    pub fn get_effort_tot(&self) -> Effort {
        self.weeks.values().map(|single| single.effort_tot()).sum()
    }

    pub fn get_effort_by_week(&self, week: WeekId) -> Effort {
        self.weeks.get(&week).map_or(Effort(0), |f| f.effort_tot())
    }

    /// Effort registrato nelle settimane fino a (e inclusa) `week` — ossia
    /// l'effort "usato" a una certa data. Usato per la % sotto il nome del dev.
    pub fn effort_up_to(&self, week: WeekId) -> Effort {
        self.weeks
            .iter()
            .filter(|(w, _)| **w <= week)
            .map(|(_, s)| s.effort_tot())
            .sum()
    }

    pub fn add(&mut self, week: WeekId, id_worker: WorkerId, effort: Effort) {
        self.weeks
            .entry(week)
            .or_insert_with(SingleEffortWeek::new)
            .add(id_worker, effort);
    }

    pub fn planned_effort(&self) -> Effort {
        self.effort
    }

    pub fn get_weeks(&self) -> Vec<WeekId> {
        let mut weeks: Vec<WeekId> = self.weeks.keys().cloned().collect();
        weeks.sort();
        weeks
    }

    /// Prima e ultima settimana in cui il dev ha effort registrato (>0).
    /// `None` se non c'è alcun effort. Usato per la barra Gantt nel PDF.
    pub fn effort_span(&self) -> Option<(WeekId, WeekId)> {
        let mut min: Option<WeekId> = None;
        let mut max: Option<WeekId> = None;
        for (week, s) in self.weeks.iter() {
            if s.effort_tot().0 == 0 {
                continue;
            }
            min = Some(min.map_or(*week, |m| m.min(*week)));
            max = Some(max.map_or(*week, |m| m.max(*week)));
        }
        Some((min?, max?))
    }

    /// True se in una qualsiasi settimana c'è un worker con effort > 0 per cui
    /// `pred(worker)` è vero (es. worker "ghost"). Usato per far lampeggiare il
    /// nome del dev quando contiene un worker ghost.
    pub fn has_worker_matching<F: Fn(WorkerId) -> bool>(&self, pred: F) -> bool {
        self.weeks.values().any(|wk| {
            wk.worker_id
                .iter()
                .any(|(id, e)| e.get_effort().0 > 0 && pred(*id))
        })
    }

    /// Come `has_worker_matching`, ma guarda solo le settimane da `from`
    /// (compresa) in poi. Usato per i worker nascosti: il lavoro già fatto non
    /// è un'anomalia, quello ancora da fare sì.
    pub fn has_worker_matching_from<F: Fn(WorkerId) -> bool>(&self, from: WeekId, pred: F) -> bool {
        self.weeks.iter().any(|(w, wk)| {
            *w >= from
                && wk
                    .worker_id
                    .iter()
                    .any(|(id, e)| e.get_effort().0 > 0 && pred(*id))
        })
    }

    /// Settimane (ordinate) in cui almeno un worker con effort > 0 soddisfa
    /// `pred` (es. worker "ghost"). Usato per colorare di rosso le barre/linee
    /// di quei periodi negli export.
    pub fn weeks_with_worker<F: Fn(WorkerId) -> bool>(&self, pred: F) -> Vec<WeekId> {
        let mut v: Vec<WeekId> = self
            .weeks
            .iter()
            .filter(|(_, wk)| {
                wk.worker_id
                    .iter()
                    .any(|(id, e)| e.get_effort().0 > 0 && pred(*id))
            })
            .map(|(w, _)| *w)
            .collect();
        v.sort();
        v
    }

    /// Settimane (ordinate) in cui almeno un worker che soddisfa `pred` è
    /// **assegnato**, anche con **effort 0**: conta l'assegnazione, non le ore.
    /// Serve all'export quando si chiede di stampare i worker "ghost" anche
    /// dove non hanno ore (vedi `weeks_with_worker`, che invece filtra > 0).
    pub fn weeks_with_worker_assigned<F: Fn(WorkerId) -> bool>(&self, pred: F) -> Vec<WeekId> {
        let mut v: Vec<WeekId> = self
            .weeks
            .iter()
            .filter(|(_, wk)| wk.worker_id.keys().any(|id| pred(*id)))
            .map(|(w, _)| *w)
            .collect();
        v.sort();
        v
    }

    /// True se al dev è assegnato almeno un worker in una qualsiasi settimana,
    /// **anche con effort 0**: conta l'assegnazione, non le ore. Usato dai filtri
    /// (worker e dev), che mostrano progetti e dev anche a effort zero, mentre un
    /// dev aggiunto e mai compilato resta nascosto.
    pub fn has_any_worker(&self) -> bool {
        self.weeks
            .values()
            .any(|wk| wk.worker_id.keys().any(|id| *id != WORKER_ID_ZERO))
    }

    /// Settimane con effort effettivo (>0), ordinate.
    pub fn effort_weeks(&self) -> Vec<WeekId> {
        let mut v: Vec<WeekId> = self
            .weeks
            .iter()
            .filter(|(_, s)| s.effort_tot().0 > 0)
            .map(|(w, _)| *w)
            .collect();
        v.sort();
        v
    }

    /// Blocco contiguo di settimane con effort (>0) che contiene `around`
    /// (settimane consecutive per numero). Vuoto se `around` non ha effort.
    pub fn contiguous_block(&self, around: WeekId) -> Vec<WeekId> {
        let has = |w: usize| {
            self.weeks
                .get(&WeekId(w))
                .is_some_and(|s| s.effort_tot().0 > 0)
        };
        if !has(around.0) {
            return Vec::new();
        }
        let mut lo = around.0;
        while lo >= WEEK_STEP && has(lo - WEEK_STEP) {
            lo -= WEEK_STEP;
        }
        let mut hi = around.0;
        while has(hi + WEEK_STEP) {
            hi += WEEK_STEP;
        }
        (lo..=hi).step_by(WEEK_STEP).map(WeekId).collect()
    }

    /// Sposta le settimane indicate di `delta` (positivo = a destra). Le
    /// settimane che finirebbero sotto 0, oppure — se il relativo limite è
    /// `Some` — fuori dai confini `trunc_start`/`trunc_end`, vengono perse.
    /// In caso di collisione con una settimana già presente, gli effort dei
    /// worker vengono uniti.
    pub fn shift_weeks(
        &mut self,
        weeks: &[WeekId],
        delta: i64,
        trunc_start: Option<i64>,
        trunc_end: Option<i64>,
    ) {
        let mut moved: Vec<(i64, SingleEffortWeek)> = Vec::new();
        for w in weeks {
            if let Some(v) = self.weeks.remove(w) {
                moved.push((w.0 as i64 + delta, v));
            }
        }
        for (nw, v) in moved {
            if nw < 0 {
                continue;
            }
            if let Some(ts) = trunc_start
                && nw < ts
            {
                continue;
            }
            if let Some(te) = trunc_end
                && nw > te
            {
                continue;
            }
            let key = WeekId(nw as usize);
            match self.weeks.get_mut(&key) {
                Some(existing) => existing.worker_id.extend(v.worker_id),
                None => {
                    self.weeks.insert(key, v);
                }
            }
        }
    }

    pub fn set_note(&mut self, week: WeekId, id_worker: WorkerId, note: &str) {
        if let Some(single) = self.weeks.get_mut(&week) {
            single.set_note(id_worker, note);
        }
    }

    pub fn set_dev_note(&mut self, note: &str) {
        self.note = if note.is_empty() {
            None
        } else {
            Some(note.to_string())
        };
    }

    pub fn get_note(&self) -> String {
        self.note.clone().unwrap_or(String::from(""))
    }

    pub fn get_all(&self, week: WeekId) -> Option<&SingleEffortWeek> {
        self.weeks.get(&week)
    }

    pub fn set_hide_effort(&mut self, hide: bool) {
        self.hide_effort = hide;
    }

    pub fn get_hide_effort(&self) -> bool {
        self.hide_effort
    }

    /// Percentuale dichiarata **corrente** (l'ultima voce dello storico), o 0 se
    /// mai dichiarata.
    pub fn declared_pct(&self) -> u8 {
        self.declared_history.last().map_or(0, |p| p.pct)
    }

    /// Storico completo `(settimana, valore)` ordinato per settimana. Usato per
    /// il futuro grafico dell'andamento nel tempo.
    pub fn declared_history(&self) -> &[DeclaredPoint] {
        &self.declared_history
    }

    /// Registra il valore dichiarato per la settimana `week`. Una voce per
    /// settimana (se esiste già quella settimana, ne aggiorna il valore),
    /// altrimenti la aggiunge mantenendo l'ordine. Non registra nulla se il
    /// valore coincide con quello corrente (nessuna modifica). Ritorna `true`
    /// solo se lo storico è cambiato.
    pub fn set_declared_pct(&mut self, week: WeekId, pct: u8) -> bool {
        let pct = pct.min(100);
        if pct == self.declared_pct() {
            return false;
        }
        if let Some(p) = self.declared_history.iter_mut().find(|p| p.week == week) {
            p.pct = pct;
        } else {
            self.declared_history.push(DeclaredPoint { week, pct });
            self.declared_history.sort_by_key(|p| p.week);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workers_utils::worker::WorkerId;

    #[test]
    fn effort_up_to_only_counts_weeks_at_or_before() {
        let mut sd = SingleDev::new();
        let w = WorkerId(1);
        sd.add(WeekId(0), w, Effort(10)); // fino a oggi
        sd.add(WeekId(7), w, Effort(20)); // fino a oggi (== soglia)
        sd.add(WeekId(14), w, Effort(30)); // futura → esclusa

        assert_eq!(sd.effort_up_to(WeekId(7)).0, 30);
        assert_eq!(sd.get_effort_tot().0, 60);
        assert_eq!(sd.effort_up_to(WeekId(14)).0, 60);
        assert_eq!(sd.effort_up_to(WeekId(0)).0, 10);
    }

    #[test]
    fn ghost_worker_detection_by_predicate() {
        let mut sd = SingleDev::new();
        let normal = WorkerId(1);
        let ghost = WorkerId(2);
        sd.add(WeekId(0), normal, Effort(10));
        sd.add(WeekId(7), ghost, Effort(5));
        sd.add(WeekId(14), normal, Effort(8));
        let is_ghost = |w: WorkerId| w == ghost;

        assert!(sd.has_worker_matching(is_ghost));
        assert_eq!(sd.weeks_with_worker(is_ghost), vec![WeekId(7)]);
        // Nessun worker soddisfa il predicato → nessuna corrispondenza.
        assert!(!sd.has_worker_matching(|w| w == WorkerId(99)));
        assert!(sd.weeks_with_worker(|w| w == WorkerId(99)).is_empty());
    }

    #[test]
    fn worker_matching_from_ignores_past_weeks_and_zero_effort() {
        let mut sd = SingleDev::new();
        let w = WorkerId(2);
        sd.add(WeekId(7), w, Effort(5));
        sd.add(WeekId(21), w, Effort(0));
        assert!(sd.has_worker_matching_from(WeekId(7), |id| id == w), "settimana compresa");
        assert!(!sd.has_worker_matching_from(WeekId(14), |id| id == w), "passato e 0 ore");
        sd.add(WeekId(28), w, Effort(8));
        assert!(sd.has_worker_matching_from(WeekId(14), |id| id == w));
        assert!(!sd.has_worker_matching_from(WeekId(14), |id| id == WorkerId(3)));
    }

    #[test]
    fn ghost_worker_with_zero_effort_is_ignored() {
        let mut sd = SingleDev::new();
        let ghost = WorkerId(2);
        sd.add(WeekId(0), ghost, Effort(0));
        assert!(!sd.has_worker_matching(|w| w == ghost));
        assert!(sd.weeks_with_worker(|w| w == ghost).is_empty());
    }

    #[test]
    fn declared_pct_defaults_zero_and_clamps_to_100() {
        let mut sd = SingleDev::new();
        assert_eq!(sd.declared_pct(), 0);
        assert!(sd.declared_history().is_empty());
        assert!(sd.set_declared_pct(WeekId(700), 60));
        assert_eq!(sd.declared_pct(), 60);
        // Nuova settimana con valore diverso → clamp e nuova voce.
        assert!(sd.set_declared_pct(WeekId(707), 200));
        assert_eq!(sd.declared_pct(), 100);
        assert_eq!(sd.declared_history().len(), 2);
    }

    #[test]
    fn old_declared_pct_field_is_ignored_on_load() {
        // File "vecchio" con il campo `declared_pct`: deve caricarsi ignorandolo
        // (storico vuoto), non dare errore — non retro-compatibile ma non rompe
        // il load degli altri dati.
        let sd: SingleDev = ron::from_str("(weeks: {}, effort: (0), declared_pct: 60)")
            .expect("il vecchio campo declared_pct va ignorato");
        assert!(sd.declared_history().is_empty());
        assert_eq!(sd.declared_pct(), 0);
    }

    #[test]
    fn declared_history_one_entry_per_week_last_value() {
        let mut sd = SingleDev::new();
        // Due modifiche nella stessa settimana → una sola voce, l'ultimo valore.
        assert!(sd.set_declared_pct(WeekId(700), 40));
        assert!(sd.set_declared_pct(WeekId(700), 55));
        assert_eq!(sd.declared_history().len(), 1);
        assert_eq!(sd.declared_pct(), 55);
        // Stesso valore corrente → nessuna nuova voce, ritorna false.
        assert!(!sd.set_declared_pct(WeekId(707), 55));
        assert_eq!(sd.declared_history().len(), 1);
        // Settimana successiva con valore diverso → seconda voce.
        assert!(sd.set_declared_pct(WeekId(707), 70));
        assert_eq!(
            sd.declared_history(),
            &[
                DeclaredPoint {
                    week: WeekId(700),
                    pct: 55
                },
                DeclaredPoint {
                    week: WeekId(707),
                    pct: 70
                },
            ]
        );
    }

    // ── Blocco contiguo di settimane (usato da «Sposta») ────────────────────

    /// Il blocco si ferma ai buchi: una settimana senza effort spezza la serie.
    #[test]
    fn contiguous_block_stops_at_gaps() {
        let mut sd = SingleDev::new();
        let w = WorkerId(1);
        for wk in [700, 707, 714, 728, 735] {
            sd.add(WeekId(wk), w, Effort(8));
        }
        // 721 manca → due blocchi distinti.
        assert_eq!(
            sd.contiguous_block(WeekId(707)),
            vec![WeekId(700), WeekId(707), WeekId(714)]
        );
        assert_eq!(
            sd.contiguous_block(WeekId(735)),
            vec![WeekId(728), WeekId(735)]
        );
    }

    /// Una settimana con voce ma effort 0 non fa parte di alcun blocco: qui conta
    /// il lavoro, non l'assegnazione.
    #[test]
    fn contiguous_block_ignores_zero_effort_weeks() {
        let mut sd = SingleDev::new();
        let w = WorkerId(1);
        sd.add(WeekId(700), w, Effort(8));
        sd.add(WeekId(707), w, Effort(0));
        sd.add(WeekId(714), w, Effort(8));

        assert_eq!(sd.contiguous_block(WeekId(700)), vec![WeekId(700)]);
        assert!(
            sd.contiguous_block(WeekId(707)).is_empty(),
            "una settimana a zero non è il centro di nessun blocco"
        );
    }

    // ── Spostamento delle settimane (Sposta blocco / dev) ───────────────────

    /// Spostamento semplice in avanti: le settimane cambiano chiave, l'effort no.
    #[test]
    fn shift_weeks_moves_effort_forward() {
        let mut sd = SingleDev::new();
        let w = WorkerId(1);
        sd.add(WeekId(700), w, Effort(8));
        sd.add(WeekId(707), w, Effort(4));

        sd.shift_weeks(&[WeekId(700), WeekId(707)], 14, None, None);
        assert_eq!(sd.get_weeks(), vec![WeekId(714), WeekId(721)]);
        assert_eq!(sd.get_effort_by_week(WeekId(714)), Effort(8));
        assert_eq!(sd.get_effort_by_week(WeekId(721)), Effort(4));
        assert_eq!(sd.get_effort_tot(), Effort(12), "nulla si crea né si perde");
    }

    /// Chi finisce fuori dai limiti della griglia viene **perso** (comportamento
    /// voluto: la settimana non esiste nell'asse visibile).
    #[test]
    fn shift_weeks_drops_what_falls_outside_the_bounds() {
        let mut sd = SingleDev::new();
        let w = WorkerId(1);
        sd.add(WeekId(700), w, Effort(8));
        sd.add(WeekId(707), w, Effort(4));
        sd.add(WeekId(714), w, Effort(2));

        // Limite destro a 714: spostando di +7 l'ultima esce.
        sd.shift_weeks(
            &[WeekId(700), WeekId(707), WeekId(714)],
            7,
            Some(700),
            Some(714),
        );
        assert_eq!(sd.get_weeks(), vec![WeekId(707), WeekId(714)]);
        assert_eq!(sd.get_effort_tot(), Effort(12), "persa solo l'ultima");

        // Idem a sinistra: sotto `trunc_start` si perde.
        sd.shift_weeks(&[WeekId(707)], -7, Some(707), None);
        assert_eq!(sd.get_weeks(), vec![WeekId(714)]);
    }

    /// Una settimana non può finire prima dello zero, anche senza limiti.
    #[test]
    fn shift_weeks_never_goes_negative() {
        let mut sd = SingleDev::new();
        sd.add(WeekId(7), WorkerId(1), Effort(8));
        sd.shift_weeks(&[WeekId(7)], -14, None, None);
        assert!(sd.get_weeks().is_empty());
    }

    /// Se lo spostamento fa collidere due settimane, i worker si **uniscono**
    /// nella settimana di destinazione invece di sovrascriversi.
    #[test]
    fn shift_weeks_merges_workers_on_collision() {
        let mut sd = SingleDev::new();
        let a = WorkerId(1);
        let b = WorkerId(2);
        sd.add(WeekId(700), a, Effort(8));
        sd.add(WeekId(707), b, Effort(4));

        // Sposto solo la prima sopra la seconda.
        sd.shift_weeks(&[WeekId(700)], 7, None, None);
        assert_eq!(sd.get_weeks(), vec![WeekId(707)]);
        let week = sd.get_all(WeekId(707)).unwrap();
        assert_eq!(week.num_workers(), 2, "i due worker devono convivere");
        assert_eq!(sd.get_effort_by_week(WeekId(707)), Effort(12));
    }

    // ── Pianificato vs assegnato ───────────────────────────────────────────

    /// `planned_effort` (stima del dev) e `get_effort_tot` (somma delle celle)
    /// sono grandezze **indipendenti**: la seconda può superare la prima, ed è
    /// esattamente il caso di sforamento che la % presunta deve mostrare.
    #[test]
    fn planned_and_assigned_effort_are_independent() {
        let mut sd = SingleDev::new();
        sd.set_effort(Effort(40));
        sd.add(WeekId(700), WorkerId(1), Effort(30));
        sd.add(WeekId(707), WorkerId(1), Effort(25));

        assert_eq!(sd.planned_effort(), Effort(40));
        assert_eq!(sd.get_effort_tot(), Effort(55));
        assert_eq!(sd.effort_up_to(WeekId(700)), Effort(30));
    }

    /// `max_num_efforts` è il numero di righe che il dev occupa nella griglia:
    /// il massimo di worker presenti in una singola settimana.
    #[test]
    fn max_num_efforts_is_the_busiest_week() {
        let mut sd = SingleDev::new();
        sd.add(WeekId(700), WorkerId(1), Effort(8));
        sd.add(WeekId(707), WorkerId(1), Effort(8));
        sd.add(WeekId(707), WorkerId(2), Effort(8));
        sd.add(WeekId(707), WorkerId(3), Effort(8));

        assert_eq!(sd.max_num_efforts(), 3);
    }

    /// `effort_span` guarda solo le settimane con effort > 0: è la barra Gantt.
    #[test]
    fn effort_span_ignores_empty_weeks() {
        let mut sd = SingleDev::new();
        assert_eq!(sd.effort_span(), None);
        sd.add(WeekId(700), WorkerId(1), Effort(0));
        assert_eq!(sd.effort_span(), None, "solo voci a zero → nessuna barra");
        sd.add(WeekId(707), WorkerId(1), Effort(8));
        sd.add(WeekId(721), WorkerId(1), Effort(8));
        assert_eq!(sd.effort_span(), Some((WeekId(707), WeekId(721))));
    }
}
