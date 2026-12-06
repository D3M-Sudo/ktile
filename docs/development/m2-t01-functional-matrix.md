# M2-T01 — Matrice funzionale e confronto con Cortile

- **Stato:** analisi preliminare; decisione sugli algoritmi non ancora approvata.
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

## 2. Matrice delle capacità

Classificazione:
- **Required v1:** discende direttamente dal requisito di parità funzionale o dalla baseline architetturale.
- **Candidate:** comportamento osservato in Cortile da valutare nel perimetro Core/layout.
- **Out of M2:** capacità di prodotto che appartiene a backend, runtime, GUI o integrazione desktop.

| ID | Capacità / comportamento Cortile | Fonte primaria Cortile | Atteso Ktile / evidenza attuale | Criterio di accettazione proposto | Stato |
|---|---|---|---|---|---|
| CAP-01 | Layout verticale con area master e area slave; master a sinistra o destra | README Usage; `layout/vertical.go` | `LayoutRequest` supporta una work area e una lista ordinata; non esiste algoritmo concreto | Per input equivalente, produrre aree master/slave non sovrapposte, rispettando orientamento, gap e copertura | Required v1; semantica da approvare |
| CAP-02 | Layout orizzontale con master sopra o sotto gli slave | README Usage; `layout/horizontal.go` | Stesso contratto generico; nessuna opzione di orientamento nel request | Come CAP-01, con asse verticale e orientamento deterministico | Required v1; semantica da approvare |
| CAP-03 | Numero massimo di master e slave configurabile | `store/manager.go`; `config.toml` (`window_masters_max`, `window_slaves_max`) | Il modello ha preferenze layout per workspace/monitor, ma `LayoutRequest` non contiene capacità | Numero e ruolo delle finestre devono seguire parametri espliciti e validati; overflow definito | Candidate; parametri mancanti |
| CAP-04 | Finestre oltre la capacità visibile slave sono impilate dietro gli slot visibili | README Usage; `store/manager.go`; `layout/vertical.go` | `LayoutResult` richiede una placement per ogni finestra; non definisce stacking intenzionale o ordine Z | Definire se stacking è supportato; se sì, ogni finestra deve avere placement e ordine di stacking deterministico | Candidate; decisione semantica aperta |
| CAP-05 | Proporzione master/slave regolabile e proporzioni interne persistenti | `layout/vertical.go`, `layout/horizontal.go`, `store/manager.go` | `WorkspacePreferences` e `MonitorPreferences` hanno gap/layout preferiti, non rapporti; `LayoutRequest` non ha opzioni | Rapporti validati, limiti documentati, arrotondamento deterministico e conservazione dei pixel residui | Required v1 se parità include resize proporzionale; modello da estendere |
| CAP-06 | Gap tra finestre e margini dell'area di tiling | `config.toml`; layout Apply methods | Preferenze gap esistono nel modello; `LayoutRequest` non le trasporta | Gap interno/esterno non negativi; geometrie sempre positive e dentro work area; area insufficiente produce esito esplicito | Required v1; contratto incompleto |
| CAP-07 | Modalità maximized: tutte le finestre condividono la stessa geometria interna | `layout/maximized.go` | Il validator attuale accetta placement coincidenti perché verifica copertura e bounds, ma non dichiara semantica overlap | Overlap consentito soltanto con policy esplicita; ordine di stacking deterministico | Candidate; conflitto con non-overlap generale |
| CAP-08 | Modalità fullscreen: finestre portate allo stato fullscreen e dimensionate sull'intero schermo | `layout/fullscreen.go` | `LayoutRequest` ha solo `work_area`; il modello monitor distingue monitor bounds e work area | Separare esplicitamente screen bounds da work area; calcolo puro non deve inviare stati fullscreen al WM | Candidate; API insufficiente |
| CAP-09 | Ordine finestre, promozione a master e scambio tra finestre | `store/manager.go` (`AddClient`, `RemoveClient`, `MakeMaster`, `SwapClient`) | `LayoutWindow.order` e `Window.order` esistono; non ci sono comandi Core per reorder/promote/swap | Comandi deterministici aggiornano ordine/ruolo in modo atomico; nessuna mutazione parziale | Candidate; Core API da definire |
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

Non è dimostrato dalle fonti correnti che:
1. dwindle e master-stack siano stati approvati come sostituti della parità dei sei layout Cortile;
2. i sei layout Cortile debbano essere riprodotti con gli stessi nomi, invece di essere espressi come varianti/configurazioni di un insieme più piccolo di algoritmi;
3. maximized e fullscreen debbano essere implementati come algoritmi di layout anziché come modalità di presentazione/stacking gestite da Core/backend.

Questa è una **decisione di prodotto/architettura aperta**, non una lacuna risolvibile con una scelta tecnica arbitraria.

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
| Master/slave con quattro orientamenti | Mappatura diretta delle quattro modalità Cortile vertical/horizontal | Richiede capacità, proporzioni, overflow e ordine stacking definiti | Candidato prioritario per parità Cortile |
| Maximized | Comportamento semplice, ma overlap intenzionale | Richiede semantica stacking e chiarimento del significato di "tutte le finestre" | Candidato |
| Fullscreen | Distinto da maximized nel riferimento | Richiede screen bounds separati e policy di stato fullscreen, che può appartenere al Core/backend | Candidato; possibile split di responsabilità |
| Dwindle persistente | Specifica storica Ktile dettagliata; buon layout ad albero | Non coincide con le quattro modalità master/slave Cortile; richiede decisione di prodotto | Candidato legacy, non approvato dalla presente analisi |
| Grid | Utile come algoritmo generico/test | Non compare tra i sei layout utente del riferimento Cortile; legacy lo cita come test | Solo test/candidato secondario |

La shortlist non seleziona ancora algoritmi né autorizza implementazione.

## 6. Decisioni richieste per chiudere M2-T01

1. **Gerarchia algoritmi v1:** confermare se la parità con i sei layout Cortile è il criterio primario e dwindle è un miglioramento aggiuntivo, oppure se la specifica storica dwindle/master-stack sostituisce la parità dei layout Cortile.
2. **Maximized/fullscreen:** confermare se sono capacità obbligatorie di parità v1; la loro implementazione può essere ripartita tra Core, policy di stacking e backend senza forzarle entrambe nel trait algoritmo.
3. **Overflow master/slave:** definire se si vuole replicare lo stacking nascosto di Cortile o se Ktile deve mostrare tutte le finestre slave (come la specifica legacy master-stack).

## 7. Gate proposto per M2-T01

M2-T01 può essere chiusa quando:
- ogni capacità v1 ha un requisito KTL tracciabile o una decisione esplicita;
- i comportamenti Cortile sono riferiti a sorgenti versionate;
- la gerarchia tra parità Cortile e specifica legacy è risolta;
- shortlist e criteri di accettazione sono approvati;
- le capacità out-of-M2 sono assegnate alla milestone corretta.

Nessun algoritmo viene implementato in questa attività. Nessun codice Cortile è copiato.
