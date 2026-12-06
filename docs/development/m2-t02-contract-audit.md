# M2-T02 — Audit dei contratti Model, Core e Layouts

- **Stato:** M2-T02 completata e integrata in `development` il 2026-12-06 tramite PR #28, #29 e #30.
- **Branch di lavoro:** `docs/m2-t02-contract-audit`.
- **Baseline sorgenti esaminata:** `development` al commit `f3013a03f49a4b90382386047e220648bfc84ab7` (chiusura M2-T01). **Baseline documentale aggiornata:** `development` al commit `4b49890271f48f48d71fb45d282b27f308f221dc` (post-merge PR #28).
- **Prerequisito funzionale:** matrice M2-T01 approvata, inclusa la decisione opzione A.
- **Ambito:** `ktile-model`, `ktile-layouts`, `ktile-core`; nessun backend, runtime, daemon, IPC, GUI o packaging.

## 1. Sintesi esecutiva

I contratti M1 forniscono una base valida per il dominio e per il punto di estensione degli algoritmi, ma non rappresentano ancora tutti i comportamenti obbligatori definiti da M2-T01. In particolare, il contratto layout non distingue l'area di lavoro dai limiti fisici del monitor, non descrive lo stacking intenzionale e non trasporta i parametri necessari ai layout master/slave. Il Core espone il vocabolario iniziale dei comandi, ma non le operazioni di ordinamento richieste né un contratto operativo di dispatch.

**Esito:** M2-T02 individua gap contrattuali sostanziali. La raccomandazione è estendere in modo tipizzato i contratti esistenti, evitando string-map generiche, dipendenze desktop e duplicazione di stato. Le proposte sotto non sono decisioni implementative già approvate.

## 2. Fonti primarie e metodo

Fonti lette direttamente sul branch `development`:

| Fonte | SHA del contenuto | Uso |
|---|---|---|
| `crates/ktile-model/src/geometry.rs` | `0b4d27e9dc6ac4c16118f63b4582d976b081cb4e` | Rect, Size, SizeConstraints, aritmetica geometrica |
| `crates/ktile-model/src/window.rs` | `9abae3dc37d065db62546633613e59eeee2e3d34` | stato, gestione, ordine e vincoli finestra |
| `crates/ktile-model/src/state.rs` | `1f38e13dafae1413d73d78a778bbbc1dc490d9c1` | DesktopState, gruppi e transazioni |
| `crates/ktile-model/src/topology.rs` | `c4163fb22b08e2b018bd98be25c74ad5637829c9` | monitor, bounds e work area |
| `crates/ktile-model/src/profile.rs` | `032f16f90f6547cd3559d47a4cf7ae6586fe0573` | preferenze profilo |
| `crates/ktile-model/src/rules.rs` | `ac5f22eb17a29d0d7cff683555d4525318c19e75` | regole e ordinamento priorità |
| `crates/ktile-model/src/lib.rs` | `05b1cd41c8d99c456252c49bea5365642c55f872` | API pubblica Model |
| `crates/ktile-layouts/src/lib.rs` | `d8c9752aad2d37c29c6da7705de34b492621668a` | LayoutRequest, LayoutResult, validator, trait |
| `crates/ktile-core/src/lib.rs` | `2ab92f86b69cbee6645ab5fed8f59f3b3b313af5` | command/event/error e CoreService |
| `docs/development/m1.4-contracts.md` | `33a37801eb2ba7a85994b5aaee8e6eb5726c282a` | intenzione contrattuale M1 |
| `docs/development/m2-t01-functional-matrix.md` | `357cc092014d631579d3a7c680542ca67c56c8f3` | requisiti layout approvati |
| `docs/development/requirements-traceability.md` | `032272a1856ca3103a883bc3e9f81514ca1d3a71` | KTL-PROD-001 e requisiti qualità |
| `docs/adr/0001-domain-and-crate-boundaries.md` | `aff94dca1d2e936ff6715223ea80278cc9916448` | confini architetturali |

Metodo: lettura statica delle API pubbliche e delle implementazioni dei tipi, confronto con CAP-01..CAP-15 e con i criteri M2. Nessun test, build o benchmark è stato eseguito da questo audit documentale; non si attribuiscono quindi esiti di test al codice esaminato.

## 3. Fatti osservati

### 3.1 Model e geometria

- `Rect` usa coordinate signed `i32` e dimensioni positive `u32`; `right()` e `bottom()` calcolano in `i64`.
- `MonitorGeometry` espone dimensione monitor e `work_area` locale al monitor. La work area deve essere contenuta nella dimensione monitor.
- `SizeConstraints` rappresenta min/max, incrementi e aspect ratio; la validazione controlla coerenza di base, ma non definisce come un algoritmo debba soddisfare incrementi e rapporti quando partiziona l'area.
- `Window` ha `order`, `constraints`, `management`, workspace, monitor e gruppo.
- `WindowGroupKind` include `MasterStack`, `Grid` e `Custom`; `WindowGroup` contiene una lista ordinata di membri.
- Le preferenze di workspace, monitor e profilo includono layout preferito e gap, ma non capacità master/slave o proporzioni.
- `DesktopState::transact` clona lo snapshot, applica l'operazione, valida il candidato e pubblica soltanto in caso di successo. Questo fornisce una base transazionale per mutazioni del Model.

### 3.2 Layouts

- `LayoutRequest` contiene `layout_id`, una sola `work_area` e una lista di finestre con geometria corrente, vincoli e `order`.
- `LayoutResult` contiene placements con `window_id`, geometria e `order`.
- `LayoutRequest::validate` controlla work area, geometrie, vincoli e ID duplicati.
- `LayoutResult::validate_for` controlla geometrie valide, placement univoci, copertura esatta e contenimento nella sola work area.
- Il validator non controlla overlap, soddisfazione dei vincoli sulle geometrie prodotte, unicità dell'ordine o semantica Z.
- `LayoutAlgorithm` è un trait puro, ma non esistono algoritmi concreti.

### 3.3 Core

- `CoreCommand` include SetWindowMode, ActivateProfile, SelectLayout e RecomputeLayout.
- `CoreEvent` include eventi di cambio modalità, profilo, selezione, richiesta layout e risultato layout.
- `CoreService` espone snapshot e dispatch, ma non esiste un dispatcher concreto.
- Non sono presenti comandi espliciti per reorder, make-master o swap.
- Il contratto non specifica quando lo snapshot viene pubblicato rispetto alla generazione degli eventi, né come una richiesta layout fallita preserva integralmente lo stato precedente.

## 4. Gap e severità

| ID | Severità | Gap verificato | Impatto |
|---|---|---|---|
| CT-01 | Bloccante per fullscreen | LayoutRequest conosce solo `work_area`; fullscreen richiede i bounds completi del monitor | Il layout fullscreen non può essere rappresentato senza confondere area utile e schermo |
| CT-02 | Bloccante per stacking | LayoutResult non descrive gruppi di overlap intenzionale o ordine Z | Maximized e overflow non sono distinguibili da overlap accidentale |
| CT-03 | Bloccante per master/slave | Request e preferenze non trasportano capacità e proporzioni | CAP-01..CAP-05 non sono configurabili in modo esplicito |
| CT-04 | Bloccante per gap | Gap esiste nelle preferenze, ma non arriva al layout request come input validato | L'algoritmo non riceve un contratto completo per gli spazi |
| CT-05 | Bloccante per Core parity | CoreCommand non espone reorder, promote-to-master e swap | CAP-09 non può essere orchestrata dal Core |
| CT-06 | Bloccante per validazione | Validator non controlla overlap intenzionale, vincoli finali e determinismo dell'ordine | Risultati formalmente accettati possono violare requisiti M2 |
| CT-07 | Alto | LayoutWindow non esplicita eleggibilità; LayoutRequest non definisce il filtro delle finestre flottanti/escluse/non gestite | Rischio di includere finestre che non devono essere tiled |
| CT-08 | Alto | `order` in request e result non distingue chiaramente ordine logico, ordine di output e stacking Z | Ordinamento non completamente deterministico e semantica ambigua |
| CT-09 | Alto | CoreService non definisce atomicità end-to-end fra calcolo layout, mutazione dello snapshot ed eventi | Rischio di stato parzialmente pubblicato in caso di errore |
| CT-10 | Medio | Errori layout non distinguono area insufficiente, vincolo impossibile e configurazione non valida | Diagnostica e test dei fallimenti poco precisi |

## 5. Raccomandazioni contrattuali

Le seguenti sono proposte da valutare; non sono API approvate né implementate.

### R-01 — Bounds tipizzati

Introdurre un valore backend-independent che distingua:
- `screen_bounds`: intero rettangolo del monitor, in coordinate locali;
- `work_area`: area utilizzabile, contenuta in `screen_bounds`.

Invariante: entrambe le geometrie sono valide e `work_area` è contenuta nei bounds schermo. I layout ordinari usano la work area; fullscreen usa screen bounds. Il risultato deve dichiarare esplicitamente quale dominio di bounds è autorizzato, così che il validator non deduca il comportamento dal testo di `LayoutId`.

Non introdurre coordinate X11, EWMH o tipi di backend nel Model o in Layouts.

### R-02 — Overlap e stacking espliciti

Rappresentare nel risultato i gruppi di finestre che condividono intenzionalmente una geometria e il loro ordine Z. Il validator deve:
- rifiutare overlap non dichiarati;
- consentire overlap soltanto quando il gruppo dichiara la stessa geometria condivisa;
- richiedere che ogni membro esista nel request e abbia una sola placement;
- richiedere ordine Z deterministico e non ambiguo;
- distinguere i gruppi di overflow dagli slot indipendenti.

Maximized e fullscreen possono dichiarare un gruppo condiviso per tutte le finestre interessate. L'overflow master/slave dichiara un gruppo per ogni slot condiviso. L'API esatta (gruppi nel risultato o metadati tipizzati per placement) resta da selezionare nella revisione.

### R-03 — Configurazione layout tipizzata

Aggiungere un input tipizzato per i parametri richiesti:
- numero/capacità di master e slave;
- rapporto master/slave rappresentato con aritmetica razionale intera;
- gap interno ed esterno;
- opzioni specifiche del layout, soltanto se giustificate.

Evitare `HashMap<String, Value>`, numeri floating-point non normalizzati e configurazioni serializzate nel contratto puro. Definire default e limiti in modo esplicito prima di implementare gli algoritmi. Le preferenze di workspace/monitor/profilo devono essere risolte dal Core in una configurazione effettiva immutabile passata al layout.

### R-04 — Ordine e operazioni Core

Mantenere un ordine logico canonico e stabile. In caso di parità o dati storici non normalizzati, usare un tie-break stabile basato su WindowId; non affidarsi all'ordine accidentale di una HashMap.

Aggiungere comandi Core distinti per:
- spostare una finestra in una posizione;
- promuovere una finestra a master;
- scambiare due finestre.

Le transizioni devono validare appartenenza a workspace/monitor/gruppo, rifiutare ID mancanti o duplicati e usare `DesktopState::transact` o un meccanismo equivalente per atomicità. Non incorporare eventi mouse, drag-and-drop o chiamate backend.

### R-05 — Eleggibilità delle finestre

Il Core deve costruire la request da un singolo contesto workspace/monitor e includere soltanto finestre eleggibili per tiling. Floating, Excluded e Unmanaged non devono entrare accidentalmente nel set. La request deve conservare un mapping verificabile tra input e output. La policy per finestre minimizzate, nascoste, transient/dialog e sticky va riconciliata con i requisiti prima di fissare il filtro definitivo.

### R-06 — Validazione di output

Estendere il contratto per verificare:
- copertura esatta delle sole finestre eleggibili;
- bounds autorizzati per il tipo di layout;
- overlap solo secondo la policy esplicita;
- rispetto di min/max, increments e aspect ratio secondo semantica documentata;
- ordine logico e Z deterministici;
- geometrie positive e aritmetica senza overflow;
- errori espliciti per vincoli impossibili o area insufficiente.

Non definire adesso una politica di rilassamento automatico dei vincoli: un algoritmo non deve violare silenziosamente i vincoli. L'esito deve essere errore esplicito o una policy prodotto approvata.

### R-07 — Atomicità Core end-to-end

Il dispatcher deve lavorare su uno snapshot candidato, calcolare e validare il layout, e pubblicare lo stato soltanto dopo il successo completo. Un errore di selezione, calcolo o validazione non deve modificare lo snapshot osservabile. Gli eventi che attestano il successo devono essere restituiti soltanto dopo il commit logico della transazione.

## 6. Decisioni da fissare prima delle modifiche API

| ID | Decisione accettata (2026-12-06) | Contratto da applicare | Motivo |
|---|---|---|---|
| DEC-01 | Bounds tipizzati | `LayoutBounds { screen_bounds, work_area }` con scope di output esplicito | Evita inferenze basate su stringhe layout |
| DEC-02 | Stacking esplicito | Gruppi espliciti di placement condivise con ordine Z; overlap ammesso solo entro un gruppo dichiarato | Valida maximized, fullscreen e overflow senza permettere overlap generico |
| DEC-03 | Parametri layout tipizzati | Configurazione enum/struct tipizzata, rapporti razionali interi | Evita parametri non validati e dipendenza da serializzazione |
| DEC-04 | Ordine separato | Ordine logico distinto da Z-order; tie-break stabile su WindowId | Determinismo riproducibile |
| DEC-05 | Eleggibilità nel Core | Filtro nel Core prima della costruzione LayoutRequest | Layouts resta un calcolatore puro su input già selezionati |
| DEC-06 | Vincoli geometrici | Nessuna violazione silenziosa; errore esplicito se non soddisfacibili | Coerenza con criteri M2 |
| DEC-07 | Atomicità Core | Calcolo/validazione su candidato e commit unico | Evita stato parziale |

Le raccomandazioni sono coerenti con le decisioni già prese: sei comportamenti Cortile obbligatori, stacking intenzionale per maximized/fullscreen/overflow e applicazione sul window manager rinviata a M3. Non selezionano gli algoritmi interni.

## 7. Confini tra crate raccomandati

- `ktile-model`: tipi di dominio condivisi, geometria, preferenze e stato canonico; non deve dipendere da Layouts o Core.
- `ktile-layouts`: request/result/configurazione di layout, algoritmo puro e validazione del risultato; dipende da Model.
- `ktile-core`: risoluzione contesto e preferenze, filtro eleggibilità, dispatcher, transazioni e comandi di ordinamento; dipende da Model e Layouts.
- Nessun crate aggiuntivo è giustificato da questo audit.
- Nessuna dipendenza esterna è richiesta per le proposte.

## 8. Piano di verifica indipendente dopo l'approvazione

1. Test unitari per bounds, configurazione razionale, gruppi stacking e constraints.
2. Test tabellari per i sei comportamenti richiesti, inclusi empty input, singola finestra, overflow e bounds fullscreen.
3. Test negativi per overlap accidentale, vincoli impossibili, area insufficiente, ID mancanti/duplicati e ordine ambiguo.
4. Test di proprietà/determinismo: stesso input normalizzato produce output identico; adottare una nuova dipendenza soltanto se necessaria.
5. Test Core: reorder/promote/swap, filtro finestre, rollback dopo errore e nessuna mutazione parziale.
6. Controllo grafo Cargo per mantenere Model indipendente e nessun runtime/backend introdotto.
7. Debug/Release, test, doctest, Clippy, rustfmt e CI Ubuntu 24.04/Debian Stable/Fedora.

Questi controlli non sono stati eseguiti in questo audit: sono criteri di verifica futuri.

## 9. Esito e gate

**M2-T02 audit statico: COMPLETATO come analisi documentale.** I gap CT-01..CT-10 e le raccomandazioni R-01..R-07 sono registrati.

**DEC-01…DEC-07: ACCETTATE dall'utente il 2026-12-06**, secondo le raccomandazioni registrate nella sezione 6. L'accettazione fissa i requisiti contrattuali, non sceglie ogni dettaglio di rappresentazione interna né autorizza l'implementazione del dispatcher o degli algoritmi.

**Stato del gate:** COMPLETATO. PR #30 ha implementato i contratti API tipizzati e i validatori puri approvati, senza dispatcher operativo e senza algoritmi layout concreti. La PR #30 è stata integrata il 2026-12-06 con merge commit `bb041e3e6002091c19fcde7c975142cb9565f1ae`. La CI della PR sullo SHA finale è PASS; la CI post-merge [47655811147](https://github.com/D3M-Sudo/ktile/actions/runs/47655811147) è PASS su Ubuntu 24.04, Debian Stable e Fedora. L'audit finale ha confermato i confini Cargo: Model senza dipendenze esterne, Layouts dipende solo da Model, Core dipende da Model e Layouts. Nessuna dipendenza GTK, X11, D-Bus o Tokio è stata introdotta. M2-T02 è quindi chiusa. M2-T03 (dispatcher operativo e transizioni Core) è il task successivo; M2-T04 (algoritmi concreti) resta successivo a M2-T03.

**Limite dell'evidenza:** l'audit sorgenti iniziale è stato eseguito sulla baseline indicata nella tabella delle fonti. La validazione dell'implementazione API è stata eseguita dalla CI della PR #30 sullo SHA finale `37976ea7a56f4972e5f5087df1d2a854bb8172bf` e dalla CI post-merge PR #30 sul merge commit `bb041e3e6002091c19fcde7c975142cb9565f1ae`; entrambe sono PASS su Ubuntu 24.04, Debian Stable e Fedora. Non si dichiara un'esecuzione locale di `cargo test`.
