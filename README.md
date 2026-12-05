# Ktile

Ktile è un tiler per desktop Linux, progettato per offrire una gestione dinamica delle finestre con una base architetturale estendibile.

La ricostruzione corrente parte da una baseline nuova. Il riferimento funzionale è [Cortile](https://github.com/leukipp/cortile), ma requisiti, architettura e criteri di accettazione sono definiti nei documenti di questo repository.

## Stato del progetto

**Fase corrente: M1 — Fondazioni del dominio e del workspace Rust.**

M1.1 è stata integrata in `development` con la PR #8. M1.2 e M1.3 sono state integrate con la PR #9 e hanno superato audit tecnico e CI. M1.4 è stata integrata con squash merge tramite la PR #10; audit tecnico e CI, inclusa la verifica post-merge, sono PASS. M1.5 e M1.6 restano da completare.

M1 non implementa un motore di layout operativo, backend desktop, daemon, GUI o packaging.

## Documentazione normativa

- [Architettura](ARCHITECTURE.md)
- [Roadmap](ROADMAP.md)
- [Piano M1](docs/development/m1-plan.md)
- [Tracciabilità requisiti](docs/development/requirements-traceability.md)
- [Modello di dominio M1.3](docs/development/m1.3-domain-model.md)
- [Audit tecnico M1.2/M1.3](docs/development/m1.2-m1.3-audit.md)
- [Contratti M1.4](docs/development/m1.4-contracts.md)
- [Audit tecnico M1.4](docs/development/m1.4-audit.md)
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
