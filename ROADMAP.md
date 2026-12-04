# Roadmap Ktile

**Baseline:** ricostruzione da zero, approvata il 2026-12-04.  
**Flusso Git:** `feature/*` → `development` → `testing` → `main`.

## Principi di pianificazione

- Una milestone ha scope, esclusioni, deliverable e criteri verificabili.
- Ogni task parte da un branch dedicato creato dal ramo previsto dal flusso.
- Ogni PR riceve audit prima dell'integrazione.
- Dopo il merge si verifica il risultato e la propagazione al ramo successivo.
- Nessun merge senza autorizzazione esplicita dell'utente.
- Il processo è progettato per un maintainer singolo.

## Milestone

| Milestone | Obiettivo | Stato |
|---|---|---|
| M0 | Baseline di prodotto, requisiti e architettura | Approvata |
| M1 | Workspace Rust, modello dominio, invarianti, test e CI essenziale | In pianificazione documentale |
| M2 | Implementazione del motore di layout | Non avviata |
| M3 | Backend X11/EWMH e integrazione Cinnamon | Non avviata |
| M4 | Daemon, IPC e coordinamento | Non avviata |
| M5 | Configurazione, diagnostica e CLI | Non avviata |
| M6 | GUI GTK4/Libadwaita e tray | Non avviata |
| M7 | Integrazione sistema, hardening e compatibilità | Non avviata |
| M8 | Packaging, audit finale e release v1 | Non avviata |

La suddivisione potrà essere raffinata tramite ADR e PR, senza alterare i requisiti approvati.

## M1 — Fondazioni del dominio e workspace

### M1.1 — Baseline documentale
- Specifica architetturale e confini.
- Requisiti tracciabili.
- ADR per decisioni strutturali.
- Piano e criteri di accettazione M1.

### M1.2 — Workspace e toolchain
- Cargo workspace modulare.
- `rust-toolchain.toml` su Rust stable.
- Configurazione minima e riproducibile per build Debug e Release.
- Nessuna dipendenza applicativa introdotta senza necessità dimostrata.

### M1.3 — Modello di dominio
- Tipi e identificatori principali.
- Finestre, geometrie, stati di tiling e finestre flottanti.
- Regole e ambiti di applicazione.
- Associazioni workspace/monitor.
- Invarianti e transizioni valide/invalidabili.
- Nessuna dipendenza da GTK, X11, D-Bus o Tokio.

### M1.4 — Contratti Core e Layouts
- Confini e API minime per `ktile-core` e `ktile-layouts`.
- Dipendenze direzionali.
- Nessun algoritmo operativo di layout e nessuna applicazione di geometrie.

### M1.5 — Test e CI essenziale
- Unit test del modello e delle transizioni.
- Test delle invarianti.
- Build Debug/Release e controlli statici essenziali.
- Verifica automatica dei confini architetturali ove praticabile.
- Pipeline GitHub Actions essenziale e documentata.

### M1.6 — Audit e PR
- Audit del diff, requisiti, dipendenze e test.
- Verifica delle evidenze CI.
- PR verso il ramo di integrazione previsto.
- Nessun merge senza autorizzazione esplicita.

### Esclusioni M1
- Motore di layout operativo.
- Backend X11/EWMH, XRandR o integrazioni Cinnamon.
- Daemon e loop eventi.
- D-Bus o altro IPC operativo.
- GUI, tray e CLI applicativa.
- Packaging e release.
- Plugin attivi o sandbox plugin completa.
- Supporto Wayland operativo.

### Criteri di accettazione M1
1. Il workspace compila in Debug e Release.
2. Il modello è indipendente da GTK, X11, D-Bus e Tokio.
3. Le invarianti principali sono documentate e coperte da test.
4. Le transizioni di stato sono testate, inclusi input non validi.
5. I confini tra crate sono espliciti e verificabili.
6. CI e documentazione corrispondono al codice effettivamente presente.
7. Non sono stati introdotti componenti esclusi dallo scope M1.
8. L'audit finale non presenta finding bloccanti irrisolti.

## Gate tra rami

- `feature/*` → PR verso `development`: revisione tecnica e audit dell'attività.
- `development` → PR verso `testing`: integrazione della milestone e verifiche aggregate.
- `testing` → PR verso `main`: promozione dopo verifica del candidato.
- Le promozioni sono attività separate; non si presume che un merge su un ramo autorizzi automaticamente i successivi.
