//! What a copy keeps of the Word file that the project began with: its styles, numbering, theme,
//! headers and sections, and the XML of every passage that nobody touched.
//!
//! An original is untrusted even after a successful import, and it can hold words that no reader
//! sees. Nothing is copied from it as it stands: each part is written again from its tree, and
//! only listed elements, attributes and values pass. A passage with anything else is made anew.
use super::docx::{self, Word, inside, links, parse};
use super::{export::escape, zip::Package};
use crate::document::{Align, Block, Mark, NOTE, Page, Style};
use roxmltree::Node;
use std::collections::{BTreeMap, BTreeSet};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// A piece of a passage. Some need a number or a relationship of the copy.
#[derive(Clone)]
pub(super) enum Piece {
    Xml(String),
    /// The start of a link that leads out of the file.
    Link(String),
    /// A footnote with its paragraphs.
    Note(String),
    /// What stands in a cell of a table, by its row and column.
    Cell(usize, usize, Cell),
}

#[derive(Clone, Default)]
pub(super) struct Cell {
    pub(super) shapes: Vec<Shape>,
    pub(super) inner: Vec<Piece>,
}

/// The properties of a paragraph: those of the paragraph, of its mark and of its section.
#[derive(Clone, Default)]
pub(super) struct Shape {
    own: String,
    mark: String,
    section: String,
}

impl Shape {
    /// `change` says who added or removed the end of the paragraph.
    pub(super) fn xml(&self, change: &str) -> String {
        let (own, mark, section) = (&self.own, &self.mark, &self.section);
        if [own, mark, section].iter().all(|part| part.is_empty()) && change.is_empty() {
            return String::new();
        }
        let mark = match change.is_empty() && mark.is_empty() {
            true => String::new(),
            false => format!("<w:rPr>{change}{mark}</w:rPr>"),
        };
        format!("<w:pPr>{own}{mark}{section}</w:pPr>")
    }

    /// For another paragraph of the same kind. The section ends only once, and a frame stands at
    /// one place.
    fn lent(&self) -> Option<Self> {
        (!self.own.contains("<w:framePr")).then(|| Self {
            section: String::new(),
            ..self.clone()
        })
    }
}

/// A block of the original.
struct Passage {
    block: Block,
    shape: Shape,
    /// Without it, only the properties could be kept.
    body: Option<Vec<Piece>>,
}

struct Named {
    called: String,
    kind: String,
    xml: [String; 3],
    /// The styles that it needs, and the one that follows it.
    needs: Vec<String>,
    next: Option<String>,
    default: bool,
}

/// How much of the text kept what it had.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// The passages with their original XML.
    pub kept: usize,
    /// Those that were edited or added, with the properties of the original.
    pub shaped: usize,
    /// Those that take only the styles of the file.
    pub made: usize,
}

#[derive(Default)]
pub(super) struct Kept {
    passages: BTreeMap<String, Passage>,
    /// For the copy being written: what each block takes, and which ones stay as they were.
    shapes: BTreeMap<String, Shape>,
    whole: BTreeSet<String>,
    tables: BTreeSet<String>,
    /// Those that did not come back as they were. They say all of their look themselves.
    pub(super) refused: BTreeSet<String>,
    styles: BTreeMap<String, Named>,
    defaults: String,
    abstracts: BTreeMap<String, Option<String>>,
    nums: BTreeMap<String, (String, String)>,
    /// The numbers of lists above this one are free.
    pub(super) base: usize,
    pub(super) theme: Option<String>,
    pub(super) settings: String,
    /// The setup of the last section, when the pages are still those of the file.
    pub(super) section: Option<String>,
    /// The headers and footers by the name of their relationship: the kind and the XML.
    pub(super) around: BTreeMap<String, (&'static str, String)>,
    /// What the words that name no size or font must say, where the file has another one.
    pub(super) size: Option<u16>,
    pub(super) font: Option<String>,
    /// Losses that the import named.
    pub(super) found: docx::Found,
}

pub(super) fn escaped(name: &str) -> String {
    escape(name)
}

fn among(list: &str, tag: &str) -> bool {
    list.split_ascii_whitespace().any(|word| word == tag)
}

const PARAGRAPH: &str = "pStyle keepNext keepLines pageBreakBefore framePr widowControl numPr \
    suppressLineNumbers pBdr shd tabs suppressAutoHyphens kinsoku wordWrap overflowPunct \
    topLinePunct autoSpaceDE autoSpaceDN bidi adjustRightInd snapToGrid spacing ind \
    contextualSpacing mirrorIndents suppressOverlap jc textDirection textAlignment \
    textboxTightWrap outlineLvl";
const WORDS: &str = "rStyle rFonts b bCs i iCs caps smallCaps strike dstrike outline shadow emboss \
    imprint noProof snapToGrid color spacing w kern position sz szCs highlight u effect bdr shd \
    vertAlign rtl cs em lang eastAsianLayout";
const TABLE: &str = "tblStyle tblpPr tblOverlap bidiVisual tblStyleRowBandSize tblStyleColBandSize \
    tblW jc tblCellSpacing tblInd tblBorders shd tblLayout tblCellMar tblLook";
const ROW: &str =
    "gridBefore gridAfter wBefore wAfter cantSplit trHeight tblHeader tblCellSpacing jc";
const CELL: &str = "tcW gridSpan vMerge tcBorders shd noWrap tcMar textDirection tcFitText vAlign \
    hideMark";
const SIDES: &str = "top left start bottom right end insideH insideV tl2br tr2bl between bar";
const SECTION: &str = "footnotePr endnotePr type pgSz pgMar pgBorders lnNumType pgNumType cols vAlign \
    noEndnote titlePg textDirection bidi rtlGutter docGrid";
const SETTINGS: &str = "mirrorMargins alignBordersAndEdges bordersDoNotSurroundHeader \
    bordersDoNotSurroundFooter gutterAtTop defaultTabStop autoHyphenation consecutiveHyphenLimit \
    hyphenationZone doNotHyphenateCaps evenAndOddHeaders characterSpacingControl compat \
    themeFontLang clrSchemeMapping decimalSymbol listSeparator";
/// Marks and data without a place on the page. They can name people, files or other words.
const SILENT: &str = "proofErr lastRenderedPageBreak bookmarkStart bookmarkEnd permStart permEnd \
    commentRangeStart commentRangeEnd commentReference annotationRef moveFromRangeStart \
    moveFromRangeEnd moveToRangeStart moveToRangeEnd customXmlInsRangeStart customXmlInsRangeEnd \
    customXmlDelRangeStart customXmlDelRangeEnd customXmlMoveFromRangeStart \
    customXmlMoveFromRangeEnd customXmlMoveToRangeStart customXmlMoveToRangeEnd cnfStyle divId \
    rPrChange pPrChange sectPrChange tblPrChange trPrChange tcPrChange tblGridChange \
    numberingChange cellIns del moveFrom sdtPr sdtEndPr smartTagPr customXmlPr tblCaption \
    tblDescription nsid tmpl styleLink lvlPicBulletId legacy";

enum Act {
    Keep,
    Drop,
    /// What it holds stays, and it goes.
    Open,
    Refuse,
}

/// What to do with an element of Word, by the one that holds it.
fn act(parent: &str, tag: &str) -> Act {
    let keep = match parent {
        "pPr" => among(PARAGRAPH, tag),
        "rPr" => among(WORDS, tag),
        "tblPr" => among(TABLE, tag),
        "trPr" => among(ROW, tag),
        "tcPr" => among(CELL, tag),
        "sectPr" => among(SECTION, tag),
        "settings" => among(SETTINGS, tag),
        "pBdr" | "tblBorders" | "tcBorders" | "pgBorders" => among(SIDES, tag),
        "tblCellMar" | "tcMar" => among("top left start bottom right end", tag),
        "numPr" => among("ilvl numId", tag),
        "tabs" => tag == "tab",
        "cols" => tag == "col",
        "footnotePr" | "endnotePr" => among("pos numFmt numStart numRestart", tag),
        "compat" => tag == "compatSetting",
        "p" | "hyperlink" => among("r hyperlink fldSimple", tag),
        "r" => among(
            "rPr t tab ptab br cr noBreakHyphen softHyphen sym fldChar instrText footnoteReference \
             footnoteRef",
            tag,
        ),
        "fldSimple" => tag == "r",
        "tbl" => among("tblPr tblGrid tr", tag),
        "tblGrid" => tag == "gridCol",
        "tr" => among("trPr tc", tag),
        "tc" => among("tcPr p tbl", tag),
        "hdr" | "ftr" | "footnote" => among("p tbl", tag),
        "abstractNum" => among("multiLevelType lvl", tag),
        "lvl" => among(
            "start numFmt lvlRestart pStyle isLgl suff lvlText lvlJc pPr rPr",
            tag,
        ),
        "num" => tag == "lvlOverride",
        "lvlOverride" => among("startOverride lvl", tag),
        "tblStylePr" => among("pPr rPr tblPr trPr tcPr", tag),
        "rPrDefault" => tag == "rPr",
        "pPrDefault" => tag == "pPr",
        "docDefaults" => among("rPrDefault pPrDefault", tag),
        _ => false,
    };
    if keep {
        return Act::Keep;
    }
    match (parent, tag) {
        // A row that somebody deleted is not in this reading at all.
        ("trPr", "del") => Act::Refuse,
        // The mark of a paragraph that went joins it with the next one.
        ("rPr", "del" | "moveFrom") => Act::Refuse,
        ("rPr" | "trPr", "ins" | "moveTo") => Act::Drop,
        (_, "sdt" | "sdtContent" | "smartTag" | "customXml" | "ins" | "moveTo") => Act::Open,
        _ if among(SILENT, tag) => Act::Drop,
        _ => Act::Refuse,
    }
}

const KEYS: &str = "val color fill w type sz space shadow frame themeColor themeTint themeShade \
    themeFill themeFillTint themeFillShade before after line lineRule beforeLines afterLines \
    beforeAutospacing afterAutospacing left right start end firstLine hanging leftChars rightChars \
    startChars endChars firstLineChars hangingChars ascii hAnsi cs eastAsia asciiTheme hAnsiTheme \
    eastAsiaTheme cstheme hint pos leader h orient code top bottom header footer gutter num \
    equalWidth sep linePitch charSpace fmt chapStyle chapSep countBy distance restart firstRow \
    lastRow firstColumn lastColumn noHBand noVBand hRule horzAnchor vertAnchor tblpX tblpY \
    tblpXSpec tblpYSpec leftFromText rightFromText topFromText bottomFromText dropCap lines wrap \
    hSpace vSpace hAnchor vAnchor x xAlign y yAlign anchorLock ilvl numId abstractNumId tentative \
    display offsetFrom zOrder relativeTo alignment clear char font fldCharType bidi combine \
    combineBrackets vert vertCompress bg1 t1 bg2 t2 accent1 accent2 accent3 accent4 accent5 accent6 \
    hyperlink followedHyperlink";
const VALUES: &str = "auto on off true false none nil clear left right center both start end \
    distribute mediumKashida highKashida lowKashida thaiDistribute numTab single double dotted \
    dashed dotDash dotDotDash triple thick thickThinSmallGap thinThickSmallGap \
    thinThickThinSmallGap thickThinMediumGap thinThickMediumGap thinThickThinMediumGap \
    thickThinLargeGap thinThickLargeGap thinThickThinLargeGap wave doubleWave dashSmallGap \
    dashDotStroked threeDEmboss threeDEngrave outset inset words dottedHeavy dash dashedHeavy \
    dashLong dashLongHeavy dashDotHeavy dashDotDotHeavy wavyHeavy wavyDouble exact atLeast \
    baseline superscript subscript top bottom inside outside inline page margin text column \
    paragraph character indent hyphen underscore heavy middleDot bar decimal list num cr spread \
    preserve default major minor majorAscii majorHAnsi majorEastAsia majorBidi minorAscii \
    minorHAnsi minorEastAsia minorBidi eastAsia cs ascii hAnsi dxa pct auto fixed autofit never \
    overlap restart continue both notBeside around tight through drop portrait landscape nextPage \
    nextColumn continuous evenPage oddPage lines linesAndChars snapToChars allPages firstPage \
    notFirstPage front back newPage newSection eachSect eachPage pageBottom beneathText sectEnd \
    docEnd textWrapping all lrTb tbRl btLr lrTbV tbRlV tbLrV lr tb rl lrV tbV rlV begin separate \
    space nothing tab singleLevel multilevel hybridMultilevel bullet upperRoman lowerRoman \
    upperLetter lowerLetter ordinal cardinalText ordinalText decimalZero hex chicago numberInDash \
    russianLower russianUpper doNotCompress compressPunctuation \
    compressPunctuationAndJapaneseKana black blue cyan green magenta red yellow white darkBlue \
    darkCyan darkGreen darkMagenta darkRed darkYellow darkGray lightGray dark1 light1 dark2 light2 \
    accent1 accent2 accent3 accent4 accent5 accent6 hyperlink followedHyperlink background1 text1 \
    background2 text2 dot comma circle underDot solid diagStripe reverseDiagStripe horzStripe \
    vertStripe horzCross diagCross thinDiagStripe thinHorzStripe optimizeForBrowser wholeTable \
    firstRow lastRow firstCol lastCol band1Vert band2Vert band1Horz band2Horz neCell nwCell seCell \
    swCell round square angle curly";

/// A measure, a colour, a switch or one of the words of the format.
fn plain(value: &str) -> bool {
    let number = value.trim_end_matches('%');
    let number = number.strip_prefix('-').unwrap_or(number);
    among(VALUES, value)
        || (!number.is_empty()
            && number.len() <= 8
            && number.bytes().all(|b| b.is_ascii_hexdigit() || b == b'.')
            && (number.len() == 6
                || number.len() == 2
                || !number.contains(|c: char| c.is_ascii_alphabetic())))
        || ["pct", "clear"].iter().any(|kind| {
            let rest = value.strip_prefix(kind).unwrap_or(value);
            rest != value && rest.len() <= 2 && rest.bytes().all(|b| b.is_ascii_digit())
        })
}

fn font(name: &str) -> bool {
    Mark::parse(&format!("font:{name}")).is_some()
}

fn language(name: &str) -> bool {
    let mut parts = name.split('-');
    let first = parts.next().unwrap_or_default();
    let letters = |s: &str| s.bytes().all(|b| b.is_ascii_alphanumeric());
    (1..=3).contains(&first.len())
        && letters(first)
        && parts.clone().count() <= 2
        && parts.all(|s| (2..=8).contains(&s.len()) && letters(s))
}

/// The fields that every page counts for itself. Others can name files, people or addresses.
fn counting(instruction: &str) -> bool {
    let mut words = instruction.split_whitespace();
    matches!(
        words.next(),
        Some("PAGE" | "NUMPAGES" | "SECTIONPAGES" | "SECTION")
    ) && words.all(|w| {
        matches!(
            w,
            "\\*" | "MERGEFORMAT" | "Arabic" | "arabic" | "roman" | "ROMAN"
        )
    })
}

/// Whether a value passes: yes, no, or not without the whole element.
fn passes(tag: &str, key: &str, value: &str) -> Option<bool> {
    // The marks of the sessions in which something was typed.
    if key.starts_with("rsid") || among("paraId textId editId id name tplc author date", key) {
        return Some(false);
    }
    let known = match (tag, key) {
        ("pStyle" | "rStyle" | "tblStyle", "val") => true,
        ("lang" | "themeFontLang", _) => {
            return Some(among("val eastAsia bidi", key) && language(value));
        }
        ("rFonts", "ascii" | "hAnsi" | "cs" | "eastAsia") | ("sym", "font") => {
            return font(value).then_some(true).or(match tag {
                "sym" => None,
                _ => Some(false),
            });
        }
        ("sym", "char") => value.len() <= 6 && value.bytes().all(|b| b.is_ascii_hexdigit()),
        ("lvlText", "val") => value.chars().count() <= 64,
        ("decimalSymbol" | "listSeparator", "val") => value.chars().count() == 1,
        ("tblLook", "val") => value.len() <= 4 && value.bytes().all(|b| b.is_ascii_hexdigit()),
        ("tblStylePr", "type") => plain(value),
        ("numFmt", "format") => return None,
        _ => among(KEYS, key) && plain(value),
    };
    known.then_some(true)
}

/// Writes the listed parts of a tree again.
struct Filter<'a, 'i> {
    links: &'a BTreeMap<String, String>,
    notes: BTreeMap<String, Node<'a, 'i>>,
    /// The headers that can be shown, by their number in the main part.
    around: &'a BTreeMap<String, (&'static str, String)>,
    /// Even pages have headers of their own.
    even: bool,
    /// In a definition, what is not listed goes. In a passage, the passage is made anew.
    lenient: bool,
    fields: bool,
    out: Vec<Piece>,
    /// How many tables are open, and the place of the cell.
    deep: usize,
    row: usize,
    column: usize,
    shapes: Vec<Shape>,
}

impl<'a, 'i> Filter<'a, 'i> {
    fn new(
        links: &'a BTreeMap<String, String>,
        around: &'a BTreeMap<String, (&'static str, String)>,
    ) -> Self {
        Self {
            links,
            around,
            notes: BTreeMap::new(),
            even: false,
            lenient: false,
            fields: false,
            out: Vec::new(),
            deep: 0,
            row: 0,
            column: 0,
            shapes: Vec::new(),
        }
    }

    fn write(&mut self, xml: &str) {
        match self.out.last_mut() {
            Some(Piece::Xml(last)) => last.push_str(xml),
            _ => self.out.push(Piece::Xml(xml.into())),
        }
    }

    /// Where the start of the element ends, to see later whether anything stands in it.
    fn open(&mut self, node: Node) -> Option<(usize, usize)> {
        let tag = node.tag_name().name();
        let mut xml = format!("<w:{tag}");
        for a in node.attributes() {
            let key = a.name();
            if tag == "t" && key == "space" && a.value() == "preserve" {
                xml += r#" xml:space="preserve""#;
                continue;
            }
            if a.namespace() != Some(W) {
                continue;
            }
            // Only these switches of Word change where the lines break.
            if tag == "compatSetting" {
                let value = a.value();
                let fits = match key {
                    "name" => among(
                        "compatibilityMode overrideTableStyleFontSizeAndJustification \
                         enableOpenTypeFeatures doNotFlipMirrorIndents \
                         differentiateMultirowTableHeaders \
                         useWord2013TrackBottomHyphenation",
                        value,
                    ),
                    "uri" => value == "http://schemas.microsoft.com/office/word",
                    "val" => plain(value),
                    _ => false,
                };
                if !fits {
                    return None;
                }
            } else {
                match passes(tag, key, a.value()) {
                    Some(true) => {}
                    Some(false) => continue,
                    None => return None,
                }
            }
            xml += &format!(r#" w:{key}="{}""#, escape(a.value()));
        }
        self.write(&(xml + ">"));
        Some(self.length())
    }

    fn length(&self) -> (usize, usize) {
        let last = match self.out.last() {
            Some(Piece::Xml(last)) => last.len(),
            _ => 0,
        };
        (self.out.len(), last)
    }

    fn close(&mut self, node: Node, start: (usize, usize)) {
        if self.length() == start
            && let Some(Piece::Xml(last)) = self.out.last_mut()
        {
            last.pop();
            last.push_str("/>");
        } else {
            self.write(&format!("</w:{}>", node.tag_name().name()));
        }
    }

    /// The elements in another one, as far as they pass.
    fn children(&mut self, parent: Node<'a, 'i>) -> Option<()> {
        let of = parent.tag_name().name();
        self.under(parent, of)
    }

    fn under(&mut self, parent: Node<'a, 'i>, of: &str) -> Option<()> {
        for node in parent.children().filter(Node::is_element) {
            let tag = node.tag_name().name();
            if node.tag_name().namespace() != Some(W) {
                // Such as the effects that later versions of Word give to letters.
                if self.lenient || among("rPr pPr settings sectPr tblPr", of) {
                    continue;
                }
                return None;
            }
            let (from, length) = self.length();
            let done = match act(of, tag) {
                Act::Keep => self.element(node),
                Act::Drop => Some(()),
                // Their own place decides about what they hold.
                Act::Open => self.under(node, of),
                Act::Refuse => None,
            };
            if done.is_none() {
                if !self.lenient {
                    return None;
                }
                // Take back what was begun.
                self.out.truncate(from);
                if let Some(Piece::Xml(last)) = self.out.last_mut() {
                    last.truncate(length);
                }
            }
        }
        Some(())
    }

    fn element(&mut self, node: Node<'a, 'i>) -> Option<()> {
        let tag = node.tag_name().name();
        let value = |key: &str| node.attribute((W, key));
        match tag {
            "p" => {
                let shape = self.shape(node)?;
                self.write("<w:p>");
                self.write(&shape.xml(""));
                if self.deep == 1 {
                    self.shapes.push(shape);
                }
                self.words(node)?;
                self.write("</w:p>");
                return Some(());
            }
            "t" => {
                let start = self.open(node)?;
                let text: String = node.children().filter_map(|n| n.text()).collect();
                if node.children().any(|n| n.is_element()) || text.contains(NOTE) {
                    return None;
                }
                self.write(&escape(&text));
                self.close(node, start);
                return Some(());
            }
            // A page that a paragraph begins belongs to the next one here.
            "br" if value("type") == Some("page") => return None,
            "hyperlink" => {
                let to = node.attribute((R, "id")).and_then(|id| self.links.get(id));
                if let Some(to) = to {
                    self.out.push(Piece::Link(escape(to)));
                }
                self.children(node)?;
                if to.is_some() {
                    self.write("</w:hyperlink>");
                }
                return Some(());
            }
            "footnoteReference" => {
                // Its run has begun, and says how the number looks.
                let id = value("id")?;
                let body = *self.notes.get(id)?;
                let mut inner = Filter {
                    out: Vec::new(),
                    notes: BTreeMap::new(),
                    links: self.links,
                    around: self.around,
                    shapes: Vec::new(),
                    ..*self
                };
                // A table in a note would be counted as one of the text.
                if body.descendants().any(|n| n.tag_name().name() == "tbl") {
                    return None;
                }
                inner.children(body)?;
                self.out.push(Piece::Note(flat(inner.out)?));
                return Some(());
            }
            "fldSimple" => {
                let instruction = value("instr").unwrap_or_default();
                if !self.fields || !counting(instruction) {
                    return None;
                }
                self.write(&format!(
                    r#"<w:fldSimple w:instr="{}">"#,
                    escape(instruction)
                ));
                self.children(node)?;
                self.write("</w:fldSimple>");
                return Some(());
            }
            "fldChar" if !self.fields => return None,
            "instrText" => {
                let text = node.text().unwrap_or_default();
                if !self.fields || !(text.trim().is_empty() || counting(text)) {
                    return None;
                }
                self.write(&format!(
                    r#"<w:instrText xml:space="preserve">{}</w:instrText>"#,
                    escape(text)
                ));
                return Some(());
            }
            "rPr" => {
                // Words that Word does not show must not leave with the others.
                let unseen = node.children().any(|n| {
                    among("vanish webHidden specVanish", n.tag_name().name())
                        && !matches!(n.attribute((W, "val")), Some("0" | "false" | "off"))
                });
                if unseen && !self.lenient {
                    return None;
                }
            }
            "tbl" => {
                self.deep += 1;
                if self.deep == 1 {
                    self.row = 0;
                }
                let start = self.open(node)?;
                self.children(node)?;
                self.close(node, start);
                self.deep -= 1;
                return Some(());
            }
            "tr" if self.deep == 1 => {
                let before = node
                    .children()
                    .find(|n| n.has_tag_name((W, "trPr")))
                    .and_then(|p| p.children().find(|n| n.has_tag_name((W, "gridBefore"))))
                    .and_then(|n| n.attribute((W, "val"))?.parse().ok());
                self.column = before.unwrap_or(0);
                let start = self.open(node)?;
                self.children(node)?;
                self.close(node, start);
                self.row += 1;
                return Some(());
            }
            "tc" if self.deep == 1 => return self.cell(node),
            _ => {}
        }
        let start = self.open(node)?;
        self.children(node)?;
        self.close(node, start);
        Some(())
    }

    fn cell(&mut self, node: Node<'a, 'i>) -> Option<()> {
        let properties = node.children().find(|n| n.has_tag_name((W, "tcPr")));
        let span = properties
            .and_then(|p| p.children().find(|n| n.has_tag_name((W, "gridSpan"))))
            .and_then(|n| n.attribute((W, "val"))?.parse::<usize>().ok());
        self.write("<w:tc>");
        if let Some(properties) = properties {
            self.element(properties)?;
        }
        let before = std::mem::take(&mut self.out);
        self.shapes.clear();
        for child in node.children().filter(|n| Some(*n) != properties) {
            if child.is_element() {
                match act("tc", child.tag_name().name()) {
                    _ if child.tag_name().namespace() != Some(W) => return None,
                    Act::Keep => self.element(child)?,
                    Act::Drop => {}
                    Act::Open => self.under(child, "tc")?,
                    Act::Refuse => return None,
                }
            }
        }
        let inner = std::mem::replace(&mut self.out, before);
        let shapes = std::mem::take(&mut self.shapes);
        self.out
            .push(Piece::Cell(self.row, self.column, Cell { shapes, inner }));
        self.write("</w:tc>");
        self.column += span.unwrap_or(1).clamp(1, 63);
        Some(())
    }

    /// What stands in a paragraph beside its properties.
    fn words(&mut self, paragraph: Node<'a, 'i>) -> Option<()> {
        for node in paragraph.children().filter(Node::is_element) {
            if node.has_tag_name((W, "pPr")) {
                continue;
            }
            if node.tag_name().namespace() != Some(W) {
                return None;
            }
            match act("p", node.tag_name().name()) {
                Act::Keep => self.element(node)?,
                Act::Drop => {}
                Act::Open => self.under(node, "p")?,
                Act::Refuse => return None,
            }
        }
        Some(())
    }

    fn shape(&mut self, paragraph: Node<'a, 'i>) -> Option<Shape> {
        let mut shape = Shape::default();
        let Some(properties) = (paragraph.children()).find(|n| n.has_tag_name((W, "pPr"))) else {
            return Some(shape);
        };
        let before = std::mem::take(&mut self.out);
        for node in properties.children().filter(|n| n.is_element()) {
            if node.tag_name().namespace() != Some(W) {
                continue;
            }
            let tag = node.tag_name().name();
            let done = match tag {
                "rPr" => {
                    let lenient = std::mem::replace(&mut self.lenient, true);
                    let gone = node
                        .children()
                        .any(|n| among("del moveFrom", n.tag_name().name()));
                    let own = std::mem::take(&mut self.out);
                    let done = self.children(node);
                    shape.mark = flat(std::mem::replace(&mut self.out, own))?;
                    self.lenient = lenient;
                    done.filter(|_| !gone)
                }
                "sectPr" => self.section(node).map(|xml| shape.section = xml),
                _ => match act("pPr", tag) {
                    Act::Keep => self.element(node),
                    Act::Drop => Some(()),
                    _ => None,
                },
            };
            if done.is_none() {
                self.out = before;
                return None;
            }
        }
        shape.own = flat(std::mem::replace(&mut self.out, before))?;
        Some(shape)
    }

    fn section(&mut self, node: Node<'a, 'i>) -> Option<String> {
        let before = std::mem::take(&mut self.out);
        let cover = node.children().any(|n| {
            n.has_tag_name((W, "titlePg"))
                && !matches!(n.attribute((W, "val")), Some("0" | "false" | "off"))
        });
        let mut xml = String::from("<w:sectPr>");
        for n in node.children().filter(|n| n.is_element()) {
            let tag = n.tag_name().name();
            let kind = match tag {
                "headerReference" => "header",
                "footerReference" => "footer",
                _ => continue,
            };
            let which = n.attribute((W, "type")).unwrap_or("default");
            // Headers that no page shows would leave unseen.
            let seen = match which {
                "default" => true,
                "first" => cover,
                "even" => self.even,
                _ => false,
            };
            let id = n.attribute((R, "id")).unwrap_or_default();
            let id = match self.around.get(id) {
                Some((own, _)) if *own == kind => id,
                // The one that DocGit makes from its words takes its place.
                _ if which == "default" => kind,
                _ if seen => return None,
                _ => continue,
            };
            if seen {
                xml += &format!(r#"<w:{tag} w:type="{which}" r:id="{}"/>"#, escape(id));
            }
        }
        let lenient = std::mem::replace(&mut self.lenient, true);
        let done = self.children(node);
        self.lenient = lenient;
        let rest = flat(std::mem::replace(&mut self.out, before))?;
        done.map(|()| xml + &rest + "</w:sectPr>")
    }
}

/// The XML of something that needs nothing of the copy.
fn flat(pieces: Vec<Piece>) -> Option<String> {
    let mut xml = String::new();
    for piece in pieces {
        match piece {
            Piece::Xml(own) => xml += &own,
            Piece::Cell(_, _, cell) => xml += &flat(cell.inner)?,
            Piece::Link(_) | Piece::Note(_) => return None,
        }
    }
    Some(xml)
}

/// A definition with what passes of it.
fn written(node: Node) -> Option<String> {
    let (links, around) = (BTreeMap::new(), BTreeMap::new());
    let mut filter = Filter::new(&links, &around);
    filter.lenient = true;
    filter.element(node)?;
    flat(filter.out)
}

/// The colours and fonts that styles refer to. Its names are those of whoever made them.
fn theme(xml: &str) -> Option<String> {
    const PARTS: &str = "theme themeElements clrScheme dk1 lt1 dk2 lt2 accent1 accent2 accent3 \
        accent4 accent5 accent6 hlink folHlink sysClr srgbClr schemeClr fontScheme majorFont \
        minorFont latin ea cs font fmtScheme fillStyleLst gradFill gsLst gs tint shade satMod \
        lumMod lumOff satOff hueMod hueOff alpha solidFill noFill lin path fillToRect tileRect \
        lnStyleLst ln prstDash miter round bevel effectStyleLst effectStyle effectLst outerShdw \
        innerShdw reflection glow softEdge scene3d camera rot lightRig sp3d bevelT bevelB \
        contourClr extrusionClr bgFillStyleLst";
    fn write(node: Node, out: &mut String) -> Option<()> {
        let tag = node.tag_name().name();
        if among("objectDefaults extraClrSchemeLst extLst custClrLst", tag) {
            return Some(());
        }
        if node.tag_name().namespace() != Some(A) || !among(PARTS, tag) {
            return None;
        }
        *out += &format!("<a:{tag}");
        if tag == "theme" {
            *out += &format!(r#" xmlns:a="{A}""#);
        }
        for a in node.attributes().filter(|a| a.namespace().is_none()) {
            let value = match a.name() {
                "name" => "Office",
                "typeface" => {
                    let named = a.value().is_empty() || a.value().starts_with('+');
                    let short = tag == "font" && a.value().len() <= 60;
                    if !(named || short || font(a.value())) {
                        return None;
                    }
                    a.value()
                }
                _ if a.value().len() <= 32
                    && a.value()
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-') =>
                {
                    a.value()
                }
                _ => return None,
            };
            *out += &format!(r#" {}="{}""#, a.name(), escape(value));
        }
        *out += ">";
        for child in node.children().filter(Node::is_element) {
            write(child, out)?;
        }
        *out += &format!("</a:{tag}>");
        Some(())
    }
    let document = parse(xml).ok()?;
    let mut out = String::new();
    write(document.root_element(), &mut out)?;
    Some(out)
}

/// Whether two tables differ only in the words of their cells.
fn framed_alike(a: &Block, b: &Block) -> bool {
    let frame = |cell: &Block| {
        let mut layout = cell.layout;
        (layout.item, layout.align) = (None, Align::Start);
        (cell.id.clone(), cell.style.titled(), layout)
    };
    a.rows.len() == b.rows.len()
        && (a.rows.iter().zip(&b.rows)).all(|(a, b)| a.iter().map(frame).eq(b.iter().map(frame)))
}

/// The names in a part that lead to a style or a list.
fn named(xml: &str, tags: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for tag in tags {
        let start = format!(r#"<w:{tag} w:val=""#);
        out.extend(
            xml.match_indices(&start)
                .filter_map(|(at, _)| xml[at + start.len()..].split('"').next())
                .map(str::to_owned),
        );
    }
    out
}

impl Kept {
    /// Read the file that a project began with, beside its text as the project has it.
    pub(super) fn read(file: &[u8], original: &[Block], before: &Page) -> Option<Self> {
        let word: Word = docx::read(file).ok()?;
        if word.blocks.len() != original.len()
            || (word.blocks.iter().zip(original)).any(|(a, b)| a.text != b.text)
        {
            return None;
        }
        let package = Package::open(file).ok()?;
        let main = links(&package, "_rels/.rels").ok()?;
        let main = main.iter().find(|l| l.kind == "officeDocument")?;
        let main = inside("", &main.to);
        let (folder, name) = main.rsplit_once('/').unwrap_or(("", &main));
        let near = links(&package, &inside(folder, &format!("_rels/{name}.rels"))).ok()?;
        let load = |to: &str| -> Option<String> {
            docx::text(package.get(&inside(folder, to)).ok()??).ok()
        };
        let part = |kind: &str| {
            let link = near.iter().find(|l| l.kind == kind && !l.outside)?;
            load(&link.to)
        };
        let body = docx::text(package.get(&main).ok()??).ok()?;
        let document = parse(&body).ok()?;
        // The strict form of the format has other names and measures.
        let root = document.root_element();
        if root.tag_name().namespace() != Some(W) {
            return None;
        }
        let out: BTreeMap<String, String> = (near.iter())
            .filter(|l| l.kind == "hyperlink" && l.outside)
            .filter(|l| Mark::parse(&format!("link:{}", l.to)).is_some())
            .map(|l| (l.id.clone(), l.to.clone()))
            .collect();

        let mut kept = Self {
            found: word.found,
            ..Self::default()
        };
        let none = BTreeMap::new();
        let mut even = false;
        if let Some(xml) = part("settings") {
            let settings = parse(&xml).ok()?;
            let mut filter = Filter::new(&out, &none);
            filter.lenient = true;
            filter.children(settings.root_element())?;
            kept.settings = flat(filter.out)?;
            even = settings.descendants().any(|n| {
                n.has_tag_name((W, "evenAndOddHeaders"))
                    && !matches!(n.attribute((W, "val")), Some("0" | "false" | "off"))
            });
        }
        if let Some(xml) = part("styles") {
            kept.styles(&xml)?;
        }
        if let Some(xml) = part("numbering") {
            kept.lists(&xml)?;
        }
        kept.theme = match part("theme") {
            Some(xml) => Some(theme(&xml)?),
            None => None,
        };
        for link in near.iter().filter(|l| !l.outside) {
            let kind = match link.kind.as_str() {
                "header" => "header",
                "footer" => "footer",
                _ => continue,
            };
            let tag = if kind == "header" { "hdr" } else { "ftr" };
            let Some(xml) = load(&link.to) else { continue };
            let own = parse(&xml).ok()?;
            let mut filter = Filter::new(&out, &none);
            filter.fields = true;
            if own.root_element().has_tag_name((W, tag))
                && filter.children(own.root_element()).is_some()
                && let Some(xml) = flat(filter.out)
            {
                kept.around.insert(link.id.clone(), (kind, xml));
            }
        }
        let foot = part("footnotes");
        let foot = foot.as_deref().map(parse).transpose().ok()?;
        let foot: BTreeMap<_, _> = (foot.iter())
            .flat_map(|d| d.root_element().children())
            .filter(|n| n.has_tag_name((W, "footnote")))
            .filter_map(|n| Some((n.attribute((W, "id"))?.to_owned(), n)))
            .collect();
        let around = std::mem::take(&mut kept.around);
        let places: BTreeMap<usize, _> = (word.sources.iter())
            .map(|(at, range)| (range.start, *at))
            .collect();
        for node in root.descendants() {
            let Some(at) = places.get(&node.range().start) else {
                continue;
            };
            let table = node.has_tag_name((W, "tbl"));
            if !table && !node.has_tag_name((W, "p")) {
                continue;
            }
            let block = &original[*at];
            if table != (block.style == Style::Table)
                || matches!(block.style, Style::Contents | Style::Image(_))
            {
                continue;
            }
            let mut filter = Filter::new(&out, &around);
            filter.notes = foot.clone();
            filter.even = even;
            let shape = if table {
                Shape::default()
            } else {
                match filter.shape(node) {
                    Some(shape) => shape,
                    None => continue,
                }
            };
            let done = match table {
                true => filter.element(node),
                false => filter.words(node),
            };
            let body = done.map(|()| filter.out);
            if table && body.is_none() {
                continue;
            }
            let block = block.clone();
            kept.passages
                .insert(block.id.clone(), Passage { block, shape, body });
        }
        let last = root
            .children()
            .find(|n| n.has_tag_name((W, "body")))
            .and_then(|b| b.children().rfind(|n| n.has_tag_name((W, "sectPr"))));
        if let Some(last) = last {
            let mut filter = Filter::new(&out, &around);
            filter.even = even;
            kept.section = filter.section(last);
        }
        kept.around = around;

        // The usual size and font of the text can be those of each word instead of the file.
        let size = word.usual.0.unwrap_or(22).clamp(12, 48);
        kept.size = (size != before.text).then_some(before.text);
        const OWN: &str = "Times New Roman";
        let font = Some(before.font.as_str()).filter(|f| !f.is_empty());
        let font = font.unwrap_or(OWN);
        kept.font = (word.usual.1.as_deref().unwrap_or(OWN) != font).then(|| font.to_owned());
        Some(kept)
    }

    fn styles(&mut self, xml: &str) -> Option<()> {
        let document = parse(xml).ok()?;
        let value = |n: Node, tag: &str| -> Option<String> {
            let n = n.children().find(|n| n.has_tag_name((W, tag)))?;
            Some(n.attribute((W, "val"))?.to_owned())
        };
        for node in document.root_element().children() {
            if node.has_tag_name((W, "docDefaults")) {
                self.defaults = written(node)?;
            }
            let (true, Some(id)) = (
                node.has_tag_name((W, "style")),
                node.attribute((W, "styleId")),
            ) else {
                continue;
            };
            let kind = node.attribute((W, "type")).unwrap_or("paragraph");
            if !among("paragraph character table numbering", kind) {
                continue;
            }
            let default = matches!(node.attribute((W, "default")), Some("1" | "true"));
            let custom = matches!(node.attribute((W, "customStyle")), Some("1" | "true"));
            let called = value(node, "name").unwrap_or_default();
            let mut start = format!(
                r#"<w:style w:type="{kind}"{}{} w:styleId="{}"><w:name w:val="{}"/>"#,
                if default { r#" w:default="1""# } else { "" },
                if custom { r#" w:customStyle="1""# } else { "" },
                escape(id),
                escape(&called)
            );
            let mut needs = Vec::new();
            if let Some(below) = value(node, "basedOn") {
                start += &format!(r#"<w:basedOn w:val="{}"/>"#, escape(&below));
                needs.push(below);
            }
            let mut rest = String::new();
            if let Some(link) = value(node, "link") {
                rest += &format!(r#"<w:link w:val="{}"/>"#, escape(&link));
                needs.push(link);
            }
            for tag in ["uiPriority", "semiHidden", "unhideWhenUsed", "qFormat"] {
                if let Some(n) = node.children().find(|n| n.has_tag_name((W, tag))) {
                    let own = n.attribute((W, "val")).filter(|v| plain(v));
                    rest += &match own {
                        Some(own) => format!(r#"<w:{tag} w:val="{own}"/>"#),
                        None => format!("<w:{tag}/>"),
                    };
                }
            }
            for n in node.children().filter(Node::is_element) {
                if n.tag_name().namespace() == Some(W)
                    && among("pPr rPr tblPr trPr tcPr tblStylePr", n.tag_name().name())
                {
                    rest += &written(n)?;
                }
            }
            let style = Named {
                called: called.to_lowercase(),
                kind: kind.to_owned(),
                xml: [start, rest, "</w:style>".into()],
                needs,
                next: value(node, "next"),
                default,
            };
            self.styles.insert(id.to_owned(), style);
        }
        Some(())
    }

    fn lists(&mut self, xml: &str) -> Option<()> {
        let document = parse(xml).ok()?;
        let mut highest = 0;
        for node in document.root_element().children() {
            if node.has_tag_name((W, "abstractNum")) {
                let id = node.attribute((W, "abstractNumId"))?;
                highest = highest.max(id.parse::<usize>().ok()?);
                // The levels of such a list are those of a style, which Word looks up.
                let borrowed = node.children().any(|n| n.has_tag_name((W, "numStyleLink")));
                let xml = match borrowed {
                    true => None,
                    false => written(node),
                };
                self.abstracts.insert(id.to_owned(), xml);
            } else if node.has_tag_name((W, "num")) {
                let id = node.attribute((W, "numId"))?;
                highest = highest.max(id.parse::<usize>().ok()?);
                let of = (node.children()).find(|n| n.has_tag_name((W, "abstractNumId")))?;
                let of = of.attribute((W, "val"))?.to_owned();
                let xml = written(node)?;
                let own = format!(r#"<w:abstractNumId w:val="{}"/>"#, escape(&of));
                let xml = match xml.strip_suffix("/>") {
                    Some(start) => format!("{start}>{own}</w:num>"),
                    None => {
                        let at = xml.find('>')? + 1;
                        format!("{}{own}{}", &xml[..at], &xml[at..])
                    }
                };
                self.nums.insert(id.to_owned(), (of, xml));
            }
        }
        // Word itself stays below this. More would leave no room for new lists.
        self.base = (highest < 1_000_000).then_some(highest)?;
        Some(())
    }

    /// Choose what each block of this copy takes. `old` has those that a change shows as deleted.
    pub(super) fn plan(&mut self, blocks: &[Block], old: &[Block]) -> Tally {
        self.shapes.clear();
        self.whole.clear();
        self.tables.clear();
        let mut tally = Tally::default();
        let fits = |a: &Block, b: &Block| a.style == b.style && a.layout == b.layout;
        for (at, block) in blocks.iter().enumerate() {
            if self.refused.contains(&block.id) {
                tally.made += 1;
                continue;
            }
            if let Some(own) = self
                .passages
                .get(&block.id)
                .filter(|p| fits(&p.block, block))
            {
                let whole = own.body.is_some() && own.block == *block;
                if !whole && block.style == Style::Table {
                    if own.body.is_some() && framed_alike(&own.block, block) {
                        self.tables.insert(block.id.clone());
                        tally.shaped += 1;
                    } else {
                        tally.made += 1;
                    }
                    continue;
                }
                self.shapes.insert(block.id.clone(), own.shape.clone());
                if whole {
                    self.whole.insert(block.id.clone());
                    tally.kept += 1;
                } else {
                    tally.shaped += 1;
                }
                continue;
            }
            // Like a new line in Word, it goes on as the text above it, or else as the one below.
            // A title or a clause can stand further away from the last one of its look.
            let far = match block.style {
                Style::Paragraph => 1,
                Style::Heading { .. } | Style::Item { .. } | Style::Quote => usize::MAX,
                _ => 0,
            };
            let alike = |b: &&Block| b.style == block.style && !self.refused.contains(&b.id);
            let above = blocks[..at].iter().rev().filter(alike).take(far);
            let near = above.chain(blocks[at + 1..].iter().filter(alike).take(far));
            let lent = near
                .filter_map(|b| self.passages.get(&b.id))
                .find(|p| fits(&p.block, block))
                .and_then(|p| p.shape.lent());
            match lent {
                Some(shape) => {
                    self.shapes.insert(block.id.clone(), shape);
                    tally.shaped += 1;
                }
                None => tally.made += 1,
            }
        }
        for block in old {
            if let Some(own) = self.passages.get(&block.id)
                && fits(&own.block, block)
                && !self.refused.contains(&block.id)
            {
                self.shapes
                    .entry(block.id.clone())
                    .or_insert_with(|| own.shape.clone());
            }
        }
        tally
    }

    /// The pages are not those of the file any more, so none of its sections stands.
    pub(super) fn repaginate(&mut self) {
        self.section = None;
        for passage in self.passages.values_mut() {
            passage.shape.section.clear();
        }
    }

    pub(super) fn shape(&self, block: &Block) -> Option<&Shape> {
        self.shapes.get(&block.id)
    }

    /// The properties and the content of a passage stands in it, when nobody touched it.
    pub(super) fn whole(&self, block: &Block) -> Option<(&Shape, &[Piece])> {
        let own = self.passages.get(&block.id)?;
        let body = own.body.as_deref()?;
        (self.whole.contains(&block.id)).then_some((&own.shape, body))
    }

    /// The table that this one still is, but for the words of some cells.
    pub(super) fn table(&self, block: &Block) -> Option<(&Block, &[Piece])> {
        let own = self.passages.get(&block.id)?;
        let body = own.body.as_deref()?;
        (self.tables.contains(&block.id)).then_some((&own.block, body))
    }

    /// Whether the file has a style like this one of ours.
    pub(super) fn has(&self, ours: &str) -> bool {
        let (called, kind) = known(ours);
        (self.styles.values()).any(|s| s.called == called && s.kind == kind)
    }

    /// The name that this file gives to one of our styles.
    pub(super) fn style(&self, ours: &str) -> String {
        let (called, kind) = known(ours);
        let theirs = (self.styles.iter()).find(|(_, s)| s.called == called && s.kind == kind);
        match theirs {
            Some((id, _)) => id.clone(),
            None if self.styles.contains_key(ours) => format!("DocGit{ours}"),
            None => ours.to_owned(),
        }
    }

    /// The styles that `used` needs. Ours are given by name, for those that the file lacks.
    pub(super) fn sheet(&self, used: &str, ours: &BTreeMap<String, String>) -> String {
        let mut names = named(used, &["pStyle", "rStyle", "tblStyle"]);
        let usual = self.styles.iter().filter(|(_, s)| s.default);
        names.extend(usual.map(|(id, _)| escape(id)));
        let all: BTreeMap<String, &Named> =
            self.styles.iter().map(|(id, s)| (escape(id), s)).collect();
        let mut wanted: Vec<_> = names.iter().cloned().collect();
        while let Some(id) = wanted.pop() {
            let Some(style) = all.get(&id) else { continue };
            let lists = self.lists_of(&style.xml.concat());
            let more = style.needs.iter().map(|id| escape(id));
            for id in more.chain(named(&lists.0, &["pStyle"])) {
                if names.insert(id.clone()) {
                    wanted.push(id);
                }
            }
        }
        let mut xml = format!(r#"<w:styles xmlns:w="{W}">{}"#, self.defaults);
        for (id, style) in &all {
            if !names.contains(id) {
                continue;
            }
            let [start, rest, end] = &style.xml;
            xml += start;
            if let Some(next) = &style.next
                && names.contains(&escape(next))
            {
                xml += &format!(r#"<w:next w:val="{}"/>"#, escape(next));
            }
            xml += rest;
            xml += end;
        }
        for (id, own) in ours {
            if names.contains(id) && !all.contains_key(id) {
                xml += own;
            }
        }
        xml + "</w:styles>"
    }

    /// The lists that this XML names: how they count, and each of them.
    fn lists_of(&self, used: &str) -> (String, String) {
        let (mut shapes, mut lists) = (BTreeSet::new(), String::new());
        for id in named(used, &["numId"]) {
            if let Some((of, xml)) = self.nums.get(&id) {
                shapes.insert(of);
                lists += xml;
            }
        }
        let shapes = shapes.into_iter().filter_map(|id| self.abstracts.get(id));
        (shapes.flatten().cloned().collect(), lists)
    }

    /// The same for a whole copy. `None` when it uses a list that cannot be kept.
    pub(super) fn lists_for(&self, used: &str) -> Option<(String, String)> {
        for id in named(used, &["numId"]) {
            if let Some((of, _)) = self.nums.get(&id) {
                self.abstracts.get(of)?.as_ref()?;
            }
        }
        Some(self.lists_of(used))
    }
}

/// What the format calls one of our styles, in every language of Word, and what kind it is.
fn known(ours: &str) -> (&str, &'static str) {
    match ours {
        "Grid" => ("table grid", "table"),
        "Plain" => ("plain", "table"),
        "Code" => ("code", "character"),
        "Item" => ("list paragraph", "paragraph"),
        "Quote" => ("quote", "paragraph"),
        "PageText" => ("page text", "paragraph"),
        "Heading1" => ("heading 1", "paragraph"),
        "Heading2" => ("heading 2", "paragraph"),
        "Heading3" => ("heading 3", "paragraph"),
        "TOC1" => ("toc 1", "paragraph"),
        "TOC2" => ("toc 2", "paragraph"),
        "TOC3" => ("toc 3", "paragraph"),
        "Note" => ("footnote text", "paragraph"),
        "NoteNumber" => ("footnote reference", "character"),
        other => (other, "paragraph"),
    }
}
