# Ktile

**Project status / Stato del progetto:** M1 complete; M1.7 documentation and GitHub policy content merged into development. Static and post-merge checks are complete; issue-chooser verification is deferred until the issue templates reach the default branch. Blank issues are disabled in the reconciliation change. M2 has not started. / M1 completata; la documentazione e le policy GitHub M1.7 sono integrate in development. La verifica del selettore Issue è rinviata finché i moduli non raggiungono il branch predefinito. Le issue vuote sono disabilitate nella riconciliazione. M2 non è iniziata.

Ktile is a Linux desktop tiling-window manager project being rebuilt from a clean baseline. The functional reference is [Cortile](https://github.com/leukipp/cortile); the approved requirements and architecture in this repository are normative.

Ktile è un progetto di gestione tiling delle finestre per desktop Linux, in ricostruzione da una baseline pulita. Il riferimento funzionale è [Cortile](https://github.com/leukipp/cortile); i requisiti e l'architettura approvati in questo repository sono normativi.

## Project status / Stato

- **M1 — Domain and Rust workspace foundations:** complete and promoted to development, testing, and main. / **M1 — Fondazioni del dominio e workspace Rust:** completata e promossa su development, testing e main.
- **M1.7 — Project documentation and GitHub readiness:** documentation merged into development; issue forms and blank-issue configuration are being reconciled; final chooser verification follows promotion to main. / **M1.7 — Documentazione di progetto e preparazione GitHub:** documentazione integrata in development; moduli Issue e configurazione delle issue vuote in riconciliazione; la verifica finale del selettore seguirà la promozione su main.
- **M2 — Layout engine:** not started. / **M2 — Motore di layout:** non iniziata.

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
