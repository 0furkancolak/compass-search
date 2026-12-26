<img src="assets/logo/logo.svg" alt="" width="120" align="right">

# compass-search

[Türkçe](README.md)

Searches files in parallel for a regular expression or literal text, like a small ripgrep. It respects `.gitignore`, prints `file:line:text`, and has a screen that searches while you type. It never changes a file.

The [Turkish README](README.md) is the full documentation. `compass-search --help` describes every option in English.

## Install

**macOS and Linux**, with [Homebrew](https://brew.sh). The Mac package runs on Apple Silicon and Intel:

```sh
brew install 0furkancolak/tap/compass-search
```

**Windows**, with [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install compass-search
```

Installers are on [the page of the latest release](https://github.com/0furkancolak/compass-search/releases/latest): `-setup.exe` for Windows, `.deb` for Debian and Ubuntu. The Windows file is not signed, so Windows warns when it is opened.

From a package: download the archive for your system from the [Releases](https://github.com/0furkancolak/compass-search/releases) page, unpack it, and put the program in a directory on your `PATH`:

```sh
tar -xzf compass-search-*-x86_64-unknown-linux-gnu.tar.gz    # on macOS: unzip compass-search-*.zip
sudo install compass-search-*/compass-search /usr/local/bin/
```

If macOS has no `/usr/local/bin` yet, you can create it with `sudo mkdir -p /usr/local/bin`. The Mac package is signed and approved by Apple. The Windows package is not signed, so Windows warns when a copy downloaded by hand is opened.

From source, with Rust 1.88 or newer:

```sh
git clone https://github.com/0furkancolak/compass-search
cd compass-search
cargo install --locked --path .
```

## Examples

```sh
compass-search 'fn \w+_file' src        # regular expression, only below src
compass-search -F 'a.b(c)'              # literal text
compass-search -S -w -t rust error      # smart case, whole words, only Rust files
compass-search -C2 --heading-context todo   # context and the enclosing function
compass-search -r '$2.$1' '(\w+)_(\w+)' # show matches replaced, in the output only
compass-search --files --changed-within 2d  # names of the files changed in two days
compass-search -z error /var/log        # also inside gzip and zstd files
tail -f server.log | compass-search error - # results as the lines arrive
compass-search --json todo              # messages in the format of rg --json
compass-search --interactive            # search while you type, Enter opens $EDITOR
```

Exit codes are those of `grep`: 0 for a match, 1 for none, 2 for an error. Options for every search can go into `~/.config/compass-search/config`, one per line. `--completions SHELL` prints a completion script.

On the Linux 6.8 source tree with four cores, the speed is equal to `rg` within the noise and 5 to 12 times that of single-threaded `grep`. The Turkish README has the numbers and how to repeat the measurement.

## Limits

- It was developed on Linux. On macOS 27.3, Apple M4, the tests pass and searching, the settings file, zsh completion and the interactive screen (in a pseudo terminal, with `vi`) were tried. Not tried there: a Terminal.app or iTerm2 window, clicking the links of `--hyperlink`, and a speed measurement. On Windows the tests run on a Windows Server 2022 machine of GitHub, but nobody has used it by hand. Paths are written with `\` there, and the settings file is `%USERPROFILE%\.config\compass-search\config`.
- Globs and `.gitignore` rules compare names byte by byte, as `rg` does by default. On macOS, `*.log` does not cover `CASE.LOG`, and a composed `Ö*` does not cover a name stored in decomposed form, although Git ignores both there with its default settings.
- `$VISUAL` and `$EDITOR` are split at spaces and quotes are not understood, so an editor whose path contains a space needs a name on the `PATH`.
- Files are read into memory. Text over 512 MiB, also after unpacking, is skipped with an error.
- UTF-16 is recognised only by its byte order mark. `-z` knows gzip and Zstandard, not xz, bzip2 or zip.
- `--heading-context` looks only at the indentation.
- `-U` cannot be combined with `-v`, `-o`, `-c`, `-m`, `-r`, `--vimgrep`, `--stats` or `--json`.
- The interactive screen shows at most 10,000 results.

## Licence

[Apache-2.0](LICENSE). The packages also contain the libraries listed in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt). Security problems: see [SECURITY.md](SECURITY.md).
