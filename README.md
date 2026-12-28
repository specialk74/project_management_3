# Project Management Effort Tracker

Applicazione desktop per pianificare l'**effort** (ore di lavoro) dei progetti su
una griglia settimanale in stile Gantt. Scritta in **Rust** con
[egui/eframe](https://github.com/emilk/egui); l'interfaccia è in italiano, gli
export PDF in inglese.

## Cosa fa

- **Progetti** con tripletta, descrizione, categoria, inizio/fine e stato
  (attivo, on-hold, chiuso).
- **Dev** (ruoli/discipline) per progetto, con effort pianificato, residuo,
  avanzamento presunto e dichiarato (con storico).
- **Effort settimanale** dei **worker** (persone) su ogni dev, con
  autocompletamento, note, copia/incolla e inserimento multiplo.
- **Footer** con i totali per worker e settimana, limiti di ore, ferie/malattia
  e controllo della saturazione.
- **Milestone** di sistema o di singolo progetto, con tipo (traguardo/trigger) e
  categorie di stampa (Internal/External).
- **Filtri** per worker, progetti, dev, categorie e anni; vista compatta, zoom
  delle settimane, tema chiaro/scuro, bianco/nero.
- **Cruscotti**: saturazione dei worker e matrice progetti × worker.
- **Export**: Gantt PDF/SVG (con periodo, formati delle barre, percentuali,
  worker ghost), andamento nel tempo, report di riepilogo, matrice e minuta delle
  note in Markdown.
- **Confronto e importazione** di progetti tra due file.
- **Salvataggio** in un unico file `.ron`, con backup a rotazione, salvataggio
  automatico, rilevamento delle modifiche esterne (con fusione) e, se il file è
  in un repository git, commit e push automatici.

Il manuale d'uso completo è in [`docs/MANUALE.md`](docs/MANUALE.md) ed è
consultabile anche dall'app: **Aiuto ▸ Manuale d'uso…**.

## Scaricare il programma

A ogni push su `main` che cambia il programma GitHub pubblica una nuova versione nella pagina
[Releases](https://github.com/specialk74/project_management_3/releases) (restano le
ultime 5):

| Sistema | File |
|---|---|
| macOS (Apple Silicon) | `project-management-<versione>-macos-arm64.tar.gz` |
| Linux x86-64 (glibc 2.39+, es. Ubuntu 24.04) | `project-management-<versione>-linux-x86_64.tar.gz` |
| Windows x86-64 | `project-management-<versione>-windows-x86_64.zip` |

L'archivio contiene l'eseguibile `project_management_app_2`: va avviato dalla
cartella che contiene `workers.ron`, oppure con il file dati come argomento. Non è
firmato: su Windows SmartScreen chiede conferma, su macOS va sbloccato una volta con

```bash
xattr -d com.apple.quarantine project_management_app_2
```

## Requisiti per compilare

- **Rust 1.96 o successivo** (edition 2024; lo richiede `parlance`, usata da egui 0.38).
- macOS, Windows o Linux. Su Linux servono le librerie di sistema per finestre e
  dialog di file usate da eframe e `rfd`.

### Scheda grafica

L'interfaccia è disegnata dalla GPU (wgpu: Metal su macOS, DirectX 12/Vulkan su
Windows, Vulkan/OpenGL su Linux). Su **Windows** l'app usa di default la GPU **a
basso consumo**: sui portatili con due schede (es. NVIDIA + integrata) quella ad
alte prestazioni faceva scattare lo scroll col trascinamento. La variabile
d'ambiente `WGPU_POWER_PREF` (`low`, `high`, `none`) ha sempre la precedenza, e
`WGPU_BACKEND` (`dx12`, `vulkan`, `gl`) sceglie il backend:

```powershell
$env:WGPU_POWER_PREF="high"; .\target\release\project_management_app_2.exe
```

## Avvio

```bash
cargo run                  # apre workers.ron dalla cartella corrente
cargo run -- mio_file.ron  # apre un altro file dati
cargo build --release      # eseguibile ottimizzato in target/release/
```

Se il file non esiste si parte da vuoto. Se esiste ma non si riesce a leggerlo,
l'app lo segnala all'avvio prima di partire da vuoto (salvando lo si
sovrascriverebbe). Da **File ▸ Apri…** si può scegliere un altro `.ron`.

## Il file dati

Tutto lo stato (progetti, dev, worker, categorie, milestone, impostazioni) vive in
un unico file **RON**, di default `workers.ron`.

- A ogni salvataggio il programma conserva le ultime 5 versioni come
  `workers.ron.bak1` … `bak5`.
- Alcune impostazioni esistono solo nel file, senza interfaccia: colore della
  settimana corrente, colori e intensità dei mesi, smussatura degli angoli negli
  export. Se mancano vengono scritte con i valori predefiniti al primo avvio.
- Se il file è dentro un repository git **ed è già tracciato**, ogni salvataggio
  fa anche `git add`, `commit` e `push` di quel file (mai dei backup). Un file non
  tracciato non viene toccato.

I file `.ron` e i backup sono esclusi da git (`.gitignore`): sono dati, non
codice.

## Sviluppo

```bash
cargo test                       # tutti i test (~490)
cargo test nome_del_test         # un test solo
cargo clippy --all-targets       # nessun warning ammesso
cargo audit                      # vulnerabilità note nelle dipendenze
```

Build e `cargo clippy --all-targets` sono a **zero warning**: va mantenuto così.
Il repository non è formattato con `rustfmt`, quindi non va lanciato un
`cargo fmt` globale.

### Pipeline e versioni

[`.github/workflows/ci.yml`](.github/workflows/ci.yml) esegue clippy, test e build su
macOS, Linux e Windows a ogni push; su `main`, se tutti e tre passano, pubblica la
release. Se dall'ultima release sono cambiati solo file `.md` (manuale escluso, perché
è dentro il programma) la release si salta (`tools/release-needed.sh`); per farla
comunque si avvia la pipeline a mano. Il numero di versione cresce da solo, senza commit aggiuntivi:
`tools/version.sh` prende la versione di `Cargo.toml` e somma i commit fatti da quando
quella riga è cambiata (0.38.0, 0.38.1, …). Per passare a una nuova versione minore si
cambia `version` in `Cargo.toml`. Le build locali mostrano la versione di `Cargo.toml`.

### Struttura

```
src/
├── main.rs            avvio, caricamento del file, finestra
├── app.rs             stato persistito (App), lettura/scrittura RON, validazione
├── ui/                interfaccia egui
│   ├── mod.rs         nucleo: PjmApp, UiState, Action, ciclo ui(), helper condivisi
│   ├── apply.rs       applicazione delle azioni (Action), divisa per area
│   ├── grid.rs        griglia e colonna sinistra (disegnate a coordinate)
│   ├── toolbar.rs     menù e intestazione delle settimane
│   ├── footer.rs      totali per worker e settimana
│   ├── dialogs.rs     finestre (conferme, note, popup…)
│   ├── export.rs      dialog di export e minuta
│   ├── filters.rs     finestra unica dei filtri
│   ├── saturation.rs  cruscotto saturazione
│   ├── matrix.rs      matrice progetti × worker
│   ├── compare.rs     confronto/importazione tra file
│   ├── help.rs        manuale integrato
│   ├── toasts.rs      notifiche in-app
│   ├── tests.rs       test dell'interfaccia
│   └── test_util.rs   helper per i test
├── pdf_export.rs      export PDF/SVG (Gantt, andamento, report, matrice)
├── worker_matrix.rs   dati della matrice
├── sync_merge.rs      fusione a 3 vie con le modifiche esterne
├── project_diff.rs    confronto tra progetti
├── git_autosync.rs    commit/push automatici del file dati
├── ui_style.rs        dimensioni, colori, tema
└── date_utils/, project_utils/, single_dev_utils/, single_effort_utils/,
    workers_utils/, dev_utils/, milestones.rs, categories.rs   modello dati
```

L'interfaccia è *immediate mode*: a ogni frame si disegna dallo stato corrente,
le interazioni producono delle `Action` che vengono applicate a fine frame.

### Documenti

| File | Contenuto |
|---|---|
| [`docs/MANUALE.md`](docs/MANUALE.md) | manuale d'uso (incluso nell'app) |
| [`CLAUDE.md`](CLAUDE.md) | guida tecnica all'architettura e alle convenzioni del codice |
| [`.claude/rules/`](.claude/rules) | dettagli tecnici per area (griglia, regole, export, …), caricati in base ai file toccati |
| [`MIGLIORAMENTI.md`](MIGLIORAMENTI.md) | roadmap delle funzionalità |
| [`REVISIONE_CODICE.md`](REVISIONE_CODICE.md) | revisione della qualità del codice e registro degli interventi |

### Dipendenze principali

eframe/egui 0.38 (interfaccia), egui_extras (calendario), egui_commonmark
(manuale), printpdf 0.14 (PDF), rfd (dialog di file), ron + serde (file dati),
jiff (date).

## Font

Gli export PDF usano i font **DejaVu Sans** inclusi in `assets/fonts/`, con la
loro licenza (`LICENSE-DejaVu.txt`). L'interfaccia usa i font di egui, compresi
quelli per simboli ed emoji (opzione `monochrome_emoji_fonts`).
