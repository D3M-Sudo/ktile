# M1 — Piano di implementazione

- **Stato:** M1.1 completata; M1.2 e M1.3 implementate in branch, in attesa di verifica.
- **Data baseline:** 2026-12-04.

## Obiettivo

Realizzare le fondazioni tecniche per il modello di dominio di Ktile: workspace Rust, modello completo, invarianti, contratti iniziali tra crate, test e CI essenziale. M1 non realizza il motore di layout.

## Sequenza

| Task | Attività | Deliverable | Stato / gate |
|---|---|---|---|
| M1.1 | Baseline documentale e ADR | Architettura, requisiti, ADR, piano M1 | Completata; PR #8 integrata in development |
| M1.2 | Workspace e toolchain | Cargo workspace, `rust-toolchain.toml` | Implementata; build Debug/Release verificate dalla CI finale |
| M1.3 | Modello dominio | Tipi, stati, regole, finestre, geometrie, associazioni | Implementata; invarianti e test verificati dalla CI finale |
| M1.4 | Contratti Core/Layouts | API minime e dipendenze direzionali | Pianificata |
| M1.5 | Test e CI | Unit test, test transizioni, workflow essenziale | CI completa per formattazione, Clippy, test e build Debug/Release; audit M1.6 in corso |
| M1.6 | Audit e PR | Report audit e PR verso development | In corso |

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

## Sequenza Git

Branch dedicati da `development`; PR verso `development`. Le promozioni successive verso `testing` e `main` sono PR separate e richiedono verifiche e autorizzazioni distinte.
