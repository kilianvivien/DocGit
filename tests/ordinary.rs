//! Ordinary files edited without a project: what is written is read back, or refused.
use docgit_core::{document::Style, formats::markdown};

fn again(text: &str) -> String {
    let first = markdown::read(text.as_bytes()).unwrap();
    let written = markdown::write(&first.blocks).unwrap();
    let second = markdown::read(&written).unwrap();
    assert!(second.found.is_empty());
    let shown = |word: &docgit_core::formats::docx::Word| {
        let blocks = word.blocks.iter();
        blocks.map(|b| b.json().to_string()).collect::<Vec<_>>()
    };
    assert_eq!(shown(&first), shown(&second));
    String::from_utf8(written).unwrap()
}

#[test]
fn markdown_survives_a_save() {
    for text in [
        "# Modalités\n\nPayment in **30 days** & *sans frais*.\n",
        "> Voir [le règlement](https://example.org/rules?a=1&b=2).\n\n> Second\n",
        "- Livre\n  - Carte\n    1. Un\n    2. Deux\n- Fin\n\nAfter\n",
        "| Type | Prix |\n| --- | --- |\n| A\\|dulte | 5 € |\n|  | **x** |\n",
        "a ***b** c* ~~d~~ [**e** f](mailto:a@example.org) g\\\nh\n",
        "\\# not a title\n\n1\\. not a list\n\n\\- nor this\n\n\\*plain\\* \\<b\\> \\&amp; \\`c\\`\n",
        "Two\\\n3\\. lines\n",
    ] {
        again(text);
    }
    let long: String = (1..=120).map(|i| format!("{i}. Article\n")).collect();
    assert_eq!(again(&long), long);
    // What is already plain Markdown does not change at all.
    for text in ["# Title\n\nOne **two** *three*.\n", "- a\n  - b\n- c\n"] {
        assert_eq!(again(text), text);
    }
}

#[test]
fn markdown_refuses_what_it_cannot_hold() {
    let mut blocks = markdown::read(b"# Title\n\ntext\n").unwrap().blocks;
    blocks[0].style = Style::Heading {
        level: 1,
        numbered: true,
    };
    assert!(markdown::write(&blocks).is_err());
    blocks[0].style = Style::Item {
        level: 2,
        ordered: false,
    };
    assert!(markdown::write(&blocks).is_err());
    assert_eq!(markdown::write(&blocks[1..]).unwrap(), b"text\n");
}
