# Ktile

**Project status / Stato del progetto:** M1 and M1.7 are complete and promoted to development, testing, and main. M2 implementation is in progress on `development`; M2-T01, M2-T02, M2-T03, and the M2-T04a contract design are complete; M2-T04a implementation is in progress. PR #33 closed F-01 (initial `DesktopState` validation in both dispatcher constructors); post-merge CI run [49304913110](https://github.com/D3M-Sudo/ktile/actions/runs/49304913110) passed on Ubuntu 24.04, Debian Stable, and Fedora. F-02 (sticky-window semantics across workspaces) remains assigned to M2-T05. / M1 e M1.7 sono completate e promosse su development, testing e main. L'implementazione di M2 è in corso su `development`; M2-T01, M2-T02 e M2-T03 sono completate; M2-T04a implementa il contratto delle proporzioni per finestra e M2-T04b seguirà con i sei algoritmi. La PR #33 ha chiuso F-01, relativo alla validazione dello stato iniziale in entrambi i costruttori del dispatcher; la CI post-merge è passata su Ubuntu 24.04, Debian Stable e Fedora. F-02, relativo alla semantica delle finestre sticky tra workspace, resta assegnato a M2-T05.

Ktile is a Linux desktop tiling-window manager project being rebuilt from a clean baseline. The functional reference is [Cortile](https://github.com/leukipp/cortile); the approved requirements and architecture in this repository are normative.

Ktile è un progetto di gestione tiling delle finestre per desktop Linux, in ricostruzione da una baseline pulita. Il riferimento funzionale è [Cortile](https://github.com/leukipp/cortile); i requisiti e l'architettura approvati in questo repository sono normativi.

## Project status / Stato

- **M1 — Domain and Rust workspace foundations:** complete and promoted to development, testing, and main. / **M1 — Fondazioni del dominio e workspace Rust:** completata e promossa su development, testing e main.
- **M1.7 — Project documentation and GitHub readiness:** complete; policies, bilingual user documentation, and GitHub templates are present on all permanent branches; authenticated chooser smoke test PASS. / **M1.7 — Documentazione di progetto e preparazione repository GitHub:** completata; policy, documentazione utente bilingue e moduli GitHub sono presenti su tutti i branch permanenti; smoke test autenticato del selettore PASS.
- **M2 — Layout engine:** implementation in progress on `development`; M2-T01, M2-T02, and M2-T03 are complete. M2-T04a implements the accepted per-window proportion contract; M2-T04b will implement the six required layout algorithms after T04a is merged. The F-01 corrective gate is closed by PR #33 and its passing post-merge CI.  F-02 (sticky-window semantics across workspace contexts) remains assigned to M2-T05. See [M2 implementation plan](docs/development/m2-plan.md). / **M2 — Motore di layout:** implementazione in corso su `development`; M2-T01, M2-T02 e M2-T03 sono completate. La correzione F-01 è chiusa con la PR #33 e la relativa CI post-merge superata. M2-T04a implementa il contratto delle proporzioni per finestra; M2-T04b implementerà i sei algoritmi dopo il merge di T04a.  F-02 (semantica delle finestre sticky tra workspace) resta assegnato a M2-T05. Vedi [piano M2](docs/development/m2-plan.md).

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
