# M1 — Piano di implementazione

- **Stato:** approvato come piano; implementazione non avviata.
- **Data baseline:** 2026-12-04.

## Obiettivo

Realizzare le fondazioni tecniche per il modello di dominio di Ktile: workspace Rust, modello completo, invarianti, contratti iniziali tra crate, test e CI essenziale. M1 non realizza il motore di layout.

## Sequenza

| Task | Attività | Deliverable | Gate |
|---|---|---|---|
| M1.1 | Baseline documentale e ADR | Architettura, requisiti, ADR, piano M1 | Coerenza e tracciabilità |
| M1.2 | Workspace e toolchain | Cargo workspace, `rust-toolchain.toml` | Build Debug/Release |
| M1.3 | Modello dominio | Tipi, stati, regole, finestre, geometrie, associazioni | Invarianti e test |
| M1.4 | Contratti Core/Layouts | API minime e dipendenze direzionali | Confini verificabili |
| M1.5 | Test e CI | Unit test, test transizioni, workflow essenziale | CI verde con evidenze |
| M1.6 | Audit e PR | Report audit e PR verso development | Nessun finding bloccante |

## Modello richiesto

La specifica e l'implementazione M1 devono rappresentare almeno:

- finestre e identificatori;
- geometrie e dimensioni;
- stati di tiling e finestre flottanti;
- regole, priorità e ambiti di applicazione;
- associazioni workspace e monitor;
- profili e preferenze pertinenti al dominio;
- stati e transizioni validi;
- condizioni di esclusione e capacità necessarie per descrivere la disponibilità delle funzioni.

I tipi concreti e le invarianti devono essere definiti prima o insieme all'implementazione, con ADR per ogni modifica sostanziale alla baseline.

## Esclusioni

Non implementare in M1:

- algoritmo o motore operativo di layout;
- backend X11/EWMH, XRandR o adapter Cinnamon;
- daemon, event loop o gestione sessione;
- D-Bus o altro trasporto IPC operativo;
- GUI, tray o CLI applicativa;
- packaging, installazione o release;
- plugin attivi o sandbox completa;
- backend Wayland operativo.

## Criteri di accettazione

1. Workspace compila in Debug e Release.
2. Il crate di modello non dipende da GTK, X11, D-Bus o Tokio.
3. Le invarianti di dominio sono documentate e testate.
4. Le transizioni valide e non valide sono coperte da test.
5. Le dipendenze tra crate rispettano la direzione approvata.
6. I controlli CI corrispondono ai componenti effettivamente presenti.
7. Nessun componente escluso è stato introdotto.
8. Audit finale senza finding bloccanti aperti.

## Evidenze richieste

- log o esito della build Debug e Release;
- output dei test;
- esito CI associato al commit della PR;
- verifica dei confini crate;
- elenco delle dipendenze e motivazione;
- audit del diff con finding, severità e risoluzione;
- dichiarazione esplicita dei test desktop reali non applicabili a M1.

## Sequenza Git

Il branch M1 di lavoro nasce da `development`. La PR di task documentale/implementativo è diretta a `development`. Le promozioni successive verso `testing` e `main` sono PR separate e richiedono le rispettive verifiche e autorizzazioni.
