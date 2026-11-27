// SPDX-License-Identifier: GPL-2.0-or-later
// Integration tests may unwrap: a failure should fail the test.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
//! The credits: every surface names the author of the Rust port and keeps the authors of the
//! original simulator.

use prometheuscs::app::consts::{
    ABOUT_COPYRIGHT, AUTHOR, ORIGINAL_AUTHORS, ORIGINAL_CREDIT_TITLE, PORT_CREDIT_TITLE,
};

/// The text of a file of the repository.
fn read(path: &str) -> String {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{}: {e}", full.display()))
}

/// The text under a `## ` heading of a Markdown text, up to the next heading of that level.
fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    let start = text.find(&format!("\n{heading}\n")).unwrap_or_else(|| panic!("no `{heading}`"));
    let body = &text[start + heading.len() + 2..];
    body.find("\n## ").map_or(body, |end| &body[..end])
}

/// The text with every run of white space, line breaks included, as one space.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The name of the author and of each original author is in the text.
fn assert_both_roles(text: &str, what: &str) {
    for name in [AUTHOR].iter().chain(&ORIGINAL_AUTHORS) {
        assert!(text.contains(name), "{what} does not name {name}");
    }
}

#[test]
fn the_author_constants_are_exact() {
    assert_eq!(AUTHOR, "Julio C. B. Gardona");
    assert_eq!(ORIGINAL_AUTHORS, ["Paul Falstad", "Iain Sharp"]);
}

#[test]
fn the_about_texts_credit_both_roles() {
    assert_eq!(PORT_CREDIT_TITLE, "Porte em Rust e melhorias");
    assert_eq!(ORIGINAL_CREDIT_TITLE, "Simulador original (CircuitJS1)");
    assert_eq!(
        ABOUT_COPYRIGHT,
        "© Paul Falstad e Iain Sharp (CircuitJS1); porte em Rust e melhorias: Julio C. B. Gardona"
    );
    assert_both_roles(ABOUT_COPYRIGHT, "the copyright line");
    assert!(!ABOUT_COPYRIGHT.contains('@'), "no contact data");
}

#[test]
fn the_readme_credits_both_roles() {
    let readme = read("README.md");
    for heading in ["## De onde vem", "## Licença"] {
        assert_both_roles(section(&readme, heading), heading);
    }
    let old = "Se você gosta deste programa, o crédito é de Paul Falstad e Iain Sharp.";
    assert!(!one_line(&readme).contains(old), "the old sentence leaves the port out");
    for line in readme.lines().filter(|l| l.contains(AUTHOR)) {
        assert!(!line.contains('@'), "no contact data: {line}");
    }
}

#[test]
fn the_package_lists_the_author() {
    assert_eq!(env!("CARGO_PKG_AUTHORS"), AUTHOR);
}

#[test]
fn the_user_guide_credits_both_roles() {
    let guide = read("docs/guia-do-usuario.md");
    let (introduction, _) = guide.split_once("## Sumário").expect("the table of contents");
    assert_both_roles(introduction, "the introduction of the guide");
    assert!(guide.contains("| Sobre… | Versão, autoria e licença |"));
}

#[test]
fn the_attribution_credits_the_projects_own_material() {
    let attribution = read("assets/ATTRIBUTION.md");
    assert!(attribution.contains("de Julio C. B. Gardona"));
    for name in ORIGINAL_AUTHORS {
        assert!(attribution.contains(name), "{name}");
    }
    // the sentence about CircuitJS1 covers the imported assets only
    assert!(attribution.contains("The assets in the first table"));
    assert!(!attribution.contains("All assets below"));
}

#[test]
fn the_book_builder_credits_the_author() {
    let builder = one_line(&read("docs/livro/build_book.py"));
    for text in [
        "pdfauthor={Julio C. B. Gardona}",
        "Porte em Rust e explicações: Julio C. B. Gardona",
        "o porte em Rust e as explicações são de Julio C. B. Gardona",
    ] {
        assert!(builder.contains(text), "the book builder lacks `{text}`");
    }
    for name in ORIGINAL_AUTHORS {
        assert!(builder.contains(name), "{name}");
    }
    assert!(!builder.contains("pdfauthor={Projeto PrometheusCS}"));
}

#[test]
fn the_examples_index_credits_both_roles() {
    assert_both_roles(&read("docs/exemplos/README.md"), "the examples index");
}
