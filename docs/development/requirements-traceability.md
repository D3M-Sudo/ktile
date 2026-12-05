# Registro requisiti e tracciabilità

Stato: baseline approvata il 2026-12-04.
Uso: fonte di tracciabilità tra decisioni, requisiti, milestone ed evidenze.

## Requisiti architetturali e M1

| ID | Requisito | Verifica prevista | Stato |
|---|---|---|---|
| KTL-ARCH-001 | Core indipendente da GTK, X11, D-Bus e Tokio | Analisi dipendenze e controlli CI | Vincolo mantenuto |
| KTL-ARCH-002 | Workspace Cargo modulare con confini giustificati | Grafo dipendenze | KTL-M1-005 |
| KTL-ARCH-003 | Architettura ibrida: daemon, libreria condivisa e client indipendenti | Test contratti e processi | Da milestone successive |
| KTL-ARCH-004 | Tokio nel servizio e GLib Main Context nella GUI, con confini espliciti | Revisione architetturale e test | Da milestone successive |
| KTL-ARCH-005 | API backend multi-desktop; X11/EWMH iniziale e adapter Cinnamon dove necessario | Test backend e matrice compatibilità | Da milestone backend |
| KTL-ARCH-006 | D-Bus dietro un contratto IPC indipendente dal trasporto | Test contratto e adapter | Da milestone IPC |
| KTL-ARCH-007 | Plugin predisposti ma disabilitati nella v1 | Audit configurazione e superficie esposta | Da milestone plugin |
| KTL-ARCH-008 | Rilevare capacità e disabilitare selettivamente funzioni non supportate | Test capability matrix | Da milestone backend |
| KTL-ARCH-009 | Wayland predisposto ma non operativo nella v1 | Verifica scope release | Vincolo di release |
| KTL-M1-001 | Workspace Rust modulare e toolchain dichiarata | Build Debug/Release | Implementato; CI post-merge PASS |
| KTL-M1-002 | Modello dominio completo per finestre, geometrie, stati, regole, flottanti, workspace e monitor | Revisione specifica e test | Implementato; audit PASS |
| KTL-M1-003 | Invarianti esplicite e testate | Unit test | Implementato; audit PASS |
| KTL-M1-004 | Transizioni di stato valide e non valide testate | Unit test | Implementato; audit PASS |
| KTL-M1-005 | Confini tra model, layouts e core verificabili | Grafo dipendenze e controlli CI | Implementati in M1.4; CI e audit in corso |
| KTL-M1-006 | CI essenziale coerente con lo scope effettivo | Run GitHub Actions | Controllo dipendenze aggiunto in M1.4 |
| KTL-M1-007 | Nessun motore di layout operativo o backend desktop in M1 | Audit del diff e dipendenze | Vincolo mantenuto; audit M1.4 richiesto |

## Evidenza M1.2/M1.3

Il report docs/development/m1.2-m1.3-audit.md registra l'audit tecnico della PR #9 e i finding KT-01–KT-08. La PR #9 è stata integrata in development con squash merge; la CI post-merge è PASS.

## Evidenza M1.4

La specifica dei contratti è in docs/development/m1.4-contracts.md. Lo stato passa a verificato soltanto dopo CI e audit sul commit della PR.

## Regole di manutenzione

- Ogni nuovo requisito riceve un ID stabile.
- Ogni requisito modificato deve aggiornare origine, verifica e milestone.
- Una decisione non è considerata implementata perché compare nel registro.
- Lo stato passa a verificato solo quando esiste un'evidenza riproducibile associata al commit.
- Le decisioni storiche non presenti nel riepilogo completo non devono essere ricostruite per supposizione; si aggiungono solo dopo recupero della fonte primaria.
