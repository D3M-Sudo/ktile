# ADR-0001 — Dominio indipendente e confini dei crate

- **Stato:** Accepted
- **Data:** 2026-12-04
- **Ambito:** architettura del software

## Contesto

Ktile deve supportare più backend e desktop nel tempo. Un modello legato a GTK, X11, D-Bus o a un runtime asincrono renderebbe costoso il riuso e la verifica delle politiche.

## Decisione

Adottare un Cargo workspace modulare. I primi confini di dominio sono:

- `ktile-model`: tipi, identità, geometrie, stati, regole e invarianti;
- `ktile-layouts`: contratti e modelli di layout;
- `ktile-core`: politiche e transizioni del dominio.

Il Core non dipende da GTK, X11, D-Bus o Tokio. I crate ulteriori saranno creati solo quando esiste una responsabilità autonoma e un confine API giustificato. Il workspace potrà includere crate backend, IPC, GUI, CLI, configurazione, plugin, diagnostica e integrazione sistema quando le milestone li introducono.

## Alternative considerate

1. Monolite Rust con moduli interni: più semplice all'inizio, ma meno efficace nel rendere verificabili i confini.
2. Un crate per ogni sottosistema fin dall'inizio: eccessiva frammentazione prima che esistano API e responsabilità concrete.
3. Dominio incorporato nel daemon: accoppiamento a runtime e orchestrazione.

## Conseguenze

- I confini tra crate sono verificabili in CI.
- Le API pubbliche devono essere minime.
- Il modello può essere testato senza display server o GUI.
- La struttura concreta resta incrementale e non deve contenere crate vuoti.
