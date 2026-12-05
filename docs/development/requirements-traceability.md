# Registro requisiti e tracciabilità

**Stato:** baseline approvata il 2026-12-04.  
**Uso:** fonte di tracciabilità tra decisioni, requisiti, milestone ed evidenze.

## Requisiti di prodotto

| ID | Requisito | Origine / decisione | Verifica prevista |
|---|---|---|---|
| KTL-PROD-001 | Parità funzionale con Cortile come obiettivo della v1, con miglioramenti approvati | Discovery prodotto | Matrice funzionale comparativa e test di accettazione |
| KTL-PROD-002 | Cinnamon è il desktop primario iniziale | Discovery prodotto | Test manuali su Cinnamon/Muffin reale |
| KTL-PROD-003 | GUI completa per dashboard, workspace, monitor, regole, layout, profili e impostazioni | Discovery prodotto | Test funzionali GUI |
| KTL-PROD-004 | Configurazione TOML, GUI, profili e import/export | Discovery prodotto | Test parsing, validazione, migrazioni e GUI |
| KTL-PROD-005 | Modalità automatica e manuale selezionabili | Discovery prodotto | Test funzionali end-to-end |
| KTL-PROD-006 | Scorciatoie, tray, drag & drop e hot corners fanno parte della direzione funzionale approvata | Discovery prodotto | Verifica per capacità e desktop |
| KTL-PROD-007 | Supporto finestre flottanti, esclusioni e gestione completa delle finestre speciali | Discovery prodotto | Matrice regole e test backend |
| KTL-PROD-008 | Workspace e monitor hanno configurazioni indipendenti e sincronizzabili | Discovery prodotto | Test multi-workspace/multi-monitor |
| KTL-PROD-009 | Accessibilità da tastiera e screen reader; temi chiaro/scuro | Discovery prodotto | Audit accessibilità e test GUI |
| KTL-PROD-010 | Interfaccia e documentazione in inglese e italiano | Discovery prodotto | Verifica cataloghi e documentazione |
| KTL-PROD-011 | GPL-3.0-or-later; stable e prerelease | Decisioni 37B, 42B | Audit licenza e release |
| KTL-PROD-012 | GitHub Releases è il canale di distribuzione iniziale | Decisione 73A | Verifica processo release |

## Requisiti architetturali

| ID | Requisito | Origine / decisione | Verifica prevista |
|---|---|---|---|
| KTL-ARCH-001 | Core indipendente da GTK, X11, D-Bus e Tokio | Decisioni 50–55; ADR-0001 | Analisi dipendenze e controlli CI |
| KTL-ARCH-002 | Workspace Cargo modulare; crate creati solo con confini giustificati | Decisioni 51, 74, 77; ADR-0001 | Grafo dipendenze |
| KTL-ARCH-003 | Architettura ibrida: daemon, libreria condivisa e client indipendenti | Decisione 50; ADR-0003 | Test contratti e processi |
| KTL-ARCH-004 | Tokio nel servizio e GLib Main Context nella GUI, con confini espliciti | Decisione 52; ADR-0003 | Revisione architetturale e test |
| KTL-ARCH-005 | API backend multi-desktop; X11/EWMH iniziale e adapter Cinnamon dove necessario | Decisioni 53, 82; ADR-0002 | Test backend e matrice compatibilità |
| KTL-ARCH-006 | D-Bus iniziale dietro un contratto IPC indipendente dal trasporto | Decisione 54; ADR-0003 | Test contratto e adapter |
| KTL-ARCH-007 | Plugin esterni predisposti ma disabilitati nella v1 | Decisioni 55, 83; ADR-0003 | Audit configurazione e superficie esposta |
| KTL-ARCH-008 | Rilevare capacità e disabilitare selettivamente funzioni non supportate | Decisione 47 | Test capability matrix |
| KTL-ARCH-009 | Wayland predisposto ma non operativo nella v1 | Decisione 48B | Verifica scope release |

## Requisiti piattaforma e distribuzione

| ID | Requisito | Origine / decisione | Verifica prevista |
|---|---|---|---|
| KTL-PLAT-001 | Debian/Ubuntu con DE EWMH/X11 come base di compatibilità iniziale | Decisione 24C | CI e test reali selezionati |
| KTL-PLAT-002 | CI su Ubuntu LTS, Debian Stable e Fedora | Decisione 63C | Matrice GitHub Actions |
| KTL-PLAT-003 | Matrice EWMH con Muffin, Mutter, KWin e altri WM selezionati | Decisione 45C | Report compatibilità |
| KTL-PLAT-004 | DEB e AppImage stabili; Flatpak sperimentale | Decisioni 67, 81C | Installazione, aggiornamento e rimozione |
| KTL-PLAT-005 | Flatpak non è stabile finché la compatibilità non è dimostrata | Decisione 81C | Evidenze sandbox e test funzionali |
| KTL-PLAT-006 | Rust stable corrente dichiarata in `rust-toolchain.toml` | Decisione 88B | Toolchain installata da CI |

## Requisiti di qualità e processo

| ID | Requisito | Origine / decisione | Verifica prevista |
|---|---|---|---|
| KTL-QUAL-001 | Test unitari e di transizione del Core | Decisione 56B | Suite automatica |
| KTL-QUAL-002 | Test X11 mock/integrati in ambiente virtuale | Decisione 57B | Suite d'integrazione |
| KTL-QUAL-003 | Fault injection e stress su errori, crash, disconnessioni e hotplug | Decisione 59D | Test dedicati per milestone |
| KTL-QUAL-004 | Soglie di qualità differenziate per componente | Decisione 60D | Policy test documentata |
| KTL-QUAL-005 | Audit sicurezza, dipendenze, licenze, SBOM e segreti in CI | Decisione 65D | Report CI nelle milestone di hardening/supply-chain; non è un gate implementato in M1.5 |
| KTL-QUAL-006 | Build Debug e Release | Decisione 64B | CI |
| KTL-QUAL-007 | Test Cinnamon/Muffin reali non sostituibili da test virtuali | Decisione 57B e baseline desktop | Evidenze manuali registrate nelle milestone desktop |
| KTL-QUAL-008 | Migrazioni versionate, backup e rollback; non eliminare dati utente senza consenso | Decisioni 78C e 72D | Test migrazione e rollback |
| KTL-PROC-001 | Branch dedicati e flusso feature → development → testing → main | Decisioni 87C, 92A | Audit PR e confronti commit |
| KTL-PROC-002 | Audit prima di ogni PR e verifica dopo il merge | Decisione 90B | Report audit e post-merge |
| KTL-PROC-003 | Processo compatibile con maintainer singolo | Vincolo operativo approvato | Nessun gate che richiede secondo reviewer |

## Requisiti M1

| ID | Requisito | Verifica | Stato |
|---|---|---|---|
| KTL-M1-001 | Workspace Rust modulare e toolchain dichiarata | Build Debug/Release | PASS; PR #9 integrata; CI post-merge PASS |
| KTL-M1-002 | Modello dominio completo per finestre, geometrie, stati, regole, flottanti, workspace e monitor | Revisione specifica e test | PASS; audit tecnico M1.2/M1.3 |
| KTL-M1-003 | Invarianti esplicite e testate | Unit test | PASS; copertura M1.5 estesa; audit e CI PASS |
| KTL-M1-004 | Transizioni di stato valide e non valide testate | Unit test | PASS; casi Tiled/Floating e atomicità ampliati in M1.5 |
| KTL-M1-005 | Confini tra model, layouts e core verificabili | Grafo dipendenze e controlli CI | PASS; implementati in M1.4 e verificati da CI |
| KTL-M1-006 | CI essenziale coerente con lo scope effettivo | Run GitHub Actions su Ubuntu, Debian e Fedora | PASS; CI PR run 47542673522 e CI post-merge run 47542894506 |
| KTL-M1-007 | Nessun motore di layout operativo o backend desktop in M1 | Audit del diff e dipendenze | PASS; audit cumulativo M1.6 |

## Evidenza audit M1.2/M1.3

Il report `docs/development/m1.2-m1.3-audit.md` registra l'audit tecnico della PR #9 e i finding KT-01–KT-08. La PR #9 è stata integrata in `development` con squash commit `8a0d251b08d67e7d777bca898cbffbe2fc083b86`; la CI post-merge è PASS.

## Evidenza M1.4

La specifica dei contratti è in `docs/development/m1.4-contracts.md`; l'audit è registrato in `docs/development/m1.4-audit.md`. La PR #10 è stata integrata in `development` con squash commit `093d18b8c7c06107019a9f6a8d90fa4a9d5d7c2a`. Audit tecnico PASS; CI sul codice, sul HEAD finale della PR e post-merge PASS (run 47535643171, 47535649824, 47537960082 e 47538373228).

## Evidenza M1.5

L'audit tecnico è registrato in `docs/development/m1.5-audit.md`. PR #12 è stata integrata in `development` con squash commit `2f98cf1dec7ad3589ccbf6ecfffb97ca2a1cd88d`. CI PR run 47542673522 e CI post-merge run 47542894506: Ubuntu 24.04, Debian Stable e Fedora PASS. La suite contiene 32 test unitari, eseguiti in Debug e Release; doctest, Clippy, rustfmt, controllo dipendenze e build Debug/Release sono PASS.

## Evidenza M1.6

L'audit cumulativo e la riconciliazione documentale sono registrati in `docs/development/m1.6-audit.md`. La PR #13 è stata integrata in `development` con squash commit `4f3ca4e8c654a17e31212f897542c4a4bf7eb2e9`. CI PR run 47543966364 e CI post-merge run 47544153337: PASS su Ubuntu 24.04, Debian Stable e Fedora. M1.6 è completata in `development`; le promozioni verso `testing` e `main` restano gate separati.

## Regole di manutenzione

- Ogni nuovo requisito riceve un ID stabile.
- Ogni requisito modificato deve aggiornare origine, verifica e milestone.
- Una decisione non è considerata implementata perché compare in questo registro.
- Lo stato passa a verificato solo quando esiste un'evidenza riproducibile associata al commit.
- Le decisioni storiche non presenti nel riepilogo completo non devono essere ricostruite per supposizione; si aggiungono solo dopo recupero della fonte primaria.


## Project documentation and GitHub requirements

| ID | Requirement | Origin | Verification |
|---|---|---|---|
| KTL-DOC-001 | Full LICENSE text matches GPL-3.0-or-later metadata | Decision 37B | SPDX/license text and Cargo manifest review |
| KTL-DOC-002 | User documentation is available in English and Italian and distinguishes implemented from planned behavior | KTL-PROD-010 | Bilingual content review |
| KTL-DOC-003 | Contribution and support instructions follow the approved single-maintainer Git flow | Decisions 87C, 90B, 92A | Policy review |
| KTL-DOC-004 | Security policy prohibits public vulnerability disclosure and conditions private reporting on verified GitHub settings | M1.7 policy decision | Security policy and repository settings verification |
| KTL-DOC-005 | Code of conduct defines expected behavior and a realistic reporting route | M1.7 | Policy review |
| KTL-DOC-006 | Changelog records unreleased changes without inventing releases | M1.7 | Changelog review |
| KTL-GH-001 | Issue forms and PR template guide reproducible reports and evidence | M1.7 | GitHub form rendering and PR review |

## M1.7 requirements

| ID | Requirement | Verification | Status |
|---|---|---|---|
| KTL-M1.7-001 | Project and GitHub documentation baseline is complete | PR #18 merged; post-merge content and policy audit | PASS — documentation baseline merged; overall M1.7 acceptance retains UI gate |
| KTL-M1.7-002 | Private vulnerability reporting is documented and owner-confirmed as enabled | SECURITY.md; owner confirmation 2026-12-05; independent API read unavailable | OWNER CONFIRMED / API UNVERIFIED |
| KTL-M1.7-003 | Bilingual user documentation accurately describes current project state | Post-merge content review | PASS |
| KTL-M1.7-004 | GitHub issue and PR templates are usable | YAML validation PASS; GitHub file preview displays issue-form fields and PR-template Markdown; blank issues disabled; verify chooser contents after promotion to default branch `main` | PARTIAL — final chooser verification deferred until promotion |
| KTL-M1.7-005 | Project status and branch promotion history are accurate | Cross-document review of PR #19 final head; CI run 47557554587 PASS on the current PR head; merge pending | PASS — reconciliation complete; merge pending |

## M1.7 evidence

Scope and acceptance criteria: docs/development/m1.7-project-documentation.md. PR #18 was merged into development with merge commit 567da885ddc8056473f4ebcbda4079d8828fa760. Post-merge CI run 47554931193 passed on Ubuntu 24.04, Debian Stable, and Fedora. Static checks and file-preview rendering passed. The owner-session chooser screenshot showed only Blank issue and private security reporting because the issue-form files are not yet present on default branch `main`; blank issues are now disabled in the reconciliation branch. Final chooser verification is deferred until promotion to `main`.

## Requisiti di documentazione di progetto e GitHub

| ID | Requisito | Origine | Verifica |
|---|---|---|---|
| KTL-DOC-001 | Il testo completo di LICENSE corrisponde ai metadati GPL-3.0-or-later | Decisione 37B | Revisione testo SPDX e manifest Cargo |
| KTL-DOC-002 | La documentazione utente è disponibile in inglese e italiano e distingue comportamento implementato e pianificato | KTL-PROD-010 | Revisione bilingue |
| KTL-DOC-003 | Le istruzioni per contribuire e ricevere supporto rispettano il flusso Git con maintainer singolo | Decisioni 87C, 90B, 92A | Revisione policy |
| KTL-DOC-004 | La policy di sicurezza vieta la divulgazione pubblica e subordina la segnalazione privata alle impostazioni GitHub verificate | Decisione policy M1.7 | Revisione SECURITY.md e verifica impostazioni repository |
| KTL-DOC-005 | Il codice di condotta definisce comportamenti attesi e un canale realistico di segnalazione | M1.7 | Revisione policy |
| KTL-DOC-006 | Il changelog registra le modifiche non rilasciate senza inventare release | M1.7 | Revisione changelog |
| KTL-GH-001 | I moduli Issue e il template PR guidano segnalazioni riproducibili e verifiche basate su evidenze | M1.7 | Validazione YAML e revisione template |

## Requisiti M1.7

| ID | Requisito | Verifica | Stato |
|---|---|---|---|
| KTL-M1.7-001 | La baseline di documentazione di progetto e GitHub è completa | PR #18 integrata; audit post-merge di contenuti e policy | PASS — baseline documentale integrata; accettazione complessiva M1.7 conserva il gate UI |
| KTL-M1.7-002 | La policy documenta la segnalazione privata e il proprietario conferma l'attivazione | SECURITY.md; conferma proprietario 2026-12-05; lettura API indipendente non disponibile | OWNER CONFIRMED / API NON VERIFICABILE |
| KTL-M1.7-003 | La documentazione utente bilingue descrive correttamente lo stato attuale | Revisione contenuti post-merge | PASS |
| KTL-M1.7-004 | I moduli GitHub Issue e il template PR sono utilizzabili | Sintassi YAML PASS; anteprima GitHub mostra i campi dei moduli Issue e il Markdown del template PR; issue vuote disabilitate; verificare il selettore dopo la promozione sul branch predefinito `main` | PARZIALE — verifica finale del selettore rinviata alla promozione |
| KTL-M1.7-005 | Stato del progetto e promozione dei branch sono descritti correttamente | Revisione incrociata dell'HEAD finale della PR #19; CI run 47557554587 PASS sull'HEAD corrente della PR; merge in attesa | PASS — riconciliazione completata; merge in attesa |

## Evidenze M1.7

Ambito e criteri di accettazione: docs/development/m1.7-project-documentation.md. PR #18 è stata integrata in development con merge commit 567da885ddc8056473f4ebcbda4079d8828fa760. La CI post-merge 47554931193 è PASS su Ubuntu 24.04, Debian Stable e Fedora. I controlli statici e l'anteprima dei moduli sono PASS. La schermata autenticata del selettore mostra soltanto issue vuota e segnalazione privata di sicurezza perché i moduli non sono ancora presenti sul branch predefinito `main`; le issue vuote sono ora disabilitate nel branch di riconciliazione. La verifica finale del selettore è rinviata alla promozione su `main`. L'attivazione di Private Vulnerability Reporting è confermata dal proprietario il 2026-12-05; l'API non consente una verifica indipendente.
