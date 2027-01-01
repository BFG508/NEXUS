# Changelog

## [1.1.1] - 2027-01-01

### Changed
- The README holds the method, the steps to add a corpus and the stability rules that were in `docs/`.
- `notebooks/` is now `examples/`, the bibliography is at the top, and the synthetic texts share one folder.
- The project has a logo.

### Fixed
- The pipeline no longer prints an error of Git when it runs outside a checkout.

## [1.1.0] - 2026-09-06

### Fixed
- Required Procrustes alignments to have enough anchors for the actual embedding dimension and full numerical anchor rank.
- Added deterministic frequency-stability filtering and row-normalized anchor fitting.
- Rejected unsupported cross-language semantic comparisons in the monolingual baseline.
- Removed the implicit `dirname(dirname(config_path))` project-root assumption in favor of an explicit portable config root.
- Stopped semantic bootstrap from swallowing unexpected exceptions.
- Withheld semantic confidence intervals when too few valid bootstrap replicates survive.
- Strengthened raw corpus-manifest validation and normalized configured lexicon terms with the same tokenizer.

### Changed
- Reworked semantic bootstrap to build/alignment each resampled embedding pair once and reuse it across all concepts.
- Switched within-document resampling to circular moving blocks with exact document-length preservation.
- Added explicit configured comparison pairs.
- Increased CSV floating-point output precision and expanded run provenance with dirty-tree/root information.
- Reduced the synthetic demonstration embedding dimension to a scale supported by its small shared vocabulary.

### NEXUS
- Added repository-level `semantic_culture_profile.v1` export and explicit-policy ETHOS-to-EDEN adapters without adding integration code to the standalone ETHOS release.
- Migrated active documentation to the NEXUS English/GIDEON-style presentation while preserving historical release ZIPs unchanged.

All notable changes to this project will be documented in this file.

## [1.0.0] - 2026-09-06

### Stable
- Promoted the v0.2.0 correctness and reproducibility baseline to the first stable ETHOS research-framework release.
- Declared the exported public API stable for the 1.x series.
- Added an explicit API-stability and compatibility policy.

### Compatibility
- No source-code, test, numerical or methodological behavior changes relative to v0.2.0.
- The synthetic corpus remains a software validation fixture and is not historical evidence.

## [0.2.0] - 2026-09-06

### Fixed
- Preserved document boundaries throughout concept matching, co-occurrence, contextual valence, PPMI-SVD embeddings and semantic-shift analysis.
- Reworked block bootstrap so sampled blocks remain independent sequences and cannot create artificial cross-block contexts.
- Moved the Julia test entry point from `tests/` to the standard `test/` directory so `Pkg.test()` and `julia-runtest` execute the suite correctly.
- Added group-level metadata validation for label, period and analysis language.

### Added
- Regression tests for document-boundary isolation, deterministic bootstrap, TF-IDF values, PPMI invariants and Procrustes orthogonality.
- Extended run provenance with ETHOS version, Git commit when available, OS, architecture, CPU/thread information and BLAS vendor.
- CI corpus validation and end-to-end pipeline smoke test.

### Changed
- Optimized TF-IDF by precomputing document row totals.
- Clamped cosine similarity to its mathematical range and added explicit rejection of degenerate embedding dimensions.
- Tightened required corpus-manifest fields and corpus validation.
- The pipeline now uses boundary-preserving token-sequence collections internally while retaining single-sequence public methods for compatibility.

## [0.1.1] - 2026-09-06

### Changed
- Consolidated package metadata, scripts, tests, reports, documentation, citation information, fixtures, and repository paths under the canonical ETHOS identity.
- Defined the canonical acronym as **Evolution of Textual Humanism, Ontology and Semantics**.
- Preserved the original project specification for provenance.

### Compatibility
- No methodological, numerical, or scientific behavior changes relative to v0.1.0.

## [0.1.0] - 2026-09-06

### Added
- Reproducible corpus manifest and checksum validation.
- Configurable Unicode-aware tokenization and task-specific preprocessing.
- Word-level and concept-level analysis with multiword aliases.
- Frequency, document-term matrix, TF-IDF, co-occurrence and PPMI baselines.
- PPMI-SVD word embeddings implemented with Julia standard libraries.
- Orthogonal Procrustes alignment for cross-corpus semantic comparison.
- Concept semantic-shift metrics and block-bootstrap uncertainty estimates.
- Transparent contextual-valence analysis with local negation handling.
- PCA-based visualization exported as dependency-free SVG.
- End-to-end pipeline, tests, CI, documentation and synthetic example corpus.
