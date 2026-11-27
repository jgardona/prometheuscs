# Feature Specification: Credit the author of the Rust port and its enhancements

**Feature Branch**: `enhancement/credits`

**Created**: 2026-11-27

**Status**: Draft

**Input**: User description: "We need to add in docs and in the application credits for me Julio C. B. Gardona for this rust port and some enhancements. Currently there arent mentions."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See who made the port from inside the program (Priority: P1)

A person using the simulator opens the **Sobre…** (About) dialog to learn who is behind the
program. They find that Julio C. B. Gardona wrote the Rust port and added enhancements, and that
the original simulator is the work of Paul Falstad and Iain Sharp. The two roles are clearly
told apart.

**Why this priority**: the About dialog is where a program states its authorship, and it reaches
every user, including those who never read the documentation. Today it names only the original
authors and the program itself as the author of the port.

**Independent Test**: run the program, open the About dialog and check that both the port author
and the original authors are named with their roles.

**Acceptance Scenarios**:

1. **Given** the program is running, **When** the user opens the About dialog, **Then** it names
   Julio C. B. Gardona as the author of the Rust port and enhancements.
2. **Given** the About dialog is open, **When** the user reads the authorship information,
   **Then** Paul Falstad and Iain Sharp are still named as the authors of the original
   CircuitJS1.
3. **Given** the interface is set to any of the available languages, **When** the user opens the
   About dialog, **Then** the name appears, spelled the same way.

---

### User Story 2 - See who made the port from the project page (Priority: P2)

A visitor reads the project's front page (README) to find out what the project is and who made it.
They learn that Julio C. B. Gardona ported it to Rust and enhanced it, without losing sight of the
fact that it derives from the work of Paul Falstad and Iain Sharp.

**Why this priority**: the front page is the first thing a visitor or contributor sees. It
currently tells the origin story without saying who did the port.

**Independent Test**: read the README alone and answer "who wrote the original?" and "who wrote
this port?".

**Acceptance Scenarios**:

1. **Given** the README, **When** a reader reaches the section about the project's origin,
   **Then** it names Julio C. B. Gardona as the author of the port and enhancements.
2. **Given** the README, **When** a reader reads the statement about who deserves credit for the
   program, **Then** it credits the original authors for the original work and Julio C. B. Gardona
   for the port and enhancements, with no sentence that contradicts either.
3. **Given** the README license section, **When** a reader looks for the rights holders, **Then**
   the original copyright holders remain named and the author of the port is named for the port
   and enhancements.

---

### User Story 3 - Keep the credit in the other documents and project records (Priority: P3)

Someone who receives only one document (for instance the PDF book of circuit examples), or who
looks at the project's package information, can also tell who made the port and wrote the
project's own material.

**Why this priority**: these surfaces travel on their own, but they reach fewer people than the
About dialog and the README.

**Independent Test**: open each of the listed surfaces separately and find the name in each.

**Acceptance Scenarios**:

1. **Given** the PDF book of circuit examples, **When** the reader looks at the title page and at
   "Sobre este livro", **Then** Julio C. B. Gardona is named as the author of the port and of the
   project's explanations, and the origin of the circuits is still attributed to Paul Falstad and
   Iain Sharp.
2. **Given** the PDF book, **When** the reader checks the file's author property, **Then** it
   names Julio C. B. Gardona.
3. **Given** the user guide, the examples index and the asset attribution list, **When** a reader
   opens any of them, **Then** the authorship of the port or of the project's own material is
   credited to Julio C. B. Gardona.
4. **Given** the project's package information, **When** someone reads its authors, **Then** Julio
   C. B. Gardona is listed.

### Edge Cases

- **Regenerated documents**: some documents (the examples index and the PDF book) are produced by
  project tools. The credit must still be there after they are produced again.
- **Original works**: the example circuits, translations and imported icons are not by the port
  author. No new text may suggest otherwise.
- **Small windows**: the About dialog must show the full name without cutting it off at its
  default size.
- **Repeated credit**: each document states the credit where authorship is discussed; it is not
  repeated throughout the body text.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The name MUST be written exactly as "Julio C. B. Gardona" on every surface.
- **FR-002**: The credit MUST describe the contribution as the Rust port and enhancements, and
  MUST NOT present Julio C. B. Gardona as the author of the original simulator or of the imported
  material.
- **FR-003**: Every existing credit and copyright notice for Paul Falstad, Iain Sharp and third
  parties MUST be preserved, including the notices at the top of source files.
- **FR-004**: The About dialog MUST name Julio C. B. Gardona as the author of the port and
  enhancements, together with the original authors and their role.
- **FR-005**: The README MUST credit Julio C. B. Gardona in the section about the project's origin
  and in the license section, and its existing statement about who deserves credit MUST be
  reworded so that it covers both the original authors and the port author.
- **FR-006**: The user guide MUST state the authorship of the port and of the original, where the
  reader can find it without searching the whole guide.
- **FR-007**: The PDF book of circuit examples MUST name Julio C. B. Gardona on the title page, in
  "Sobre este livro" and in the file's author property, and the committed PDF MUST be regenerated
  so that it shows the credit.
- **FR-008**: The examples index MUST credit the author of the explanations, and the credit MUST
  survive regeneration of the index.
- **FR-009**: The asset attribution list MUST credit Julio C. B. Gardona for the project's own
  artwork (the program emblem), leaving the attribution of imported assets unchanged.
- **FR-010**: The project's package information MUST list Julio C. B. Gardona as an author.
- **FR-011**: User-facing credit text MUST be in the language of the surface that holds it
  (Portuguese for the dialog and the Portuguese documents).
- **FR-012**: The credit MUST NOT include an email address or other personal contact detail.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All 7 surfaces (About dialog, README, user guide, PDF book, examples index, asset
  attribution list, package information) name Julio C. B. Gardona, up from 0 today.
- **SC-002**: A user can find out who made the port from the running program in at most 2 actions
  (open the menu, choose About).
- **SC-003**: 100% of the credits and copyright notices for the original and third-party authors
  that exist today are still present afterwards.
- **SC-004**: A reader of the README or the About dialog can correctly say who wrote the original
  and who wrote the port.
- **SC-005**: After the generated documents are produced again, 100% of them still carry the
  credit.

## Assumptions

- The name is used as typed in the request: "Julio C. B. Gardona".
- The enhancements are credited as a whole ("porte em Rust e melhorias"). No list of individual
  enhancements is added; the README already describes what is different from the original.
- The credit covers authorship of the port, of the enhancements and of the project's own material.
  The license (GPL-2.0-or-later) and the original copyright statements do not change.
- No email, personal website or social link is shown, since none was requested.
- Source file headers are out of scope: the request is about the documentation and the
  application.
- The individual circuit example documents are out of scope. Their closing line already says the
  explanation belongs to this project, and the project's author is named in the examples index and
  in the PDF book.
- The records under `specs/` are working history and receive no credit lines.
- The website link in the About dialog keeps pointing to the original project.
