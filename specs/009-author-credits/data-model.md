# Data Model: Credits

No data is stored or exchanged. The model is the set of fixed texts the program and the documents
share.

## Credit

| Role | Who | Covers |
|------|-----|--------|
| Port and enhancements | Julio C. B. Gardona | The Rust port, its enhancements, and the project's own material (explanations, artwork, screenshots) |
| Original simulator | Paul Falstad, Iain Sharp | CircuitJS1 and the imported circuits, translations and component icons |
| Third-party glyphs | As listed in `assets/ATTRIBUTION.md` | Interface icons; unchanged by this feature |

Rules:

- The name is written exactly "Julio C. B. Gardona", on one line (FR-001).
- A role never covers material of another role (FR-002).
- Existing notices are only added to, never removed (FR-003).
- No credit carries an email, URL or other contact (FR-012).

## Constants (`src/app/consts.rs`)

| Name | Value | Used by |
|------|-------|---------|
| `AUTHOR` | `Julio C. B. Gardona` | About dialog, examples index, tests |
| `ORIGINAL_AUTHORS` | `Paul Falstad`, `Iain Sharp` | About dialog, tests |
| `PORT_CREDIT_TITLE` | `Porte em Rust e melhorias` | About dialog |
| `ORIGINAL_CREDIT_TITLE` | `Simulador original (CircuitJS1)` | About dialog |
| `ABOUT_COPYRIGHT` | `© Paul Falstad e Iain Sharp (CircuitJS1); porte em Rust e melhorias: Julio C. B. Gardona` | About dialog |

`ABOUT_COPYRIGHT` is a literal; a test checks that it contains `AUTHOR` and each of
`ORIGINAL_AUTHORS`.

## Surface

Each of the seven surfaces has a source (the file edited) and, for two of them, a generated output.

| Surface | Source | Generated output |
|---------|--------|------------------|
| About dialog | `src/app/consts.rs`, `src/app/dialogs.rs` | — |
| README | `README.md` | — |
| User guide | `docs/guia-do-usuario.md` | — |
| PDF book | `docs/livro/build_book.py` | `docs/livro-circuitos-de-exemplo.pdf` |
| Examples index | `src/exdocs/index.rs` | `docs/exemplos/README.md` |
| Asset attribution | `assets/ATTRIBUTION.md` | — |
| Package information | `Cargo.toml` | — |
