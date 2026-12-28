# Revisione del codice

Analisi del codebase alla ricerca di codice **duplicato, obsoleto, ridondante o
non ottimizzato**. Ogni voce ha un codice stabile (es. «facciamo C1»). Nessuna
voce si esegue senza approvazione.

**Come si usa**: quando una voce è fatta, si spunta (`- [x]`), si aggiunge una
nota su cosa è stato fatto e si aggiornano i numeri qui sotto. Il file va
aggiornato **a ogni modifica** che tocca una voce (anche parziale).

Qui sta solo la **qualità interna del codice**. Le nuove **funzionalità e la UX**
sono in [`MIGLIORAMENTI.md`](MIGLIORAMENTI.md).

Legenda impatto/rischio: **Alto** / **Medio** / **Basso** / **Nullo**.

## Stato attuale

| Misura | Inizio (2026-10-24) | Ora |
|---|---|---|
| Righe Rust | ~28.000 | ~53.000 |
| Warning `cargo build` | 82 | **0** |
| Warning `cargo clippy` | ~135 | **0** (anche sui test) |
| Test | 275 verdi | 498 verdi |

## Ordine consigliato

1. ~~**A1, A3–A7, D3** — pulizia a rischio nullo~~ ✅ fatto
2. ~~**D1, D2** — bug latenti~~ ✅ fatto
3. ~~**C1, C2** — il guadagno di velocità più visibile~~ ✅ fatto
4. ~~**A2** — migrazione API egui deprecate~~ ✅ fatto
5. ~~**B2–B7, C3–C5** — duplicati e ottimizzazioni minori, in due blocchi:
   5a: B2–B7 (duplicati) · 5b: C3–C5 (ottimizzazioni)~~ ✅ fatto
6. ~~**B1, B9, E1–E3** — riordino~~ ✅ fatto
7. ~~**B10** — a parte: la modifica più invasiva~~ ✅ fatto
8. ~~**A13** — migrazione da chrono a jiff~~ ✅ fatto
9. ~~**A14, B11–B13**~~ ✅ fatto · ~~**E5**~~ ✅ fatto
10. ~~**A15** — aggiornamento printpdf 0.13.0~~ ✅ fatto
11. ~~**A16** — aggiornamento egui 0.38 (+ jiff 1.0)~~ ✅ fatto
12. ~~**A17** — aggiornamento printpdf 0.14.0~~ ✅ fatto

---

## A. Codice obsoleto o morto

- [x] **A1. 15 warning "falling back to `f32`"** — diventeranno **errori** in una
  futura versione di Rust. In `compare.rs` (7), `grid.rs` (3), `saturation.rs` (3),
  `export.rs` (2). _Impatto: Alto · Rischio: Nullo._
  _(fatto: letterali `1.0_f32`/`2.0_f32`… nei `Stroke::new`; 0 warning rimasti)_

- [x] **A2. 50 usi di API egui deprecate** — `close_menu` (35: 31 in `toolbar.rs`,
  4 in `grid.rs`), `SidePanel`/`TopBottomPanel` (8), `exact_width` (3),
  `screen_rect` (4), `enable_scrolling` (3), `SelectableLabel` (2), `menu::bar`,
  `allocate_new_ui`, `style_mut`, `default_width`. Spariranno al prossimo
  aggiornamento di egui. Proposta: passare alle API nuove (sostituzione 1:1; i test
  dei menù lo coprono). _Impatto: Medio · Rischio: Basso._
  _(fatto: verificato nel sorgente di egui 0.34.3 che ogni funzione deprecata chiama
  la nuova, quindi il comportamento è identico: `close_menu()` →
  `close_kind(UiKind::Menu)` (non `close()`, che chiuderebbe il contenitore più
  vicino), `SidePanel`/`TopBottomPanel` → `Panel`, `exact_width`/`default_width` →
  `exact_size`/`default_size`, `enable_scrolling(false)` →
  `scroll_source(ScrollSource::NONE)`, `screen_rect` → `content_rect`,
  `SelectableLabel::new` → `Button::selectable`, `allocate_new_ui` →
  `scope_builder`, `style_mut` → `global_style_mut`. **Unica differenza**:
  `menu::bar` → `MenuBar`: con un menù aperto, passando il mouse su un altro menù
  della barra si apre quello (come nelle barre dei menù normali); lo stile è lo
  stesso. Migrati anche i 13 usi deprecati **nei test** (`Context::run` →
  `run_ui`, `Panel::show(ctx)` → `show_inside`), non conteggiati all'inizio.
  Build: 0 warning)_

- [x] **A3. `#![allow(unused)]` / `#![allow(dead_code)]` in 10 file del modello**
  (`projects.rs`, `project.rs`, `single_dev.rs`, `worker.rs`, `workers.rs`,
  `devs.rs`, `dev.rs`, `sinlge_effort.rs`, `sinlge_effort_week.rs`, `milestones.rs`)
  — nascondevano il codice morto. _Impatto: Medio · Rischio: Nullo._
  _(fatto: direttive tolte; emersi e rimossi 3 import inutili e una variabile
  inutilizzata in un test)_

- [x] **A4. Codice morto nel modello** (emerso da A3). _Impatto: Basso · Rischio: Basso._
  _(fatto: nessuna funzione era del tutto inutilizzata, ognuna è usata almeno da un
  test → tutte marcate `#[cfg(test)]`: `MilestoneScope::label`,
  `Milestone::in_scope`, `is_global`, `Milestones::add`/`add_with_kind`/`get`/
  `has_category`/`purge_project`, `Project::new`, `Projects::set_closed`,
  `Worker::set_name`/`set_bg_color`/`set_font_color`, `Workers::del`)_

- [x] **A5. Wrapper usati solo dai test** — `project_shapes`, `build_pdf`,
  `build_pdf_project`, `build_svg_project` (`pdf_export.rs`),
  `ProjectDiff::changed_devs` (`project_diff.rs`). _Impatto: Basso · Rischio: Nullo._
  _(fatto: marcati `#[cfg(test)]`, nota in `CLAUDE.md`)_

- [x] **A6. Codice commentato** — test in `dates.rs`, `reset_effort` in
  `sinlge_effort_week.rs`, un `if` in `project.rs`. _(fatto: rimossi)_

- [x] **A7. Commenti obsoleti** — riferimenti a Slint (`ui_style.rs`, `ui/mod.rs`);
  esempi di documentazione in `dates.rs` che citavano un crate `project_app`
  inesistente, e il commento di `get_default_weeks` attaccato a `parse_date_str`.
  _(fatto: commenti aggiornati; il codice di `dates.rs` verificato identico riga per
  riga)_

- [x] **A8. Aggiornamento egui 0.34 → 0.37** (eframe, egui_extras 0.37.0;
  egui_commonmark 0.23 → 0.26). Misurato su una copia: 7 errori di compilazione
  (`scroll_area::State.offset` privato → `offset()`, 2 cambi sugli `Id`, un campo
  nuovo negli eventi dei test) e 52 API deprecate (25 `Id::new` →
  `Id::unique`/`IdSalt::new`, 14 `show_inside` → `show`, 11 `ui.id()` →
  `scope_id()`, 2 `horizontal_align` → `align`). Rischi: nuovo motore del testo
  (harfrust/skrifa/vello_cpu → misure dei testi), scroll sincronizzato
  (API dell'offset cambiata), scelta degli `Id` (stato di menù/scroll).
  Piano: commit + branch dedicato, errori, deprecazioni fino a 0 warning, test,
  **prova a mano** dell'interfaccia. _Impatto: Medio · Rischio: Medio._
  _(approvato il 2026-10-24)_
  _(fatto, branch `egui-0.37`: punti 1–5. **Errori**: offset → 
  `clamped_offset()`, salt `impl Hash + Debug`, campo `source` negli eventi dei
  test. **Deprecazioni**: 52 → 0 (`Id::new` = `Id::unique` in 0.37, quindi
  comportamento identico; `scope_id`, `show`, `align(Align2::CENTER_TOP)`).
  **Scoperto durante il lavoro**: (1) egui 0.37 attiva il «rimbalzo» dello scroll:
  disattivato, altrimenti intestazione/footer/colonna sinistra si disallineano;
  (2) egui 0.37 non carica più i font con simboli/emoji → attivata l'opzione
  `monochrome_emoji_fonts` (stessi font e regolazioni di 0.34), altrimenti ℹ ⚠ ⛔
  ✔ ⚑ ⚡ ⌘ 🔎 🗑 sarebbero quadratini; (3) **difetto già presente in 0.34**: «✕»
  non c'è in nessun font di egui, quindi i pulsanti «Pulisci» (manuale) e «Chiudi»
  (toast) mostravano un quadratino → sostituito con «✖»; nuovo test
  `every_ui_symbol_is_renderable` che controlla tutti i simboli delle stringhe;
  (4) nuovo controllo di egui 0.37 sui test (texture non applicate) → helper
  `run_ui_test`; (5) **segnalato dall'utente nella prova a mano**: lo scroll
  trascinando col mouse (tasto destro e trascina, usato ovunque) non funzionava
  più, perché in 0.37 il trascinamento del contenuto vale di default solo sui
  touch screen → `drag_scroll()` su tutte le 27 aree di scorrimento dell'utente
  (le 5 che seguono un'altra area restano escluse), test
  `right_drag_scrolls_the_grid_both_ways`. Build e clippy 0 warning, 289 test
  verdi. **Prova a mano superata** (confermata dall'utente il 2026-10-24).)_

- [x] **A9. Aggiornamento printpdf 0.9.1 → 0.12.8.** Misurato su una copia:
  nessuna modifica al codice (0 errori, 0 warning), 290 test verdi, aspetto
  identico (prima pagina di Gantt/report/andamento: 7–83 pixel diversi su 500.000,
  bordi dei caratteri), stesso testo cercabile (nel Gantt stesse 1.720 parole, in
  ordine di lettura diverso), PDF **10–40 volte più piccoli** (Gantt 2,1 MB →
  180 KB: solo i caratteri usati del font vengono incorporati), dipendenze
  589 → 542. _Impatto: Basso · Rischio: Basso._ _(approvato il 2026-10-24)_
  _(applicato sul branch `egui-0.37`: cambiata solo la versione in `Cargo.toml`
  (+ `Cargo.lock`); build e clippy 0 warning, 290 test verdi. **Prova a mano
  superata** (confermata dall'utente il 2026-10-24).)_

- [x] **A10. Aggiornamento delle dipendenze indirette** (`cargo update`, solo
  versioni compatibili). Le 10 dipendenze dirette sono già all'ultima versione;
  disponibili 35 aggiornamenti compatibili di dipendenze indirette (tokio, uuid,
  smallvec, zerovec…) e la rimozione di 9 pacchetti Windows non più usati.
  `cargo audit` (542 pacchetti): **nessuna vulnerabilità**; 6 avvisi «non più
  mantenuto» su dipendenze indirette (bincode, ttf-parser, zbus_names, zvariant,
  zvariant_derive, clipboard-win), non risolvibili da qui: arrivano da egui, rfd
  e printpdf. Prova a mano: dialog Apri/Salva/Esporta, copia/incolla delle celle.
  _Impatto: Basso · Rischio: Basso._ _(approvato il 2026-10-24)_
  _(applicato sul branch `egui-0.37`: `cargo update`, cambia solo `Cargo.lock`;
  pacchetti 542 → 532, nessun altro aggiornamento compatibile rimasto. Build e
  clippy 0 warning, 290 test verdi. `cargo audit`: nessuna vulnerabilità, avvisi
  «non più mantenuto» 6 → 5 (sparito `clipboard-win`). **Prova a mano superata**
  (dialog Apri/Salva/Esporta, copia/incolla; confermata dall'utente il 2026-10-24).)_

- [x] **A11. Aggiornamento rfd 0.17.2 → 0.18.0** (finestre native Apri…/Salva
  degli export), fuori dal range di `Cargo.toml`. Nello stesso giro: `cargo
  update` (~30 dipendenze indirette compatibili, fra cui wgpu/naga 30.0.2) e
  minimi di `Cargo.toml` allineati (`jiff` 0.2.43, `printpdf` 0.12.9).
  `cargo audit` (530 pacchetti): nessuna vulnerabilità, i soliti 5 avvisi «non
  più mantenuto» (vedi A10). _Impatto: Basso · Rischio: Basso._ _(approvato il
  2026-11-13)_ _(applicato: cambiata solo la versione in `Cargo.toml` (+
  `Cargo.lock`), nessuna modifica al codice; build e clippy 0 warning, 347 test
  verdi. **Da provare a mano**: File ▸ Apri…, Esporta PDF/SVG, Minuta, Report.)_

- [x] **A12. Warning `needless_range_loop` del nuovo clippy (0.1.100)** in
  `src/ui/matrix.rs` (righe «Ore per dev» della matrice: `for wi in 0..n` usato
  per indicizzare `m.dev_hours`). _Impatto: Nullo · Rischio: Nullo._ _(approvato
  il 2026-11-13)_ _(fatto: `m.dev_hours.iter().enumerate().take(n)`, stesso
  comportamento; clippy di nuovo a 0 warning, 347 test verdi.)_

- [x] **A15. Aggiornamento printpdf 0.12.14 → 0.13.0** (proposta del
  2026-11-26, da approvare), fuori dal range di `Cargo.toml`. Provato su una
  copia del progetto: cambia solo la versione in `Cargo.toml`, **nessuna
  modifica al codice** (0 errori, build e clippy 0 warning), 467 test verdi.
  Con lei salgono azul-core/azul-css/azul-layout 0.0.20 → 0.0.21 e
  **rust-fontconfig 5.0.2 → 5.2.0** (oggi bloccata proprio da printpdf
  0.12); nessun'altra dipendenza cambia. `cargo audit`: nessuna
  vulnerabilità, gli stessi 6 avvisi «non più mantenuto». Non verificato
  l'aspetto dei PDF (i test controllano che siano validi, non che siano
  uguali). _Impatto: Basso · Rischio: Basso._ **Da provare a mano dopo
  l'applicazione**: un export per tipo (Gantt singolo e multiplo, Andamento,
  Report, Matrice, Torte, Effort per worker) confrontato con quello di prima.
  _(approvato e fatto il 2026-12-01: `printpdf = "0.13.0"`, salgono azul-*
  0.0.21 e rust-fontconfig 5.2.0; nessuna modifica al codice, build e clippy 0
  warning, 479 test verdi, audit invariato. **Confronto dei PDF**: Gantt (6
  progetti), Andamento, Report e Domanda e capacità generati dal `workers.ron`
  vero con 0.12.14 e con 0.13.0 hanno la stessa dimensione e sono identici
  byte per byte fino all'ultimo KB; lì cambiano solo l'ordine delle chiavi
  nel dizionario Info e i prefissi casuali dei font/ID del documento, che
  cambiano a ogni generazione. Matrice, Torte ed Effort per worker non sono
  stati confrontati, ma usano lo stesso writer `pdf_document`.)_

- [x] **A17. Aggiornamento printpdf 0.13.4 → 0.14.0** (proposta del 2026-12-28),
  fuori dal range di `Cargo.toml`. _Impatto: Basso · Rischio: Basso._ **Da provare a
  mano**: un export per tipo, come per A15.
  _(approvata e applicata il 2026-12-28: `printpdf = "0.14.0"`, con lopdf 0.48.0; via
  dal lock chacha20, rand e rand_core. Nessuna modifica al codice: le novità
  incompatibili riguardano parti non usate (PDF con tag, fatture, preflight).
  **Confronto dei PDF** generati dal `workers.ron` vero con 0.13.1, 0.13.4 e 0.14.0:
  Gantt, Andamento, Report, Matrice, Torte, Effort per worker e Domanda e capacità
  (215 pagine) hanno la stessa dimensione e lo stesso contenuto, a parte gli
  identificativi casuali dei font. Build e clippy 0 warning, 492 test verdi. Prova a
  mano dell'utente superata.)_

- [x] **A16. Aggiornamento egui/eframe/egui_extras 0.37 → 0.38,
  egui_commonmark 0.26 → 0.27 e jiff 0.2.46 → 1.0.3** (proposta del
  2026-12-01, da approvare), fuori dal range di `Cargo.toml`. Vanno insieme:
  `egui_extras` 0.38 usa **jiff 1.0** per il date-picker, quindi con la sola
  egui la build dà 9 errori di tipo (date jiff 0.2 ≠ 1.0 in
  `date_utils::picker`); alzando anche jiff tutto torna. Provato su una copia
  del progetto: cambiano **solo le versioni in `Cargo.toml`**, nessuna
  modifica al codice, build e clippy 0 warning, 479 test verdi. `cargo audit`:
  nessuna vulnerabilità, gli stessi 6 avvisi «non più mantenuto». Richiede
  Rust ≥ 1.95 (qui 1.100). Toglie anche il **vincolo di A13** (la migrazione
  da chrono si potrebbe fare direttamente su jiff 1.0). _Impatto: Medio
  (resta sull'egui corrente) · Rischio: Medio_: i test coprono la logica e
  il disegno, non come si comporta davvero la finestra. **Da provare a mano
  dopo l'applicazione**: scroll col trascinamento (tasto destro) in griglia
  e nelle viste, menù e sottomenù della barra, finestre separate (Saturazione,
  Matrice, Torte, Effort per worker, Domanda e capacità), date picker, manuale
  in Aiuto, tema chiaro/scuro; su Windows la fluidità dello scroll (GPU, vedi
  `prefer_low_power_gpu`). _(approvato e fatto il 2026-12-01: in
  `Cargo.toml` eframe/egui/egui_extras 0.38.0, egui_commonmark 0.27.0, jiff
  1.0.3; nessuna modifica al codice, build e clippy 0 warning, 479 test verdi.
  Restano le prove a mano elencate sopra.)_

- [x] **A13. Migrazione da `chrono` a `jiff`** — approvata e applicata il
  2026-12-10, prova a mano dell'utente superata.
  _Fatto: chrono tolto da `Cargo.toml` e dal lock; tutto il programma usa
  `jiff::civil::Date`. `date_utils::picker` è sparito (il calendario usa lo
  stesso tipo); in `dates.rs` nuovi `ymd`, `year_of` e `month_of`, che
  sostituiscono i doppioni di `worker_effort.rs` e `demand.rs`. `add_months`
  del PDF usa l'aritmetica di jiff. **Confronto prima/dopo** sul file dati
  reale: CSV, SVG, PDF e minuta (89 file) e le date dal 1887 al 2298 identici
  byte per byte; «oggi» verificato con tre fusi orari. Unica differenza: date
  oltre l'anno 9999 non più accettate. Build e clippy 0 warning, 491 test
  verdi.
  L'analisi qui sotto è quella scritta prima di procedere._
  `cargo audit` del 2026-11-17 segnala **chrono 0.4.45 «non più mantenuto»**
  (RUSTSEC-2026-0543, del 2026-09-14, nessuna versione che lo risolva). Per ora
  funziona e non ha vulnerabilità note: il rischio è solo che i bug futuri non
  vengano più corretti. A differenza degli altri avvisi (dipendenze di egui, rfd,
  printpdf), chrono è una nostra **dipendenza diretta**.
  **Perché jiff**: è già nel progetto, richiesto dal date-picker di
  `egui_extras` 0.37, e le conversioni chrono ⇄ jiff vivono già tutte in
  `date_utils::picker` (B8). Alla fine si toglierebbe una dipendenza e quelle
  conversioni.
  **Cosa tocca** (~70 righe con chrono in 14 file): soprattutto
  `date_utils/dates.rs` (23: giorni ⇄ data, lunedì della settimana, «oggi» locale,
  parsing `yy-mm-dd`/`yyyy-mm-dd`, `week_label`) e `pdf_export.rs` (16: date US,
  mesi dell'asse, `short_date`); poi `picker.rs`, `ui/mod.rs`, `matrix.rs`,
  `worker_pies.rs`, `worker_effort.rs`, `ui/worker_effort.rs` (aggiunta di 12
  mesi), `filters.rs`, i due CSV, `ui_style.rs` (mese delle bande),
  `git_autosync.rs` (ora del commit) e i test. Tipi usati: `NaiveDate` (la
  maggior parte), `Datelike`, `Local`, `Duration`, `Days`, `Months`, `Weekday`.
  **Punti delicati**: i giorni (`WeekId`, `days_to_local`/`local_to_days`) sono
  salvati nel `.ron` come numeri, quindi l'origine del conteggio deve restare
  **identica** (un test di andata e ritorno su molte date, prima e dopo, lo
  garantisce); «oggi» deve restare la data **locale** (vedi D1); i formati di
  data delle etichette, dei nomi file e degli export (`%y-%m-%d`, `%m/%d/%Y`,
  `%b %d`) devono uscire uguali — jiff usa `strftime` con quasi le stesse
  direttive, da verificare una per una.
  **Vincolo** (superato): con egui 0.37 jiff era fermo alla 0.2; da A16
  (2026-12-01) il progetto usa jiff 1.0.3, quindi la migrazione si fa
  direttamente sulla 1.0.
  **Modo proposto**: prima `dates.rs` dietro le stesse funzioni (il resto del
  codice non se ne accorge), test verdi; poi i chiamanti un file alla volta;
  infine via chrono da `Cargo.toml`. Da provare a mano: date in griglia,
  intestazioni e footer, settimana corrente, date picker, export PDF/CSV (date e
  nomi file). _Impatto: Medio (dipendenza mantenuta, una in meno) · Rischio:
  Medio (date ovunque, ma coperte da test)._
  **Analisi d'impatto (2026-11-17)**:
  - *Volume*: ~35 punti di codice (non test) e ~25 nei test, in 20 file. Le
    funzioni di `dates.rs` restano con lo stesso nome, quindi la gran parte dei
    chiamanti (37 `days_to_local`, 49 `local_to_days`, 21 lunedì della
    settimana, 19 `today()`) non cambia: cambia solo il tipo che ricevono
    (`jiff::civil::Date` al posto di `NaiveDate`).
  - *Formati*: 31 `.format(...)` diventano `.strftime(...)` con le **stesse
    direttive** (`%Y %y %m %d %H %M %S`, `US_DATE` = `%m/%d/%Y`, tutte
    supportate da jiff con lo stesso zero-padding). I nomi dei mesi negli
    export vengono già da `MONTHS_EN`, non dal formattatore.
  - *Tipi*: in jiff anno/mese/giorno sono `i16`/`i8` (in chrono `i32`/`u32`):
    qualche cast in più (`month_of`, indici di `MONTHS_EN`, `month_bands`).
  - *Giorni dall'epoca*: jiff 0.2 non ha un costruttore «giorno N
    dall'epoca»; si fa con `date(1970, 1, 1)` ± `n.days()` e `since`. È il
    punto più delicato: `WeekId` è salvato nel `.ron`, quindi prima di togliere
    chrono un test deve confrontare le due implementazioni su molte date
    (1970–2100, bisestili comprese).
  - *«Oggi» locale* (D1): `Zoned::now().date()` usa il fuso di sistema; le
    feature di default di jiff (già attive per egui_extras) includono il
    database dei fusi **anche su Windows** (`tzdb-bundle-platform`), quindi
    nessun ritorno all'UTC. Da verificare a mano su Windows dopo la mezzanotte
    del lunedì.
  - *Aritmetica*: `+ Duration::days/weeks` → `+ n.days()/n.weeks()`;
    `checked_add_months(12)` → `checked_add(1.year())` (stesso troncamento a
    fine mese, es. 29/2 → 28/2).
  - *File dati e export*: **nessun cambiamento di formato**. Nessun tipo chrono
    è serializzato (le date nel `.ron` sono numeri); nomi file, etichette e CSV
    devono uscire identici, e i test esistenti li confrontano già come testo.
  - *Cosa sparisce*: la dipendenza `chrono` e le conversioni di
    `date_utils::picker` (il date picker riceve direttamente le date).
  - *Rischio jiff 1.0*: migrando ora sulla 0.2, il passaggio alla 1.0 (quando
    egui lo farà) potrebbe richiedere piccoli ritocchi: probabilmente pochi,
    ma in quel caso si toccherebbero le date due volte.
  - *Stima*: ~150–200 righe cambiate; lavoro di qualche ora, quasi tutto
    meccanico, con i test (386) come rete.

- [x] **A14. Funzioni presenti solo per i test** (proposta del 2026-11-22, da
  approvare). Il compilatore non le segnala perché sono `#[cfg(test)]`, ma il
  programma non le usa mai: esistono solo per il loro stesso test.
  `Milestones::purge_project` (nessuna cancellazione di progetti la chiama),
  `Milestone::is_global`, `Worker::set_name` / `set_bg_color` / `set_font_color`
  (i nomi passano da `Workers::rename`; i colori del worker non si cambiano da
  nessuna parte). Proposta: toglierle insieme ai loro test. Gli helper solo di
  test che stanno nel codice vero (`same_rgb`, `worker_divider_rects` in
  `ui/mod.rs`) andrebbero in `ui/test_util.rs`. _Impatto: Basso · Rischio: nullo._
  _(fatto il 2026-11-22: tolte `purge_project`, `is_global` (il test dei
  file vecchi controlla `owner.is_none()`), `Worker::set_name` /
  `set_bg_color` / `set_font_color` e i 6 test che provavano solo quelle;
  `same_rgb` e `worker_divider_rects` spostate in `ui/test_util.rs`)_

## B. Codice duplicato

- [x] **B1. Export PDF ripetuto** — `build_pdf` e `build_pdf_selected` quasi
  identici (~50 righe ciascuno); la preparazione del documento (font regular/bold,
  `PdfDocument`, salvataggio) è ripetuta **6 volte** in `pdf_export.rs`. Proposta:
  helper `new_doc()` / `save_doc(pages)` e un unico `build_pdf_filtered`.
  _(fatto: `pdf_document(title, &pages)` è l'unico punto che crea il PDF (font,
  pagine, salvataggio; `None` senza pagine) e lo usano tutti gli export: Gantt,
  progetto singolo, andamento, report, matrice. `build_pdf` e `build_pdf_selected`
  passano da `gantt_pdf(app, bar, filtro)`. Report e matrice prima salvavano anche
  con zero pagine: verificato che non può succedere (almeno una pagina per
  progetto / per blocco di worker), quindi il comportamento non cambia)_

- [x] **B2. Data della settimana** — `primo_giorno_settimana_corrente(&days_to_local(w)).format("%y-%m-%d")`
  ripetuto **21 volte** in 8 file. Proposta: helper `week_label(w)`.
  _(fatto: `date_utils::dates::week_label(days)` (lunedì in `yy-mm-dd`, inverso di
  `parse_date_str`) usato nei 15 punti dell'applicazione; restano a parte il titolo
  della minuta (è la data di oggi, non una settimana) e i test, che formattano da
  sé per controllare in modo indipendente. Test
  `week_label_is_the_monday_and_round_trips_with_parse`)_

- [x] **B3. Lettura di `"Worker|ore"`** — `split('|')` ripetuto 7 volte (6 in
  `grid.rs`). Proposta: helper `cell_worker(text)` / `parse_cell(text)`.
  _(fatto: `cell_worker(text)` (nome) nei 5 punti di `grid.rs` e `parse_cell(text)`
  (nome + ore, `None` se non c'è esattamente un `|`) in `commit_editing` e
  nell'azione `CommitCell`; i controlli propri di ciascuno (nome non vuoto, worker
  esistente) restano lì. Test `cell_text_parsing_matches_the_old_split_rules`
  confronta i due helper con la vecchia regola su 9 casi limite)_

- [x] **B4. Ricerca per testo** — `matches(q, hay)` esiste in `filters.rs` ma è
  riscritto a mano in `dialogs.rs` (inserimento multiplo, clona progetto, finestra
  Worker) e in `matrix.rs`. Proposta: renderlo condiviso.
  _(fatto: `search_matches(q, testo)` in `filters.rs`, condivisa; usata da tutti i
  filtri, dall'inserimento multiplo, da «Clona progetto», dalla finestra Worker,
  dalla matrice e dalla ricerca nel manuale)_

- [x] **B5. Finestre di conferma** — rimozione dev, cancella effort, cancella
  milestone hanno lo stesso scheletro. Proposta: unico
  `confirm_window(ctx, titolo, testo, etichetta_ok) -> Option<bool>`.
  _(fatto: `confirm_window(ctx, titolo, etichetta_ok, contenuto) -> Option<bool>`
  in `dialogs.rs` (`Some(true)` conferma, `Some(false)` Annulla o ✕, `None` ancora
  aperta); ci passano rimozione dev, cancella effort, cancella milestone e anche
  `bound_move_window`. Test `confirm_window_reports_ok_cancel_or_still_open` più i
  test esistenti delle quattro finestre)_

- [x] **B6. Ricerca nomi tramite liste complete** — `dev_name` ordina **tutti** i
  dev per trovarne uno; `pdf_export::project_name` fa lo stesso con tutti i progetti.
  Proposta: accesso diretto per id (`Devs::get_name(id)`, `get_info(proj)`).
  _(fatto: nuovo `Devs::get(id)`; `dev_name`, e anche `dev_color` e
  `dev_text_color` che facevano lo stesso con `list_full`, leggono il dev
  direttamente; `pdf_export::project_name` usa `Projects::get_info`)_

- [x] **B7. Due `project_label` con regole diverse** (`ui/mod.rs` e
  `sync_merge.rs`): lo stesso progetto può avere nomi diversi in finestre diverse.
  Proposta: una sola funzione.
  _(fatto: regola unica `Project::label(id)`: tripletta → prima riga non vuota
  della descrizione → «Progetto N». `ui::project_label` e i messaggi di conflitto
  di `sync_merge` la usano. Effetti: negli elenchi un progetto senza tripletta e
  con descrizione su più righe mostra solo la prima; i messaggi di conflitto
  nominano sempre il progetto (prima potevano restare senza nome). Test
  `label_is_tripletta_then_first_description_line_then_number`)_

- [x] **B8. Conversioni per jiff** (richiesto dal date-picker di egui) sparse tra
  `ui/mod.rs` e `matrix.rs`. Proposta: riunirle in `date_utils`.
  _(fatto: nuovo modulo `date_utils::picker` con `today_jiff`, `days_to_jiff`,
  `jiff_to_days`, `date_str_to_jiff`, `jiff_to_date_str`, costruite su due sole
  conversioni chrono ⇄ jiff. La lettura `yy-mm-dd`/`yyyy-mm-dd` non è più
  duplicata: `parse_date_str` e il calendario usano lo stesso `parse_ymd`. Unica
  differenza: un anno fuori dall'intervallo di jiff (±9999) ora dà `None` invece
  di finire troncato. Test
  `conversions_round_trip_and_parse_like_the_rest_of_the_app`)_

- [x] **B9. Test** — sequenza di click (sposta/premi/rilascia) copiata ~11 volte,
  estrazione dei testi disegnati ~19, preparazione dello schermo 29. Proposta:
  modulo di helper per i test (`click_at`, `drawn_texts`, `screen`).
  _(fatto: `src/ui/test_util.rs` (solo test) con `screen(w, h)`,
  `click_events(pos, tasto)`, `drawn_texts(out)` e `text_pos(out, testo)` (spostato
  da `tests.rs`). Usati nei 6 array di click copiati, in `queue_click`/
  `queue_right_click`, in 5 estrazioni di testo e in 29 definizioni di schermo,
  anche nei test di `saturation.rs` e `matrix.rs`. Le estrazioni con filtri propri
  (colore, solo visibili, prefisso) restano nei loro test. Sistemato anche il
  commento di `queue_click`, già troncato a metà frase nel commit)_

- [x] **B10. 9 opzioni di export come stato globale** (thread-local:
  `set_show_pct`, `set_show_year`, scope, allow-list, ghost, ghost_red, corner,
  range…) impostate prima di ogni `build_*` e azzerate a mano. Proposta: struttura
  `ExportOptions` passata come parametro. _Tocca tutte le firme dell'export._
  _(fatto: in `pdf_export.rs` non c'è più nessun `thread_local`. Le 7 scelte
  dell'utente (percentuali, anno, ambito milestone, milestone scelte, ghost, colore
  ghost, periodo) sono in `ExportOptions` (default = quelli delle dialog), passata
  a `build_pdf_selected`, `build_pdf_project_fmt`, `build_svg_project_fmt` e giù
  fino ai disegni; `window()` e `milestone_shown()` sono suoi metodi. La
  smussatura degli angoli non è una scelta della dialog ma del file: letta da
  `app.corner_pct` e passata come valore a `rect_round`/`round_rect_pts`. Lato UI
  `UiState::export_options(...)` costruisce le opzioni e `scoped_exports` ne fa una
  copia per ambito: non c'è più niente da «rimettere a posto» dopo un export (prima
  bastava un percorso che dimenticasse il reset per sporcare l'export successivo).
  I test passano le opzioni esplicitamente invece di impostare e ripristinare
  globali; `scoped_exports_builds_one_item_per_scope` verifica anche che le
  opzioni di base arrivino a ogni ambito. Comportamento invariato: 286 test verdi)_

- [x] **B11. Cinque combo «filtro a spunte» quasi uguali** (proposta del
  2026-11-22, da approvare): `categories_combo` e `statuses_combo` (matrice),
  `devs_combo` e `priorities_combo` (torte), `workers_combo` (Effort per worker)
  ripetono ~45 righe ciascuna: testo «X: tutti / a, b», spunte con
  `ticked_in_all` / `can_untick(_visible)` / `toggle_in_all`, voci nascoste,
  pulsante «Tutti/Tutte», tooltip. Proposta: una sola `tick_combo<T>(ui, salt,
  titolo, larghezza, voci: &[(T, etichetta, nascosta)], set)`; le cinque
  diventano chiamate di poche righe (~220 → ~90). `categories_combo` userebbe
  anche `all_category_items` di `filters.rs` invece di ricostruire la lista.
  _Impatto: Medio · Rischio: Basso (ci sono test per ogni combo)._
  _(fatto il 2026-11-22: `TickCombo { salt, title, all_word, width, height,
  hover }.show(ui, &[TickItem<T>], set)` in `ui/matrix.rs`; le cinque combo
  sono wrapper di ~15–20 righe. La combo ora scarta da sola gli id non più
  elencati e riporta a vuoto un set con tutte le voci (prima solo stati e
  worker). `can_untick` e `can_untick_visible` unite in `can_untick(set,
  visibili, voce)`; `categories_combo` usa `all_category_items`)_
- [x] **B12. Dati di Matrice e Torte ricostruiti in 3 punti ciascuno**
  (proposta del 2026-11-22, da approvare): la chiamata a
  `worker_matrix::build_filtered` (7 argomenti presi da `UiState`, più l'ordine
  per worker) è ripetuta in `matrix_window`, `ExportWorkerMatrix` ed
  `ExportWorkerMatrixCsv`, e quella a `worker_pies::build_filtered` (9
  argomenti) in `pies_window`, `ExportWorkerPies` ed `ExportWorkerPiesCsv`.
  Proposta: `matrix_view_data(app, state, from, to)` e `pies_view_data(…)`,
  come esiste già `worker_effort_data` per Effort per worker. Così finestra ed
  export non possono divergere (se si aggiunge un filtro, oggi va messo in tre
  posti). _Impatto: Basso · Rischio: Basso._
  _(fatto il 2026-11-22: `matrix_view_data` (filtri + ordine) in
  `ui/matrix.rs` e `pies_view_data` in `ui/pies.rs`, usate da finestre,
  PDF/SVG e CSV)_
- [x] **B13. Flag `*_was_open` delle tre finestre di riempimento**
  (`bulk_fill_was_open`, `auto_fill_was_open`, `bulk_clear_was_open` in
  `UiState`, messi a mano a ogni apertura e chiusura). Le tre finestre usano già
  `BulkFill`: il flag starebbe meglio dentro `BulkFill` (`opened: bool`) e si
  azzererebbe da solo con la finestra. _Impatto: Basso · Rischio: Basso._
  _(fatto il 2026-11-22: `BulkFill.opened`, i tre campi di `UiState` e i
  14 punti che li impostavano sono spariti)_

## C. Prestazioni (lavoro ripetuto a ogni frame)

- [x] **C1. La griglia elabora tutto a ogni frame** — ogni progetto × dev ×
  settimana (~104 colonne), anche fuori schermo; per ogni cella interazione,
  stringhe, ricerche nomi. Nessun taglio sulla parte visibile (nessun `clip_rect` in
  `grid.rs`). **Il collo di bottiglia principale.** Proposta: saltare righe e
  colonne fuori vista, mantenendo il calcolo del cumulativo.
  _(fatto: `grid` salta i blocchi dev fuori dall'area visibile (+ margine di una
  colonna, `CULL_MARGIN`) e `draw_dev_cells` le colonne fuori vista, sommando però
  le loro ore al cumulativo. Il blocco/colonna con la cella in modifica si disegna
  sempre, altrimenti l'editor perderebbe il focus e confermerebbe da solo. La
  colonna sinistra non è tagliata: ha campi modificabili e costa poco (una riga per
  dev, non per settimana). **Misura** con il `workers.ron` reale (29 progetti,
  153 dev, 158 colonne, schermo 1600×900, build release): **10,4 → 0,5 ms per
  frame** per la griglia. Test `grid_skips_offscreen_columns_but_keeps_the_cumulative`,
  `grid_keeps_drawing_the_cell_being_edited_when_scrolled_away`; entrambi falliscono
  se si toglie il taglio o l'eccezione per la cella in modifica)_

- [x] **C2. `project_layout` calcolato due volte per frame** (colonna sinistra e
  griglia; tre col salto a progetto). Proposta: calcolarlo una volta in `body`.
  _(fatto: `body_layout` lo calcola una volta in `body` e lo passa a
  `left_column`, `grid` e al salto a progetto; `grid` non riceve più `dev_filter`,
  che gli serviva solo per il layout)_

- [x] **C3. Ricerche ripetute per cella** — `get_id_by_name` scorre tutti i worker,
  due volte per cella; in `draw_left_devs` lo stesso dev viene cercato ~5 volte;
  `dev_name` ordina la lista dei dev a ogni chiamata. Proposta: mappa nome→id per
  frame, una sola lettura di `get_single_dev`.
  _(fatto, senza mappa: la causa era che `gather_slots` costruiva il testo
  «Worker|ore» **dall'id** e `draw_cell_static` ricavava di nuovo l'id **dal
  nome**. Ora `gather_slots` restituisce anche l'id e la cella lo usa: zero
  ricerche per nome. In `draw_left_devs` il dev si legge una volta per blocco
  (erano 9 letture) e `project_has_cells` (voce «Cancella gli effort di tutti i
  dev») si calcola una volta per progetto invece che per ogni dev (costo che
  cresceva col quadrato dei dev). `dev_name` già risolto con B6)_

- [x] **C4. Saturazione** — `saturation_cell` calcolata **3 volte** per ogni
  worker × colonna a ogni frame (riepilogo, Σ, celle). Proposta: una matrice per frame.
  _(fatto: matrice `cells[worker][colonna]` calcolata una volta per frame e letta
  da riepilogo, colonna Σ e celle)_

- [x] **C5. Footer** — `worker_remaining_hours` ricostruisce `weeks_vec` per ogni
  worker a ogni frame; `Workers::list()` copia e ordina tutti i nomi a ogni
  chiamata. Proposta: settimane calcolate una volta per frame.
  _(fatto: `remaining_weeks(app, anno, this_week)` calcola le settimane una volta
  per frame; `worker_remaining_hours` riceve l'elenco e somma solo le ore del
  worker. `Workers::list()` lasciata com'è: nel footer è chiamata una volta per
  frame, altrove solo da finestre aperte, quindi una cache non vale la
  complessità. Test `remaining_hours_follow_the_year_and_the_null_filter`, che
  prima non c'era)_

## D. Incoerenze e possibili bug

- [x] **D1. «Oggi» calcolato in modi diversi** — `UiState.this_week` (footer,
  saturazione) è calcolato **solo all'avvio**, `current_week_id()` (griglia) è sempre
  aggiornato: se l'app resta aperta oltre il lunedì, griglia e footer segnano
  settimane diverse. Inoltre la griglia usa **UTC** e il PDF l'ora **locale**: in
  Italia, il lunedì tra le 00:00 e le 01:00/02:00, la griglia mostra ancora la
  settimana precedente. Proposta: un'unica funzione «settimana di oggi», in ora
  locale, ricalcolata a ogni frame.
  _(fatto: in `date_utils::dates` le funzioni `today()` (data locale),
  `today_days()` e `current_monday_days()` sono l'unica fonte di «oggi»;
  `current_week_id()`, il default delle date, «Nuovo progetto», minuta, matrice e
  tutti gli export PDF passano da lì; nessun `Utc::now` rimasto. `UiState.this_week`
  è ricalcolato in cima a ogni frame. Restano su `Local::now()` solo i timestamp con
  l'ora: commit git, nome file, ora dei toast. Test
  `today_and_current_monday_agree`, `grid_and_footer_share_the_same_current_week`)_

- [x] **D2. `unwrap()` che possono far crashare l'app** se l'id di un progetto o di
  un dev non esiste più (es. dopo un ricaricamento esterno): `Projects::del_row`/
  `add_dev`/`del_dev`/`list_devs`, `Project::del_row`/`reset_effort`/`set_effort`…
  Proposta: no-op sicuri.
  _(fatto: `Projects::del_row`/`add_dev`/`del_dev`/`add_effort`/`add_dev_effort`
  ignorano un progetto inesistente, `list_devs` torna vuoto; `Project::del_row`/
  `reset_effort` ignorano un dev inesistente, `get_week_with_max_worker` torna
  `None`; gli `unwrap()` dopo `add_dev` (sicuri ma fragili) sostituiti da
  `Project::dev_mut` (crea il dev se manca). Nessun `unwrap()` rimasto nel modello
  fuori dai test. Verificati anche quelli dell'interfaccia e del PDF andamento: sono
  protetti da un controllo subito prima. Test
  `calls_on_missing_project_or_dev_do_not_panic`)_

- [x] **D3. `MIGLIORAMENTI.md` #14** diceva «ferie/malattia = capacità 0», il codice
  fa il contrario. _(fatto: testo corretto)_

## E. Struttura (facoltativo)

- [x] **E1.** `ui/mod.rs` ha ~6.300 righe, di cui ~2.480 di test: spostarli in
  `src/ui/tests.rs`. _(fatto: `mod.rs` 6.484 → 3.799 righe, test in `tests.rs`
  (modulo figlio, `use super::*` invariato); verificato prima che nessuna stringa
  su più righe dipendesse dal rientro tolto)_
- [x] **E2.** Refusi nei nomi dei file: `sinlge_effort.rs`,
  `sinlge_effort_week.rs` → `single_…`. _(fatto con `git mv`, così git conserva la
  storia; aggiornati moduli e `use`. Le rinomine sono già in staging)_
- [x] **E3.** Stile clippy (53 warning nel codice, ~85 contando i test): ~32 `if`
  annidabili, 21 assegnazioni dopo `Default::default()` (test), `mut` inutili, 4
  `run_ui` con risultato ignorato nei test, ecc. Nota: il repo **non** è formattato
  con `rustfmt` (152 differenze già all'ultimo commit): un `cargo fmt` globale
  toccherebbe molti file, va deciso a parte.
  _(fatto: `cargo clippy --fix` (51 correzioni: `if` annidati uniti con le *let
  chains*, `is_some_and`, `values()`, `sort_by_key`, `#[derive(Default)]`…) e il
  resto a mano (inizializzazioni dirette al posto di `Default` + assegnazione, `mut`
  e risultati `run_ui`, un alias di tipo, 5 `#[allow(too_many_arguments)]` come da
  convenzione del progetto). `clippy --fix` lascia la formattazione rotta: le sole
  righe toccate sono state formattate con `rustfmt +nightly --file-lines` (il resto
  dei file resta com'era), più 6 blocchi a mano; ripristinate 9 riformattazioni
  fuori ambito nei test. **Attenzione**: per `clear_efforts` clippy suggeriva
  `.any()`, che si fermerebbe al primo dev: scritto come ciclo esplicito con un
  commento. **Il `cargo fmt` globale resta da decidere a parte.** Clippy: 0
  warning, anche sui test)_
- [x] **E4.** Nella radice ~10 copie/backup di `.ron` (già ignorati da git). Dati
  dell'utente: **non si toccano** senza richiesta esplicita.
  _(fatto su richiesta: le 5 copie manuali (`workers (1).ron`, `workers_old.ron`,
  `workers_old2.ron`, `workers copy.ron`, `workers copy 2.ron`) spostate nel
  **Cestino di macOS** (recuperabili con «Rimetti a posto» finché non si svuota).
  Prima verificato il contenuto: tutte tranne `workers copy.ron` avevano progetti
  assenti dal file in uso (`OVT Incr. 2.3` — probabilmente rinominato in
  `OVT - Incr. 2.3` —, `ALTRO`, `OVT - 3400/4600`, `BCN`, `BM6070`, `CL8000`,
  `CLAM 2040?)`, `CO8`, `P&P Terze parti`, `STX`); per questo il Cestino e non la
  cancellazione definitiva. Restano `workers.ron` e i backup automatici
  `.bak1–5`)_

- [x] **E5. Funzioni molto lunghe** (proposta del 2026-11-22, facoltativa):
  `PjmApp::apply` aveva ~1.090 righe (un unico `match` su tutte le `Action`).
  Proposta minima: dividerla per area, con il `match` principale che smista. Solo
  spostamento di codice, nessun cambio di comportamento. _Impatto: Medio
  (leggibilità) · Rischio: Basso._
  _(approvato e fatto il 2026-12-10: nuovo `src/ui/apply.rs` con `apply` che
  smista le 99 azioni a 10 funzioni — `apply_file`, `apply_compare`,
  `apply_project`, `apply_effort`, `apply_registry`, `apply_worker`,
  `apply_milestone`, `apply_rules`, `apply_export`, `apply_view_export` —, la più
  lunga di ~210 righe; rami spostati senza modifiche, `ui/mod.rs` da ~5.830 a
  ~4.740 righe. Lo smistamento è esaustivo (un'azione nuova non smistata non
  compila) e il test `every_action_is_handled_by_its_area` controlla che ogni
  area gestisca proprio le azioni che riceve.)_
  **Non toccate** (fuori dalla proposta minima, funzioni di disegno):
  `compare_view_stage` (~640 righe), `page_shapes` (~580), `draw_matrix_sorted`
  (~515), `toolbar` (~430), `matrix_pages` (~410), `filters_window` (~400). Da
  dividere solo quando ci si deve mettere mano.

## Fatti in precedenza (da `MIGLIORAMENTI.md`)

Voci di qualità del codice nate nella roadmap prima di questo report, spostate qui
con il loro numero originale (M = `MIGLIORAMENTI.md`).

- [x] **M15. Fixare il test rosso** `get_name_by_id_not_found_returns_empty` — rosso da prima ("unknown" vs ""); decidere il comportamento e allineare. _(fatto: `Workers::get_name_by_id` ora ritorna `""` per un id inesistente invece di `"unknown"`, coerente con `WORKER_ID_ZERO` (anch'esso `""`) ed evita che una stringa spuria finisca in UI/filtri; test verde)_
- [x] **M16. Spezzare `ui.rs` in moduli** (toolbar, grid, footer, dialogs) — migliora navigabilità/manutenzione. _(fatto: `ui.rs` (6550 righe) → cartella `src/ui/` con `mod.rs` (nucleo: `UiState`/`PjmApp`/`Action`/`ui()` + tipi + helper condivisi + test) e i sottomoduli `toolbar`, `grid`, `footer`, `dialogs`, `export`, `help`, `saturation`. Solo funzioni spostate (i tipi restano in `mod.rs`); i figli accedono al nucleo via `use super::*`, il padre ai figli via re-export `pub(crate) use`. Stessi test verdi.)_
- [x] **M17. Più test sulla logica** (merge a 3 vie, effort, layout) _(fatto: da 128 a 165 test. **Merge a 3 vie** (`sync_merge.rs`, 5→15): conflitto sui dati generali del progetto e stessa modifica identica su entrambi i lati, intestazione del collega + mio dev che convivono, progetto cancellato dal collega / cancellato da me e modificato da lui, dev aggiunto dal collega, messaggio di conflitto che nomina progetto e dev, globali prese in blocco (fissa la perdita del worker del collega, comportamento noto) e stato ricalcolato dopo il merge. **Effort**: `sinlge_effort_week.rs` da 0 a 5 test (`add` sostituisce e non somma, la nota sopravvive alla correzione delle ore, `remove_zero`); `single_dev.rs` 6→15 (`contiguous_block` con buchi e settimane a zero, `shift_weeks`: troncamento ai bordi, mai sotto zero, **unione** dei worker in collisione; pianificato vs assegnato, `max_num_efforts`, `effort_span`); `project.rs` +3 (presunta oltre il 100% = sforamento, dev pianificato ma mai lavorato, `progress_breakdown` come sorgente unica). **Layout** (`ui/mod.rs`, prima a copertura zero): `columns_vec` a zoom 0/1/2 senza settimane perse o duplicate, confine d'anno che spezza i gruppi e inserisce la colonna canarino, offset colonne coerenti con la larghezza totale, `centered_scroll_x` mai negativo, `dev_inner_h`/`dev_block_height` per modalità, e `project_layout` in una UI headless (altezze che quadrano con `total_content_h`, header compresso col filtro, progetti senza worker che spariscono, compatta più bassa della normale). Le asserzioni chiave sono state verificate con mutation check: rompendo `zoom_group`, la scelta dell'intestazione in conflitto e l'unione in collisione, i rispettivi test falliscono)_
- [x] **M18. Dedup "Select All" nei dialog** — il pattern "checkbox Select All + lista selezionabile", prima copiato in 8 finestre, è stato estratto in helper condivisi. _(fatto: `select_all_checkbox` — primitiva usata da tutte le 8 sedi; `project_checklist` — blocco lista progetti condiviso da `pdf_multi_export_window` e `minuta_window`, con dimensionamento adattivo via `available_height()` + `auto_shrink` invece del margine fisso sullo schermo; test headless `project_checklist_shrinks_and_caps`)_

---

## Registro delle modifiche

- **2026-10-24** — Report iniziale.
- **2026-10-24** — Fatto il punto 1 dell'ordine consigliato (A1, A3, A4, A5, A6, A7,
  D3). Warning build 82 → 61, clippy ~135 → 114, 275 test verdi.
- **2026-10-24** — Spostate qui da `MIGLIORAMENTI.md` le voci di qualità del codice
  già fatte (#15–#18 → M15–M18); aggiunti i rimandi tra i due file.
- **2026-10-24** — Fatto il punto 2 dell'ordine consigliato (D1, D2). Warning build
  61, clippy 114 (invariati), 278 test verdi (+3).
- **2026-10-24** — Fatto il punto 3 dell'ordine consigliato (C1, C2). Griglia
  10,4 → 0,5 ms per frame sul file reale. Warning build 61, clippy 114 (invariati),
  280 test verdi (+2).
- **2026-10-24** — Fatto il punto 4 dell'ordine consigliato (A2), compresi gli usi
  deprecati nei test. Warning build 61 → **0**, clippy 114 → 53, 280 test verdi.
- **2026-10-24** — Punto 5, blocco 5a (B2–B7, duplicati). Build 0 warning, clippy
  53, 284 test verdi (+4).
- **2026-10-24** — Punto 5, blocco 5b (C3–C5, ottimizzazioni). Build 0 warning,
  clippy 53, 285 test verdi (+1). Punto 5 completato.
- **2026-10-24** — Fatto il punto 6 (B1, B9, E1, E2, E3). Build 0 warning,
  **clippy 0 warning** (anche sui test), 285 test verdi.
- **2026-10-24** — Fatto B8 (conversioni jiff in `date_utils::picker`). Build e
  clippy 0 warning, 286 test verdi (+1).
- **2026-10-24** — Chiuso E4: copie manuali dei `.ron` spostate nel Cestino.
- **2026-10-24** — Fatto B10 (opzioni di export come parametro `ExportOptions`,
  niente più stato globale). Build e clippy 0 warning, 286 test verdi. Tutte le
  voci del report sono chiuse.
- **2026-10-24** — Aggiunta e approvata A8 (aggiornamento egui 0.37).
- **2026-10-24** — A8, punti 1–4 sul branch `egui-0.37`: compila con egui 0.37,
  0 warning (build e clippy), 288 test verdi. In attesa della prova a mano.
- **2026-10-24** — A8: ripristinato lo scroll trascinando col mouse in tutte le
  viste (egui 0.37 lo limitava ai touch screen). 289 test verdi.
- **2026-10-24** — Chiusa A8: prova a mano dell'utente superata. egui 0.37,
  build e clippy 0 warning, 290 test verdi. Tutte le voci del report sono chiuse.
- **2026-10-24** — Aggiunta e approvata A9 (aggiornamento printpdf 0.12.8).
- **2026-10-24** — A9 applicata (printpdf 0.12.8), in attesa della prova a mano.
- **2026-10-24** — Chiusa A9: prova a mano dell'utente superata. Tutte le voci del
  report sono chiuse.
- **2026-10-24** — Aggiunta e approvata A10 (aggiornamento dipendenze indirette).
- **2026-10-24** — A10 applicata (`cargo update`), in attesa della prova a mano.
- **2026-10-24** — Chiusa A10: prova a mano dell'utente superata. Tutte le voci del
  report sono chiuse.
- **2026-10-24** — Conseguenza di A8 segnalata dall'utente: su Windows, portatile
  con due GPU, lo scroll col trascinamento scattava con egui 0.37. Escluse cause
  nell'app (allineamento, tempo di frame ~3 ms, ridisegni); risolto con
  `WGPU_POWER_PREF=low`, ora predefinito su Windows (`prefer_low_power_gpu` in
  `main.rs`, la variabile resta prioritaria). 291 test verdi.
- **2026-11-13** — Aggiunte e approvate A11 (rfd 0.18.0, con `cargo update` e
  minimi di `Cargo.toml` allineati) e A12 (warning del nuovo clippy nella
  matrice). Applicate: build e clippy 0 warning, 347 test verdi. A11 in attesa
  della prova a mano delle finestre Apri/Salva.
- **2026-11-17** — `cargo update` (pollster 1.0.2, uuid 1.29.3); `cargo audit`
  segnala chrono «non più mantenuto»: aggiunta A13 (migrazione a jiff), aperta e
  non ancora approvata. Build e clippy 0 warning, 385 test verdi.
- **2026-11-17** — A13: aggiunta l'analisi d'impatto (volume, formati, tipi,
  giorni dall'epoca, «oggi» locale, nessun cambio di formato dei file). Ancora
  da approvare.
- **2026-11-18** — `cargo update`: printpdf 0.12.9 → 0.12.11 (con lopdf 0.44 →
  0.47 e azul-* 0.0.18), bytes, smallvec, ucd-trie; minimo di `printpdf` in
  `Cargo.toml` allineato a 0.12.11. `cargo audit`: nessuna vulnerabilità, gli
  stessi 6 avvisi «non più mantenuto» (chrono compreso, vedi A13). jiff resta
  0.2.46 (disponibile la 1.0.1, bloccata da egui_extras 0.37). Build e clippy 0
  warning, 392 test verdi. Da provare a mano: gli export PDF.
- **2026-11-19** — `cargo update`: printpdf 0.12.11 → 0.12.13 (con azul-*
  0.0.20), pin-project 1.2.0, pin-project-lite, pollster; minimo di `printpdf`
  in `Cargo.toml` allineato a 0.12.13. `cargo audit`: nessuna vulnerabilità,
  gli stessi 6 avvisi «non più mantenuto» (chrono compreso, vedi A13). jiff
  resta 0.2.46 (1.0.1 bloccata da egui_extras 0.37). Build e clippy 0 warning,
  424 test verdi. Da provare a mano: gli export PDF.
- **2026-11-20** — `cargo update`: allsorts-azul 0.17.2 → 0.17.3 (usata da
  printpdf), cc 1.11.3, zcheapstr 1.4.0; nessuna dipendenza diretta cambiata,
  quindi `Cargo.toml` invariato. `cargo audit` (531 pacchetti): nessuna
  vulnerabilità, gli stessi 6 avvisi «non più mantenuto» (chrono compreso, vedi
  A13). jiff resta 0.2.46 (1.0.1 bloccata da egui_extras 0.37). Build e clippy
  0 warning, 453 test verdi. Da provare a mano: un export PDF (allsorts).
- **2026-11-21** — `cargo update`: **printpdf 0.12.13 → 0.12.14** (diretta:
  minimo in `Cargo.toml` portato a 0.12.14), form_urlencoded 1.2.3, url 2.5.9,
  walkdir 2.5.1, toml_edit/toml_parser, zerocopy 0.8.64. `cargo audit` (531
  pacchetti): nessuna vulnerabilità, gli stessi 6 avvisi «non più mantenuto»
  (chrono, vedi A13). Restano indietro jiff 0.2.46 (1.0.2 bloccata da
  egui_extras 0.37) e rust-fontconfig 5.0.2 (5.1.0 esclusa da azul-core
  0.0.20, `<5.1`). Build e clippy 0 warning, 457 test verdi. Da provare a
  mano: un export PDF (printpdf).
- **2026-11-22** — Nuova revisione (richiesta: semplificare, cercare codice
  morto): proposte **A14** (funzioni solo per i test), **B11** (cinque combo a
  spunte uguali), **B12** (dati di Matrice/Torte costruiti in 3 punti),
  **B13** (flag `*_was_open`), **E5** (funzioni molto lunghe). Nessuna
  dipendenza inutilizzata, 0 warning di codice morto dal compilatore. Niente
  applicato: in attesa di approvazione.
- **2026-11-22** — Fatte **A14, B11, B12, B13** (approvate): circa 270 righe
  in meno in `src/`, comportamento invariato (le combo a spunte ora scartano
  sempre gli id spariti). Tolti 6 test che provavano solo le funzioni
  eliminate: 458 test verdi, build e clippy 0 warning. E5 resta proposta.
- **2026-11-22** — `cargo update`: allsorts-azul 0.17.3 → 0.17.4 (usata da
  printpdf), hashbrown 0.17.1 → 0.17.2; nessuna dipendenza diretta cambiata,
  quindi `Cargo.toml` invariato. `cargo audit` (531 pacchetti): nessuna
  vulnerabilità, gli stessi 6 avvisi «non più mantenuto» (chrono compreso, vedi
  A13). Restano indietro jiff 0.2.46 (1.0.2 bloccata da egui_extras 0.37) e
  rust-fontconfig 5.0.2 (5.1.0 esclusa da azul-core). Build e clippy 0
  warning, 459 test verdi. Da provare a mano: un export PDF (allsorts).
- **2026-11-23** — `cargo update`: solo dipendenze indirette (ahash 0.8.13,
  pathfinder_simd 0.5.7; tolti getrandom 0.3.4, r-efi, wasip2, wit-bindgen).
  `Cargo.toml` invariato. Nessuna vulnerabilità, gli stessi 6 avvisi. Restano
  indietro jiff 0.2.46 (1.0.2, A13) e rust-fontconfig 5.0.2 (5.1.0, printpdf).
- **2026-11-24** — `cargo update`: crc32fast 1.5.6, litrs 1.1.0, rangemap
  1.9.0, zerocopy 0.8.65, zlib-rs 0.6.9 (tutte indirette). Nessuna
  vulnerabilità, gli stessi 6 avvisi.
- **2026-11-25** — `cargo update`: ahash 0.8.14, sha2 0.11.2, toml_edit
  0.25.21, toml_parser 1.1.7 (tutte indirette). Nessuna vulnerabilità, gli
  stessi 6 avvisi; rust-fontconfig 5.2.0 disponibile, ancora bloccata.
- **2026-11-26** — `cargo update`: allocator-api2 0.2.22, zerocopy 0.8.66
  (indirette); `Cargo.toml` invariato. Uscito **printpdf 0.13.0**, fuori range:
  provato su una copia (compila senza modifiche, 467 test verdi, sblocca
  rust-fontconfig 5.2.0) e aggiunta **A15**, da approvare. Nessuna
  vulnerabilità, gli stessi 6 avvisi. jiff resta 0.2.46 (1.0.3, A13). Build e
  clippy 0 warning, 467 test verdi.
- **2026-12-01** — `cargo update`: ahash 0.8.15, arrayvec 0.7.9, cc 1.12.0,
  find-msvc-tools 0.1.16, sha2 0.11.3, webbrowser 1.2.8,
  yeslogic-fontconfig-sys 6.0.2, zune-core 0.5.4 (tutte indirette);
  `Cargo.toml` invariato. Uscita **egui 0.38** (con eframe/egui_extras 0.38,
  egui_commonmark 0.27), fuori range: richiede jiff 1.0; provata su una copia
  (nessuna modifica al codice, 479 test verdi) e aggiunta **A16**, da
  approvare. Restano indietro anche printpdf 0.12.14 (0.13.0, A15) e
  rust-fontconfig 5.0.2 (5.2.0, sbloccata da A15). Nessuna vulnerabilità, gli
  stessi 6 avvisi. Build e clippy 0 warning, 479 test verdi.
- **2026-12-01** — **A16** applicata: egui/eframe/egui_extras 0.38.0,
  egui_commonmark 0.27.0, jiff 1.0.3 (28 pacchetti cambiati in `Cargo.lock`),
  nessuna modifica al codice. Build e clippy 0 warning, 479 test verdi. Restano
  fuori range solo printpdf 0.12.14 (0.13.0, A15) e rust-fontconfig 5.0.2.
- **2026-12-01** — **A15** applicata: printpdf 0.13.0 (con azul-core/css/layout
  0.0.21 e rust-fontconfig 5.2.0), nessuna modifica al codice. Build e clippy 0
  warning, 479 test verdi, audit invariato. PDF confrontati con quelli della
  0.12.14: contenuto identico (vedi A15). Nessuna dipendenza resta fuori range.
- **2026-12-02** — `cargo update`: jiff 1.1.0 (minimo in `Cargo.toml`
  allineato da 1.0.3), pin-project-lite 0.2.19. Nessuna dipendenza fuori range.
  Nessuna vulnerabilità, gli stessi 6 avvisi. Build e clippy 0 warning, 479
  test verdi.
- **2026-12-03** — `cargo update`: android_system_properties 0.1.7,
  futures-lite 2.7.0, os_pipe 1.2.4, parlance 0.1.2, rust-fontconfig 5.3.0,
  xcursor 0.3.12, aggiunte windows-link/windows-sys 0.101.0 (tutte indirette);
  `Cargo.toml` invariato, nessuna dipendenza fuori range. Nessuna
  vulnerabilità, gli stessi 6 avvisi. Build e clippy 0 warning, 483 test verdi.
- **2026-12-10** — `cargo update`: 39 pacchetti, fra cui serde 1.0.230,
  serde_json 1.0.157, jiff 1.1.1, printpdf 0.13.1 (minimi in `Cargo.toml`
  allineati per questi quattro), azul-core/css/layout 0.0.22. Risolte **3
  vulnerabilità** di serde_json (RUSTSEC-2026-0649, 0650, 0659) e tolte le
  versioni ritirate di serde e printpdf. Restano gli stessi 6 avvisi «non più
  mantenuto». Nessuna dipendenza diretta fuori range. Build e clippy 0 warning,
  490 test verdi. README allineato (versioni, numero di test).
- **2026-12-10** — **A13** applicata: via chrono, date solo con jiff 1.1.1; tolto
  `date_utils::picker`. Export sul file reale identici prima e dopo (vedi A13).
  Build e clippy 0 warning, 491 test verdi; avvisi di `cargo audit` da 6 a 5.
  In attesa della prova a mano.
- **2026-12-10** — Chiusa **A13**: prova a mano dell'utente superata.
- **2026-12-10** — **E5** applicata: `PjmApp::apply` divisa per area in
  `src/ui/apply.rs`. Build e clippy 0 warning, 492 test verdi (+1). Tutte le voci
  del report sono chiuse.
- **2026-12-28** — `cargo update`: 72 voci del lock, fra cui egui/eframe/egui_extras
  0.38.1 e printpdf 0.13.4 (minimi in `Cargo.toml` allineati per questi quattro),
  azul-core/css/layout 0.0.24, rust-fontconfig 5.4.0. Fuori range: printpdf 0.14.0
  (aggiunta **A17**, da approvare). `cargo audit`: **1 vulnerabilità** media nuova,
  zbus 5.19.1 (RUSTSEC-2026-0724, corretta dalla 6.9.0): solo su Linux, indiretta
  via accesskit/egui, si risolve quando egui la aggiorna; 5 avvisi «non più
  mantenuto».
- **2026-12-28** — Aggiunta la pipeline GitHub (`.github/workflows/ci.yml`,
  `tools/version.sh`, `crate::VERSION`). Per farla passare: un avviso nuovo di clippy
  1.101 in `matrix.rs` (`then` → `then_some`) e 3 test che fallivano solo
  nell'ultima settimana dell'anno (clic a posizione fissa, finito sulla colonna di
  confine d'anno; ora `second_week_x`). Clippy 0 warning per i tre sistemi, 492
  test verdi su macOS.
- **2026-12-28** — **A17** applicata: printpdf 0.14.0, nessuna modifica al codice. PDF
  di tutti i tipi con lo stesso contenuto di 0.13.1 e 0.13.4 (vedi A17). Clippy 0
  warning, 492 test verdi. In attesa della prova a mano.
- **2026-12-28** — Prima esecuzione della pipeline: su Windows falliva la fase dei
  test. Corretto `toasts_layer_draws_and_expires`, che sottraeva un'ora a
  `Instant::now()` (su Windows va in panico se la macchina è accesa da meno). I test
  falliti ora compaiono nelle annotazioni della pipeline.
- **2026-12-28** — Seconda esecuzione della pipeline: su Windows restavano 2 test rossi
  in `app.rs` (`old_week_color_field_is_ignored`,
  `priorities_default_round_trip_usage_and_validate`): cercavano `\n`, ma lì `ron` va
  a capo con `\r\n`. Corretti i test; il formato del file non cambia.
- **2026-12-28** — Chiusa **A17**: prova a mano dell'utente superata. Pipeline verde sui
  tre sistemi, prima release pubblicata (0.38.6).
- **2026-12-28** — Miglioramento #64 (lampeggio rosso dei worker archiviati con ore
  dalla settimana corrente in poi): il lampeggio del ghost è ora in `alarm_blink`,
  condiviso da nome del dev e celle. Nella finestra «Worker (visibilità e ghost)»
  i worker archiviati hanno «(nascosto)» accanto al nome. 498 test verdi, clippy pulito.
- **2026-12-28** — Pipeline solo per Windows, su richiesta dell'utente: tolti macOS (GitHub
  spesso non aveva Mac liberi e la release saltava) e Linux. Su questi sistemi il
  programma si compila a mano; clippy e test su macOS restano quelli locali.
