# Changelog

## 0.1.1 - 2026-12-17

### Fixed

- The physics routine no longer overflows for action magnitudes above 99.
- The core validates the whole `spartan_init.txt` before it creates the database. A bad record used to leave a partial database behind.
- The import tool validates the whole queue first and keeps it if anything fails. It used to empty the queue even after an error.
- The import, snapshot and audit tools exit with 1 when the database is missing or a file operation fails.
- `spartanGen.py` exits with 1 when it cannot write its file.

## 0.1.0

First release.
