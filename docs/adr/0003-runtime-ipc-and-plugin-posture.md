# ADR-0003 — Runtime, IPC e postura plugin

- **Stato:** Accepted
- **Data:** 2026-12-04
- **Ambito:** processi e comunicazione

## Contesto

Il progetto richiede daemon, GUI e CLI indipendenti, comunicazione documentata e un futuro modello di estensione controllato.

## Decisione

- Architettura ibrida: daemon centrale, libreria condivisa e client indipendenti.
- Tokio nel servizio; GLib Main Context nella GUI, con confini espliciti.
- Contratto IPC indipendente dal trasporto; D-Bus è il primo trasporto tramite `zbus`.
- I plugin sono predisposti nell'architettura ma disabilitati nella v1.
- La direzione futura dei plugin è: processi esterni, API versionata, permessi per capacità, revoca e gestione dei crash.

## Alternative considerate

1. GUI e daemon nello stesso processo: scartata come architettura primaria per ridurre isolamento e indipendenza dei client.
2. D-Bus come API di dominio: scartata perché lega il contratto pubblico a un trasporto.
3. Plugin attivi nella v1: scartati per contenere superficie d'attacco e scope della prima release.

## Conseguenze

Il daemon è il punto di coordinamento. GUI e CLI restano client. La sandbox completa dei plugin non è un deliverable M1 o v1; prima di attivare plugin sarà necessaria una specifica di sicurezza dedicata.
