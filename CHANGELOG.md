# Changelog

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
