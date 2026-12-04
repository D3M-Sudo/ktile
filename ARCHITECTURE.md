# Architettura Ktile

**Stato:** baseline approvata; non ancora implementata integralmente.  
**Ultimo aggiornamento:** 2026-12-04.

Questo documento è la sintesi normativa dell'architettura. I dettagli e le motivazioni sono nei documenti sotto `docs/architecture/` e `docs/adr/`.

## 1. Obiettivo architetturale

Ktile è un tiler desktop Linux ispirato funzionalmente a Cortile, con parità funzionale come obiettivo della prima versione e miglioramenti moderni. Cinnamon è il desktop primario iniziale; X11/EWMH è il primo backend operativo. Il sistema deve poter evolvere verso altri desktop e Wayland senza accoppiare il dominio a un window manager specifico.

Ktile è un'applicazione utente che coopera con il window manager presente. Non lo sostituisce e non implementa un compositor.

## 2. Stack e decisioni principali

| Area | Baseline |
|---|---|
| Linguaggio | Rust stable corrente, fissata tramite `rust-toolchain.toml` |
| Workspace | Cargo workspace modulare |
| GUI | GTK4 + Libadwaita |
| Runtime servizio | Tokio |
| Runtime GUI | GLib Main Context |
| IPC | Contratto indipendente dal trasporto; D-Bus iniziale tramite `zbus` |
| Configurazione | TOML versionato, migrazioni esplicite |
| Backend iniziale | X11/EWMH tramite `x11rb`, con XRandR |
| Desktop primario | Cinnamon/Muffin; EWMH come interfaccia primaria |
| Tray | Provider indipendente: XAppStatusIcon su Cinnamon, StatusNotifierItem come alternativa |
| Plugin | API e infrastruttura predisposte; disabilitati nella v1 |
| Distribuzione | GitHub Releases; DEB e AppImage stabili; Flatpak sperimentale |

Le librerie e le versioni effettive devono essere rivalutate durante l'implementazione rispetto alla toolchain e alle piattaforme supportate. Le scelte di stack non autorizzano a introdurre dipendenze in anticipo rispetto alla milestone.

## 3. Componenti logici

- **ktile-model** — tipi del dominio, identificatori, geometrie, stati, regole e valori validati. Nessuna dipendenza da GTK, X11, D-Bus o Tokio.
- **ktile-layouts** — contratti e modelli dei layout. In M1 non contiene un motore operativo.
- **ktile-core** — politiche e transizioni del dominio, indipendenti dall'I/O. In M1 si definiscono confini e contratti minimi, senza orchestrazione runtime o calcolo operativo dei layout.
- **Backend API** — contratti per capacità e operazioni desktop.
- **Backend X11** — adapter X11/EWMH con `x11rb` e XRandR.
- **Adapter Cinnamon** — integrazioni specifiche, ad esempio XApp, soltanto dove EWMH non è sufficiente e con test mirati.
- **IPC API** — interfaccia indipendente dal trasporto; D-Bus è la prima implementazione.
- **Configuration** — parsing, validazione, versionamento e migrazioni TOML.
- **Diagnostics** — logging, stato diagnostico e report degli errori.
- **System integration** — avvio utente, unità systemd user opzionale e integrazione desktop.
- **Daemon** — servizio centrale, coordinatore del ciclo di vita e delle richieste.
- **GUI** — dashboard e interfacce per workspace, monitor, regole, layout, profili e impostazioni.
- **CLI** — client indipendente per comandi, automazione e diagnostica.
- **TrayProvider** — astrazione indipendente dalla GUI per le implementazioni di tray supportate.

## 4. Dipendenze e confini

1. Il dominio non dipende da toolkit grafici, server display, trasporti IPC o runtime asincroni.
2. I backend implementano contratti definiti a livello superiore; non dettano il modello del dominio.
3. Il daemon orchestra i componenti e possiede il ciclo di vita del servizio.
4. GUI e CLI sono client; non duplicano la logica di dominio.
5. Il trasporto D-Bus non è il contratto IPC: è un adapter.
6. Il provider tray non è incorporato nella GUI.
7. Le dipendenze tra crate sono direzionali e controllate; le API pubbliche sono minime.
8. Le capacità non disponibili sono rilevate e le funzioni dipendenti sono disabilitate in modo selettivo e dichiarato.

## 5. Modello di dominio

Il primo modello comprende almeno:

- identità stabili per finestre, workspace, monitor, profili e regole;
- geometria e dimensioni, con tipi che rendono espliciti i vincoli;
- stato della finestra e stato di tiling;
- finestre flottanti e motivi di esclusione;
- regole e ambito di applicazione;
- associazione tra finestre, workspace e monitor;
- configurazione e preferenze di layout;
- capacità desktop necessarie per descrivere le funzionalità disponibili.

Le invarianti devono essere esplicite, documentate e testate. Le transizioni devono rifiutare o rappresentare gli stati non validi senza dipendere da I/O. La specifica dettagliata del modello è un deliverable M1 e precede la sua implementazione.

## 6. Sequenza di realizzazione

1. Fondazioni documentali, requisiti e ADR.
2. Workspace Rust e toolchain.
3. Modello dominio completo.
4. Contratti iniziali per layouts e core.
5. Test, controlli architetturali e CI essenziale.
6. Backend X11 e integrazione desktop.
7. Daemon e IPC.
8. Configurazione e diagnostica.
9. GUI e tray.
10. CLI e integrazione di sistema.
11. Packaging, audit e release.

La roadmap definisce i gate e impedisce di anticipare componenti appartenenti a milestone successive.

## 7. Piattaforme e compatibilità

La prima compatibilità operativa riguarda distribuzioni Debian/Ubuntu con desktop e window manager X11/EWMH. La CI aggiunge Fedora. La matrice di test considera Muffin, Mutter, KWin e altri window manager selezionati. Cinnamon è il target desktop primario per i test manuali reali.

Wayland è un obiettivo architetturale successivo: non è un requisito operativo della v1. Le sessioni e le capacità non supportate devono essere rilevate, non simulate.

## 8. Sicurezza e plugin

I plugin sono disabilitati nella v1. L'architettura futura prevede processi separati, API versionata, autorizzazioni esplicite per capacità, revoca, limiti e gestione dei crash. Un plugin non riceve accesso diretto al display o privilegi generici: richiede operazioni autorizzate al daemon. La sandbox completa non rientra in M1.

## 9. Verifica e qualità

La qualità è dimostrata da test unitari e di transizione, test d'integrazione appropriati, fault injection, controlli dei confini tra crate, audit dipendenze/licenze/supply chain e verifiche manuali su desktop reali. Xvfb o altri ambienti virtuali non dimostrano la compatibilità reale con Cinnamon/Muffin.

## 10. Stato

Questa architettura è una baseline approvata, non una dichiarazione di implementazione. Ogni componente deve essere marcato come pianificato, in sviluppo, implementato o verificato sulla base di evidenze aggiornate.
