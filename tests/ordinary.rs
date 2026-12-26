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

#[test]
fn plain_text_survives_a_save_and_is_never_flattened() {
    use docgit_core::formats::text;
    for source in [
        "One\nTwo\n",
        "\n  Indented\tand tabbed\n\n\nEnd\n",
        "Préambule\n\u{c}Article 1\n",
        "\n",
    ] {
        let word = text::read(source.as_bytes()).unwrap();
        assert_eq!(text::write(&word.blocks).unwrap(), source.as_bytes());
    }
    let word = text::read("\u{feff}a\r\nb".as_bytes()).unwrap();
    assert_eq!(word.lines, ["a", "b"]);
    assert!(text::read(&[0xff, 0xfe, b'a', 0]).is_err());
    assert!(text::read(b"a\0b").is_err());
    let rich = markdown::read(b"a **b**\n").unwrap();
    assert!(text::write(&rich.blocks).is_err());
}

#[test]
fn a_simple_copy_names_what_it_leaves_out() {
    use docgit_core::{
        document::Page,
        formats::{docx, odt, text},
    };
    let file = std::fs::read("fixtures/documents/fr-styled.docx").unwrap();
    let word = docx::read(&file).unwrap();
    let (plain, found) = text::copy(&word.blocks, &word.page, false).unwrap();
    let named: Vec<_> = found.into_iter().collect();
    assert_eq!(named, ["looks", "merged", "notes", "numbers"]);
    let plain = String::from_utf8(plain).unwrap();
    for part in [
        "\nArticle 1 Horaires\nLe premier bateau part à 7 heures précises[1].\n",
        "\nVoir le site <https://example.org/iles> ou le fichier.\n- Vélos\n  - pliants\na) Chiens\n",
        "\nPassager\tPrix\nAdulte plein tarif\t12\n",
        "\n[1] Sauf en hiver.\n",
    ] {
        assert!(plain.contains(part), "{plain}");
    }
    let (markdown, found) = text::copy(&word.blocks, &word.page, true).unwrap();
    assert_eq!(found.into_iter().collect::<Vec<_>>(), named);
    let markdown = String::from_utf8(markdown).unwrap();
    for part in [
        "\n## Article 1 Horaires\n",
        "part à **7 heures** *précises*\\[1\\].\n",
        "\n- Vélos\n  - pliants\n\na) Chiens\n",
        "\n| Adulte plein tarif | **12** |\n",
        "\n\\[1\\] Sauf en *hiver*.\n",
    ] {
        assert!(markdown.contains(part), "{markdown}");
    }
    // Every fixture can be written in both.
    for entry in std::fs::read_dir("fixtures/documents").unwrap() {
        let path = entry.unwrap().path();
        let bytes = std::fs::read(&path).unwrap();
        let word = match path.extension().and_then(|e| e.to_str()) {
            Some("docx") => docx::read(&bytes),
            Some("odt") => odt::read(&bytes),
            _ => continue,
        };
        let Ok(word) = word else { continue };
        for markdown in [true, false] {
            let copy = text::copy(&word.blocks, &Page::default(), markdown);
            assert!(copy.is_ok(), "{} {markdown}", path.display());
        }
    }
}
