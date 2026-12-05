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

| Milestone | Objective | Status |
|---|---|---|
| M0 | Product baseline, requirements, and architecture | Approved |
| M1 | Rust workspace, domain model, invariants, tests, and essential CI | Complete; promoted to development, testing, and main |
| M1.7 | Project documentation and GitHub repository readiness | In progress; dedicated PR targets development |
| M2 | Operational layout engine | Not started; blocked until M1.7 acceptance |
| M3 | X11/EWMH backend and Cinnamon integration | Not started |
| M4 | Daemon, IPC, and coordination | Not started |
| M5 | Configuration, diagnostics, and CLI | Not started |
| M6 | GTK4/Libadwaita GUI and tray | Not started |
| M7 | System integration, hardening, and compatibility | Not started |
| M8 | Packaging, final audit, and v1 release | Not started |

## M1 — Domain and Rust workspace foundations

M1.1–M1.6 are complete. The cumulative audit is recorded in docs/development/m1.6-audit.md. The baseline was promoted through PR #15 (development → testing), PR #16 (ancestry reconciliation), and PR #17 (testing → main). PR #17 post-merge CI run 47546177926 passed on Ubuntu 24.04, Debian Stable, and Fedora.

M1.1–M1.6 sono completate. L'audit cumulativo è in docs/development/m1.6-audit.md. La baseline è stata promossa tramite PR #15 (development → testing), PR #16 (riconciliazione ancestry) e PR #17 (testing → main). La CI post-merge PR #17, run 47546177926, è PASS su Ubuntu 24.04, Debian Stable e Fedora.

## M1.7 — Project documentation and GitHub readiness

### Scope
- Add the full GPL-3.0-or-later license text.
- Add contribution, support, security, and code-of-conduct policies.
- Add bilingual GitHub issue forms and a pull request template.
- Add English and Italian user documentation.
- Add a changelog without inventing a versioned release.
- Reconcile README, roadmap, M1 plan, and traceability with the actual branch state.
- Prepare Private Vulnerability Reporting instructions, conditional on repository settings verification.

### Exclusions
- No application code, dependencies, runtime, packaging, or release automation.
- No activation or modification of repository security settings in this milestone.
- No installation or usage instructions for unavailable application components.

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

## M2 and later

M2 starts only after M1.7 is accepted and merged into development. Its implementation scope remains the operational layout engine, following the approved architecture and contracts. Later milestones retain their separate acceptance gates.
