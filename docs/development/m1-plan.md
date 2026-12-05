# M1 — Implementation plan

- Status: M1.1–M1.6 complete and integrated; M1 promoted to testing and main.
- M1.7 project documentation and GitHub readiness are complete and promoted to development, testing, and main; authenticated issue-chooser smoke test PASS. M2 remains not started.
- Baseline date: 2026-12-04.
- M1.6 closure commit on development: c2ed0dd650bf84c0055100608956a86ea7c8eff5.

## Objective

Establish the technical foundations for Ktile's domain model: Rust workspace, complete model, initial crate contracts, tests, and essential CI. M1 does not implement the layout engine.

## Sequence

| Task | Activity | Deliverable | Status / gate |
|---|---|---|---|
| M1.1 | Documentation baseline and ADRs | Architecture, requirements, ADRs, M1 plan | Complete; PR #8 |
| M1.2 | Workspace and toolchain | Cargo workspace, rust-toolchain.toml | Complete; PR #9 |
| M1.3 | Domain model | Types, states, rules, windows, geometry, associations | Complete; PR #9; technical audit PASS |
| M1.4 | Core/Layouts contracts | Minimal APIs and directional dependencies | Complete; PR #10; audit and post-merge CI PASS |
| M1.5 | Tests and CI | Transition tests, contract validation, Ubuntu/Debian/Fedora CI | Complete; PR #12; audit and PR/post-merge CI PASS |
| M1.6 | Audit and PR | Audit report, documentation reconciliation, PR to development | Complete; PR #13/#14; cumulative audit and CI PASS |

## Exclusions

No operational layout engine, X11/EWMH backend, daemon, operational D-Bus, GUI, tray, application CLI, packaging, active plugins, or operational Wayland backend in M1.

## Acceptance criteria

1. Workspace builds in Debug and Release.
2. The model has no GTK, X11, D-Bus, or Tokio dependencies.
3. Main invariants are documented and tested.
4. Valid and invalid transitions are covered, including transaction atomicity.
5. Crate dependencies follow the approved direction and are checked in CI.
6. CI and documentation match the code.
7. No excluded component is introduced.
8. Final audit has no unresolved blocking finding.

## Integrated evidence

- PR #8: documentation baseline, merged into development.
- PR #9: workspace and model, squash merge 8a0d251b08d67e7d777bca898cbffbe2fc083b86.
- PR #10: Core/Layouts contracts, squash merge 093d18b8c7c06107019a9f6a8d90fa4a9d5d7c2a.
- PR #11: M1.4 documentation reconciliation, squash merge 1614c1d16ede75e49d58f34a1fcd1c5d2cd79cf3.
- PR #12: tests and CI, squash merge 2f98cf1dec7ad3589ccbf6ecfffb97ca2a1cd88d; PR run 47542673522 and post-merge run 47542894506 PASS.
- PR #13: cumulative audit and M1 reconciliation, squash merge 4f3ca4e8c654a17e31212f897542c4a4bf7eb2e9; PR run 47543966364 and post-merge run 47544153337 PASS.
- PR #14: post-merge M1.6 status reconciliation; PR run 47544517781 and post-merge run 47544929176 PASS.

## Promotion record

- PR #15 promoted development to testing using a squash merge; CI PR and post-merge PASS.
- PR #16 reconciled permanent-branch ancestry using a merge commit without changing the tree.
- PR #17 promoted testing to main using a merge commit; CI PR run 47545782069 and post-merge run 47546177926 PASS on Ubuntu 24.04, Debian Stable, and Fedora.
- The M1 tree is consistent across development, testing, and main.

## Next gate

M1.7 is not part of the original M1 technical implementation. It adds project and GitHub documentation before M2. See m1.7-project-documentation.md. M2 must not start until M1.7 is accepted.


## M1.7 final status

M1.7 is complete and promoted through all permanent branches. PR #18 added the documentation and GitHub policy baseline; PR #19 reconciled the issue configuration; PR #20 promoted development to testing; PR #21 promoted testing to main.

- development HEAD: `120e951713151a8c610e545e3ca8ae1a679737c9`.
- testing HEAD: `c55f375554df9ae8fa90e0c60b60ac1f997eba08`.
- main HEAD: `56b17447dd7b66212319b71eceb2304448a855d1`.
- Common tree: `60b3b62f95a18f10eea9a9ec52b7c49297bbeb4e`.
- Post-merge CI: runs 47558201677 (development), 47558728726 (testing), and 47559029319 (main), all PASS on Ubuntu 24.04, Debian Stable, and Fedora.
- Authenticated GitHub issue chooser: Bug Report and Feature Request available; Blank issue absent, confirmed by the repository owner. No issue was created or submitted.

M1.7 acceptance is complete. M2 has not started; its planning and implementation require a separate explicit user instruction.
