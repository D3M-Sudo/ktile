# Ktile — panoramica architetturale

## Contesto

Ktile è un'applicazione desktop per il tiling delle finestre. Cinnamon è il desktop primario iniziale; il backend X11/EWMH è il primo backend operativo. L'architettura deve consentire backend e desktop differenti senza contaminare il dominio.

## Vista a componenti

```text
             +-------------------------+
             |       GUI GTK4          |
             |       CLI client        |
             +------------+------------+
                          |
                    IPC contract
                          |
                  D-Bus adapter (v1)
                          |
             +------------v------------+
             |       Ktile daemon      |
             | lifecycle / orchestration|
             +---+------------------+--+
                 |                  |
          domain/core          backend API
                 |                  |
       +---------v-------+   +------v---------+
       | model / layouts |   | X11/EWMH       |
       | core policies   |   | x11rb / RandR  |
       +-----------------+   +------+---------+
                                    |
                              X11 window manager
                           Muffin / Mutter / KWin
```

La vista è concettuale. Non implica che tutti i componenti siano già implementati né definisce prematuramente ogni crate.

## Responsabilità

| Componente | Responsabilità | Non deve |
|---|---|---|
| Model | Tipi, identità, stati e invarianti | Accedere a I/O o runtime |
| Layouts | Contratti e modelli di layout | Dipendere dal backend |
| Core | Politiche e transizioni | Conoscere GTK o protocollo display |
| Backend API | Contratti desktop e capacità | Esportare dettagli X11 nel dominio |
| X11 backend | Tradurre tra modello e X11/EWMH | Diventare la fonte della policy di dominio |
| Cinnamon adapter | Estensioni specifiche motivate | Dipendere da API interne instabili di Muffin |
| IPC contract | Operazioni e messaggi pubblici | Essere definito dal solo D-Bus |
| D-Bus adapter | Trasporto IPC iniziale | Contenere logica di dominio |
| Daemon | Ciclo di vita e coordinamento | Duplicare policy di GUI/CLI |
| GUI / CLI | Presentazione e invocazione | Implementare logica di dominio duplicata |
| TrayProvider | Astrazione e provider tray | Essere legato alla GUI |

## Runtime

Il servizio usa Tokio. La GUI usa GLib Main Context. I due runtime non condividono implicitamente il controllo dell'esecuzione: la comunicazione passa attraverso API e confini asincroni espliciti. La scelta dei meccanismi di bridging è un dettaglio di implementazione da validare quando GUI e daemon saranno introdotti.

## Backend e capacità

EWMH è il contratto iniziale per X11. `x11rb` è la libreria di accesso X11 e XRandR fornisce informazioni sui monitor. Un adapter Cinnamon/XApp è ammesso quando serve una capacità non coperta in modo sufficiente da EWMH. Le capacità vengono rilevate e le funzioni non disponibili sono disabilitate in modo selettivo.

## Tray

L'interfaccia `TrayProvider` separa il tray dal toolkit GUI. Il provider primario su Cinnamon è XAppStatusIcon; StatusNotifierItem è l'alternativa prevista. GTK4 non è trattato come fornitore diretto di una status icon.

## Plugin

Nella v1 i plugin non sono attivi. L'architettura futura deve prevedere processi separati, API versionata, permessi espliciti, revoca e limiti operativi. Nessun accesso diretto al display è concesso ai plugin.

## Verifiche

La CI può verificare build, test e contratti software. La compatibilità con Muffin e gli altri window manager richiede test reali in ambienti desktop appropriati. Un server X virtuale non è prova sufficiente di compatibilità Cinnamon.
