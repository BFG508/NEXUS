# Changelog

## 1.0.0 - 2026-12-29

### Added

- `src/catalog.R` checks the catalog: columns, numbers, repeated planets and usable rows. Errors name the column and the row.
- `scripts/process_data.R` accepts `--output=FILE`.
- `tests/browser.R` opens the dashboard in a real browser, checks it at five widths and saves screenshots.
- Tests for empty, malformed and incomplete catalogs.
- The README defines what 1.x keeps stable.

### Changed

- A mass of zero or less counts as missing.
- Planets at the same distance are ordered by name.
- The functions are in `src/` and the tests in `tests/`, with one folder less each.
- The labels of the dashboard say what each control does. It starts with the planets above an index of 0.5, and the sliders use its accent color.
- The dashboard fits phones of 320 pixels of width, and its controls are larger on touch screens.
- The dashboard shows the new logo. The earlier one is kept in `brand/archive/`.

### Fixed

- A catalog without usable planets no longer replaces the processed table with an empty one.
- `fetch_data.R` keeps the previous download when the server answers with an error page.
- The Drake equation no longer rounds small results to zero, and the notes and page numbers of the dashboard have enough contrast to read.
- `evaluate_biosignatures` accepts a table without rows.

## 0.1.1 - 2026-12-19

### Fixed

- The Earth Similarity Index uses the published exponents, each weight divided by the number of properties. Mars gives the published 0.70 instead of 0.24. All scores rise; the order of the planets does not change.
- Thermal classes compare the organism limits with a surface temperature estimate (equilibrium temperature plus 33 K, the value for Earth). Earth used to be classified as cryptobiosis.
- A planet without temperature is `Unknown` instead of sterile.
- The planet table shows catalog names as text, never as markup.

### Changed

- The dashboard says that atmospheres and biosignatures are simulated.

## 0.1.0

First release.
