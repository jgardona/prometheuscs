# Contract: Credit surfaces

The text each surface shows. Line breaks may differ, but the name "Julio C. B. Gardona" is never
split across lines. Constant names are defined in [data-model.md](../data-model.md).

## C1. About dialog (FR-004)

| Element | Value |
|---------|-------|
| Developer name | `AUTHOR` |
| Credit section 1 | title `PORT_CREDIT_TITLE`, people: `AUTHOR` |
| Credit section 2 | title `ORIGINAL_CREDIT_TITLE`, people: `ORIGINAL_AUTHORS` |
| Copyright | `ABOUT_COPYRIGHT` |

Unchanged: application name, icon, version, comments, license, website.

## C2. README (FR-005)

In "De onde vem", after the introduction of the original authors:

> O porte para Rust e as melhorias deste projeto são de **Julio C. B. Gardona**.

The sentence "Se você gosta deste programa, o crédito é de Paul Falstad e Iain Sharp." becomes:

> Se você gosta deste programa, o crédito do simulador original é de Paul Falstad e Iain Sharp;
> o do porte em Rust e das melhorias, de Julio C. B. Gardona.

In "Licença", after the first paragraph:

> Porte em Rust e melhorias: Julio C. B. Gardona.

## C3. User guide (FR-006)

A paragraph in the introduction, before "Sumário":

> **Créditos.** O prometheuscs é um porte em Rust, com melhorias, feito por Julio C. B. Gardona.
> O simulador original, CircuitJS1, é de Paul Falstad e Iain Sharp.

In section 8, the empty description of the `Sobre…` row becomes `Versão, autoria e licença`.

## C4. PDF book (FR-007)

| Place | Value |
|-------|-------|
| PDF author property | `Julio C. B. Gardona` |
| Title page, below the subtitle block | `Porte em Rust e explicações: Julio C. B. Gardona` |
| "Sobre este livro", origin paragraph | `Os circuitos vêm da coleção do simulador original de Paul Falstad e Iain Sharp (CircuitJS1); o porte em Rust e as explicações são de Julio C. B. Gardona.` |

The license sentence that follows is unchanged.

## C5. Examples index (FR-008)

A paragraph written by `render_index`, after the first paragraph:

> Os circuitos vêm do CircuitJS1, de Paul Falstad e Iain Sharp; as explicações são de Julio C. B. Gardona.

## C6. Asset attribution (FR-009)

- The opening sentence refers to the assets of the first table only: "The assets in the first table
  come from CircuitJS1 …". Copyright and license text stay.
- Under "Imagens do próprio projeto", before the table:
  `Material próprio do projeto, de Julio C. B. Gardona, sob GPL-2.0-or-later. Os circuitos que aparecem nas capturas são do CircuitJS1.`
- The two tables are unchanged.

## C7. Package information (FR-010)

```toml
authors = ["Julio C. B. Gardona"]
```

## Acceptance checks common to all surfaces

- Contains `Julio C. B. Gardona` (FR-001).
- Original authors still present wherever they are today (FR-003).
- No `@` or `<...>` contact next to the credit (FR-012).
