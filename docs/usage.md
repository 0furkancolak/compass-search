# Compass Search: usage

[Main page](../README.md) | [Türkçe](usage.tr.md)

## Usage

```console
$ compass-search -C1 'fn walkers\(' src
src/walk.rs-63-/// One walker applies the same settings to all of its paths, so different settings need separate ones.
src/walk.rs:64:pub fn walkers(args: &Args, roots: &[PathBuf]) -> Result<Vec<Walker>, Box<dyn Error>> {
src/walk.rs-65-    let mut groups: Vec<(Settings, Vec<&Path>)> = Vec::new();
```

Common examples:

```sh
compass-search 'fn \w+_file' src        # regular expression, only below src
compass-search -F 'a.b(c)'              # literal text
compass-search -i todo                  # any case
compass-search -t rust -g '!tests/**' x # only Rust files, without the tests
compass-search -c unwrap                # number of matching lines per file
compass-search -l unwrap                # only the file names
compass-search -- --force               # a pattern that starts with a dash
compass-search -w -e kfree -e kmalloc   # either pattern, as a whole word
compass-search -o 'https?://\S+' docs   # only the matching parts
compass-search -v '^#' settings.conf    # the lines that do not match
compass-search -U 'unsafe \{\n\s*let'   # a match that spans lines
ps aux | compass-search firefox -       # text from a pipe
compass-search --sort path -m1 TODO     # fixed order, one line per file
compass-search --interactive            # search while you type
compass-search --heading-context todo   # with the lines of the function or heading around the match
compass-search -r '$2.$1' '(\w+)_(\w+)' # show the match replaced, in the output only
compass-search --files --changed-within 2d # names of the files changed in the last two days
compass-search -z error /var/log        # also inside gzip and zstd files
tail -f server.log | compass-search error - # as the lines arrive
```

**What to look for**

| Option | Meaning |
|:--|:--|
| `-e PATTERN`, `--regexp` | Pattern to look for, repeatable. With it, all plain arguments are paths |
| `-f FILE`, `--file` | Reads patterns from a file, one per line. `-` is standard input |
| `-F`, `--fixed-strings` | Takes the pattern as literal text |
| `-i`, `--ignore-case` | Upper and lower case match alike |
| `-S`, `--smart-case` | Works like `-i` unless the pattern has a capital letter |
| `-s`, `--case-sensitive` | Tells upper and lower case apart (default) |
| `-w`, `--word-regexp` | Whole words only |
| `-v`, `--invert-match` | Selects the lines that do not match |
| `-U`, `--multiline` | A match may span several lines |
| `-m N`, `--max-count` | Selects at most N lines per file |

**Where to look**

| Option | Meaning |
|:--|:--|
| `-t TYPE`, `--type` | File type (`rust`, `py`, `js`...), repeatable. The names are those of ripgrep |
| `-T TYPE`, `--type-not` | Skips files of this type |
| `--type-add NAME:GLOB` | Defines a new type or extends one, for example `'web:*.{html,css}'` |
| `--type-list` | Lists the known types and their patterns |
| `-g GLOB`, `--glob` | File pattern, excludes with a leading `!`, repeatable. Relative to the current directory |
| `--max-depth N` | Goes at most N directories deep |
| `--max-filesize SIZE` | Skips larger files (`500K`, `10M`). Does not apply to a file that you name |
| `--changed-within TIME`, `--changed-before TIME` | Filters by the time of the last change (`30m`, `2h`, `3d`, `1w`) |
| `-z`, `--search-zip` | Also looks inside files compressed with gzip or Zstandard |
| `--no-ignore`, `--hidden` | Also searches ignored or hidden files |

**What to print**

| Option | Meaning |
|:--|:--|
| `-A N`, `-B N`, `-C N` | Shows N lines after, before or on both sides of a match |
| `--heading-context` | Adds the function, class or heading lines that contain the match, as `file=line=text` |
| `-o`, `--only-matching` | Prints only the matching parts, each on its own line |
| `-r TEXT`, `--replace` | Shows this text in place of the match. `$1` and `${name}` are captured groups. No file is changed |
| `-n`, `--line-number` | Prints line numbers (default) |
| `-N`, `--no-line-number` | Leaves line numbers out. If both are given, the last one counts. `--json` always has numbers |
| `--column` | Also prints the column of the first match, counted in bytes from 1 |
| `--vimgrep` | Prints `file:line:column:text` for each match, for editors |
| `-c`, `--count` | Prints the number of matching lines, and nothing for files without a match |
| `-l`, `--files-with-matches` | Prints only the names of files with a match |
| `--files-without-match` | Prints only the names of files without a match |
| `--files` | Searches nothing and lists the files that would be searched |
| `--json` | Prints one JSON message per line, in the format of `rg --json` |
| `--stats` | Prints totals at the end: matches, lines, files, bytes, time |
| `--sort KEY`, `--sortr KEY` | Order by `path` or `modified`, reversed with `--sortr`. Searches on one thread |
| `--hyperlink` | Makes file names clickable in the terminal when colour is on |
| `--max-columns N` | Shortens a long line to about N bytes around its first match, `0` never shortens |
| `--color auto\|always\|never` | Colour. `auto` uses it only on a terminal and respects `NO_COLOR` |

**Other options**

| Option | Meaning |
|:--|:--|
| `--interactive` | Opens the screen that searches while you type |
| `--no-config` | Does not read the settings file |
| `--completions SHELL` | Prints a completion script (`bash`, `zsh`, `fish`, `elvish`, `powershell`) |
| `-j N`, `--threads` | Number of threads |

The exit codes are those of `grep`: `0` for a match, `1` for none, `2` for an error. If one file cannot be read, the others are still searched and the code is `2`.

### The live screen

`compass-search --interactive [PATTERN] [PATH...]` searches while you type. The results are on the left, and that part of the file is on the right, or below in a narrow window.

| Key | Action |
|:--|:--|
| `↑` `↓`, `Ctrl-P` `Ctrl-N`, `PgUp` `PgDn` | Selects a result |
| `Enter` | Opens the line in `$VISUAL`, else `$EDITOR`, else `vi`. You return to the screen when you close it |
| `←` `→` `Home` `End`, `Ctrl-W`, `Ctrl-U` | Moves within the pattern, deletes a word or everything before the cursor |
| `Ctrl-R` | Searches again |
| `Esc`, `Ctrl-C` | Quits |

Options that say how and where to search, such as `-i`, `-S`, `-F`, `-t`, `-g` and `-z`, work here too. VS Code and its variants, Helix, Sublime Text and Zed receive the line number in their own notation, other editors as `+LINE file`.

### The settings file

Options that you want in every search can go into `~/.config/compass-search/config`, or below `XDG_CONFIG_HOME` if that is set. `COMPASS_SEARCH_CONFIG` can name another file. Each line is one option, and lines that start with `#` are comments:

```
# The value is on the same line, after =
--smart-case
--glob=!*.min.js
```

The command line wins over the settings file. `--no-config` ignores the file, which is a good idea in scripts. A settings file in the searched directory is not read, on purpose: a downloaded project could otherwise hide its own files from your search.

### Shell completion

```sh
compass-search --completions zsh > ~/.zfunc/_compass-search   # a directory in fpath
compass-search --completions bash > ~/.local/share/bash-completion/completions/compass-search
```

### Standard input

The path `-` searches standard input, which appears as `<stdin>` in the results. If it is the only source, results are printed as the lines arrive, and `-m N` and `-l` stop after enough matches without waiting for the end. Without any path the program behaves like `rg`: it searches standard input if that is a pipe, a socket or a file, and the current directory otherwise.

This rule can surprise you in loops and in some automated environments. The program reads the whole list of a `while read` loop, and a pipe or socket that stays open makes it wait. For this reason it first writes a note to stderr when it is about to search standard input without having been given a path. In scripts it is enough to write the path:

```sh
while read -r name; do compass-search "$name" .; done < list.txt
```

## Installing from an archive

Download the archive for your system from the [Releases](https://github.com/0furkancolak/compass-search/releases) page, unpack it and put the program in a directory on your `PATH`:

```sh
tar -xzf compass-search-*-x86_64-unknown-linux-gnu.tar.gz    # on macOS: unzip compass-search-*.zip
sudo install compass-search-*/compass-search /usr/local/bin/
```

If macOS has no `/usr/local/bin` yet, create it first with `sudo mkdir -p /usr/local/bin`.

## How it works

1. **Walking** (`walk.rs`): the `ignore` library walks the directories on several threads and applies `.gitignore`, `.ignore`, type and glob rules.
2. **Reading** (`source.rs`): the first 8 KiB of a file are read first. A file with a NUL byte there counts as binary and is skipped. UTF-16 text with a byte order mark is converted to UTF-8, and with `-z` compressed data is recognised by its first bytes and unpacked. Standard input is searched in chunks of whole lines (`stream.rs`).
3. **Pattern** (`pattern.rs`): for speed, a file is searched in one piece and not line by line. To keep that correct, the pattern is rewritten so that it can never consume a line end: `[^a]` does not cover the line end, and `\A` means the start of a line. With `-U` this step is left out.
4. **Lines** (`matches.rs`, `lines.rs`, `context.rs`, `headings.rs`): selected lines are numbered, context and heading lines are added, and overlapping groups are merged.
5. **Format** (`render.rs`, `json.rs`): lines are written as text or JSON.
6. **Output** (`output.rs`): the output of each file is prepared in memory and then written at once under a lock, so files never mix. If the pipe closes (`| head`), the search ends quietly.
7. **Live screen** (`interactive/`): runs the same walking and matching in the background. A search starts when you pause typing, and a changed pattern drops the old search.

Invalid UTF-8 bytes are searched and printed as they are. On a terminal, lines longer than 1000 bytes are shortened. A pipe or file always receives the full line.

## Speed

Measured on the Linux 6.8 source tree of Ubuntu (83,558 text files) on a cloud virtual machine with 4 cores (Intel Xeon 2.10 GHz), with the files in the disk cache. Compared with ripgrep 16.0.0 and GNU grep 3.11. The values are milliseconds, mean ± standard deviation:

| Search | compass-search | rg | grep | compass-search -j1 | rg -j1 |
|:--|--:|--:|--:|--:|--:|
| Literal text, `EXPORT_SYMBOL_GPL` | 188 ± 7 | 193 ± 7 | 1143 ± 88 | 631 ± 11 | 618 ± 13 |
| Regular expression, `static\s+int\s+\w+_probe\(` | 229 ± 16 | 221 ± 6 | 1209 ± 30 | 751 ± 4 | 657 ± 32 |
| Any case, `todo\|fixme` | 236 ± 7 | 231 ± 7 | 2787 ± 144 | 781 ± 14 | 718 ± 53 |
| No match | 182 ± 6 | 187 ± 12 | 1185 ± 38 | 599 ± 22 | 596 ± 36 |

What to know when you read these numbers:

- **With all cores, the difference to `rg` is within the noise**, so "faster than rg" would be wrong. On one thread the regular expression took about 14% longer than with `rg`. Both programs use the same libraries for walking and searching, and most of the speed comes from there.
- `grep` uses one thread, so the fair comparison is with the `-j1` columns. It also does not know `.gitignore` and searches 353 files more.
- A cold disk, a single huge file and macOS were not measured.

With `rg` and `hyperfine` installed you can repeat the measurement:

```sh
cargo build --release --locked
scripts/benchmark.sh /path/to/source/tree
```

### Comparing the results

In the `kernel/` directory of the kernel, 78 combinations of options were tried, 68 against ripgrep 16.0.0 and 10 against GNU grep 3.11. In 77 of them the sorted output and the exit code were identical. The only difference is `-m N -A M`, which follows `grep` on purpose, as the table below says.

Where the two programs disagree, Compass Search does this:

| Case | Behaviour |
|:--|:--|
| `-c -o` | Counts lines, like `grep` (`rg` counts matches) |
| Empty match with `-o` | Not printed, like `grep`, but the exit code is `0` |
| `-m N -A M` | Like `grep`: a match after the limit appears as a context line |
| `-o -v` | Prints the whole line, like `rg` (`grep` prints nothing) |
| `-o` with context | Prints the context lines too, like `rg` |
| Several `-e` with `-r` | `$1` is the first group of the pattern that matched (`rg` numbers the groups of all patterns together) |
| `--stats` | Goes to stdout, like `rg`. The number of printed bytes and a separate search time are missing |

## Limits

- On macOS 27.3, Apple M4, the tests passed. Searching, unreadable files, symbolic links, input from pipes and sockets, the settings file and the live screen were also tried by hand. For 18 selected combinations of options, the sorted output and exit code were the same as those of ripgrep 15.2.0. The speed was not measured on macOS. On Windows the tests run on a Windows Server 2022 machine of GitHub, and nobody has used the program there by hand. Paths are written with `\` there, and the settings file is `%USERPROFILE%\.config\compass-search\config`.
- macOS opens files without telling apart upper and lower case or the Unicode form of a letter (a single `Ö`, or `O` plus two dots), but `-g` patterns and `.gitignore` rules compare names byte by byte. `rg` does the same by default. The rule `*.log` does not cover `CASE.LOG`, and an `Ö*` typed as one letter does not cover a file whose name is stored in decomposed form. Git ignores both with its default settings on macOS.
- Without `--sort path` the order of the files can change with every run. The lines of one file are always in order.
- `--heading-context` does not know the language and looks only at the indentation. It finds no headings in text without indentation, such as Markdown, and takes a label at the start of a line in C for a heading. It cannot be combined with `--json`.
- `-U` cannot be combined with `-v`, `-o`, `-c`, `-m`, `-r`, `--vimgrep`, `--stats` or `--json`. `rg` counts matches instead of lines in these cases, and doing the same would make the program noticeably larger.
- `-r` cannot be combined with `--json`. `--stats` cannot be combined with `--json` or `--files`.
- The `--json` output lacks the statistics of `rg` (the `stats` field and the `summary` message). Shortened lines and colour do not apply to JSON.
- Standard input is searched only after it has been read to the end when it is combined with `-U`, `-z`, `--heading-context`, UTF-16 text or other paths. If binary data arrives, a note is written and the search ends there.
- Files are read into memory whole. A text file over 512 MiB, or a compressed file that exceeds this size when unpacked, is not searched. A warning is written and the exit code is `2`.
- UTF-16 is recognised only by its byte order mark. Without one, its NUL bytes make the file count as binary. Binary files are skipped without a warning.
- `$` takes `\n` for the line end. In files with Windows line ends (`\r\n`), `text$` does not match, but `text\r?$` does. `rg` does the same by default.
- `-z` knows only gzip and Zstandard. It does not open bzip2, xz or zip, and a tar archive counts as one binary file.
- The filters for time and size trust the values reported by the file system. A file whose time cannot be read is searched.
- The live screen shows at most 10,000 results, and which ones these are can change when there are more. The preview covers 150 lines before and after. The screen cannot be combined with `-e`, `-f`, `-U`, `-o`, `-r` or the options for the output format.
- The live screen was tried on Linux in `tmux` with `vim`, and on macOS in a pseudo terminal with `vi` and a stand-in editor. It was not tried in a Terminal.app or iTerm2 window. The command lines for other editors were checked only by unit tests, without starting the editors. `$VISUAL` and `$EDITOR` are split at spaces and quotes are not understood. If the path of your editor contains a space (such as `subl` inside `Sublime Text.app`), use a name without spaces on your `PATH`.
- The output of `--hyperlink` was tested byte by byte, but nobody has clicked it in a real terminal. Of the completion scripts, the one for bash and, on macOS, the one for zsh were run. The others were not tried.
- `.gitignore` counts even without a Git repository, and those in parent directories are read too. A search inside a repository does not apply rules from above it. If your home directory has a `.gitignore` that ignores everything, searches outside of repositories may need `--no-ignore`.
- Symbolic links are followed only if you name them on the command line. `--hidden` also searches the `.git` directory.
- Lines are written to the terminal as they are. Like `grep` and `rg`, the program does not remove terminal control characters found in a file. The live screen does.

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Unit tests are in `src/<module>/tests.rs`. Tests that run the real program are in `tests/end_to_end/`.

The steps for packaging and releases are in [docs/YAYIN.md](YAYIN.md) (in Turkish).
