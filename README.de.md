<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="">

<h1>Compass Search</h1>

Durchsucht Ihre Dateien parallel, zeigt die Funktion rund um einen Treffer und hat eine Ansicht, die schon beim Tippen sucht.

[Website (Englisch)](https://compass-search.nafru.com/en/) | [Download](https://github.com/0furkancolak/compass-search/releases/latest) | [Sponsern](https://github.com/sponsors/nafrucom)

[English](README.md) | [Türkçe](README.tr.md) | Deutsch

[![Version](https://img.shields.io/github/v/release/0furkancolak/compass-search)](https://github.com/0furkancolak/compass-search/releases/latest)
[![CI](https://github.com/0furkancolak/compass-search/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/compass-search/actions/workflows/ci.yml)
[![Lizenz](https://img.shields.io/badge/Lizenz-Apache--2.0-blue)](LICENSE)

</div>

![Die Live-Suche von Compass Search: links die Treffer für "gitignore", rechts die Datei rund um den ausgewählten Treffer](docs/ekran.png)

## Warum

Sie suchen in einem großen Projekt eine einzige Zeile. `grep` läuft durch das ganze Verzeichnis `node_modules`, füllt den Bildschirm mit Build-Ausgaben, und nach dem Fund öffnen Sie die Datei nur, um zu sehen, zu welcher Funktion die Zeile gehört.

Compass Search liest Dateien parallel, überspringt alles, was in `.gitignore` steht, und zeigt auf Wunsch die Funktion rund um den Treffer. Dateien verändert es nie.

## Funktionen

- **Sucht beim Tippen.** `--interactive` zeigt auf der einen Seite die Treffer und auf der anderen die Datei. Enter öffnet die Zeile in Ihrem Editor.
- **Nennt die Funktion eines Treffers.** `--heading-context` ergänzt die Zeilen, die den Treffer umschließen, etwa den Anfang der Funktion oder Klasse.
- **So schnell wie ripgrep, der Unterschied liegt im Messrauschen.** Gemessen an den Quellen von Linux 6.8 mit vier Kernen. Mit nur einem Thread dauerte die Suche nach einem regulären Ausdruck rund 14 % länger als mit `rg`. Die [Messwerte](docs/usage.md#speed) stehen in der Referenz.
- **Liest komprimierte Dateien und Datenströme.** `-z` öffnet gzip und Zstandard. Die Ausgabe von `tail -f` wird durchsucht, sobald neue Zeilen ankommen.
- **Wählt Dateien genau aus.** Nach Typ, Muster, Tiefe, Größe oder letzter Änderung, zum Beispiel `--changed-within 2d`.
- **Zeigt eine Ersetzung, ohne sie vorzunehmen.** `-r` gibt an der Stelle des Treffers einen anderen Text aus. Die Dateien bleiben unverändert.
- **Passt zu Skripten und Editoren.** Die Exit-Codes sind die von `grep`, `--json` schreibt das Format von `rg --json`, und `--vimgrep` gibt für jeden Treffer eine Zeile aus.

ripgrep ist ausgereifter und hat mehr Optionen. Compass Search ist das kleinere Programm. Dafür zeigt es die Funktion rund um den Treffer und bietet die Live-Suche.

## Installation

**macOS und Linux** mit [Homebrew](https://brew.sh):

```sh
brew install 0furkancolak/tap/compass-search
```

**Windows** mit [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install compass-search
```

**Installationsprogramme und Archive** finden Sie auf [der Seite der neuesten Version](https://github.com/0furkancolak/compass-search/releases/latest):

| System | Datei |
| --- | --- |
| Windows (x86_64) | `-setup.exe`, installiert nur für Ihr Benutzerkonto und trägt das Programm in `PATH` ein, oder `.zip` |
| Debian und Ubuntu (x86_64) | `.deb` |
| Andere Linux-Systeme (x86_64) | `.tar.gz` |
| macOS (Apple Silicon und Intel) | `.zip` |

Das Mac-Paket ist signiert und von Apple beglaubigt. Die Windows-Dateien sind nicht signiert, deshalb warnt Windows, wenn Sie eine von Hand heruntergeladene Datei öffnen. Ob ein Download unbeschädigt ist, können Sie mit der Datei `SHA256SUMS` auf derselben Seite prüfen.

**Aus dem Quellcode** mit Rust 1.88 oder neuer:

```sh
git clone https://github.com/0furkancolak/compass-search
cd compass-search
cargo install --locked --path .
```

## Schnellstart

```sh
compass-search 'fn \w+_file' src             # regulärer Ausdruck, nur unterhalb von src
compass-search -F 'a.b(c)'                   # fester Text
compass-search -i -t rust todo               # Groß- und Kleinschreibung egal, nur Rust-Dateien
compass-search -C2 --heading-context todo    # zwei Zeilen um jeden Treffer und seine Funktion
compass-search --files --changed-within 2d   # Namen der in den letzten zwei Tagen geänderten Dateien
compass-search --interactive                 # Suche beim Tippen
```

Jedes Ergebnis hat die Form `Datei:Zeile:Text`. Zeilen rund um einen Treffer tragen `-` statt `:`, Zeilen der umgebenden Funktion `=`:

```console
$ compass-search --heading-context 'follow_links|hidden' src/walk.rs
src/walk.rs=120=fn walk_builder(args: &Args, settings: &Settings, roots: &[&Path]) -> Result<WalkBuilder, Box<dyn Error>> {
src/walk.rs=125=    builder
src/walk.rs:127:        .hidden(!args.hidden)
```

Optionen, die bei jeder Suche gelten sollen, können Sie in `~/.config/compass-search/config` eintragen, eine pro Zeile. `compass-search --help` beschreibt alle Optionen.

## Grenzen

- **Unter Windows hat es noch niemand von Hand benutzt.** Die Tests laufen dort auf einem Rechner von GitHub mit Windows Server 2022.
- **Zeilen werden unverändert ausgegeben.** Terminal-Steuerzeichen in einer Datei erreichen wie bei `grep` und `rg` Ihr Terminal. Die Live-Suche entfernt sie.
- Dateien werden in den Arbeitsspeicher geladen. Text über 512 MiB, auch nach dem Entpacken, wird mit einer Warnung und Exit-Code 2 übersprungen.
- `-z` kennt gzip und Zstandard, aber weder xz noch bzip2 oder zip. UTF-16 wird nur an der Byte-Reihenfolge-Markierung (BOM) erkannt.
- `--heading-context` achtet nur auf die Einrückung. In Text ohne Einrückung, etwa Markdown, findet es keine Überschriften.
- Muster und Regeln aus `.gitignore` vergleichen Namen Byte für Byte. Unter macOS erfasst `*.log` die Datei `CASE.LOG` nicht.
- Die Live-Suche zeigt höchstens 10.000 Treffer. Unter macOS wurde sie in einem Pseudoterminal ausprobiert, nicht in einem Fenster von Terminal.app oder iTerm2.
- Die Geschwindigkeit wurde unter macOS nicht gemessen.

Die [vollständige Liste](docs/usage.md#limits) nennt auch die Optionen, die sich nicht kombinieren lassen.

## Dokumentation

- [Referenz auf Englisch](docs/usage.md): alle Optionen, die Live-Suche, die Einstellungsdatei, die Funktionsweise, die Geschwindigkeitsmessung und alle Grenzen. Eine deutsche Fassung gibt es nicht.
- [Änderungen](CHANGELOG.md) (Türkisch)
- [Sicherheit](SECURITY.md) (Englisch)

## Mitmachen

Fehler und Ideen können Sie als [Issue](https://github.com/0furkancolak/compass-search/issues) melden. Bevor Sie eine Änderung einreichen, sollten `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` und `cargo test --locked` fehlerfrei durchlaufen. Sicherheitslücken gehören nicht in ein öffentliches Issue. Wie Sie sie vertraulich melden, steht in [SECURITY.md](SECURITY.md).

## Unterstützen

Compass Search ist kostenlos. Wenn Ihnen das Programm hilft, können Sie die Arbeit über [GitHub Sponsors](https://github.com/sponsors/nafrucom) unterstützen. Alle Funktionen bleiben in jedem Fall kostenlos.

## Lizenz

[Apache-2.0](LICENSE). Die Lizenzen der enthaltenen Bibliotheken stehen in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).

Entwickelt von [Nafru](https://nafru.com). Für alles andere gibt es die [Kontaktseite](https://nafru.com/de/kontakt).
