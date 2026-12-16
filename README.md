# Haumea Browser

Browser desktop minimale scritto in Rust, con **WebKitGTK** come motore per visualizzare le pagine.

![Icona Haumea Browser](assets/haumea-browser.svg)

## 1. Cos'è

Haumea Browser è una piccola applicazione per Linux con una barra degli indirizzi compatta e le funzioni essenziali di navigazione. WebKitGTK gestisce HTML, CSS, JavaScript, cookie e login solo per la sessione aperta. Alla chiusura, i dati dei siti vengono scartati. È un progetto personale e in evoluzione, non un sostituto completo di Firefox o Chromium.

## 2. A chi si rivolge

- A chi vuole una finestra browser essenziale, con i comandi principali sempre visibili.
- A chi usa Ubuntu e preferisce un'applicazione Linux integrata con il motore WebKitGTK di sistema.
- A chi vuole esplorare o contribuire a un piccolo progetto Rust con interfaccia GTK.

## 3. Perché provarlo

- Interfaccia ridotta a indirizzo, vai, indietro, avanti e ricarica.
- Temi dell'interfaccia chiaro e scuro, con **Sistema** selezionato all'avvio e scelta valida per la sessione corrente.
- Motore WebKitGTK aggiornato tramite gli aggiornamenti del sistema.
- JavaScript attivo; accessi e cookie funzionano durante la sessione e vengono scartati alla chiusura.
- Navigazione temporanea: i dati dei siti non vengono conservati tra un avvio e l'altro.
- Blocco locale delle richieste verso tracker conosciuti, con contatore per pagina, interruttore e autorizzazione temporanea per il sito aperto.
- Impostazioni WebKitGTK orientate a contenere l'uso di memoria: budget di pressione memoria da 512 MB per processo web, cache delle pagine e WebGL disattivati; accelerazione hardware usata solo quando richiesta dal sito.
- Codice Rust e pacchetto Debian riproducibile con lo script incluso.

La release 0.2.3 aveva disattivato completamente l'accelerazione hardware per ridurre la RAM, ma questo poteva impedire la visualizzazione di alcuni video. Dalla 0.2.4 WebKitGTK può attivarla quando la pagina ne ha bisogno. La 0.2.5 aggiunge una soglia di pressione memoria da 512 MB per ciascun processo web; WebKit prova a liberare memoria non essenziale quando serve. La 0.2.6 usa un profilo temporaneo che non conserva cookie, accessi, archiviazione dei siti o cache dopo la chiusura; i download vengono annullati per evitare di salvare file. La 0.2.7 aggiunge la scelta del tema dell'interfaccia. La 0.2.8 introduce ricette di pacchettizzazione per altre distribuzioni. La 0.2.9 aggiunge il blocco delle richieste verso una lista locale di tracker conosciuti. La 0.3.0 rinomina l’applicazione Haumea Browser, consente di personalizzare la blocklist e rafforza la gestione FFI GTK/WebKit. La soglia RAM resta una richiesta di recupero, non un tetto rigido. Cache delle pagine e WebGL restano disattivati; i siti 3D basati su WebGL hanno funzioni limitate.

Il selettore **Sistema / Chiaro / Scuro** si trova nella barra superiore. **Sistema** usa il tema GTK attivo sul desktop; la scelta manuale cambia solo l'interfaccia di Haumea Browser, non i colori delle pagine visitate. La scelta vale per la sessione corrente e non viene salvata.

## Privacy e dati locali

Ogni avvio crea una sessione WebKit temporanea. Cookie, accessi, archiviazione dei siti e cache restano disponibili mentre il browser è aperto, poi vengono scartati. Haumea Browser non registra una cronologia di navigazione e annulla i download invece di salvare file. Per questo dovrai accedere di nuovo ai siti a ogni avvio.

Il blocco tracker usa un elenco incluso nel programma e, se presente, legge anche una lista facoltativa da `trackers.txt` all'avvio. Non scarica liste e non invia telemetria. Il contatore mostra le richieste bloccate nella pagina corrente; l'eccezione per il sito aperto dura soltanto fino alla chiusura. La lista è limitata e non impedisce il fingerprinting, la raccolta dell'indirizzo IP o il tracciamento effettuato direttamente dal sito visitato.

### Personalizzare la blocklist

Il file facoltativo si trova in `$XDG_CONFIG_HOME/haumea-browser/trackers.txt`, se `XDG_CONFIG_HOME` è un percorso assoluto; altrimenti in `~/.config/haumea-browser/trackers.txt`. Per mantenere le impostazioni dopo l'aggiornamento, Haumea Browser legge anche `~/.config/rusty-browser/trackers.txt` se il nuovo file non esiste. Non copia, crea o modifica automaticamente questi file. Le modifiche vengono lette al prossimo avvio.

Scrivi un dominio per riga. `#` avvia un commento; una riga che inizia con `!` esclude un dominio dall'elenco integrato. La regola più specifica prevale e, per lo stesso dominio, vale l'ultima riga. Sono accettati nomi di dominio ASCII senza schema, porta o wildcard; le righe non valide vengono ignorate.

```text
# Blocca un tracker aggiuntivo e i suoi sottodomini
telemetry.example.net

# Escludi questo tracker dall'elenco integrato
!metrics.example.org
```

Per creare il file nella posizione predefinita:

```sh
mkdir -p ~/.config/haumea-browser
nano ~/.config/haumea-browser/trackers.txt
```

Questa impostazione riguarda i dati locali di Haumea Browser: non può cancellare l'attività già registrata dai siti web, dai servizi in cui accedi, dalla rete o dal provider internet. I dati persistenti lasciati da versioni precedenti di WebKitGTK non vengono rimossi automaticamente.

## 4. Requisiti e risorse

### Per installare e usare il pacchetto

- Debian **13** o Ubuntu **26.10**, architettura **amd64** (Intel/AMD a 64 bit).
- Una sessione grafica Linux, X11 o Wayland.
- `libwebkit2gtk-4.1-0` versione **2.34 o successiva**, che porta con sé GTK 3 e le altre librerie runtime richieste.
- `curl`, usato solo dalla modalità testuale.

Il pacchetto Debian dichiara le dipendenze runtime; `apt` le risolve automaticamente.

### Per compilare dai sorgenti

- `rustc` e `cargo`.
- `dpkg-deb` per generare il pacchetto Debian.
- Le librerie runtime WebKitGTK/GTK sopra indicate.
- Nessuna crate Rust esterna: il progetto collega le librerie WebKitGTK e GTK presenti nel sistema.
- Una blocklist personalizzata è facoltativa e usa un semplice file di testo nella cartella di configurazione utente.

Su Ubuntu, se gli strumenti non sono già installati:

```sh
sudo apt update
sudo apt install rustc cargo dpkg libwebkit2gtk-4.1-0 curl
```

## Debian e Ubuntu

Scarica `haumea-browser_0.3.0_amd64.deb` dalla [release 0.3.0](https://github.com/randomaccessgiulio/haumea-browser/releases/tag/v0.3.0), poi esegui dalla cartella in cui hai salvato il file:

```sh
sudo apt install ./haumea-browser_0.3.0_amd64.deb
```

L'installazione aggiunge Haumea Browser al menu applicazioni. Per rimuoverlo:

```sh
sudo apt remove haumea-browser
```

La pipeline crea il pacchetto in Debian 13. Può essere installato anche su distribuzioni basate su Debian o Ubuntu quando è disponibile `libwebkit2gtk-4.1-0` versione 2.34 o successiva; il gestore pacchetti verifica e installa le dipendenze necessarie.

## Fedora, openSUSE, Arch e Manjaro

Scarica il pacchetto della tua distribuzione dalla [release 0.3.0](https://github.com/randomaccessgiulio/haumea-browser/releases/tag/v0.3.0). Questi sono pacchetti indipendenti del progetto, non provengono dai repository ufficiali delle distribuzioni. La licenza del progetto è lasciata non specificata.

### Fedora

Per Fedora x86_64, scarica l'RPM `haumea-browser-0.3.0-1.fc*.x86_64.rpm` e installalo:

```sh
sudo dnf install ./haumea-browser-0.3.0-1.fc*.x86_64.rpm
```

### openSUSE Tumbleweed

Per openSUSE Tumbleweed x86_64, scarica l'RPM `haumea-browser-0.3.0-1.x86_64.rpm` e installalo:

```sh
sudo zypper install ./haumea-browser-0.3.0-1.x86_64.rpm
```

Per creare l'RPM dai sorgenti servono Rust/Cargo, `gcc`, `rpm-build` e le librerie runtime GTK 3 e WebKitGTK 4.1 (`gtk3`, `webkit2gtk4.1` su Fedora). Dalla cartella principale del progetto:

```sh
./packaging/rpm/build-rpm.sh
```

Lo script rileva le dipendenze runtime native tramite RPM. Su Tumbleweed usa `libgtk-3-0` e `libwebkit2gtk-4_1-0`.

### Arch Linux e Manjaro

Scarica il file `haumea-browser-0.3.0-1-x86_64.pkg.tar.zst` dalla release e installalo:

```sh
sudo pacman -U ./haumea-browser-0.3.0-1-x86_64.pkg.tar.zst
```

Per compilarlo dai sorgenti servono `base-devel`, Git, Rust/Cargo, GTK 3 e WebKitGTK 4.1. Dalla cartella del progetto esegui:

```sh
cd packaging/arch
makepkg -si
```

La PKGBUILD scarica il tag della versione corrispondente. Dopo la pubblicazione, la pipeline GitHub costruisce il `.deb` su Debian 13, gli RPM e il pacchetto Arch, poi li allega alla release.

## Avvio e uso

Avvia **Haumea Browser** dal menu applicazioni. Scrivi un indirizzo completo, oppure una ricerca, nella barra superiore e premi Invio o **Vai**. Usa le frecce per la cronologia e il simbolo di ricarica per aggiornare la pagina; passa il puntatore sui pulsanti per leggerne le etichette.

**Tracker ON/OFF** attiva o disattiva il blocco. **Richieste** mostra quante richieste a tracker sono state bloccate nella pagina corrente. **Consenti sito** crea un'eccezione temporanea per l'host aperto; premilo di nuovo per rimuoverla.

La modalità grafica è quella predefinita:

```sh
cargo run --release
```

La modalità testuale è disponibile con `--text`; mostra testo e link ma non esegue JavaScript:

```sh
cargo run --release -- --text
```

## Creare il pacchetto Debian

Da questa cartella esegui:

```sh
./package-deb.sh
```

Lo script compila la versione release e crea il `.deb` sia nella cartella `outputs` superiore sia in `dist/`.

## Contenuto del repository

- `src/` — applicazione Rust e interfaccia WebKitGTK.
- `assets/haumea-browser.svg` — icona vettoriale del progetto.
- `packaging/` — voce del menu desktop.
- `package-deb.sh` — script per generare il pacchetto Debian.
- `packaging/rpm/` — spec RPM e script di build per Fedora e openSUSE Tumbleweed.
- `packaging/arch/PKGBUILD` — pacchetto compilato per Arch Linux e Manjaro.
- `.github/workflows/distro-packages.yml` — compilazione automatica dei pacchetti alla pubblicazione di una release.
- `CHANGELOG.md` — cronologia delle versioni.
- `CREDITS.md` — crediti del progetto.

## Licenza

La licenza non è ancora stata definita dall'autore.

## Crediti

Vedi [CREDITS.md](CREDITS.md): il progetto è ideato da **Giulio (@itsgiuliooo)** con il supporto di **ChatGPT** per progettazione, sviluppo, icona e documentazione.
