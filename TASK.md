# compass-search

Dosyalarda paralel arama yapar (küçük ripgrep).

## Requirements

- Search a directory in parallel with a regular expression or a literal string, respecting `.gitignore`.
- Options: ignore case, context lines, file type or glob filter, count only, file names only.
- Coloured output only on a terminal; output of one file is never mixed with another; exit codes 0, 1 and 2 as in `grep`.
- Skip binary files, handle invalid UTF-8 and very long lines, stop quietly on a closed pipe.
- Measure against `rg` or `grep` on a real source tree and put the honest numbers in the README.

## Done

Every check in `CLAUDE.md` passes, the program was run and its output seen, the README is complete, and a pull request to `main` is open with its CI green.
