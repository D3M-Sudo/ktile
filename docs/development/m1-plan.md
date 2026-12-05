# M1 — Piano di implementazione

- Stato: M1.1–M1.6 completate e integrate in `development`; promozione verso `testing` e `main` non ancora eseguita.
- Data baseline: 2026-12-04.
- Ultima baseline integrata: `4f3ca4e8c654a17e31212f897542c4a4bf7eb2e9` (merge PR #13).

## Obiettivo

Realizzare le fondazioni tecniche per il modello di dominio di Ktile: workspace Rust, modello completo, contratti iniziali tra crate, test e CI essenziale. M1 non realizza il motore di layout.

## Sequenza

| Task | Attività | Deliverable | Stato / gate |
|---|---|---|---|
| M1.1 | Baseline documentale e ADR | Architettura, requisiti, ADR, piano M1 | Completata; PR #8 integrata in development |
| M1.2 | Workspace e toolchain | Cargo workspace, rust-toolchain.toml | Completata; PR #9 integrata in development |
| M1.3 | Modello dominio | Tipi, stati, regole, finestre, geometrie, associazioni | Completata; PR #9 integrata; audit tecnico PASS |
| M1.4 | Contratti Core/Layouts | API minime e dipendenze direzionali | Completata; PR #10 integrata; audit e CI post-merge PASS |
| M1.5 | Test e CI | Test transizioni, validazione contratti e CI su Ubuntu/Debian/Fedora | Completata; PR #12 integrata; audit e CI PR/post-merge PASS |
| M1.6 | Audit e PR | Report audit, riconciliazione documentale e PR verso development | Completata; PR #13 integrata; audit e CI PR/post-merge PASS |

## Esclusioni

Non implementare in M1: motore operativo di layout, backend X11/EWMH, daemon, D-Bus operativo, GUI, tray, CLI applicativa, packaging, plugin attivi o backend Wayland operativo.

## Criteri di accettazione

1. Workspace compila in Debug e Release.
2. Il modello non dipende da GTK, X11, D-Bus o Tokio.
3. Le invarianti sono documentate e testate.
4. Le transizioni valide e non valide sono coperte.
5. Le dipendenze tra crate rispettano la direzione approvata.
6. CI e documentazione corrispondono al codice.
7. Nessun componente escluso è introdotto.
8. Audit finale senza finding bloccanti.

## Evidenze richieste

- Build Debug e Release.
- Output dei test.
- CI associata al commit della PR.
- Verifica confini crate e dipendenze.
- Audit del diff.
- Dichiarazione dei test desktop reali non applicabili a M1.

## Evidenze integrate

- PR #8: baseline documentale, integrata in `development`.
- PR #9: workspace e modello, merge commit `8a0d251b08d67e7d777bca898cbffbe2fc083b86`.
- PR #10: contratti Core/Layouts, merge commit `093d18b8c7c06107019a9f6a8d90fa4a9d5d7c2a`.
- PR #11: riconciliazione documentale M1.4, merge commit `1614c1d16ede75e49d58f34a1fcd1c5d2cd79cf3`.
- PR #12: test e CI, merge commit `2f98cf1dec7ad3589ccbf6ecfffb97ca2a1cd88d`; CI PR run 47542673522 e CI post-merge run 47542894506 PASS.
- PR #13: audit cumulativo e riconciliazione finale M1, merge commit `4f3ca4e8c654a17e31212f897542c4a4bf7eb2e9`; CI PR run 47543966364 e CI post-merge run 47544153337 PASS.

## Sequenza Git

Branch dedicati da `development`; PR verso `development`. Le promozioni successive verso `testing` e `main` sono PR separate e richiedono verifiche e autorizzazioni distinte.
