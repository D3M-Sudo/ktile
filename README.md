# Ktile

Ktile è un tiler per desktop Linux, progettato per offrire un'esperienza completa di gestione dinamica delle finestre con una base architetturale estendibile.

La ricostruzione corrente parte da una baseline nuova. Il riferimento funzionale è [Cortile](https://github.com/leukipp/cortile), ma Ktile non è un porting meccanico: requisiti, architettura e criteri di accettazione sono definiti nei documenti di questo repository.

## Stato del progetto

**Fase corrente: M1 — Fondazioni del dominio e del workspace Rust.**

M1 definisce e verifica il modello di dominio, le invarianti, i confini tra crate e la CI essenziale. Non implementa il motore di layout, un backend desktop, un daemon operativo, la GUI o il packaging.

## Documentazione normativa

- [Architettura](ARCHITECTURE.md) — baseline architetturale e confini dei componenti.
- [Roadmap](ROADMAP.md) — milestone, sequenza di sviluppo e gate.
- [Panoramica architetturale](docs/architecture/system-overview.md) — componenti, flussi e responsabilità.
- [Piano M1](docs/development/m1-plan.md) — attività, esclusioni e criteri di accettazione.
- [Tracciabilità requisiti](docs/development/requirements-traceability.md) — collegamento tra decisioni, requisiti e verifiche.
- [Registro ADR](docs/adr/) — decisioni architetturali motivate.

La documentazione precedente alla ricostruzione è conservata in [docs/archive/legacy-pre-rebuild/](docs/archive/legacy-pre-rebuild/) come riferimento storico. Non costituisce una specifica attiva.

## Direzione tecnica

- Core Rust indipendente dal desktop e dai dettagli di trasporto.
- Backend X11/EWMH iniziale, con architettura predisposta per backend nativi e Wayland futuri.
- GUI GTK4/Libadwaita, daemon e CLI come applicazioni separate.
- D-Bus come primo trasporto IPC, dietro un contratto indipendente dal trasporto.
- Configurazione TOML versionata.
- DEB e AppImage come formati stabili iniziali; Flatpak sperimentale fino a prova di compatibilità.
- Plugin predisposti a livello di architettura ma disabilitati nella prima versione.

## Flusso di sviluppo

`feature/*` → `development` → `testing` → `main`

Ogni attività usa un branch dedicato. Le milestone sono integrate tramite PR. Ogni PR riceve un audit prima dell'integrazione; dopo il merge viene verificata la propagazione e lo stato risultante. Il maintainer del repository è singolo: il processo non richiede una seconda approvazione umana.

## Licenza

GPL-3.0-or-later.
