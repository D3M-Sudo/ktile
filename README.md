# Ktile

Ktile è un tiler per desktop Linux, progettato per offrire una gestione dinamica delle finestre con una base architetturale estendibile.

La ricostruzione corrente parte da una baseline nuova. Il riferimento funzionale è [Cortile](https://github.com/leukipp/cortile), ma requisiti, architettura e criteri di accettazione sono definiti nei documenti di questo repository.

## Stato del progetto

**Fase corrente: M1 — Fondazioni del dominio e del workspace Rust.**

M1.1 è completata. M1.2 e M1.3 sono implementate su un branch di lavoro; la CI di build, test e qualità è superata. Audit M1.6 e integrazione restano aperti. M1 non implementa il motore di layout, backend desktop, daemon, GUI o packaging.

## Documentazione normativa

- [Architettura](ARCHITECTURE.md)
- [Roadmap](ROADMAP.md)
- [Piano M1](docs/development/m1-plan.md)
- [Tracciabilità requisiti](docs/development/requirements-traceability.md)
- [Modello di dominio M1.3](docs/development/m1.3-domain-model.md)
- [Panoramica di sistema](docs/architecture/system-overview.md)
- [Decisioni architetturali](docs/adr/)

## Sviluppo

È richiesta la toolchain Rust stable indicata in `rust-toolchain.toml`.

Comandi principali:

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
```

La compatibilità desktop reale non è dimostrata da questi test: richiede verifiche successive su Cinnamon/Muffin e sugli altri window manager selezionati.
