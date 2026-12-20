# Ktile roadmap

**Baseline:** approved rebuild; M1 completed and promoted on 2026-12-05.  
**Git flow:** feature/* → development → testing → main.

## Planning principles

- Each milestone has scope, exclusions, deliverables, and verifiable acceptance criteria.
- Each task uses a dedicated branch from the intended base.
- Every PR receives an audit before integration.
- The result and propagation are verified after merge.
- No merge without explicit user authorization, except a previously granted conditional authorization within its stated scope.
- The process supports a single maintainer; a second reviewer is not mandatory.

## Milestones

| Milestone / Milestone | Objective / Obiettivo | Status / Stato |
|---|---|---|
| M0 | Product baseline, requirements, and architecture / Baseline prodotto, requisiti e architettura | Approved / Approvata |
| M1 | Rust workspace, domain model, invariants, tests, and essential CI / Workspace Rust, modello dominio, invarianti, test e CI essenziale | Complete; promoted to development, testing, and main / Completata e promossa su development, testing e main |
| M1.7 | Project documentation and GitHub repository readiness / Documentazione di progetto e preparazione repository GitHub | Complete; all documents and templates promoted to development, testing, and main; authenticated chooser smoke test PASS / Completata; documenti e moduli promossi su development, testing e main; smoke test autenticato del selettore PASS |
| M2 | Operational layout engine / Motore di layout operativo | M2-T01–T04b complete on development; six required algorithms integrated by PR #39; post-merge CI PASS on Ubuntu, Debian and Fedora; F-02 assigned to M2-T05 / M2-T01–T04b completate su development; sei algoritmi obbligatori integrati con PR #39; CI post-merge PASS su Ubuntu, Debian e Fedora; F-02 assegnato a M2-T05 |
| M3 | X11/EWMH backend and Cinnamon integration / Backend X11/EWMH e integrazione Cinnamon | Not started / Non iniziata |
| M4 | Daemon, IPC, and coordination / Daemon, IPC e coordinamento | Not started / Non iniziata |
| M5 | Configuration, diagnostics, and CLI / Configurazione, diagnostica e CLI | Not started / Non iniziata |
| M6 | GTK4/Libadwaita GUI and tray / GUI GTK4/Libadwaita e tray | Not started / Non iniziata |
| M7 | System integration, hardening, and compatibility / Integrazione sistema, hardening e compatibilità | Not started / Non iniziata |
| M8 | Packaging, final audit, and v1 release / Packaging, audit finale e release v1 | Not started / Non iniziata |

## M1 — Domain and Rust workspace foundations

### M1.1 — Documentation baseline
- Architecture, requirements traceability, ADRs, and M1 acceptance plan.
- Completed with PR #8.

### M1.2 — Workspace and toolchain
- Modular Cargo workspace and Rust stable toolchain declaration.
- Completed with PR #9.

### M1.3 — Domain model
- Window, geometry, state, rule, floating-window, workspace, monitor, and profile domain types.
- Explicit invariants, validation, and atomic state transitions.
- No GTK, X11, D-Bus, or Tokio dependencies in the model.
- Completed with PR #9; test coverage extended in PR #12.

### M1.4 — Core and Layouts contracts
- Initial API boundaries and directional crate dependencies.
- No concrete layout algorithm or operational geometry application.
- Completed with PR #10; documentation reconciliation in PR #11.

### M1.5 — Tests and CI
- Unit and state-transition tests, contract validation, Debug/Release verification.
- CI on Ubuntu 24.04, Debian Stable, and Fedora.
- Completed with PR #12; PR run 47542673522 and post-merge run 47542894506 PASS.

### M1.6 — Audit and PR
- Cumulative audit of requirements, diff, dependencies, tests, and CI evidence.
- Post-merge documentation reconciliation.
- Completed with PR #13 and PR #14; audit and CI evidence recorded in docs/development/m1.6-audit.md.

## M1 exclusions

- Operational layout engine.
- X11/EWMH, XRandR, or Cinnamon backend.
- Daemon and event loop.
- Operational D-Bus or other IPC.
- Application GUI, tray, and CLI.
- Packaging and releases.
- Active plugins or complete plugin sandbox.
- Operational Wayland support.

## M1 acceptance criteria

1. Workspace builds in Debug and Release.
2. Domain model is independent of GTK, X11, D-Bus, and Tokio.
3. Main invariants are documented and tested.
4. Valid and invalid state transitions are tested, including transaction atomicity.
5. Crate boundaries are explicit and automatically verifiable.
6. CI and documentation match the actual code.
7. No component excluded from M1 is introduced.
8. Final audit has no unresolved blocking finding.

M1.1–M1.6 are complete. The cumulative audit is in docs/development/m1.6-audit.md. The baseline was promoted through PR #15 (development → testing), PR #16 (ancestry reconciliation), and PR #17 (testing → main). PR #17 post-merge CI run 47546177926 passed on Ubuntu 24.04, Debian Stable, and Fedora.

M1.1–M1.6 sono completate. L'audit cumulativo è in docs/development/m1.6-audit.md. La baseline è stata promossa tramite PR #15 (development → testing), PR #16 (riconciliazione ancestry) e PR #17 (testing → main). La CI post-merge PR #17, run 47546177926, è PASS su Ubuntu 24.04, Debian Stable e Fedora.

## M1.7 — Project documentation and GitHub readiness

### Scope
- Add the full GPL-3.0-or-later license text.
- Add contribution, support, security, and code-of-conduct policies.
- Add bilingual GitHub issue forms and a pull request template.
- Add English and Italian user documentation.
- Add a changelog without inventing a versioned release.
- Reconcile project status and requirement traceability.
- Prepare Private Vulnerability Reporting instructions, conditional on repository settings verification.

### Exclusions
- No application code, dependencies, runtime, packaging, or release automation.
- No activation or modification of repository security settings.
- No instructions for unavailable application components.

### Acceptance
1. All required project documents exist and are linked.
2. License text matches Cargo SPDX metadata.
3. Policies accurately describe the single-maintainer process.
4. Security policy never directs vulnerability reports to public issues.
5. Private Vulnerability Reporting is not described as active until verified in repository settings.
6. English and Italian user documentation accurately state current limitations.
7. GitHub forms and PR template render correctly.
8. README, roadmap, M1 plan, and traceability are consistent.
9. CI and final audit pass on the final PR head.

### Ambito
- Aggiungere il testo completo della licenza GPL-3.0-or-later.
- Aggiungere policy per contributi, supporto, sicurezza e codice di condotta.
- Aggiungere moduli GitHub Issue bilingui e template Pull Request.
- Aggiungere documentazione utente in italiano e inglese.
- Aggiungere un changelog senza inventare release versionate.
- Riconciliare README, roadmap, piano M1 e tracciabilità con lo stato effettivo dei branch.
- Preparare le istruzioni per Private Vulnerability Reporting, subordinandole alla verifica delle impostazioni repository.

### Esclusioni
- Nessun codice applicativo, dipendenza, runtime, packaging o automazione release.
- Nessuna attivazione o modifica delle impostazioni di sicurezza del repository.
- Nessuna istruzione d'installazione o uso per componenti non disponibili.

### Accettazione
1. Tutti i documenti previsti esistono e sono collegati.
2. Il testo della licenza corrisponde ai metadati SPDX di Cargo.
3. Le policy descrivono correttamente il processo con maintainer singolo.
4. La policy di sicurezza non indirizza mai le segnalazioni di vulnerabilità verso issue pubbliche.
5. Private Vulnerability Reporting non è dichiarato attivo prima della verifica delle impostazioni.
6. La documentazione utente italiana e inglese descrive correttamente i limiti attuali.
7. I moduli GitHub e il template PR vengono renderizzati correttamente.
8. README, roadmap, piano M1 e tracciabilità sono coerenti.
9. CI e audit finale sono PASS sull'HEAD finale della PR.

## M2 and later

M1.7 is accepted and its final closure has been propagated through development, testing, and main. M2 planning started on 2026-12-06. The implementation scope remains the operational, backend-independent layout engine and the Core required to use it. M2-T01 through M2-T04a are complete on `development`. PR #36 integrated the accepted per-window proportion contract; post-merge CI run [49325988485](https://github.com/D3M-Sudo/ktile/actions/runs/49325988485) passed on Ubuntu 24.04, Debian Stable, and Fedora. M2-T04b is complete on `development` through PR #39 (merge commit `c3c7dd01d0f92f903c4bad38602ba5a6ce711102`); post-merge CI run [50565128266](https://github.com/D3M-Sudo/ktile/actions/runs/50565128266) passed on Ubuntu 24.04, Debian Stable, and Fedora. F-01 is closed. F-02, the semantics of sticky-window ordering and desired state across workspace contexts, remains assigned to M2-T05. See [docs/development/m2-plan.md](docs/development/m2-plan.md) and [docs/development/m2-t04b-layout-algorithms-plan.md](docs/development/m2-t04b-layout-algorithms-plan.md).

## M2 e milestone successive

M1.7 è stata accettata e la sua chiusura finale è stata propagata su development, testing e main. La pianificazione di M2 è iniziata il 2026-12-06. L'ambito resta il motore di layout operativo, indipendente dal backend, e il Core necessario per utilizzarlo. M2-T01–T04a sono completate su `development`. La PR #36 ha integrato il contratto delle proporzioni per finestra; la CI post-merge run [49325988485](https://github.com/D3M-Sudo/ktile/actions/runs/49325988485) è passata su Ubuntu 24.04, Debian Stable e Fedora. M2-T04b è in implementazione su `feature/m2-t04b-layout-algorithms`; i sei comportamenti obbligatori e la registrazione Core sono implementati sul branch, con accettazione finale subordinata a CI e review. F-01 è chiuso. F-02, relativo alla semantica delle finestre sticky tra workspace, resta assegnato a M2-T05. Vedi [docs/development/m2-plan.md](docs/development/m2-plan.md) e [docs/development/m2-t04b-layout-algorithms-plan.md](docs/development/m2-t04b-layout-algorithms-plan.md).


## M1.7 final closure — 2026-12-05

M1.7 is complete. PR #18 introduced the project documentation, policies, license, user guide, and GitHub templates in `development`. PR #19 reconciled the issue-template configuration and project status. PR #20 promoted the result to `testing`; PR #21 promoted it to `main`.

Promotion evidence:
- `development`: `165ca8922bfe71f412e83ae3b42ecb73e6de06a4`.
- `testing`: `e897c622faa0f6ec5b235bc0c2743c5c3e041bcb`.
- `main`: `dfb306401c1ea1a83b1c61552601b3fdca2c5852`.
- All three branches have the same tree SHA: `a5dceb4fa177a7f75787b2cce9ef8af4e1cade90`.

Post-merge CI passed on Ubuntu 24.04, Debian Stable, and Fedora:
- development PR #18: [47554931193](https://github.com/D3M-Sudo/ktile/actions/runs/47554931193).
- development PR #19: [47558201677](https://github.com/D3M-Sudo/ktile/actions/runs/47558201677).
- testing PR #20: [47558728726](https://github.com/D3M-Sudo/ktile/actions/runs/47558728726).
- main PR #21: [47559029319](https://github.com/D3M-Sudo/ktile/actions/runs/47559029319).

The repository owner completed the authenticated issue-chooser smoke test and confirmed that Bug Report and Feature Request are available and Blank issue is absent. No issue was created or submitted. Private Vulnerability Reporting remains owner-confirmed / API-unverified.

M1.7 acceptance is complete. M2 implementation is in progress on `development`; M2-T01 through M2-T04b are complete. PR #36 integrated the per-window proportion contract and its post-merge CI passed on Ubuntu 24.04, Debian Stable, and Fedora. PR #39 integrated the six required Cortile-compatible behaviors and its post-merge CI passed on Ubuntu 24.04, Debian Stable, and Fedora. F-01 is closed; sticky-window cross-workspace semantics (F-02) remain scheduled for M2-T05.


## M2 — Operational layout engine

M2 implementation is in progress on `development`. The approved sequence is Core-first: M2-T01 through M2-T04b are complete. PR #36 implemented the accepted per-window proportion contract; post-merge CI run [49325988485](https://github.com/D3M-Sudo/ktile/actions/runs/49325988485) passed on Ubuntu 24.04, Debian Stable, and Fedora. PR #39 completed the six required Cortile-compatible behaviors; post-merge CI run [50565128266](https://github.com/D3M-Sudo/ktile/actions/runs/50565128266) passed on Ubuntu 24.04, Debian Stable, and Fedora. M2-T05 now hardens geometry, failure semantics and sticky-window cross-workspace policy (F-02).

The scope excludes X11/EWMH (M3), daemon and IPC (M4), GUI, tray, CLI, real-window geometry application, and Wayland operation. These boundaries prevent backend/runtime concerns from entering the layout engine.

M2-T01 established the authoritative functional capability matrix using approved product requirements and the upstream Cortile reference. M2-T02 audited and extended the typed Model/Layouts/Core contracts. M2-T03, M2-T04a and M2-T04b are complete on `development` (PR #39; post-merge CI PASS). The task sequence, acceptance criteria, baseline findings, and verification strategy are in [docs/development/m2-plan.md](docs/development/m2-plan.md) and [docs/development/m2-t04b-layout-algorithms-plan.md](docs/development/m2-t04b-layout-algorithms-plan.md).

### Final propagation evidence after M1.7 closure

- PR #22 closed M1.7 on `main`; PR CI run [47559635494](https://github.com/D3M-Sudo/ktile/actions/runs/47559635494) passed. A separate post-merge push run on `main` was not independently confirmed in the audit.
- PR #23 propagated the final closure to `testing`; PR CI run [47559881923](https://github.com/D3M-Sudo/ktile/actions/runs/47559881923) and post-merge run [47560068085](https://github.com/D3M-Sudo/ktile/actions/runs/47560068085) passed.
- PR #24 propagated the final closure to `development`; PR CI run [47560261621](https://github.com/D3M-Sudo/ktile/actions/runs/47560261621) and post-merge run [47560433558](https://github.com/D3M-Sudo/ktile/actions/runs/47560433558) passed.
- All three permanent branches have the same tree SHA recorded above; GitHub comparisons show zero changed files.
