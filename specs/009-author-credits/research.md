# Research: Credit the author of the Rust port and its enhancements

The Technical Context had no `NEEDS CLARIFICATION` markers. These are the design decisions, based
on the repository as of commit `ba5d3b3`.

## 1. Where the About dialog shows the name

- **Decision**: set the developer name (shown under the program name on the first page), add two
  credit sections (port and enhancements; original simulator) and replace the "porte
  prometheuscs" part of the copyright line.
- **Rationale**: the developer name is visible as soon as the dialog opens (SC-002). The two
  sections tell the roles apart (FR-002, US1). All three calls exist in the libadwaita binding the
  project already uses (0.9.2).
- **Alternatives considered**: only the copyright line (buried in the legal page, easy to miss);
  `set_developers` (lists the name under a generic heading that does not say "port"); a legal
  section (meant for third-party licenses).

## 2. Single source for the dialog texts

- **Decision**: constants in `src/app/consts.rs`.
- **Rationale**: that module builds without the `gui` feature, so CI tests the texts without a
  display, and `src/exdocs/index.rs` can use the same name.
- **Alternatives considered**: literals in `dialogs.rs` (compiled only with `gui`, not testable in
  the family builds); `env!("CARGO_PKG_AUTHORS")` as the source (relies on a deprecated field and
  joins several authors with `:`).

## 3. Package information

- **Decision**: `authors = ["Julio C. B. Gardona"]` in `Cargo.toml`, without an email. A test
  checks that it equals the constant.
- **Rationale**: FR-010 asks for it and it is the only author field of the package. The Cargo
  reference (local copy for 1.100) marks the field as deprecated but still supported and surfaced
  in package metadata; it raises no build warning that would break the quality gate.
- **Alternatives considered**: a `[package.metadata]` table (no tool reads it); skipping the field
  (leaves FR-010 unmet).

## 4. Generated examples index

- **Decision**: add the credit sentence to `render_index` in `src/exdocs/index.rs`, then run
  `cargo run --release --bin exdocs -- sync`.
- **Rationale**: `docs/exemplos/README.md` says not to edit it by hand, and
  `tests/example_docs.rs` fails if it differs from what `sync` writes (FR-008, SC-005).
- **Alternatives considered**: editing the Markdown (lost at the next sync, and fails the test).

## 5. PDF book

- **Decision**: change `docs/livro/build_book.py` (PDF author property, title page, "Sobre este
  livro"), then rebuild the committed PDF.
- **Rationale**: the PDF is generated. A trial build of one example succeeded on this machine
  (about 2 s). The current PDF has 1155 pages, 6.5 MB, and author "Projeto PrometheusCS".
- **Consequences**: the rebuild also picks up any document change made since the last build, prints
  today's date and the `HEAD` hash on the title page, and adds a new binary of a few megabytes to
  the git history.
- **Alternatives considered**: patching the PDF's metadata and cover directly (lost at the next
  build).

## 6. Wording that conflicts with the new credit

- **Decision**: reword the three sentences that would contradict or blur it.
  - README: "o crédito é de Paul Falstad e Iain Sharp" becomes a sentence that splits the credit.
  - `assets/ATTRIBUTION.md`: "All assets below come from CircuitJS1" is narrowed to the first
    table, because the same file lists the project's own images further down.
  - Book: "a explicação é deste projeto" names the author of the explanations.
- **Rationale**: FR-002 and FR-005.
- **Alternatives considered**: appending the credit and leaving the sentences (self-contradicting).

## 7. How to verify

- **Decision**: one integration test reads the source of each surface (`tests/credits.rs`); the
  dialog and the PDF are also checked by hand.
- **Rationale**: CI has no display and no LaTeX or `pdfinfo`, so the test reads
  `build_book.py` rather than the PDF.
- **Alternatives considered**: a headless GTK test (new CI setup for three calls); a test that
  parses the PDF (needs a new dependency, against Principle V).
