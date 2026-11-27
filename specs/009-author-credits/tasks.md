---

description: "Task list for crediting the author of the Rust port and its enhancements"
---

# Tasks: Credit the author of the Rust port and its enhancements

**Input**: Design documents from `/specs/009-author-credits/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/credit-surfaces.md,
quickstart.md

**Tests**: included. The constitution requires test-first development (Principle II): write the
test, see it fail, then implement.

**Organization**: tasks are grouped by user story so each can be done and checked on its own.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: can run in parallel (different files, no dependency on an unfinished task)
- **[Story]**: US1 (About dialog), US2 (README), US3 (other documents and package information)

## Rules for every task

From data-model.md, quoted:

- "The name is written exactly "Julio C. B. Gardona", on one line (FR-001)."
- "A role never covers material of another role (FR-002)."
- "Existing notices are only added to, never removed (FR-003)."
- "No credit carries an email, URL or other contact (FR-012)."

User-facing credit text is in Portuguese (FR-011). Do not change source file headers, the
individual documents `docs/exemplos/<name>.md`, `LICENSE` or anything under `specs/` other than
this task list. Commit only if the user asks.

---

## Phase 1: Setup

**Purpose**: confirm the starting point

- [X] T001 From the repository root, run `cargo test --test example_docs --test about_icon` and
  `cargo run --release --bin exdocs -- sync`; expect the tests to pass and `nada mudou`, so that
  later changes to `docs/exemplos/README.md` come only from this feature. Report any difference
  before going on

---

## Phase 2: Foundational (blocks all user stories)

**Purpose**: the name and the original authors in one place

- [X] T002 Create `tests/credits.rs`: first line `// SPDX-License-Identifier: GPL-2.0-or-later`;
  `#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]` with the comment used in
  `tests/about_icon.rs`; a `//!` module comment; a helper `read(path: &str) -> String` that reads a
  file relative to `env!("CARGO_MANIFEST_DIR")`; and the test `the_author_constants_are_exact`,
  asserting that `prometheuscs::app::consts::AUTHOR == "Julio C. B. Gardona"` and
  `ORIGINAL_AUTHORS == ["Paul Falstad", "Iain Sharp"]`
- [X] T003 Run `cargo test --test credits` and confirm it fails because the constants do not exist
- [X] T004 In `src/app/consts.rs`, after `PROGRAM_NAME`, add
  `pub const AUTHOR: &str = "Julio C. B. Gardona";` and
  `pub const ORIGINAL_AUTHORS: [&str; 2] = ["Paul Falstad", "Iain Sharp"];`, each with a `///`
  comment stating its role (author of the Rust port and enhancements; authors of the original
  CircuitJS1). The file must keep building without the `gui` feature. Run
  `cargo test --test credits` and confirm it passes

**Checkpoint**: the constants exist; the user stories can start

---

## Phase 3: User Story 1 - See who made the port from inside the program (Priority: P1) 🎯 MVP

**Goal**: the **Sobre…** dialog names the port author and the original authors, with their roles.

**Independent Test**: run the program, open **Sobre…** and find both the port author and the
original authors, each under its role (quickstart.md, section 2).

### Tests for User Story 1

- [X] T005 [US1] Add to `tests/credits.rs` the test `the_about_texts_credit_both_roles`, asserting
  in `prometheuscs::app::consts`: `PORT_CREDIT_TITLE == "Porte em Rust e melhorias"`;
  `ORIGINAL_CREDIT_TITLE == "Simulador original (CircuitJS1)"`;
  `ABOUT_COPYRIGHT == "© Paul Falstad e Iain Sharp (CircuitJS1); porte em Rust e melhorias: Julio C. B. Gardona"`;
  `ABOUT_COPYRIGHT` contains `AUTHOR` and each of `ORIGINAL_AUTHORS`; and it contains no `@`.
  Run `cargo test --test credits` and confirm it fails

### Implementation for User Story 1

- [X] T006 [US1] In `src/app/consts.rs` add the constants `PORT_CREDIT_TITLE`,
  `ORIGINAL_CREDIT_TITLE` and `ABOUT_COPYRIGHT` (all `pub const &str`, literal values exactly as in
  T005, each with a `///` comment); run `cargo test --test credits` and confirm it passes
- [X] T007 [US1] In `pub fn about` of `src/app/dialogs.rs`: call
  `d.set_developer_name(super::consts::AUTHOR)`;
  `d.add_credit_section(Some(super::consts::PORT_CREDIT_TITLE), &[super::consts::AUTHOR])` and then
  `d.add_credit_section(Some(super::consts::ORIGINAL_CREDIT_TITLE), &super::consts::ORIGINAL_AUTHORS)`;
  replace the `set_copyright(&format!(...))` call with
  `d.set_copyright(super::consts::ABOUT_COPYRIGHT)`. Leave application name, icon, version,
  comments, license type and website as they are. Run `cargo build --features gui`
- [X] T008 [US1] Check the dialog built from `src/app/dialogs.rs` as in
  `specs/009-author-credits/quickstart.md` section 2 (`cargo run --release --features gui`, open
  **Sobre…**): name visible and not cut off at the default size, two credit sections with the right
  people, copyright line with both roles, same name after changing the language. If no display is
  available or the dialog cannot be inspected, say so and leave this task unchecked

**Checkpoint**: User Story 1 works on its own (MVP)

---

## Phase 4: User Story 2 - See who made the port from the project page (Priority: P2)

**Goal**: the README says who ported and enhanced the program, with no contradicting sentence.

**Independent Test**: read `README.md` alone and answer "who wrote the original?" and "who wrote
this port?".

### Tests for User Story 2

- [X] T009 [US2] Add to `tests/credits.rs` a helper that returns the text of a `## ` section of a
  Markdown file, and the test `the_readme_credits_both_roles`: the sections `## De onde vem` and
  `## Licença` of `README.md` each contain `AUTHOR` and each of `ORIGINAL_AUTHORS`; with runs of
  whitespace collapsed to one space, the file does not contain
  `Se você gosta deste programa, o crédito é de Paul Falstad e Iain Sharp.`; and no line that
  contains `AUTHOR` contains `@`. Run `cargo test --test credits` and confirm it fails

### Implementation for User Story 2

- [X] T010 [US2] Edit `README.md` following contract C2, wrapping lines like the rest of the file
  without splitting the name: (a) in `## De onde vem`, after the first paragraph (the one about
  Paul Falstad and Iain Sharp), add
  `O porte para Rust e as melhorias deste projeto são de **Julio C. B. Gardona**.`;
  (b) replace the sentence `Se você gosta deste programa, o crédito é de Paul Falstad e Iain Sharp.`
  with `Se você gosta deste programa, o crédito do simulador original é de Paul Falstad e Iain Sharp; o do porte em Rust e das melhorias, de Julio C. B. Gardona.`,
  keeping the sentence with the original's links after it; (c) in `## Licença`, after the first
  paragraph, add `Porte em Rust e melhorias: Julio C. B. Gardona.`. Run `cargo test --test credits`
  and confirm it passes

**Checkpoint**: User Stories 1 and 2 work independently

---

## Phase 5: User Story 3 - Keep the credit in the other documents and project records (Priority: P3)

**Goal**: user guide, PDF book, examples index, asset attribution and package information carry
the credit, and the generated files keep it when rebuilt.

**Independent Test**: open each of the five surfaces separately and find the name in each.

### Tests for User Story 3

- [X] T011 [US3] Add to `tests/credits.rs` these tests (expected texts in
  `specs/009-author-credits/contracts/credit-surfaces.md`, C3 to C7):
  `the_package_lists_the_author` (`env!("CARGO_PKG_AUTHORS") == AUTHOR`);
  `the_user_guide_credits_both_roles` (the part of `docs/guia-do-usuario.md` before `## Sumário`
  contains `AUTHOR` and each original author, and the file contains
  `| Sobre… | Versão, autoria e licença |`);
  `the_attribution_credits_the_projects_own_material` (`assets/ATTRIBUTION.md` contains
  `de Julio C. B. Gardona`, still names each original author, contains
  `The assets in the first table` and no longer contains `All assets below`);
  `the_book_builder_credits_the_author` (`docs/livro/build_book.py` contains
  `pdfauthor={Julio C. B. Gardona}`,
  `Porte em Rust e explicações: Julio C. B. Gardona` and
  `o porte em Rust e as explicações são de Julio C. B. Gardona`, still names each original author,
  and does not contain `pdfauthor={Projeto PrometheusCS}`; collapse whitespace before matching the
  sentences);
  `the_examples_index_credits_both_roles` (`docs/exemplos/README.md` contains `AUTHOR` and each
  original author)
- [X] T012 [P] [US3] In the `tests` module of `src/exdocs/index.rs`, add the unit test
  `the_index_credits_the_circuits_and_the_explanations`: the output of `render_index` for the
  module's `MENU` contains
  `Os circuitos vêm do CircuitJS1, de Paul Falstad e Iain Sharp; as explicações são de Julio C. B. Gardona.`
- [X] T013 [US3] Run `cargo test --test credits` and `cargo test --lib exdocs::index`, and confirm
  that the tests from T011 and T012 fail

### Implementation for User Story 3

- [X] T014 [P] [US3] In the `[package]` table of `Cargo.toml`, below `description`, add
  `authors = ["Julio C. B. Gardona"]` (no email). Confirm `Cargo.lock` does not change
- [X] T015 [P] [US3] In `docs/guia-do-usuario.md`: add before `## Sumário` the paragraph
  `**Créditos.** O prometheuscs é um porte em Rust, com melhorias, feito por Julio C. B. Gardona. O simulador original, CircuitJS1, é de Paul Falstad e Iain Sharp.`
  (wrapped without splitting any name), and change the table row `| Sobre… | |` to
  `| Sobre… | Versão, autoria e licença |`
- [X] T016 [P] [US3] In `assets/ATTRIBUTION.md`: change the opening sentence from
  `All assets below come from CircuitJS1` to `The assets in the first table come from CircuitJS1`,
  keeping the link, copyright and license text; under `## Imagens do próprio projeto`, before the
  table, add on one line
  `Material próprio do projeto, de Julio C. B. Gardona, sob GPL-2.0-or-later. Os circuitos que aparecem nas capturas são do CircuitJS1.`
  Do not change either table
- [X] T017 [P] [US3] In `render_index` of `src/exdocs/index.rs`, right after the first paragraph is
  pushed, push a new paragraph, followed by a blank line, built with `format!` and
  `crate::app::consts::AUTHOR`:
  `Os circuitos vêm do CircuitJS1, de Paul Falstad e Iain Sharp; as explicações são de {AUTHOR}.`
- [X] T018 [US3] Run `cargo run --release --bin exdocs -- sync` (after T017); confirm with
  `git diff --stat` that the only file it changed is `docs/exemplos/README.md`, then run it again
  and expect `nada mudou`
- [X] T019 [P] [US3] In `docs/livro/build_book.py`, following contract C4: change
  `pdfauthor={Projeto PrometheusCS}` to `pdfauthor={Julio C. B. Gardona}`; in `CAPA`, after the
  `{\large Objetivo, teoria, ... \par}` block, add `\vspace{0.6cm}` and
  `{\large Porte em Rust e explicações: Julio C. B. Gardona\par}` (no `%` character, because the
  string is formatted with `%`); under `\subsection*{Origem e licença}`, replace the first sentence
  with `Os circuitos vêm da coleção do simulador original de Paul Falstad e Iain Sharp (CircuitJS1); o porte em Rust e as explicações são de Julio C. B. Gardona.`,
  keeping the name on one line and the license sentence unchanged. Check with
  `python3 docs/livro/build_book.py --only ohms --work target/livro-teste --out target/livro-teste/teste.pdf`
- [X] T020 [US3] Rebuild the committed book (after T019) with `python3 docs/livro/build_book.py`,
  which overwrites `docs/livro-circuitos-de-exemplo.pdf`. Confirm: no `aviso:` lines that the old
  sources did not produce; `pdfinfo` shows `Author: Julio C. B. Gardona` and about 1155 pages;
  `pdftotext -f 1 -l 4 docs/livro-circuitos-de-exemplo.pdf -` shows the name on the title page and
  in "Sobre este livro" next to the original authors. The title page prints the `HEAD` hash: tell
  the user that it points at the sources only if they were committed before this step
- [ ] T021 [US3] Run `cargo test --test credits --test example_docs` and
  `cargo test --lib exdocs::index`; all must pass

**Checkpoint**: all seven surfaces carry the credit

---

## Phase 6: Polish & Cross-Cutting Concerns

- [ ] T022 Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`;
  fix any failure in the files this feature touched (`src/app/consts.rs`, `src/app/dialogs.rs`,
  `src/exdocs/index.rs`, `tests/credits.rs`)
- [X] T023 Check that `tests/credits.rs` passes without the interface and with a family left out,
  as the CI job does:
  `cargo test --no-default-features --features passive,reactive,sources,switches,outputs,logic,diodes,analog,transistors,mosfets,digital --test credits`
  Result: the command above fails to build on the untouched commit `ba5d3b3` too (as does leaving
  out `passive`), so it was run with `digital` left out instead, and passed.
- [X] T024 Verify that nothing was lost (`specs/009-author-credits/quickstart.md` section 5): in
  `git diff -U0 -- . ':!docs/livro-circuitos-de-exemplo.pdf' ':!specs'`, every removed line naming
  Paul Falstad or Iain Sharp has a replacement that still names them, and no source file header
  changed
- [X] T025 Verify all surfaces (`specs/009-author-credits/quickstart.md` section 6):
  `git grep -l "Julio C. B. Gardona" -- . ':!specs' ':!tests'` lists `Cargo.toml`, `README.md`,
  `assets/ATTRIBUTION.md`, `docs/exemplos/README.md`, `docs/guia-do-usuario.md`,
  `docs/livro/build_book.py` and `src/app/consts.rs` (plus `src/exdocs/index.rs`, whose unit test
  spells the name)

---

## Dependencies & Execution Order

### Phase dependencies

- Phase 1 → Phase 2 → user stories → Phase 6.
- Phase 2 blocks every story: US1, US2 and US3 use `AUTHOR` and `tests/credits.rs`.

### User story dependencies

- **US1, US2, US3** do not depend on each other's behavior and each can be delivered alone.
- They share `tests/credits.rs` (T005, T009, T011), so those test tasks are done one at a time.

### Within each story

- Tests first, seen failing, then implementation.
- US1: T005 → T006 → T007 → T008.
- US2: T009 → T010.
- US3: T011, T012 → T013 → T014 to T017 and T019 → T018 (after T017) and T020 (after T019) → T021.

### Parallel opportunities

- US3 tests: T012 (`src/exdocs/index.rs`) alongside T011.
- US3 implementation: T014, T015, T016, T017 and T019 touch different files.
- Across stories, after Phase 2: the implementation tasks T007, T010 and T015 touch different
  files.

## Parallel Example: User Story 3

```text
# After T013, edit five different files together:
T014  Cargo.toml
T015  docs/guia-do-usuario.md
T016  assets/ATTRIBUTION.md
T017  src/exdocs/index.rs
T019  docs/livro/build_book.py
```

## Implementation Strategy

### MVP first

1. Phases 1 and 2.
2. Phase 3 (US1): the About dialog.
3. Stop and check the dialog.

### Incremental delivery

1. US1: credit visible in the program.
2. US2: credit on the project page.
3. US3: remaining documents, package information and the rebuilt book (the PDF last).
4. Phase 6.

## Notes

- T006 and T004 edit `src/app/consts.rs`; T012 and T017 edit `src/exdocs/index.rs`. Do them in
  order.
- The work is small: one person doing it in task order is the simplest route.
