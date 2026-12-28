# Miglioramenti / Roadmap

Elenco numerato dei possibili miglioramenti. Ogni voce ha un numero stabile per
riferirsi ad essa velocemente ("facciamo la #7").

**Come usarlo**: quando una voce è gestita, spunta la casella mettendo una `x`
(`- [x] ...`) e spostala nella sezione **Fatti**. Aggiungere note tra parentesi se
serve (es. data, PR, decisioni).

Qui stanno le **funzionalità e la UX** (cosa vede l'utente). La qualità interna del
codice (duplicati, codice morto, prestazioni, bug latenti) è in
[`REVISIONE_CODICE.md`](REVISIONE_CODICE.md).

Legenda difficoltà: **Bassa** / **Media** / **Alta**.
Il "tempo" è una scala di complessità/impegno (lavoro sviluppatore + verifica),
non il tempo di digitazione.

---

# Da fare

## A. Robustezza & dati condivisi

- [ ] **1. Lock consigliato sul file** (crate `fs2`/flock o file `.lock`) — chiude il *lost update* rimasto dopo la scrittura atomica, serializzando i salvataggi tra colleghi. _Tempo: ~2-3 h · Difficoltà: Media (poco affidabile su share di rete/OneDrive)._

## B. Produttività nell'editing (UX)

- [ ] **9. Persistenza preferenze UI** (tema, compatta, zoom, footer, B/N) — ora `UiState` si resetta a ogni avvio; salvarle in un file di config. _Tempo: ~2-3 h · Difficoltà: Bassa._
- [ ] **49. Limite settimana per tutti più chiaro** — il popup sulla data applica il **minimo** fra le ore scritte e il limite che ogni worker ha già, quindi non alza mai un limite (es. ghost rimasto a 0 al 4/1/2027 dopo aver messo tutti a 16). Scriverlo nel popup, o aggiungere l'opzione «imposta esattamente queste ore». _Tempo: ~1 h · Difficoltà: Bassa._
- [ ] **56. Avviso sui colori milestone poco visibili** — il selettore colore della gestione milestone accetta ancora colori invisibili su uno dei due temi (quasi neri o quasi bianchi): accanto al colore un avviso «poco visibile col tema scuro/chiaro», riusando la regola di contrasto dei colori automatici (`readable_on_both_themes`). _Tempo: ~1 h · Difficoltà: Bassa._

## C. Gestione anagrafiche (oggi si può solo aggiungere)

- [ ] **11. UI colore del dev** (sfondo/testo) — i colori sono nel `.ron` ma non modificabili da UI; replicare il color-picker delle milestone. _Tempo: ~2-3 h · Difficoltà: Bassa-Media._

## D. Reportistica & export

- [ ] **37. Torte: riepilogo del gruppo** — le due torte (dev/categorie e categorie) con le tabelle per **tutti** i worker scelti insieme, come primo blocco della finestra e prima pagina del PDF. Con il filtro Dev (#53) diventa anche «tutti i Frontend insieme». _Tempo: ~2-3 h · Difficoltà: Bassa-Media._
- [ ] **38. Torte: ore per stato dei progetti** — quante ore su progetti attivi / on-hold / chiusi, tre numeri sotto la tabella delle categorie (finestra e PDF). _Tempo: ~1-2 h · Difficoltà: Bassa._
- [ ] **39. Andamento nel tempo per worker** — barre mensili delle ore colorate per dev, con la linea della capacità: mostra *quando* il worker è sopra/sotto carico (la torta dà solo il totale del periodo). Vista a sé, con export PDF. _Tempo: ~1 day · Difficoltà: Media._
- [ ] **40. Matrice: righe «Ore per dev» senza colori** — le etichette dei dev in fondo alla matrice sono ancora colorate col colore del dev; valutare se toglierle come i nomi dei worker (#35). _Tempo: ~30 min · Difficoltà: Bassa._
- [ ] **41. PDF matrice / torte: niente testo rimpicciolito** — matrice: alcune celle hanno il testo più piccolo per farci stare dev, ore e %; alternativa meno worker per pagina (colonne più larghe, più pagine). ~~Torte: oltre ~13 righe la tabella rimpicciolisce il testo invece di continuare su una seconda pagina.~~ _(torte fatte 2026-11-13: niente più testo ridotto, la tabella continua sulle pagine dopo; resta la matrice)_ _Tempo: ~2-3 h · Difficoltà: Media._
- [ ] **42. PDF: larghezza vera del testo ovunque** — solo la matrice misura i testi con le metriche del font (`font_text_w_mm`); Gantt, report e torte usano ancora la stima per carattere (`text_w_mm`), che può far sconfinare o troncare male i testi nelle colonne strette. Passare tutti alla misura vera, controllando che le impaginazioni non cambino. _Tempo: ~half day · Difficoltà: Media._
- [ ] **43. Effort per worker: tooltip sul totale** — passando sulla cella del totale, «Totale 13h · max 10h (130%) · ferie» (con il limite della settimana se c'è): spiega da solo il rosso / arancione / giallo. _Tempo: ~30-60 min · Difficoltà: Bassa._
- [ ] **44. Effort per worker: riga «Max»** — sotto il Totale, il limite effettivo di ogni settimana scritto in chiaro, a video e nel PDF (dove il tooltip non c'è). _Tempo: ~1 h · Difficoltà: Bassa._
- [ ] **45. Effort per worker: etichette e date sempre visibili** — scorrendo a destra (53 settimane) la colonna progetto × dev resta ferma, scorrendo in giù resta ferma l'intestazione delle date, come nella matrice. _Tempo: ~2-3 h · Difficoltà: Media._
- [ ] **46. Effort per worker: riepilogo e filtro segnalazioni** — accanto al nome «3 sett. oltre il max · 5 sotto l'80% · occupazione 92%», e una spunta «Solo worker con segnalazioni» per vedere subito chi controllare. _Tempo: ~2 h · Difficoltà: Bassa-Media._
- [ ] **47. Effort per worker: soglia dell'arancione nel file** — l'80% diventa un'impostazione del `.ron` senza UI (es. `under_pct`, default 80), come `month_tint_pct`, segnalata da «Problema nel file» se fuori da 0–100. _Tempo: ~1 h · Difficoltà: Bassa._
- [ ] **48. Effort per worker: clic su una cella → griglia** — salta al progetto e alla settimana nella griglia, per correggere subito l'effort. _Tempo: ~2 h · Difficoltà: Media._
- [ ] **54. Torte: fetta «Altri» per i progetti piccoli** — con molti progetti l'anello esterno della prima torta si riempie di fette sottilissime: sotto una soglia (es. 2% del worker) i progetti di una fetta dev·categoria si raggruppano in un'unica fetta «Altri», con l'elenco nel tooltip; le tabelle restano complete. Stessa resa nel PDF/SVG. _Tempo: ~1-2 h · Difficoltà: Bassa-Media._
- [ ] **55. Torte: clic su una fetta di progetto → griglia** — salta al progetto nella griglia (come la ricerca per tripletta), per correggere subito gli effort. _Tempo: ~1 h · Difficoltà: Bassa._

## H. Capacity planning (domanda vs capacità per ruolo)

- [ ] **60. Vista «Domanda e capacità per dev»** — risponde a «abbiamo abbastanza
  persone, per ruolo, per il lavoro che arriva?», che oggi il programma non dice:
  sa chi fa cosa e chi è saturo, ma non quanti Frontend servono a marzo rispetto a
  quanti ce ne sono. _(proposta del 2026-11-26, da approvare; i dettagli si
  concordano prima di partire)_ Si fa a fasi, ognuna utile da sola:
  1. ✅ _(fatta il 2026-11-26: Vista ▸ **Domanda per dev…**; diventerà «Domanda
     e capacità» con la fase 2. In più della proposta: la colonna «In ritardo»
     per i progetti con la fine già passata, lo Stato che a ogni apertura
     riparte da Attivi + On-Hold, la colonna «Totale» e una barretta blu /
     arancione in ogni cella.)_ **Domanda per dev e per mese** (nessun cambio
     al file). Nuova finestra (Vista ▸
     Domanda e capacità…, finestra vera del sistema come Saturazione): righe = dev,
     colonne = mesi di un periodo scelto (default 12 mesi da oggi, combo anni come
     Matrice e Torte), filtri Categorie / Stato / Priorità come Matrice e Torte.
     Ogni cella divide la domanda in due: **assegnata** (ore già in griglia per
     quel dev in quel mese, di tutti i progetti) e **da assegnare** (il residuo
     del dev, pianificato − ore in griglia, se positivo, spalmato in modo uguale
     sulle settimane che restano fra oggi, o l'inizio del progetto se è dopo, e
     la fine del progetto). I residui dei progetti senza data di fine vanno in una
     colonna «Senza data». Tooltip con i progetti che compongono la cella.
     _Tempo: ~1 day · Difficoltà: Media._
  2. ✅ _(fatta il 2026-11-26: la vista si chiama ora **Domanda e capacità…**;
     capacità e scarto in ogni cella con il segno sulla barretta e il fondo
     rossastro dove manca, «capacità non dichiarata» per i dev senza quote,
     pulsante «Quote dei worker…»; il PDF mostra le stesse cose)_ **Capacità per
     dev** (nuovo dato nel file). Ogni worker dichiara **quali dev
     sa fare**, con una quota (es. Alice: Frontend 70%, Test 30%): nuova colonna
     «Dev» nella scheda Worker di Aggiungi ▸ Worker, dev e categorie…, salvata
     come campo opzionale del worker (i file vecchi si aprono uguali). Capacità
     del dev nel mese = Σ delle ore massime effettive dei suoi worker (limiti di
     settimana, ferie con il massimo a 0, ghost esclusi: la regola di
     Saturazione) × la loro quota. In finestra, per ogni dev: capacità, domanda,
     **scarto** (verde se avanza, rosso se manca, con le ore) e una riga
     «Totale». Proposta di quote dalle assegnazioni degli ultimi 6 mesi, da
     confermare a mano. _Tempo: ~1 day · Difficoltà: Media._
  3. ✅ _(fatta il 2026-11-26: PDF insieme al filtro Dev e alla legenda; CSV in
     due file, la domanda con una riga per dev × mese × progetto e la capacità
     con una riga per dev × mese)_ **Export** PDF (inglese, A4 orizzontale, come gli altri) e CSV (riga = dev ×
     mese: Assigned, Unassigned, Capacity, Gap). _Tempo: ~half day · Difficoltà:
     Bassa-Media._
  4. **Scenari** (facoltativa): progetti **ipotetici** con una probabilità (la
     loro domanda pesata a parte, in tratteggio) e **worker previsti** da una
     data (es. «un Backend da maggio»), che contano solo in questa vista. _Tempo:
     ~1-2 days · Difficoltà: Media-Alta._

  **Cosa cambia per l'utente**: una finestra in più, una colonna in più nel
  registro dei worker; la griglia, il footer, le altre viste e gli export
  esistenti restano come sono. **Nel file**: dalla fase 2 un campo nuovo per
  worker (dalla 4 anche per progetti e worker previsti). **Attenzione con i
  colleghi**: una versione vecchia del programma apre il file ma, al primo
  salvataggio, **perde** quel campo; conviene aggiornare tutti insieme.
  **Limiti**: la domanda «da assegnare» è una stima (spalmata in parti uguali,
  non secondo il vero andamento del lavoro); un dev senza pianificato non ha
  domanda da assegnare. _Tempo totale: ~2,5 days per le fasi 1-3, ~4 days con
  gli scenari._

---

# Fatti

## G. Automazioni (regole senza scrivere codice)

- [x] **58. Regole di automazione** — regole scritte dall'utente che il programma
  applica da solo, es. «milestone *Collaudo* = 2 settimane dopo la fine del dev
  *Backend*» o «milestone *Rilascio* = 8 settimane dopo la milestone *Collaudo*».
  _(fatto 2026-11-18, tutte e cinque le fasi)_

  **Scelte fatte (2026-11-18)**: le regole stanno **nel `.ron`** (quindi
  condivise via git) e si creano da una **finestra del programma** con elenchi a
  tendina, senza sintassi; sono **sempre allineate** (il risultato segue la sua
  ancora: se il dev finisce più tardi, la milestone si sposta da sola); valgono
  **per tutti i progetti, per una categoria / priorità, o per un solo progetto**
  (vince la più specifica); oltre alle milestone serviranno date del progetto,
  dev ed effort, avvisi.

  **Forma di una regola**: *bersaglio* = *ancora* ± N settimane, in un *ambito*.
  - *Ancore*: inizio / fine di un dev (prima / ultima settimana con effort),
    inizio / fine del progetto, un'altra milestone.
  - *Bersagli*: una milestone (fase 1), inizio / fine del progetto (fase 2).
  - *Ambito*: tutti i progetti, una categoria, una priorità, un progetto.
  - Interruttore «attiva» per regola; nome/descrizione libera.

  **Semantica (confermata il 2026-11-18)**:
  - Il bersaglio **esiste se e solo se esiste l'ancora**: niente effort sul dev →
    la milestone non c'è; tolta la milestone *Collaudo* → sparisce anche
    *Rilascio*.
  - Una milestone governata da una regola **non si sposta a mano** in quel
    progetto: nel menù della griglia è disabilitata, con il nome della regola
    nel tooltip (altrimenti la regola la rimetterebbe subito a posto).
  - Le regole si ricalcolano **dopo ogni modifica** (stesso passo dell'Annulla:
    un Ctrl+Z annulla anche il loro effetto) e all'apertura del file; le catene
    (A → B → C) si risolvono in ordine, un **ciclo** è segnalato e la regola
    resta ferma.
  - Una regola che usa una milestone o un dev eliminati è segnalata (e
    l'eliminazione chiede conferma).

  **Fasi**:
  1. ~~Milestone rispetto a dev / progetto / altra milestone: modello, motore,
     finestra «Regole…», blocco nel menù della griglia, test e manuale.~~
     _(fatta 2026-11-18: `src/rules.rs` + `src/ui/rules.rs`, Aggiungi ▸ Regole
     di automazione…; semantica confermata dall'utente)_
  2. ~~Date del progetto come bersaglio (es. «fine progetto = ultima milestone +
     1 settimana»).~~ _(fatta 2026-11-18: bersagli «Inizio / Fine progetto
     (data)», nuove ancore primo / ultimo effort e prima / ultima milestone;
     senza ancora la data resta com'è; date governate non modificabili a mano)_
  3. ~~Dev ed effort (es. «se c'è il dev *Backend*, aggiungi il dev *Test*»; «il dev
     *Test* parte 2 settimane dopo la fine del *Backend*»): spostare effort è
     delicato, va pensata a parte.~~ _(fatta 2026-11-18, scelte dell'utente:
     «Aggiungi dev B se c'è il dev A» — A nel progetto anche senza ore, B
     aggiunto sempre e mai tolto; «Ore del dev B» spostate in blocco **solo su
     comando** con anteprima, senza perdere ore; niente regole sul pianificato
     per ora)_
  4. ~~Avvisi: regole che non cambiano nulla ma segnalano (toast, colore), es.
     «*Rilascio* prima della fine del dev *Backend*».~~ _(fatta 2026-11-18:
     «Avviso: punto non prima di / non dopo ancora ± N», controllato solo se
     punto e ancora esistono; «⚠» accanto alla tripletta, notifica per gli
     avvisi nuovi, finestra «Avvisi delle regole» con salto al progetto)_
  5. ~~Regole in testo e log~~ _(fatta 2026-11-18: «Esporta in testo… /
     Importa da testo…» nella finestra delle regole, un blocco `[regola]` per
     regola con riferimenti per nome, l'importazione aggiunge e salta le
     identiche, le righe non valide nel resoconto; «Log…» salva la diagnosi di
     ogni regola progetto per progetto — `src/rules_text.rs`,
     `rules::diagnose`)_

- [x] **59. Regole: solo progetti attivi e anteprima all'attivazione**
  _(fatto 2026-11-19)_ — (1) di norma una regola vale solo per i progetti
  **attivi** (prima toccava anche on-hold e closed, riscrivendo milestone e
  date di progetti già consegnati); accanto all'ambito la tendina «Solo attivi
  / Attivi + on-hold / Attivi + closed / Tutti gli stati», nel testo `stati =
  …`; un progetto che esce dagli stati ammessi tiene milestone e date, non più
  governate. (2) attivare una regola — o cambiare ambito, stati, cosa, ancora
  di una regola attiva — che cambierebbe dei progetti apre prima «Attivare la
  regola?» con l'elenco delle modifiche per progetto; «Applica» / «Annulla».
  Lo stesso per **Importa da testo…**: se le regole importate cambierebbero
  dei progetti, prima «Importare le regole?»; «Annulla» non importa nulla.
  (3) spegnere / eliminare una regola (o restringerne l'ambito, cambiarne la
  milestone…) che lascerebbe delle milestone senza regola apre «Spegnere /
  Eliminare la regola?» con il loro elenco e la spunta «Toglile dai
  progetti» (spenta = restano, come prima); date e dev aggiunti restano
  sempre. (4) in griglia un «⚙» nella fascia alta della colonna segna le
  milestone e le date di inizio / fine governate da una regola (tooltip con
  la regola), e «⚙» davanti a «Inizio:/Fine:» governate nella colonna di
  sinistra. (5) «⚙» accanto alla tripletta (e la voce «Regole di questo
  progetto…» nel menù della fascia milestone) apre «Regole — ABC»: le regole
  che agiscono lì e cosa fanno, e quelle che non agiscono con il motivo.
  (6) finestra delle regole: filtri (ricerca su nome e regola, tipo,
  attive / spente, «N di M regole») e colonna «Stato» con i progetti in cui
  la regola non agisce («senza ancora», «ad altre regole», «esclusi per
  stato»).
  (7) avvisi con **più punti e più ancore** (ogni coppia controllata) e la
  spunta **«Blocca»**: una modifica qualunque che crea o peggiora una
  violazione viene annullata per intero, con notifica; le violazioni già
  presenti restano avvisi; le modifiche alle regole non si bloccano.
  (8) finestra delle regole ridisegnata come **elenco + dettaglio** (prima una
  riga per regola che non stava in larghezza): a sinistra le regole (attiva,
  nome, regola in una riga, stato), a destra i campi della selezionata, uno
  per riga; l'aiuto in una sezione richiudibile. (9) nei testi delle regole
  (tendine, riassunti, «Regole — ABC», avvisi) i nomi dei dev e delle
  milestone nel loro colore, su due sfondi diversi che seguono il tema
  (scuri nel tema scuro, chiari nel chiaro); la regola in una riga un po'
  più grande.

## A. Robustezza & dati condivisi

- [x] **2. Backup a rotazione** — tiene le ultime N versioni del `.ron` come rete di sicurezza. _(fatto: `App::rotate_backups`, `<file>.bak1..bak5` a ogni salvataggio; test `backup_rotation_keeps_previous_version`)_
- [x] **3. Autosave periodico** — salvataggio ogni N minuti sfruttando la scrittura atomica. _(fatto: `PjmApp::maybe_autosave`, ogni 120s se ci sono modifiche e nessun conflitto in attesa)_
- [x] **4. Validazione dello schema al load** — messaggio chiaro se il RON è incoerente, invece del fallimento silenzioso. _(fatto: `App::validate` + finestra "Problema nel file" su avvio/apertura falliti o riferimenti pendenti)_

## B. Produttività nell'editing (UX)

- [x] **7. Toast/area di stato in-app per errori** _(fatto: `src/ui/toasts.rs` — `toasts_layer` disegna in basso a destra le notifiche di `UiState.toasts`; `ToastLevel {Info, Success, Warning, Error}` decide icona/colore/durata, **solo gli errori sono permanenti** (✖ per chiudere; era ✕, che nessun font di egui contiene), un testo ripetuto rinfresca invece di impilare, cap a `MAX_TOASTS`. Ha assorbito `external_notice` (rimosso dalla toolbar) e **tutti** gli `eprintln!`: `App::save` → `Result<(), String>`, `save_to_disk` → `bool` (solo il salvataggio riuscito azzera `changed`; in uscita l'errore annulla la chiusura), `save_export_dialog` notifica il file scritto, gli errori del thread git passano da `git_autosync::report`/`take_error` → `poll_background_errors`. Restano modali gli errori di caricamento (`load_error_window`). Test: `toast_icons_are_renderable`, `repeated_toasts_refresh_instead_of_stacking`, `toast_list_is_capped_keeping_the_newest`, `only_errors_are_sticky`, `toasts_layer_draws_and_expires`, `failed_save_reports_an_error_toast`)_
- [x] **8. Ricerca/salto rapido a un progetto** — utile con molti progetti. _(fatto: unificato nella finestra "Progetti" — `⌘/Ctrl+P` o Filtri ▸ Progetti… — con ricerca, spunta visibilità e tripletta cliccabile che scrolla alla riga via `pending_scroll_y`)_
- [x] **19. Cancella gli effort di un dev o di tutto il progetto** — tasto destro sul nome del dev ▸ «Cancella gli effort…» / «Cancella gli effort di tutti i dev…», con conferma. _(fatto 2026-10-24: svuota le celle della griglia — worker, ore, note di cella —; restano effort pianificato, nota dev e % dichiarata. Voci disabilitate se non c'è nulla da cancellare. `Action::ClearEfforts`, `clear_efforts_window`)_
- [x] **20. Cancella tutte le milestone di un progetto** — in fondo al sottomenù «Aggiungi milestone qui», con conferma che le elenca. _(fatto 2026-10-24: toglie le milestone collocate nel progetto, di sistema e personalizzate, senza eliminarle — restano nel gestore e si possono ricollocare —; gli altri progetti non cambiano. `Action::ClearProjectMilestones`)_
- [x] **21. Evidenziare un worker in tutta la griglia** — click sinistro sul nome nel footer: le sue righe «Worker|ore» nelle celle dei dev diventano gialle su scuro; riclic per spegnere, click su un altro per spostare. _(fatto 2026-10-24: solo sessione. Il massimo ore globale del worker è passato al tasto destro ▸ «Ore max…», accanto a «Ghost»)_
- [x] **22. Limite ore della settimana per tutti anche dalla data del footer** — prima solo dalla data in alto. _(fatto 2026-10-24: stessa finestra «Limite settimana (tutti)»)_
- [x] **23. Mettere in ferie tutti i worker di una settimana** — spunta «Metti tutti i worker in ferie» nella finestra del limite settimanale. _(fatto 2026-10-24: stato «Ferie» a tutti tranne chi è in «Malattia»; le ore restano quelle inserite; spunta già accesa se tutti sono in ferie, togliendola si rimuovono)_
- [x] **6. Navigazione da tastiera nella griglia** (frecce/Tab tra celle) — velocizza molto l'inserimento effort. _(fatto 2026-10-24: con una cella in modifica, frecce, Tab/Shift+Tab e Invio/Shift+Invio confermano e aprono la cella vicina; salta le celle bloccate e i dev dei progetti dove la settimana non è modificabile, su/giù attraversano dev e progetti, la griglia scorre per tenere visibile la cella. Senza cella aperta i tasti non fanno nulla. `nav_target`, `Action::OpenCellEditor`; test `nav_target_skips_locked_cells_and_crosses_devs`, `keyboard_moves_between_cells_and_commits`, `keyboard_navigation_scrolls_the_cell_into_view`)_
- [x] **64. Worker nascosto con lavoro ancora da fare** — se un worker archiviato ha ore dalla settimana corrente in poi, il nome del dev e le sue celle lampeggiano in rosso. _(fatto 2026-12-28: solo a video; un worker tolto solo dal footer non conta; «(nascosto)» accanto al nome in Filtri ▸ Worker (visibilità e ghost)…)_
- [x] **24. Autocompletamento senza i worker nascosti** — scrivendo in una cella non vengono più proposti i worker con la spunta «Elenchi» spenta. _(fatto 2026-10-24: scritto per intero, un nome nascosto viene comunque accettato)_

## D. Reportistica & export

- [x] **12. Export CSV/Excel** della matrice effort — per analisi esterne/pivot. _(fatto 2026-11-16: File ▸ Esporta CSV…, una riga per cella progetto × dev × worker × settimana con categoria, priorità, stato, anno, mese, ore e nota; separatore «;» e BOM UTF-8 per aprirlo direttamente in Excel; periodo e 0 ore facoltativi. Niente `.xlsx` nativo: il CSV basta per le pivot e non richiede nuove dipendenze. Poi esteso alle viste: pulsante «Esporta CSV…» in Matrice, Torte, Saturazione ed Effort per worker, con i dati e i filtri della finestra — `src/view_csv.rs`; le torte salvano a parte anche capacità e ore libere per worker)_
- [x] **62. Export di un progetto: date sì/no per ogni dev** — spunta «Date» accanto a ogni dev nella finestra «Esporta PDF/SVG»: spenta, nel PDF/SVG non compaiono le date di quel dev; barra e percentuali restano. Ricordata per progetto finché il programma è aperto. _(fatto 2026-12-10)_
- [x] **61. Esporta per Power BI a ogni salvataggio** — voce con spunta nel menù File, **accesa di default** (nel file compare solo `powerbi_export: false` quando è spenta): a ogni salvataggio (manuale, automatico, in uscita) i CSV delle viste sono riscritti **sempre con lo stesso nome** nella cartella `<nome del file>_powerbi` accanto al `.ron`, così in Power BI si collegano una volta sola e basta «Aggiorna». File: `effort.csv`, `matrice.csv`, `torte_ore.csv`, `torte_capacita.csv`, `effort_per_worker.csv`, `saturazione.csv`, `saturazione_mesi.csv`, `domanda.csv`, `domanda_capacita.csv` (stesse colonne di «Esporta CSV…»). Regole fisse: periodo = tutta la griglia, nessun filtro delle finestre, progetti di ogni stato (domanda: solo attivi + on-hold), worker «Elenchi». Un file è riscritto solo se cambia, in modo atomico; un errore (es. file aperto in Excel) è un avviso, il salvataggio del `.ron` resta valido. «Esporta CSV…» continua a proporre il nome con la data. _(fatto 2026-12-02, `src/powerbi.rs`, ~25 ms in release sui dati reali)_ **Modello**: nella stessa cartella anche un progetto Power BI Desktop `<nome>.pbip` (modello `model.bim` con una tabella per CSV, colonne tipizzate, parametro `CartellaCsv`, report vuoto), ogni file creato solo se manca. _(fatto 2026-12-03)_ **Report**: 8 pagine già pronte (Matrice, Effort nel tempo, Torte, Saturazione mesi/settimane, Effort per worker, Domanda e capacità, Domanda per progetto) in formato PBIR, con slicer e misure DAX che seguono i filtri (% del worker, Occupazione, Saturazione); scritte solo finché il report è vuoto, misure aggiunte anche al modello TMDL salvato da Desktop, e `model.bim` non più ricreato accanto al TMDL (avrebbe rotto il progetto). _(fatto 2026-12-04, `src/powerbi_report.rs`, provato in Power BI Desktop 2.150 sui dati reali)_
- [x] **13. PDF: selezione multipla di progetti** — più flessibile dell'attuale trigger a singolo progetto. _(fatto: con più progetti visibili l'export apre `pdf_multi_export_window` (Select All + checkbox per progetto) → `Action::ExportPdfSelected` → `build_pdf_selected`; test `build_pdf_selected_only_includes_selected_projects`)_
- [x] **14. Cruscotto saturazione worker** (chi è sovra-allocato, per settimana/mese) — vista sintetica per la pianificazione. _(fatto: Vista ▸ Saturazione worker… — `saturation_window`; selettore settimana/mese, lista criticità con salto, heatmap worker×periodo, totali Σ; ferie/malattia **non** azzerano la capacità: conta il max ore effettivo della settimana)_
- [x] **31. ~~Matrice: intestazione del worker colorata per dev~~** _(tolta il 2026-10-25: la divisione per dev la mostrano le torte, #33)_ — lo sfondo col nome del worker è diviso fra i colori dei dev in proporzione alle ore (50% e 50% → metà e metà), a video e nel PDF. _(fatto 2026-10-25: ore di tutti i progetti della matrice nel periodo, con i filtri di categoria/stato; grigio se il worker ha solo assegnazioni a effort 0)_
- [x] **32. Matrice: worker ben separati e ore per dev** — bordo spesso e scuro fra un worker e l'altro (con i colori dei dev la divisione non si vedeva più) e, in fondo, una riga per ogni dev con ore e percentuale sul totale del worker (`30h · 75%`), a video e nel PDF. _(fatto 2026-10-25)_
- [x] **36. Ore libere nel footer** — il tooltip del numero verde accanto al worker aggiunge «Già assegnate: Ah, quindi libere: Fh» (o «… oltre la capacità»), uguale alla riga «Da qui a fine periodo» delle torte (periodo fino al 31/12, senza filtro Categorie); con «Nulli» la riga non c'è. _(fatto 2026-10-25)_
- [x] **35. Matrice ordinabile per ore** — clic sul nome di un worker: i progetti di ogni categoria si ordinano per le sue ore (quelli senza di lui in fondo), «▼» sul nome, di nuovo clic per l'ordine normale; l'export PDF segue lo stesso ordine. Tolti i colori dei dev dai nomi dei worker. _(fatto 2026-10-25)_
- [x] **34. Matrice: ore e percentuale nelle celle** — ogni dev nella cella ha le ore del worker nell'intervallo e la percentuale sul totale delle sue ore (`Frontend 120h 18%`, `0h` se solo assegnato); nei nomi lunghi si accorcia il nome, mai ore e percentuale (nel PDF almeno 4 caratteri del nome, poi testo più piccolo). Nel PDF i testi della matrice sono misurati con le larghezze vere del font, quindi non sconfinano più dalle celle. _(fatto 2026-10-25)_
- [x] **33. Torte dev/categorie per worker** — nuova finestra (Vista ▸ Torte dev/categorie per worker…): per ogni worker una torta a due anelli (dev dentro, categorie di ogni dev fuori) e una per categoria, con le percentuali dentro le fette quando ci stanno e accanto le tabelle con ore e percentuali; periodo Da/A/Anni e filtro Categorie come la matrice; export PDF (una pagina per worker, torte grandi con la tabella sotto) e SVG (un file per worker); con un periodo che arriva alla settimana corrente, ore divise in fatte (settimane concluse) / pianificate (dalla corrente in poi) / totale nelle tabelle e nel totale del worker; ore disponibili e occupazione del worker nel periodo (stessa regola della Saturazione, rosso oltre il 100%) e ore libere da qui a fine periodo (capacità dalla settimana corrente meno pianificate, come il numero verde del footer; rosso se oltre la capacità). _(fatto 2026-10-25)_
- [x] **5. Undo/Redo** — menu Modifica ▸ Annulla (`Cmd/Ctrl+Z`) / Ripeti (`Cmd/Ctrl+Shift+Z`), fino a 50 passi, istantanee dello stato dopo ogni gesto (un trascinamento = un passo); non tocca la visibilità dei progetti; cronologia azzerata aprendo un file o all'arrivo delle modifiche di un collega. _(fatto 2026-11-14)_
- [x] **10. Rinomina / Nascondi / Elimina worker, dev, categoria** — finestra «Worker, dev e categorie» (Aggiungi): nome modificabile (non vuoto, senza «|», unico), uso (celle/progetti), «Nascosto» = archiviato (i dati restano, sparisce dalle scelte per il lavoro nuovo), elimina solo se non usato. _(fatto 2026-11-14)_
- [x] **57. Settimana corrente uguale ovunque** — Saturazione ed Effort per worker hanno lo stesso bordo verde acceso della griglia attorno alla colonna della settimana corrente (prima: chip e bordino verde per cella nella Saturazione, solo grassetto in Effort per worker). _(fatto 2026-11-14)_
- [x] **53. Torte: scelta dei dev** — combo «Dev» accanto a Categorie (spunte, nessuna = tutti): torte, tabelle, totale, % e occupazione contano solo i dev scelti, in AND con le categorie; le ore libere restano su tutto il lavoro; PDF/SVG seguono la scelta e la scrivono nel sottotitolo (`Devs: …`). Solo sessione. _(fatto 2026-11-13)_
- [x] **52. Torte: progetti del worker** — la prima torta ha un terzo anello esterno con i progetti (tripletta) di ogni dev·categoria, in una tinta della categoria diversa per progetto; i tooltip delle fette di dev e categoria elencano i progetti con ore e %; le tabelle (finestra e PDF/SVG) hanno le righe dei progetti sotto ogni categoria. Nel PDF le tabelle troppo lunghe continuano sulle pagine dopo. _(fatto 2026-11-13)_
- [x] **51. Aggiungi efforts e data di fine** — tasto destro sulla fascia milestone ▸ «Aggiungi efforts…» apre l'inserimento multiplo sul dev e sulla settimana cliccati; nella finestra, accanto a «Per quante settimane», si può scegliere la data di fine («oppure fino al:», collegata al numero di settimane). «Sposta devs» rinominato «Sposta efforts». _(fatto 2026-11-02)_
- [x] **50. Effort per worker: totali e segnalazioni** — riga «Totale» sotto le settimane (somma delle righe mostrate), a video e nel PDF: cella **rossa** oltre il max della settimana, **arancione** sotto l'80% (anche in ferie/malattia, dove si guarda sempre il max), colonna **gialla** se nella settimana non ci sono ore (non in ferie/malattia). _(fatto 2026-10-29)_
- [x] **25. Saturazione più leggibile e navigabile** — date senza anno (`mm-gg`, o `mm` per mese) con una riga dell'anno sopra; finestra ridimensionabile fino a tutto schermo; intestazione sempre visibile scorrendo tra i worker; col cursore su una cella si evidenziano data e worker; si apre già con «Solo da settimana corrente». _(fatto 2026-10-24)_
- [x] **26. Anno corretto nei PDF con periodo scelto a mano** — con un «Da» non di lunedì a inizio mese (es. 1/1/2026) l'asse partiva da pochi giorni del mese prima e l'etichetta dell'anno mostrava quello sbagliato («2025 · Jan Feb…»). _(fatto 2026-10-24: gli anni ai lati sono quelli del primo e ultimo mese leggibili; caso reale «OVT 3»)_
- [x] **27. PDF molto più leggeri** — 10–40 volte più piccoli (Gantt 2,1 MB → 180 KB) a parità di aspetto e testo cercabile. _(fatto 2026-10-24 con l'aggiornamento a printpdf 0.12, voce A9 di `REVISIONE_CODICE.md`: vengono incorporati solo i caratteri usati)_

## E. Qualità del codice / manutenzione

Le voci #15–#18 sono state spostate in [`REVISIONE_CODICE.md`](REVISIONE_CODICE.md)
(sezione «Fatti in precedenza», come M15–M18).

## F. Piattaforma & compatibilità

- [x] **63. Avviso di una nuova versione** — all'avvio e ogni 12 ore il programma controlla l'ultima release su GitHub; se è più recente mostra una notifica e il pulsante «Nuova versione X.Y.Z» accanto al numero di versione, che apre la pagina da cui scaricarla. Non scarica né installa nulla; solo nelle versioni pubblicate, non nelle build locali. _(fatto 2026-12-28, `src/update_check.rs`, con `curl`: nessuna dipendenza nuova)_
- [x] **28. Scorrere trascinando col mouse, ovunque** — tasto premuto e trascina, in orizzontale e verticale, su griglia, saturazione, matrice, manuale, filtri e dialog. _(fatto 2026-10-24: con egui 0.37 il trascinamento funzionava solo sui touch screen; ripristinato su tutte le aree di scorrimento)_
- [x] **29. Niente scatti su Windows con due schede grafiche** — su un portatile con NVIDIA RTX 2000 Ada + integrata lo scroll col trascinamento scattava. _(fatto 2026-10-24: su Windows si usa di default la GPU a basso consumo; la variabile `WGPU_POWER_PREF` resta prioritaria, vedi README)_
- [x] **30. Icone sempre visibili** — simboli di toast e milestone (ℹ ⚠ ⛔ ✔ ⚑ ⚡), ⌘, 🔎, 🗑 e il pulsante di chiusura. _(fatto 2026-10-24: con egui 0.37 servono i font dei simboli, ora attivati; «✕» non era mai stato disegnabile e mostrava un quadratino → «✖». Un test controlla che ogni simbolo dell'interfaccia sia disegnabile)_

---

## Consigliati per primi (quick win ad alto valore)

1. **#9** Persistenza preferenze UI
2. **#5** Undo/Redo (il salto di qualità UX più grande)
3. **#11** UI colore del dev

> Nota: per le voci grosse (#5 Undo/Redo, #10 elimina/rinomina)
> conviene concordare prima il comportamento nei casi limite.
