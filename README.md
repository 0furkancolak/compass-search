<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="">

<h1>Compass Search</h1>

Searches your files in parallel, shows the function around each match, and has a screen that searches while you type.

[Website](https://compass-search.nafru.com/en/) | [Download](https://github.com/0furkancolak/compass-search/releases/latest) | [Sponsor](https://github.com/sponsors/nafrucom)

English | [Türkçe](README.tr.md) | [Deutsch](README.de.md)

[![Release](https://img.shields.io/github/v/release/0furkancolak/compass-search)](https://github.com/0furkancolak/compass-search/releases/latest)
[![CI](https://github.com/0furkancolak/compass-search/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/compass-search/actions/workflows/ci.yml)
[![Licence](https://img.shields.io/badge/Licence-Apache--2.0-blue)](LICENSE)

</div>

![The live screen of Compass Search: matches for "gitignore" on the left, the file around the selected match on the right](docs/ekran.png)

## Why

You are looking for one line in a large project. `grep` walks through all of `node_modules`, fills the screen with build output, and when it finds something you open the file just to learn which function the line belongs to.

Compass Search reads files in parallel, skips whatever `.gitignore` lists and can print the function around a match. It never changes a file.

## Features

- **Searches while you type.** `--interactive` shows results on one side and the file on the other. Enter opens the line in your editor.
- **Names the function of a match.** `--heading-context` adds the lines that contain the match, such as the start of its function or class.
- **As fast as ripgrep, within the noise.** Measured on the Linux 6.8 sources with four cores. On one thread, a regular expression took about 14% longer than with `rg`. The [numbers](docs/usage.md#speed) are in the reference.
- **Looks into compressed files and streams.** `-z` reads gzip and Zstandard. Lines from `tail -f` are searched as they arrive.
- **Picks files precisely.** By type, glob, depth, size or time of the last change, for example `--changed-within 2d`.
- **Shows a replacement without making it.** `-r` prints matches with another text in their place. The files stay as they are.
- **Fits into scripts and editors.** Exit codes are those of `grep`, `--json` writes the format of `rg --json`, and `--vimgrep` prints a line for each match.

ripgrep is more mature and has more options. Compass Search is a smaller tool, and what it adds is the function around a match and the live screen.

## Install

**macOS and Linux**, with [Homebrew](https://brew.sh):

```sh
brew install 0furkancolak/tap/compass-search
```

**Windows**, with [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install compass-search
```

**Installers and archives** are on [the page of the latest release](https://github.com/0furkancolak/compass-search/releases/latest):

| System | File |
| --- | --- |
| Windows (x86_64) | `-setup.exe`, installs for your user and adds the program to `PATH`, or `.zip` |
| Debian and Ubuntu (x86_64) | `.deb` |
| Other Linux (x86_64) | `.tar.gz` |
| macOS (Apple Silicon and Intel) | `.zip` |

The Mac package is signed and notarized by Apple. The Windows files are not signed, so Windows warns when you open a copy you downloaded by hand. You can check a download against the `SHA256SUMS` file on the same page.

**From source**, with Rust 1.88 or newer:

```sh
git clone https://github.com/0furkancolak/compass-search
cd compass-search
cargo install --locked --path .
```

## Quick start

```sh
compass-search 'fn \w+_file' src             # a regular expression, only below src
compass-search -F 'a.b(c)'                   # literal text
compass-search -i -t rust todo               # any case, only Rust files
compass-search -C2 --heading-context todo    # two lines around each match, and its function
compass-search --files --changed-within 2d   # names of the files changed in the last two days
compass-search --interactive                 # search while you type
```

Every result has the form `file:line:text`. Lines around a match use `-` instead of `:`, and lines of the enclosing function use `=`:

```console
$ compass-search --heading-context 'follow_links|hidden' src/walk.rs
src/walk.rs=120=fn walk_builder(args: &Args, settings: &Settings, roots: &[&Path]) -> Result<WalkBuilder, Box<dyn Error>> {
src/walk.rs=125=    builder
src/walk.rs:127:        .hidden(!args.hidden)
```

Options that you want in every search can go into `~/.config/compass-search/config`, one per line. `compass-search --help` describes all of them.

## Limits

- **Nobody has used it by hand on Windows yet.** The tests run there on a Windows Server 2022 machine of GitHub.
- **Lines are printed as they are.** Terminal control characters inside a file reach your terminal, as with `grep` and `rg`. The live screen removes them.
- Files are read into memory. Text over 512 MiB, also after unpacking, is skipped with a warning and exit code 2.
- `-z` knows gzip and Zstandard, not xz, bzip2 or zip. UTF-16 is recognised only by its byte order mark.
- `--heading-context` looks only at the indentation. It finds no headings in text without indentation, such as Markdown.
- Globs and `.gitignore` rules compare names byte by byte. On macOS, `*.log` does not cover `CASE.LOG`.
- The live screen shows at most 10,000 results. On macOS it was tried in a pseudo terminal, not in a Terminal.app or iTerm2 window.
- The speed was not measured on macOS.

The [full list](docs/usage.md#limits) also names the options that cannot be combined.

## Documentation

- [Usage](docs/usage.md): every option, the live screen, the settings file, how it works, the speed measurement and the full list of limits.
- [Changelog](CHANGELOG.md) (in Turkish)
- [Security policy](SECURITY.md)

## Contributing

Bug reports and ideas are welcome as [issues](https://github.com/0furkancolak/compass-search/issues). Before you send a change, please run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked`. Security problems do not belong in a public issue. [SECURITY.md](SECURITY.md) describes how to report them privately.

## Support

Compass Search is free. If it helps you, you can support the work through [GitHub Sponsors](https://github.com/sponsors/nafrucom), and every feature stays free either way.

## Licence

[Apache-2.0](LICENSE). The licences of the included libraries are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).

Made by [Nafru](https://nafru.com). For anything else, use the [contact page](https://nafru.com/en/contact).
