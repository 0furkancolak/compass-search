# compass-search

Dosyalarda paralel arama yapar (küçük ripgrep).

## Requirements

- Search a directory in parallel with a regular expression or a literal string, respecting `.gitignore`.
- Options: ignore case, context lines, file type or glob filter, count only, file names only.
- Select lines that do not match, whole words only, several patterns at once, matches that span lines, and at most N lines per file.
- Print only the matching parts, or JSON messages in the format of `rg --json`.
- Search standard input when the path is `-` or when no path is given and text is piped in, never silently in place of files.
- Sort the output by path on request.
- Search while the user types on request: a screen with the results, a preview of the file, and the user's editor on Enter.
- Read patterns from a file; choose smart case; show a replacement in the output only; print columns, one line per match for editors, totals, and clickable paths.
- List the files that would be searched or that do not match; let the user define file types; filter by depth, size and time of change; sort by path or time in either direction.
- Search gzip and Zstandard files up to a bounded unpacked size, and UTF-16 text with a byte order mark.
- Print results of streamed standard input as the lines arrive.
- Show the function or heading around a match, based on indentation.
- Read default options from a file of the user, never from the searched directory; print shell completion scripts.
- Never change a file.
- Coloured output only on a terminal; output of one file is never mixed with another; exit codes 0, 1 and 2 as in `grep`.
- Skip binary files, handle invalid UTF-8 and very long lines, stop quietly on a closed pipe.
- Measure against `rg` or `grep` on a real source tree and put the honest numbers in the README.
- Be ready for a public release: a package with its licences, a logo, installation notes, a changelog and a short English README. Publishing itself stays with the owner.

## Done

Every check in `CLAUDE.md` passes, the program was run and its output seen, the README is complete, and a pull request to `main` is open with its CI green.
