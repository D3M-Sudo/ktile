# Contributing to Ktile / Contribuire a Ktile

Ktile is under active reconstruction. Read the approved requirements, architecture, ADRs, and roadmap before proposing changes.
Ktile è in fase di ricostruzione. Consultare requisiti, architettura, ADR e roadmap approvati prima di proporre modifiche.

## Project rules / Regole del progetto

- Do not implement future-milestone functionality without an approved scope.
- Do not claim desktop compatibility without reproducible evidence on the relevant desktop and window manager.
- Do not add dependencies or crates without a justified architectural boundary.
- Keep changes focused and document material decisions.

- Non implementare funzionalità di milestone future senza uno scope approvato.
- Non dichiarare compatibilità desktop senza evidenze riproducibili sul desktop e window manager interessati.
- Non aggiungere dipendenze o crate senza un confine architetturale giustificato.
- Mantenere le modifiche circoscritte e documentare le decisioni rilevanti.

## Development flow / Flusso di sviluppo

Repository flow: feature/* → development → testing → main.

1. Create a focused branch from the intended base. Use prefixes such as feature/, fix/, docs/, or chore/.
2. Open pull requests targeting development unless the roadmap defines another target.
3. Describe scope, design decisions, tests, limitations, and risks.
4. Run relevant checks and provide evidence.
5. Do not merge directly into main. Promotions to testing and main are separate pull requests.

Flusso: feature/* → development → testing → main.

1. Creare un branch circoscritto dalla base prevista, usando prefissi come feature/, fix/, docs/ o chore/.
2. Aprire pull request verso development, salvo diversa indicazione nella roadmap.
3. Descrivere ambito, decisioni, test, limiti e rischi.
4. Eseguire i controlli pertinenti e fornire evidenze.
5. Non eseguire merge diretti su main. Le promozioni verso testing e main richiedono PR separate.

## Quality and documentation / Qualità e documentazione

Use the Rust stable toolchain declared in rust-toolchain.toml and run:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --all-targets`
- `cargo test --workspace --release --all-targets`
- `cargo test --workspace --doc`
- `cargo test --workspace --release --doc`
- `cargo build --workspace`
- `cargo build --workspace --release`

Usare la toolchain Rust stable dichiarata in rust-toolchain.toml ed eseguire gli stessi comandi indicati sopra.

Update English and Italian documentation when behavior or policy changes. Update CHANGELOG.md for user-relevant changes, traceability when requirements change, and ADRs for material architecture decisions. Never describe planned behavior as implemented.

Aggiornare la documentazione italiana e inglese quando cambiano comportamento o policy. Aggiornare CHANGELOG.md per modifiche rilevanti, la tracciabilità quando cambiano i requisiti e gli ADR per decisioni architetturali rilevanti. Non descrivere come implementato un comportamento soltanto pianificato.

## Maintainer model / Modello di manutenzione

The project currently has a single maintainer. A second reviewer is not a mandatory acceptance condition. Contributions remain subject to maintainer review, CI, and an evidence-based audit appropriate to scope.

Il progetto ha un solo maintainer. Un secondo revisore non è un requisito obbligatorio. I contributi restano soggetti a revisione del maintainer, CI e audit basato su evidenze adeguate allo scope.

## Security / Sicurezza

Do not report vulnerabilities in public issues or pull requests. Follow SECURITY.md. Do not include credentials, tokens, private data, or unredacted logs in public submissions.

Non segnalare vulnerabilità tramite issue o pull request pubbliche. Seguire SECURITY.md. Non includere credenziali, token, dati privati o log non ripuliti nelle segnalazioni pubbliche.
