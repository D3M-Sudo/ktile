# ADR-0002 — Strategia backend desktop

- **Stato:** Accepted
- **Data:** 2026-12-04
- **Ambito:** integrazione desktop

## Contesto

Cinnamon/Muffin è il desktop primario iniziale, ma Ktile deve poter evolvere verso altri ambienti e verso Wayland. Un accoppiamento esclusivo a API interne del window manager sarebbe fragile.

## Decisione

- X11/EWMH è il backend operativo iniziale.
- `x11rb` è la libreria X11 iniziale; XRandR è usato per il rilevamento dei monitor.
- EWMH è l'interfaccia primaria verso i window manager X11.
- Un adapter Cinnamon/XApp può integrare capacità specifiche quando necessario.
- Mutter, KWin e altri window manager selezionati fanno parte della matrice di compatibilità.
- Le capacità vengono rilevate; le funzioni non supportate sono disabilitate selettivamente.
- Wayland è predisposto a livello architetturale, ma non deve essere operativo per la v1.

## Alternative considerate

1. Dipendenza diretta da API interne Muffin: scartata per fragilità e portabilità.
2. Solo EWMH senza adapter: non copre le integrazioni desktop specifiche approvate.
3. Implementare X11 e Wayland insieme: aumenta il rischio prima di stabilizzare il dominio e la v1.

## Conseguenze

La compatibilità reale deve essere provata su desktop e window manager effettivi. I test virtuali X11 coprono solo una parte del comportamento e non sostituiscono le verifiche manuali Cinnamon/Muffin.
