# Quickstart: validate the credits

Run from the repository root. Expected texts are in
[contracts/credit-surfaces.md](contracts/credit-surfaces.md).

## Prerequisites

- The build requirements in the README (Rust, GTK 4, libadwaita).
- For the book: `python3`, `xelatex`, `rsvg-convert`, and `pdfinfo` / `pdftotext` for the checks.

## 1. Automated checks

```bash
cargo fmt --check
```

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
cargo test
```

```bash
cargo test --test credits
```

Expected: all pass. `cargo test` includes the check that the committed examples index equals what
`sync` writes.

## 2. About dialog (User Story 1)

```bash
cargo run --release --features gui
```

Open the menu and choose **Sobre…**.

- The name appears under the program name without being cut off, at the default size.
- The credits page shows both sections, each with its own people.
- The legal page shows the copyright line with both the original authors and the port author.
- Change the language in Opções > Idioma, restart if asked, and open it again: the name is the
  same.

## 3. Generated index (SC-005)

```bash
cargo run --release --bin exdocs -- sync
```

Expected: `nada mudou`, and `docs/exemplos/README.md` still holds the credit.

## 4. PDF book

```bash
python3 docs/livro/build_book.py
```

```bash
pdfinfo docs/livro-circuitos-de-exemplo.pdf
```

```bash
pdftotext -f 1 -l 4 docs/livro-circuitos-de-exemplo.pdf -
```

Expected: `Author: Julio C. B. Gardona`; the name on the title page and in "Sobre este livro"; the
original authors still named; page count close to 1155.

## 5. Nothing lost (SC-003)

```bash
git diff -U0 -- . ':!docs/livro-circuitos-de-exemplo.pdf' ':!specs'
```

Expected: every removed line that named Paul Falstad or Iain Sharp has a replacement that still
names them, and no source file header changed.

## 6. All surfaces (SC-001)

```bash
git grep -l "Julio C. B. Gardona" -- . ':!specs' ':!tests'
```

Expected: `Cargo.toml`, `README.md`, `assets/ATTRIBUTION.md`, `docs/exemplos/README.md`,
`docs/guia-do-usuario.md`, `docs/livro/build_book.py` and `src/app/consts.rs` (plus
`src/exdocs/index.rs` only if its test spells the name). The PDF is checked in step 4.
