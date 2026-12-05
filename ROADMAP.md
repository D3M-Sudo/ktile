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
| M1.7 | Project documentation and GitHub repository readiness / Documentazione di progetto e preparazione repository GitHub | Documentation merged; blank issues disabled; final chooser verification deferred until promotion to main / Documentazione integrata; issue vuote disabilitate; verifica finale del selettore rinviata alla promozione su main |
| M2 | Operational layout engine / Motore di layout operativo | Not started; blocked until M1.7 chooser verification passes after promotion to main / Non iniziata; bloccata fino al superamento della verifica del selettore M1.7 dopo la promozione su main |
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

M2 starts only after M1.7 is accepted and merged into development. Its implementation scope remains the operational layout engine, following the approved architecture and contracts. Later milestones retain their separate acceptance gates.

## M2 e milestone successive

M2 inizierà soltanto dopo l'accettazione e il merge di M1.7 in development. Il suo ambito resta il motore di layout operativo, in accordo con architettura e contratti approvati. Le milestone successive manterranno gate di accettazione separati.


## M1.7 post-merge status — 2026-12-05

PR #18 was merged into `development` with merge commit `567da885ddc8056473f4ebcbda4079d8828fa760`. Post-merge CI run [47554931193](https://github.com/D3M-Sudo/ktile/actions/runs/47554931193) passed on Ubuntu 24.04, Debian Stable, and Fedora.

The documentation, policy, license, traceability, and static GitHub-template checks are complete. GitHub's repository file preview recognizes the bug-report and feature-request form fields, and the pull request template's Markdown preview displays its headings and checkboxes. The owner-session screenshot shows that `/issues/new/choose` is accessible but lists only Blank issue and Report a security vulnerability. The forms are present on `development` but not on default branch `main`, so final chooser verification must wait until promotion. The owner approved disabling blank issues; the expected chooser after promotion is Bug Report, Feature Request, and private security reporting, with no Blank issue option. Private Vulnerability Reporting remains owner-confirmed; independent API verification is unavailable.

M2 remains blocked until that post-promotion UI check is completed. No M2 implementation has started.
