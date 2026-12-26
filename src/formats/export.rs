//! Build a fresh package from public document blocks only. Never copy unknown parts,
//! revision XML, author metadata or attachments from an imported file.
use super::{Error, docx};
use crate::document::{BREAK, Block, Mark, NOTE, Style};
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn numbering() -> String {
    let mut xml = format!(r#"<w:numbering xmlns:w="{W}">"#);
    let mut instances = String::new();
    for (id, kind) in [(1, "bullet"), (2, "decimal"), (3, "decimal")] {
        xml += &format!(r#"<w:abstractNum w:abstractNumId="{id}">"#);
        for i in 0..4 {
            let label = match id {
                1 => "•".to_string(),
                2 => format!("%{}.", i + 1),
                _ => "Article %1".into(),
            };
            let left = 360 * (i + 1);
            xml += &format!(
                r#"<w:lvl w:ilvl="{i}"><w:start w:val="1"/><w:numFmt w:val="{kind}"/><w:lvlText w:val="{label}"/><w:pPr><w:ind w:left="{left}" w:hanging="360"/></w:pPr></w:lvl>"#
            );
        }
        xml += "</w:abstractNum>";
        instances += &format!(r#"<w:num w:numId="{id}"><w:abstractNumId w:val="{id}"/></w:num>"#);
    }
    xml + &instances + "</w:numbering>"
}

#[derive(Default)]
struct Parts {
    links: String,
    notes: String,
    count: usize,
}

impl Parts {
    fn paragraph(&mut self, block: &Block) -> Result<String, Error> {
        let mut xml = String::from("<w:p><w:pPr>");
        let list = |id, level| {
            format!(r#"<w:numPr><w:ilvl w:val="{level}"/><w:numId w:val="{id}"/></w:numPr>"#)
        };
        match block.style {
            Style::Heading { level, numbered } => {
                xml += &format!(r#"<w:pStyle w:val="Heading{level}"/>"#);
                if numbered {
                    xml += &list(3, 0);
                }
            }
            Style::Item { level, ordered } => xml += &list(if ordered { 2 } else { 1 }, level - 1),
            Style::Quote => xml += r#"<w:pStyle w:val="Quote"/>"#,
            _ => {}
        }
        xml += "</w:pPr>";
        if block.style == Style::Note {
            xml += "<w:r><w:footnoteRef/><w:tab/></w:r>";
        }
        let mut notes = block.notes.iter();
        let marks = block.marks();
        let mut chars = block.text.chars().enumerate().peekable();
        while let Some((i, c)) = chars.next() {
            if xml.len() + self.links.len() + self.notes.len() > docx::LIMIT {
                return Err(Error::TooLarge);
            }
            if c == NOTE {
                let note = notes.next().ok_or(Error::Unreadable)?;
                self.count += 1;
                let id = self.count;
                let body = self.paragraph(note)?;
                self.notes += &format!(r#"<w:footnote w:id="{id}">{body}</w:footnote>"#);
                xml += &format!(r#"<w:r><w:footnoteReference w:id="{id}"/></w:r>"#);
                continue;
            }
            let mut props = String::new();
            let mut link = false;
            for mark in &marks[i] {
                props += match mark {
                    Mark::Strong => "<w:b/>",
                    Mark::Em => "<w:i/>",
                    Mark::Strike => "<w:strike/>",
                    Mark::Underline => r#"<w:u w:val="single"/>"#,
                    Mark::Link(url) => {
                        if Mark::parse(&mark.name()).is_none() || block.style == Style::Note {
                            return Err(Error::Unreadable);
                        }
                        let id = self.links.len();
                        self.links += &format!(
                            r#"<Relationship Id="link{id}" Type="{R}/hyperlink" Target="{}" TargetMode="External"/>"#,
                            escape(url)
                        );
                        xml += &format!(r#"<w:hyperlink r:id="link{id}">"#);
                        link = true;
                        r#"<w:color w:val="255DA0"/><w:u w:val="single"/>"#
                    }
                }
            }
            let mut run = c.to_string();
            while chars
                .peek()
                .is_some_and(|(j, next)| *next != NOTE && marks[*j] == marks[i])
            {
                run.push(chars.next().unwrap().1);
            }
            let text = escape(&run)
                .replace(BREAK, r#"</w:t><w:br/><w:t xml:space="preserve">"#)
                .replace('\t', r#"</w:t><w:tab/><w:t xml:space="preserve">"#);
            xml += &format!(
                r#"<w:r><w:rPr>{props}</w:rPr><w:t xml:space="preserve">{text}</w:t></w:r>"#
            );
            if link {
                xml += "</w:hyperlink>";
            }
        }
        Ok(xml + "</w:p>")
    }
}

pub fn clean(blocks: &[Block]) -> Result<Vec<u8>, Error> {
    write_copy(blocks, false)
}
pub fn write_copy(blocks: &[Block], landscape: bool) -> Result<Vec<u8>, Error> {
    let mut parts = Parts::default();
    let mut body = format!(r#"<w:document xmlns:w="{W}" xmlns:r="{R}"><w:body>"#);
    for block in blocks {
        if block.style == Style::Table {
            body += if landscape {
                r#"<w:tbl><w:tblPr><w:tblW w:w="5000" w:type="pct"/><w:tblBorders><w:bottom w:val="single"/><w:insideH w:val="single"/><w:insideV w:val="single"/></w:tblBorders></w:tblPr><w:tblGrid>"#
            } else {
                "<w:tbl><w:tblPr/><w:tblGrid>"
            };
            for _ in block.rows.first().ok_or(Error::Unreadable)? {
                body += "<w:gridCol/>";
            }
            body += "</w:tblGrid>";
            for row in &block.rows {
                body += "<w:tr>";
                if row
                    .iter()
                    .all(|cell| cell.style == Style::Cell { header: true })
                {
                    body += "<w:trPr><w:tblHeader/></w:trPr>";
                }
                for cell in row {
                    body += "<w:tc>";
                    body += &parts.paragraph(cell)?;
                    body += "</w:tc>";
                }
                body += "</w:tr>";
                if body.len() > docx::LIMIT {
                    return Err(Error::TooLarge);
                }
            }
            body += "</w:tbl>";
        } else {
            body += &parts.paragraph(block)?;
        }
        if body.len() > docx::LIMIT {
            return Err(Error::TooLarge);
        }
    }
    if landscape {
        body += r#"<w:sectPr><w:pgSz w:w="16838" w:h="11906" w:orient="landscape"/><w:pgMar w:top="720" w:bottom="720" w:left="720" w:right="720"/></w:sectPr>"#;
    }
    body += "</w:body></w:document>";
    let mut styles = format!(
        r#"<w:styles xmlns:w="{W}"><w:style w:type="paragraph" w:styleId="Quote"><w:name w:val="Quote"/><w:pPr><w:ind w:left="720"/></w:pPr></w:style>"#
    );
    for level in 1..=3 {
        styles += &format!(
            r#"<w:style w:type="paragraph" w:styleId="Heading{level}"><w:name w:val="heading {level}"/><w:pPr><w:outlineLvl w:val="{}"/></w:pPr><w:rPr><w:b/><w:sz w:val="{}"/></w:rPr></w:style>"#,
            level - 1,
            40 - level * 4
        );
    }
    styles += "</w:styles>";
    let mut types = String::from(
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>"#,
    );
    let mut rels = format!(r#"<Relationships xmlns="{REL}">{}"#, parts.links);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut add = |name: &str, data: &str| -> Result<(), Error> {
        zip.start_file(
            name,
            SimpleFileOptions::default().compression_method(CompressionMethod::Stored),
        )
        .map_err(|_| Error::Unreadable)?;
        zip.write_all(data.as_bytes())
            .map_err(|_| Error::Unreadable)
    };
    add(
        "_rels/.rels",
        &format!(
            r#"<Relationships xmlns="{REL}"><Relationship Id="main" Type="{R}/officeDocument" Target="word/document.xml"/></Relationships>"#
        ),
    )?;
    add("word/document.xml", &body)?;
    let notes = format!(
        r#"<w:footnotes xmlns:w="{W}">{}</w:footnotes>"#,
        parts.notes
    );
    for (kind, data) in [
        ("styles", styles),
        ("numbering", numbering()),
        ("footnotes", notes),
    ] {
        if kind == "footnotes" && parts.count == 0 {
            continue;
        }
        types += &format!(
            r#"<Override PartName="/word/{kind}.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.{kind}+xml"/>"#
        );
        rels += &format!(r#"<Relationship Id="{kind}" Type="{R}/{kind}" Target="{kind}.xml"/>"#);
        add(&format!("word/{kind}.xml"), &data)?;
    }
    add("word/_rels/document.xml.rels", &(rels + "</Relationships>"))?;
    add("[Content_Types].xml", &(types + "</Types>"))?;
    let file = zip.finish().map_err(|_| Error::Unreadable)?.into_inner();
    let check = docx::read(&file)?;
    if check.rejected.is_some() || !same(blocks, &check.blocks) {
        return Err(Error::Unreadable);
    }
    Ok(file)
}

fn same(a: &[Block], b: &[Block]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            x.text == y.text
                && x.style == y.style
                && same(&x.notes, &y.notes)
                && x.rows.len() == y.rows.len()
                && x.rows.iter().zip(&y.rows).all(|(l, r)| same(l, r))
        })
}
