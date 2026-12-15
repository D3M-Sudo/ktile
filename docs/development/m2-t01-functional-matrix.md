# M2-T01 — Matrice funzionale e confronto con Cortile

- **Stato:** decisione di prodotto M2-T01 approvata; matrice aggiornata in base all'opzione A. Nessuna implementazione algoritmica autorizzata da questa decisione.
- **Baseline Ktile:** `development` dopo PR #25, commit `3dac756f3e2fb7549b8e2387f8449374c9c10370`.
- **Riferimento Cortile:** commit `96a0eddbaf37706a7ed64ffdf93cfc675e144730` (2024-11-02).
- **Ambito:** comportamento puro di Core e layout; nessuna integrazione desktop o applicazione di geometrie reali.

## 1. Fonti e gerarchia

| Fonte | Uso | Autorità e limite |
|---|---|---|
| `docs/development/requirements-traceability.md`, KTL-PROD-001 | Obiettivo di parità funzionale con Cortile nella v1, con miglioramenti approvati | Requisito di prodotto approvato; non dettaglia singoli algoritmi |
| `ARCHITECTURE.md` e `docs/adr/0001-domain-and-crate-boundaries.md` | Confini Core/model/layouts e indipendenza dal backend | Baseline architetturale approvata |
| `docs/development/m1.4-contracts.md` | Contratti attualmente implementati | Fonte per lo stato reale dei crate, non per la semantica finale dei layout |
| `docs/archive/legacy-pre-rebuild/04-functional-specs-dwindle-master.md` | Specifica storica di dwindle e master-stack | Documento esplicitamente archiviato; non è dimostrato che le scelte siano state riapprovate nella baseline corrente |
| Cortile al commit indicato: README, `layout/vertical.go`, `layout/horizontal.go`, `layout/maximized.go`, `layout/fullscreen.go`, `store/manager.go`, `config.toml` | Riferimento comportamentale | Codice Go accoppiato al suo modello client/store e all'applicazione X11; si riutilizzano i comportamenti osservabili, non il codice |

**Regola di interpretazione:** KTL-PROD-001 è il requisito corrente. Le specifiche legacy sono evidenza storica utile, ma non possono prevalere automaticamente sul requisito corrente né essere considerate una decisione attuale senza riconciliazione esplicita.

**Decisione approvata dall'utente (2026-12-06, opzione A):** la parità funzionale con i sei layout Cortile è il criterio minimo della v1. La specifica storica `dwindle`/`master-stack` non li sostituisce. `dwindle` può essere valutato come layout aggiuntivo dopo che la parità richiesta è stata implementata e verificata. La decisione non seleziona ancora le strutture dati o gli algoritmi interni.

## 2. Matrice delle capacità

Classificazione:
- **Required v1:** discende direttamente dal requisito di parità funzionale o dalla baseline architetturale.
- **Candidate:** comportamento osservato in Cortile da valutare nel perimetro Core/layout.
- **Out of M2:** capacità di prodotto che appartiene a backend, runtime, GUI o integrazione desktop.

| ID | Capacità / comportamento Cortile | Fonte primaria Cortile | Atteso Ktile / evidenza attuale | Criterio di accettazione proposto | Stato |
|---|---|---|---|---|---|
| CAP-01 | Layout verticale con area master e area slave; master a sinistra o destra | README Usage; `layout/vertical.go` | `LayoutRequest` supporta una work area e una lista ordinata; non esiste algoritmo concreto | Per input equivalente, produrre aree master/slave non sovrapposte, rispettando orientamento, gap e copertura | Required v1; semantica da approvare |
| CAP-02 | Layout orizzontale con master sopra o sotto gli slave | README Usage; `layout/horizontal.go` | Stesso contratto generico; nessuna opzione di orientamento nel request | Come CAP-01, con asse verticale e orientamento deterministico | Required v1; semantica da approvare |
| CAP-03 | Numero massimo di master e slave configurabile | `store/manager.go`; `config.toml` (`window_masters_max`, `window_slaves_max`) | Il modello ha preferenze layout per workspace/monitor, ma `LayoutRequest` non contiene capacità | Numero e ruolo delle finestre devono seguire parametri espliciti e validati; overflow definito | Required v1; parametri mancanti |
| CAP-04 | Finestre oltre la capacità visibile slave sono impilate dietro gli slot visibili | README Usage; `store/manager.go`; `layout/vertical.go` | `LayoutResult` richiede una placement per ogni finestra e supporta gruppi di stacking espliciti | Tutte le finestre conservano una placement; l'overflow slave è assegnato ciclicamente agli slot visibili (`slave_index % slave_capacity`). Ogni slot con overflow ha un gruppo distinto che include la finestra principale e tutte le finestre eccedenti assegnate a quello slot; geometria condivisa e Z-order deterministico | Required v1; semantica Ktile approvata il 2026-12-14 |
| CAP-05 | Proporzione master/slave regolabile e proporzioni interne persistenti | `layout/vertical.go`, `layout/horizontal.go`, `store/manager.go` | `WorkspacePreferences` e `MonitorPreferences` hanno gap/layout preferiti, non rapporti; `LayoutRequest` non ha opzioni | Rapporti validati, limiti documentati, arrotondamento deterministico e conservazione dei pixel residui | Required v1; modello da estendere |
| CAP-06 | Gap tra finestre e margini dell'area di tiling | `config.toml`; layout Apply methods | Preferenze `inner_gap` e `outer_gap` esistono nel Model e sono risolte dal Core | `outer_gap` insets una sola volta la `work_area` nei quattro layout direzionali e in Maximized; `inner_gap` separa regioni master/slave e finestre nei layout direzionali. Maximized non applica `inner_gap`; Fullscreen non applica alcun gap. Gap impossibili o geometrie non positive producono errore esplicito | Required v1; semantica Ktile approvata il 2026-12-14 |
| CAP-07 | Modalità maximized: tutte le finestre condividono la stessa geometria interna | `layout/maximized.go` | `LayoutConfig::Maximized` è attualmente senza configurazione | Tutte le finestre tiled ricevono lo stesso rettangolo `work_area` inset da `outer_gap`; l'overlap è esplicitamente autorizzato e lo stacking è deterministico. La configurazione Maximized espone `outer_gap`; nessun `inner_gap` o proporzione master/slave | Required v1; semantica Ktile approvata il 2026-12-14 |
| CAP-08 | Modalità fullscreen: finestre portate allo stato fullscreen e dimensionate sull'intero schermo | `layout/fullscreen.go` | `LayoutRequest` ha solo `work_area`; il modello monitor distingue monitor bounds e work area | Separare esplicitamente screen bounds da work area; Core esprime l'intento fullscreen senza inviare direttamente richieste al WM; l'adapter desktop applicherà lo stato | Required v1; API insufficiente, applicazione backend fuori M2 |
| CAP-09 | Ordine finestre, promozione a master e scambio tra finestre | `store/manager.go` (`AddClient`, `RemoveClient`, `MakeMaster`, `SwapClient`) | `LayoutWindow.order` e `Window.order` esistono; non ci sono comandi Core per reorder/promote/swap | Comandi deterministici aggiornano ordine/ruolo in modo atomico; nessuna mutazione parziale. Gli eventi drag-and-drop restano responsabilità del backend/UI | Required v1 per le operazioni Core; API da definire |
| CAP-10 | Contesto separato per workspace e monitor | README Features; `store/manager.go` Location | Modello contiene workspace, monitor e preferenze distinte; request layout è per singola work area | Ogni calcolo riguarda un solo contesto esplicito; nessuna contaminazione tra workspace/monitor | Required v1; Core orchestration da definire |
| CAP-11 | Finestre flottanti e sticky | README Features | `WindowManagement::Floating`, `Excluded`, `Unmanaged` esistono; sticky non ha semantica esplicita in Layouts | Le finestre non tiled non vengono incluse nel request; la policy sticky è esplicita e testata | Required v1 a livello prodotto; gestione backend fuori M2 |
| CAP-12 | Filtri per finestre speciali/escluse | README e `config.toml`; il rilevamento è nel modello di client Cortile | Il modello Ktile distingue classificazione, osservazione, floating, excluded e unmanaged; nessuna policy completa nel Core | Policy pura e testabile seleziona le finestre eleggibili senza dipendere da X11 | Required v1; Core behavior da specificare |
| CAP-13 | Layout cycle e selezione del layout | `config.toml`; layout manager | `CoreCommand::SelectLayout` esiste; dispatcher assente | Selezione valida, stato coerente e errore atomico per ID non registrato | Required v1; dispatcher assente |
| CAP-14 | Hot corners, keyboard bindings, tray, overlay UI, addons | README Features; `config.toml` | Non appartengono ai contratti puri di layout | Nessun codice o dipendenza di queste funzioni in M2; tracciarle nelle milestone UI/backend | Out of M2 |
| CAP-15 | Applicazione delle geometrie a finestre reali e interazione col WM | README e metodi `Apply` Cortile | Nessun backend in M2; architettura assegna X11/EWMH a M3 | M2 produce solo placements; nessuna connessione display o richiesta di move/resize | Out of M2 |

## 3. Confronto con la specifica storica Ktile

La specifica archiviata `04-functional-specs-dwindle-master.md` descrive:
- `dwindle`: albero binario persistente, split direction `longest-side` o `alternating`, inserimento/rimozione e rapporti persistenti;
- `master-stack`: master singolo, stack slave, `mfact`, promozione dello slave più vecchio;
- gap `inner`/ `outer`, limiti dimensionali e comportamento per finestre minimizzate, flottanti e speciali;
- vertical/horizontal/grid come casi di test del motore, non come feature utente della v1.

Questa scelta è materialmente diversa dai sei layout espliciti di Cortile:
`vertical-left`, `vertical-right`, `horizontal-top`, `horizontal-bottom`, `maximized`, `fullscreen`.

La decisione A risolve la gerarchia di prodotto: i sei comportamenti Cortile sono il minimo funzionale v1; la specifica `dwindle`/`master-stack` resta un possibile miglioramento/addizione e non un sostituto.

Resta una distinzione architetturale, non una decisione di prodotto: maximized e fullscreen sono capacità obbligatorie, ma non devono necessariamente essere implementate come algoritmi geometrici ordinari. M2-T02 deve separare calcolo geometrico, policy di stacking e intenti di stato; M3 applicherà gli effetti al window manager.

## 4. Gap dei contratti attuali

Ispezione dei sorgenti al commit baseline:
- `ktile-layouts::LayoutRequest`: `layout_id`, singola `work_area`, finestre con geometria corrente, vincoli e ordine.
- `LayoutResult`: lista placements; validazione per geometria positiva, ID univoci, copertura esatta e bounds.
- `LayoutAlgorithm`: trait puro `calculate(&LayoutRequest)`.
- `ktile-core`: enum comandi/eventi e trait `CoreService`, senza implementazione dispatcher.

Gap rispetto alla matrice:
1. distinzione tra monitor bounds e work area per fullscreen;
2. opzioni di layout per gap, capacità master/slave e proporzioni;
3. policy esplicita per overlap/stacking;
4. semantica dei vincoli min/max, increments e aspect ratio quando lo spazio è insufficiente;
5. ordinamento/ruoli e operazioni promote/swap;
6. eleggibilità e passaggio delle sole finestre tiled;
7. comportamento su lista vuota e singola finestra;
8. contratto di atomicità del Core e rollback su errore.

Non tutti i gap richiedono necessariamente nuovi campi in `LayoutRequest`: M2-T02 deve assegnare ogni responsabilità al livello corretto e mantenere API minima.

## 5. Shortlist tecnica preliminare — non approvata

| Candidato | Vantaggio | Costo / rischio | Stato |
|---|---|---|---|
| Master/slave con quattro orientamenti | Mappatura diretta delle quattro modalità Cortile vertical/horizontal | Richiede capacità, proporzioni, overflow e ordine stacking definiti | Required v1; quattro varianti da verificare |
| Maximized | Comportamento semplice, ma overlap intenzionale | Richiede semantica stacking esplicita e deterministica | Required v1; policy in M2-T02 |
| Fullscreen | Distinto da maximized nel riferimento | Richiede screen bounds separati e intent di stato fullscreen; l'effetto sul WM è M3 | Required v1; contratto in M2-T02 |
| Dwindle persistente | Specifica storica Ktile dettagliata; buon layout ad albero | Non coincide con i sei comportamenti Cortile; non deve ritardare la parità v1 | Addizione post-parità; da pianificare separatamente |
| Grid | Utile come algoritmo generico/test | Non compare tra i sei layout utente del riferimento Cortile; legacy lo cita come test | Solo test/candidato secondario |

La gerarchia funzionale è approvata; la shortlist non seleziona ancora le strutture dati o gli algoritmi interni né autorizza implementazione.

## 6. Decisioni e conseguenze approvate

1. **Gerarchia algoritmi v1 — RISOLTA:** opzione A approvata dall'utente. I sei comportamenti Cortile costituiscono il minimo funzionale v1. `dwindle` è un'aggiunta successiva, non un sostituto.
2. **Maximized/fullscreen — RISOLTA per il requisito:** entrambe sono obbligatorie perché fanno parte dei sei comportamenti Cortile. La ripartizione tra geometria, stacking e intent di stato è un compito tecnico di M2-T02; l'effetto sul window manager resta M3.
3. **Overflow master/slave — RISOLTA per il requisito:** le finestre oltre la capacità visibile devono restare rappresentate tramite stacking esplicito e deterministico. La specifica Ktile approvata il 2026-12-14 definisce l'assegnazione ciclica per slot e un gruppo di stacking distinto per ogni slot interessato; non impone una replica letterale dell'implementazione Cortile.

Queste conseguenze derivano dalla scelta A e dal requisito di parità funzionale. Non sono un'autorizzazione a implementare ora gli algoritmi.

## 6A. Semantiche layout Ktile approvate il 2026-12-14

Le seguenti decisioni sono state approvate espressamente per Ktile dopo una valutazione comparativa delle alternative. Il comportamento upstream Cortile è una fonte di evidenza, non un'autorità che prevale automaticamente sulle esigenze del modello Ktile.

### Overflow master/slave

- Le finestre slave visibili occupano gli slot da zero a `slave_capacity - 1`.
- Ogni finestra slave eccedente è assegnata ciclicamente allo slot `slave_index % slave_capacity`, dove `slave_index` è l'indice nella sequenza slave, a partire da zero.
- Ogni slot che riceve almeno una finestra eccedente produce un distinto `StackingGroupKind::Overflow`.
- Il gruppo comprende la finestra principale dello slot e tutte le finestre eccedenti assegnate allo stesso slot; tutti i membri condividono esattamente la geometria dello slot.
- La finestra principale dello slot è sempre davanti ai membri in overflow. L'ordine Z dei membri in overflow è deterministico.
- Gli identificatori dei gruppi sono univoci e deterministici all'interno del risultato. Il validatore non può imporre un singolo gruppo Overflow globale.

### Gap

- `outer_gap` viene applicato una sola volta come inset ai quattro lati della `work_area` nei layout direzionali e in Maximized.
- `inner_gap` si applica ai separatori tra regioni master/slave e tra slot distinti nei layout direzionali.
- Maximized non applica `inner_gap`; tutte le finestre condividono il rettangolo interno risultante.
- Fullscreen usa esattamente `screen_bounds`, senza `outer_gap` né `inner_gap`.
- Gap che producono dimensioni nulle/negative o geometrie impossibili causano un errore esplicito, in conformità a DEC-06.
- Il valore predefinito esistente di `outer_gap` resta zero: questa decisione non cambia i default.

### Z-order

- `logical_order` resta distinto da `z_order`; il calcolo non riscrive l'ordine logico.
- `z_order` crescente indica una finestra progressivamente più davanti.
- Il tie-breaker deterministico è `WindowId`.
- Nei gruppi Overflow, la finestra principale dello slot deve avere Z-order superiore a ogni membro in overflow; i membri in overflow sono ordinati deterministicamente usando `(logical_order, WindowId)`.
- In Maximized e Fullscreen, l'ordine Z è determinato da `(logical_order, WindowId)`; il valore più alto è davanti.
- Il Core descrive il risultato calcolato; focus, stacking effettivo e applicazione al window manager restano fuori M2.

## 7. Gate proposto per M2-T01

M2-T01 può essere chiusa quando:
- ogni capacità v1 ha un requisito KTL tracciabile o una decisione esplicita;
- i comportamenti Cortile sono riferiti a sorgenti versionate;
- la gerarchia tra parità Cortile e specifica legacy è risolta (opzione A);
- i sei comportamenti Cortile sono identificati come baseline funzionale obbligatoria;
- maximized/fullscreen e overflow stacking sono inclusi nella baseline; i contratti tecnici dettagliati passano a M2-T02;
- shortlist e criteri di accettazione sono pronti per la revisione tecnica di M2-T02;
- le capacità out-of-M2 sono assegnate alla milestone corretta.

Nessun algoritmo viene implementato in questa attività. Nessun codice Cortile è copiato.
