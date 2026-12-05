# Ktile

Ktile è un tiler per desktop Linux, progettato per offrire una gestione dinamica delle finestre con una base architetturale estendibile.

La ricostruzione corrente parte da una baseline nuova. Il riferimento funzionale è [Cortile](https://github.com/leukipp/cortile), ma requisiti, architettura e criteri di accettazione sono definiti nei documenti di questo repository.

## Stato del progetto

**Fase corrente: M1 — Fondazioni del dominio e del workspace Rust.**

M1.1–M1.6 sono completate e integrate in `development` tramite le PR #8–#13. L'audit cumulativo M1.6 è PASS; la CI della PR #13 (run 47543966364) e la CI post-merge su `development` (run 47544153337) sono PASS.

La promozione della baseline M1 verso `testing` e successivamente `main` è ancora da eseguire tramite PR separate e verifiche dedicate.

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
- [Strategia test e CI M1.5](docs/development/m1.5-test-ci.md)
- [Audit tecnico M1.5](docs/development/m1.5-audit.md)
- [Audit conclusivo M1.6](docs/development/m1.6-audit.md)
- [Panoramica di sistema](docs/architecture/system-overview.md)
- [Decisioni architetturali](docs/adr/)

## Sviluppo

È richiesta la toolchain Rust stable indicata in `rust-toolchain.toml`.

Comandi principali:

```sh
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo test --workspace --release --all-targets
cargo test --workspace --doc
cargo test --workspace --release --doc
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo build --workspace --release
```

La compatibilità desktop reale non è dimostrata da questi test: richiede verifiche successive su Cinnamon/Muffin e sugli altri window manager selezionati.
