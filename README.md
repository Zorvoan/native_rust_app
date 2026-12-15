# Lepík – Sticky Notes

Lepík je nativní aplikace pro Windows na připínací lístečky, napsaná v Rustu.
Každý lísteček je samostatné plovoucí okno, které můžete umístit kamkoliv na
plochu, připnout nad ostatní okna a nechat ho tam i ve chvíli, kdy hlavní okno
aplikace zavřete nebo schováte. Vše se ukládá automaticky.

![Lístečky na ploše nad hlavním oknem](docs/screenshots/plocha.png)

| Přehled | Všechny lístečky | Nastavení |
|---|---|---|
| ![Přehled](docs/screenshots/prehled.png) | ![Všechny lístečky](docs/screenshots/vsechny-listecky.png) | ![Nastavení](docs/screenshots/nastaveni.png) |

> Snímky obrazovky jsou pořízené z linuxového sestavení (X11), protože vývoj
> probíhal v Linuxu. Ve Windows vypadá aplikace stejně, jen používá písmo
> Segoe UI a lístečky mají zaoblené rohy (Windows 11).

## Funkce

**Lístečky na ploše**

- každý lísteček je samostatné nativní okno bez rámečku
- přesun tažením za hlavičku, změna velikosti za okraje a pravý dolní roh
- **vždy navrchu** – špendlík v hlavičce; ve Windows přes `SetWindowPos(HWND_TOPMOST)`
- 6 pastelových barev (žlutá, růžová, modrá, zelená, fialová, oranžová)
- nadpis a víceřádkový text, odškrtnutí „Hotovo“ v patičce
- křížek lísteček **jen skryje** (nic se nemaže); obnovíte ho z hlavního okna nebo z tray
- poloha, velikost, obsah, barva a viditelnost se po restartu obnoví
- lístečky zůstávají na ploše i při minimalizovaném nebo skrytém hlavním okně

**Hlavní okno**

- přehled s pozdravem podle denní doby, dnešním datem a statistikami
  (všechny / aktivní / dokončené / na ploše)
- stránky Všechny lístečky, Oblíbené, Archivované a Nastavení
- hledání v nadpisu i textu, **bez ohledu na diakritiku a velikost písmen**
  („skola“ najde „Škola“)
- filtr podle barvy, řazení (nejnovější, nejstarší, naposledy upravené, název A–Z / Z–A)
- karta lístečku: barva, nadpis, náhled textu, datum, stav (na ploše / skrytý / archiv),
  připnutí, oblíbené, otevřít / skrýt, dokončit, archivovat, smazat
- mazání s potvrzením a možností **Vrátit zpět**
- „Srovnat lístečky“ – vrátí na obrazovku lístečky, které se ztratily mimo
  (např. po odpojení druhého monitoru)

**Systém**

- ikona v oznamovací oblasti (tray) s nabídkou: Otevřít Lepík, Nový lísteček,
  Zobrazit / Skrýt všechny lístečky, Ukončit
- zavření hlavního okna ho jen schová do tray (lze vypnout v nastavení)
- spuštění po přihlášení do Windows (zápis do `HKCU\…\Run`, bez admin práv)
- volitelné spuštění se skrytým hlavním oknem
- jen jedna běžící instance – druhé spuštění ohlásí, že Lepík už běží
- ikona a informace o verzi jsou vložené přímo v `lepik.exe`

### Klávesové zkratky

| Zkratka | Akce |
|---|---|
| `Ctrl + N` | nový lísteček (funguje i v okně lístečku) |
| `Ctrl + F` | hledat |
| `Esc` | vymazat hledání |
| `Enter` v nadpisu lístečku | přesun do textu |
| dvojklik na hlavičku lístečku | zobrazit / skrýt výběr barvy |

## Použité technologie

| Knihovna | Účel |
|---|---|
| [`eframe`](https://crates.io/crates/eframe) / [`egui`](https://crates.io/crates/egui) 0.38 | okna a UI (vykreslování přes OpenGL / `glow`), každý lísteček je samostatný *viewport* |
| [`egui-phosphor`](https://crates.io/crates/egui-phosphor) | ikony Phosphor |
| [`windows`](https://crates.io/crates/windows) | WinAPI: `SetWindowPos`, `EnumWindows`, DWM zaoblené rohy, registr, `MessageBoxW` |
| [`tray-icon`](https://crates.io/crates/tray-icon) | ikona a nabídka v oznamovací oblasti |
| [`serde`](https://crates.io/crates/serde) + [`serde_json`](https://crates.io/crates/serde_json) | ukládání do JSON |
| [`uuid`](https://crates.io/crates/uuid), [`chrono`](https://crates.io/crates/chrono), [`dirs`](https://crates.io/crates/dirs) | ID lístečků, časy, složka s daty |
| [`tracing`](https://crates.io/crates/tracing) + [`tracing-subscriber`](https://crates.io/crates/tracing-subscriber) | logování do souboru |
| [`image`](https://crates.io/crates/image) | načtení ikony |
| [`winresource`](https://crates.io/crates/winresource) | (build) ikona a verze v `.exe` |

## Požadavky

- Windows 10 nebo 11, 64bit (Windows 11 kvůli zaobleným rohům lístečků; na 10 jsou rohy hranaté)
- grafický ovladač s OpenGL 2.0+ (má prakticky každý počítač; problém může nastat jen ve
  virtuálních strojích bez 3D akcelerace)
- pro sestavení: Rust **1.89 nebo novější**

## Instalace Rustu

1. Stáhněte a spusťte `rustup-init.exe` z <https://rustup.rs>.
2. Instalátor nabídne instalaci **Visual Studio Build Tools** (linker MSVC) – potvrďte.
   Pokud je máte, stačí komponenta „Desktop development with C++“.
3. Otevřete nový terminál a ověřte:

```bash
rustc --version
```

```bash
cargo --version
```

## Spuštění

```bash
git clone https://github.com/zorvoan/native_rust_app.git
```

```bash
cd native_rust_app
```

```bash
cargo run
```

Debug sestavení otevírá i konzoli s logem; release sestavení je čistá GUI aplikace.

Parametry příkazové řádky:

| Parametr | Význam |
|---|---|
| `--minimized` | spustit jen s lístečky a ikonou v tray (používá ho automatické spuštění) |
| `--data-dir <složka>` | použít jinou složku s daty (užitečné pro testování) |

## Release build

```bash
cargo build --release
```

Výsledek: `target\release\lepik.exe`. Je to jediný soubor bez dalších závislostí –
můžete ho zkopírovat kamkoliv (např. do `C:\Program Files\Lepik\`) a spustit.
Pokud zapnete „Spouštět Lepík po přihlášení“ a pak `.exe` přesunete, Lepík si
cestu v registru při dalším spuštění sám opraví.

### Sestavení pro Windows z Linuxu (volitelné)

```bash
rustup target add x86_64-pc-windows-gnu
```

```bash
sudo apt install mingw-w64
```

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

Výsledek: `target/x86_64-pc-windows-gnu/release/lepik.exe`.

### Kontroly a testy

```bash
cargo fmt --check
```

```bash
cargo clippy --all-targets
```

```bash
cargo test
```

## Kde jsou uložená data

Windows: `%APPDATA%\Lepik\` (tj. `C:\Users\<jméno>\AppData\Roaming\Lepik\`)
Linux: `~/.local/share/Lepik/`

| Soubor | Obsah |
|---|---|
| `notes.json` | všechny lístečky |
| `notes.json.bak` | předchozí platná verze (automatická záloha) |
| `settings.json` | nastavení a poloha hlavního okna |
| `lepik.log` | log aplikace |
| `lepik.lock` | zámek proti spuštění dvou instancí |

Složku otevřete i z aplikace: **Nastavení → Data → Otevřít složku**.

Ukládání je odolné proti pádu: data se zapíší do dočasného souboru, ten se
synchronizuje na disk a teprve pak atomicky přejmenuje na `notes.json`.
Když je `notes.json` přesto poškozený (např. ruční úprava), Lepík ho odloží jako
`notes.json.corrupt-<čas>`, načte zálohu `.bak` a upozorní na to. Změny se ukládají
automaticky ~0,6 s po poslední úpravě a vždy při ukončení.

Ukázka záznamu:

```json
{
  "id": "6f1c2a8e-3d4b-4c5a-9e7f-1a2b3c4d5e6f",
  "title": "Nákupní seznam",
  "content": "Mléko, rohlíky, máslo",
  "color": "yellow",
  "created_at": "2026-12-08T09:00:00Z",
  "updated_at": "2026-12-08T09:00:00Z",
  "position_x": 80.0,
  "position_y": 90.0,
  "width": 290.0,
  "height": 300.0,
  "is_pinned": true,
  "is_favorite": true,
  "is_archived": false,
  "is_completed": false,
  "is_visible": true
}
```

## Architektura

```
src/
├── main.rs              vstupní bod: argumenty, logování, jedna instance, spuštění
├── lib.rs
├── app.rs               hlavní aplikace: stav UI, akce, tray, zavírání okna
├── state.rs             sdílený stav (Arc<Mutex>), odložené automatické ukládání
├── theme.rs             barvy, písma, stíny, styl egui
├── logging.rs
├── models/              datový model – bez UI a bez I/O
│   ├── note.rs          Note, NoteColor, hledání bez diakritiky
│   ├── collection.rs    kolekce, filtry, řazení, statistiky
│   └── settings.rs
├── storage/
│   └── json.rs          atomický zápis, záloha, obnova po poškození
├── ui/                  vykreslování (dashboard, karty, okno lístečku, nastavení, toasty)
└── platform/            vše specifické pro OS
    ├── window_manager.rs   správa oken lístečků (viewporty)
    ├── win32.rs            WinAPI: HWND_TOPMOST, zaoblené rohy, MessageBox
    ├── tray.rs             ikona v oznamovací oblasti
    ├── autostart.rs        spuštění po přihlášení (registr / .desktop)
    └── single_instance.rs
tests/                   integrační testy úložiště a modelu
```

Okna lístečků jsou *deferred viewports* z `eframe` – každé se vykresluje
samostatně, takže lístečky fungují i ve chvíli, kdy je hlavní okno schované.
Všechna okna sdílí jeden stav za `Mutex`em; úprava v lístečku se okamžitě
promítne do karty v hlavním okně a naopak.

## Co bylo otestováno

- 58 automatických testů (model, hledání, řazení, úložiště, obnova po poškození,
  zámek instance, okna) – `cargo test`
- `cargo clippy` bez varování pro Linux i Windows cíl
- ruční test spuštěné aplikace v Linuxu (X11): lístečky jako samostatná okna,
  psaní a automatické ukládání, skrytí křížkem, nový lísteček, obnova po
  restartu, hledání s diakritikou, filtry, nastavení, autostart, druhá instance,
  srovnání lístečku mimo obrazovku
- sestavení `lepik.exe` (debug i release) křížovou kompilací; `.exe` je GUI
  aplikace, obsahuje ikonu a závisí jen na systémových DLL

## Známá omezení

- **Windows verze nebyla spuštěna na skutečných Windows.** Vývojové prostředí
  bylo linuxové a Wine v něm padal ještě před spuštěním aplikace. Kód pro Windows
  (tray, `HWND_TOPMOST`, registr, zaoblené rohy, MessageBox) je přeložený a
  zkontrolovaný clippy, ale doporučuji ho projít podle kontrolního seznamu níže.
- Ikona v oznamovací oblasti existuje jen ve Windows. V Linuxu zavření hlavního
  okna aplikaci ukončí (lístečky se uloží a po dalším spuštění se obnoví).
- Při více monitorech s různým DPI se může poloha lístečku po přesunu mezi
  monitory o pár pixelů posunout (souřadnice se ukládají v logických bodech).
- Lístečky nejsou v hlavním panelu Windows (záměrně); najdete je přes tray nebo
  hlavní okno.
- Text lístečku je prostý text (bez formátování, obrázků a odkazů).
- Bez synchronizace mezi počítači – data jsou jen lokálně.

### Kontrolní seznam pro první spuštění ve Windows

1. Spusťte `lepik.exe`, vytvořte 2–3 lístečky, napište do nich text.
2. Klikněte do jiného okna (např. prohlížeče) – připnuté lístečky musí zůstat navrchu;
   po odepnutí špendlíkem se schovají za aktivní okno.
3. Zavřete hlavní okno křížkem – lístečky zůstanou, v tray je ikona.
4. Levý klik na ikonu v tray otevře hlavní okno; pravý klik ukáže nabídku.
5. Tray → Ukončit Lepík, spusťte znovu – lístečky musí být na stejném místě se stejným textem.
6. Zapněte „Spouštět Lepík po přihlášení“, odhlaste se a přihlaste – Lepík se spustí s lístečky.
7. Spusťte `lepik.exe` podruhé – objeví se hláška, že Lepík už běží.
