# Ktile

**Project status / Stato del progetto:** M1 and M1.7 are complete and promoted to development, testing, and main. M2 planning has started; implementation has not started. / M1 e M1.7 sono completate e promosse su development, testing e main. La pianificazione di M2 è iniziata; l'implementazione non è iniziata.

Ktile is a Linux desktop tiling-window manager project being rebuilt from a clean baseline. The functional reference is [Cortile](https://github.com/leukipp/cortile); the approved requirements and architecture in this repository are normative.

Ktile è un progetto di gestione tiling delle finestre per desktop Linux, in ricostruzione da una baseline pulita. Il riferimento funzionale è [Cortile](https://github.com/leukipp/cortile); i requisiti e l'architettura approvati in questo repository sono normativi.

## Project status / Stato

- **M1 — Domain and Rust workspace foundations:** complete and promoted to development, testing, and main. / **M1 — Fondazioni del dominio e workspace Rust:** completata e promossa su development, testing e main.
- **M1.7 — Project documentation and GitHub readiness:** complete; policies, bilingual user documentation, and GitHub templates are present on all permanent branches; authenticated chooser smoke test PASS. / **M1.7 — Documentazione di progetto e preparazione repository GitHub:** completata; policy, documentazione utente bilingue e moduli GitHub sono presenti su tutti i branch permanenti; smoke test autenticato del selettore PASS.
- **M2 — Layout engine:** planning in progress; implementation not started. See [M2 implementation plan](docs/development/m2-plan.md). / **M2 — Motore di layout:** pianificazione in corso; implementazione non iniziata. Vedi [piano M2](docs/development/m2-plan.md).

M1 contains the Rust workspace, domain model, initial Core/Layouts contracts, tests, and CI. It does **not** contain an operational layout engine, desktop backend, daemon, GUI, CLI, or installable application.

M1 contiene il workspace Rust, il modello di dominio, i contratti iniziali Core/Layouts, i test e la CI. **Non** contiene un motore di layout operativo, backend desktop, daemon, GUI, CLI o un'applicazione installabile.

## Documentation / Documentazione

- [User documentation — English and Italian](docs/user/README.md)
- [Architecture / Architettura](ARCHITECTURE.md)
- [Roadmap](ROADMAP.md)
- [Changelog](CHANGELOG.md)
- [Contributing / Contribuire](CONTRIBUTING.md)
- [Support / Supporto](SUPPORT.md)
- [Security policy / Sicurezza](SECURITY.md)
- [Code of Conduct / Codice di condotta](CODE_OF_CONDUCT.md)
- [License / Licenza](LICENSE)
- [Architecture decisions / Decisioni architetturali](docs/adr/)
- [Requirements traceability / Tracciabilità requisiti](docs/development/requirements-traceability.md)

## Development / Sviluppo

Use the Rust stable toolchain declared in rust-toolchain.toml.

Run the following commands with the toolchain declared in rust-toolchain.toml:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --all-targets`
- `cargo test --workspace --release --all-targets`
- `cargo test --workspace --doc`
- `cargo test --workspace --release --doc`
- `cargo build --workspace`
- `cargo build --workspace --release`

The CI workflow runs the corresponding verification on Ubuntu 24.04, Debian Stable, and Fedora.

La CI esegue formattazione, Clippy con warning bloccanti, test workspace e doctest in Debug e Release, build Debug/Release su Ubuntu 24.04, Debian Stable e Fedora.

These checks do not prove compatibility with a real desktop session. Cinnamon/Muffin and other selected window managers require dedicated integration and manual verification.

Questi controlli non dimostrano la compatibilità con una sessione desktop reale. Cinnamon/Muffin e gli altri window manager selezionati richiedono verifiche dedicate d'integrazione e test manuali.
