//! What a copy keeps of the Word file that the project began with: its styles, numbering, theme,
//! headers and sections, and the XML of every passage that nobody touched.
//!
//! An original is untrusted even after a successful import, and it can hold words that no reader
//! sees. Nothing is copied from it as it stands: each part is written again from its tree, and
//! only listed elements, attributes and values pass. A passage with anything else is made anew.
pub(super) mod drawing;
use super::docx::{self, Word, inside, links, parse};
use super::{export::escape, zip::Package};
use crate::document::{Align, Block, Mark, NOTE, Page, Style};
use crate::picture::Picture;
use roxmltree::{Node, NodeId};
use std::cell::{Cell as Told, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// A piece of a passage. Some need a number or a relationship of the copy.
#[derive(Clone)]
pub(super) enum Piece {
    Xml(String),
    Drawing(String, Picture),
    Shape(String),
    /// The start of a link that leads out of the file.
    Link(String),
    /// A footnote with its paragraphs.
    Note(String),
    /// What stands in a cell of a table, by its row and column.
    Cell(usize, usize, Cell),
    /// A part of a live reference, or an edge of what one leads to.
    Live(Live),
}

/// References keep working only while what they lead to is in the copy. That is known at the end,
/// so each part waits between marks that no XML can hold. See `Kept::settle`.
#[derive(Clone)]
pub(super) struct Live {
    role: Role,
    number: usize,
    xml: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    /// The edges of a bookmark.
    Open,
    Close,
    /// The first part of a reference, and the others.
    First,
    Rest,
}

impl Live {
    pub(super) fn waiting(&self) -> String {
        let role = match self.role {
            Role::Open => 'o',
            Role::Close => 'c',
            Role::First => 'f',
            Role::Rest => 'r',
        };
        format!("\u{2}{role}{}\u{3}{}\u{4}", self.number, self.xml)
    }
}

/// Instead of the number of a target: the reference needs none, or has none.
const ALONE: usize = usize::MAX;
const NOWHERE: usize = usize::MAX - 1;

/// What a reference leads to.
struct Target {
    /// The block of the text that holds it.
    block: String,
    /// It can go around the whole paragraph when somebody edits the words.
    loose: bool,
    /// Word shows its name.
    named: bool,
}

impl Target {
    /// Names can hold those of people, so a copy has its own.
    fn name(&self, number: usize) -> String {
        match self.named {
            true => format!("Bookmark{}", number + 1),
            false => format!("_Ref{:09}", number + 1),
        }
    }

    fn edge(&self, number: usize, role: Role) -> Live {
        let id = 1_000_000 + number;
        let xml = match role {
            Role::Open => format!(
                r#"<w:bookmarkStart w:id="{id}" w:name="{}"/>"#,
                self.name(number)
            ),
            _ => format!(r#"<w:bookmarkEnd w:id="{id}"/>"#),
        };
        Live { role, number, xml }
    }
}

/// The parts of the live references of a file, by the element where they stand.
#[derive(Default)]
struct References {
    parts: HashMap<NodeId, Live>,
    /// Edges that stand outside the paragraph they belong to.
    heads: HashMap<NodeId, Vec<Live>>,
    tails: HashMap<NodeId, Vec<Live>>,
}

/// What a field that refers to a bookmark asks: its name, the instruction around the name, and
/// whether it shows the words of the bookmark rather than its number or its page.
fn refers(instruction: &str) -> Option<(String, [String; 2], bool)> {
    let mut words = instruction.split_whitespace().peekable();
    let kind = words.next()?.to_ascii_uppercase();
    if !among("REF PAGEREF NOTEREF HYPERLINK", &kind) {
        return None;
    }
    let mut start = format!(" {kind} ");
    if kind == "HYPERLINK" {
        words.next_if(|w| w.eq_ignore_ascii_case("\\l"))?;
        start += "\\l ";
    }
    let name = words.next()?.trim_matches('"');
    if name.is_empty() || name.contains(['\\', '"']) {
        return None;
    }
    let mut rest = String::from(" ");
    let mut place = matches!(kind.as_str(), "PAGEREF" | "HYPERLINK");
    while let Some(word) = words.next() {
        let word = word.to_ascii_lowercase();
        match word.as_str() {
            "\\r" | "\\n" | "\\w" | "\\p" if kind == "REF" => place = true,
            "\\h" | "\\p" | "\\t" | "\\f" => {}
            "\\*" => {
                let form = words.next()?;
                if !shaping(form) {
                    return None;
                }
                rest += &format!("\\* {form} ");
                continue;
            }
            _ => return None,
        }
        rest += &(word + " ");
    }
    Some((name.to_lowercase(), [start, rest], !place))
}

/// How a field writes its result.
fn shaping(word: &str) -> bool {
    among(
        "MERGEFORMAT CHARFORMAT ARABIC ROMAN ALPHABETIC ORDINAL UPPER LOWER CAPS FIRSTCAP",
        &word.to_ascii_uppercase(),
    )
}

/// The number of a figure or a table counts by a name. It passes when the reader sees the name.
fn sequence(instruction: &str, seen: &str) -> Option<String> {
    let mut words = instruction.split_whitespace();
    let named = words.next()?.eq_ignore_ascii_case("SEQ");
    let name = words.next().filter(|_| named)?;
    let shown = name.replace('_', " ").to_lowercase();
    if name.contains(['\\', '"']) || !seen.to_lowercase().contains(&shown) {
        return None;
    }
    let mut out = format!(" SEQ {name} ");
    while let Some(word) = words.next() {
        match word {
            "\\*" => out += &format!("\\* {} ", words.next().filter(|w| shaping(w))?),
            "\\n" | "\\c" | "\\h" => out += &format!("{word} "),
            _ => return None,
        }
    }
    Some(out)
}

/// A field in a paragraph: its elements, the first and the last being its edges, and what it asks.
struct Field<'a, 'i> {
    nodes: Vec<Node<'a, 'i>>,
    asks: String,
}

/// The fields of a paragraph that end in it, one after the other. `None` when they are nested or
/// go on in the next one.
fn fields<'a, 'i>(paragraph: Node<'a, 'i>) -> Option<Vec<Field<'a, 'i>>> {
    let gone = |n: Node| {
        n.ancestors()
            .any(|a| among("del moveFrom", a.tag_name().name()))
    };
    let mut out = Vec::new();
    let mut open: Option<(Field, bool)> = None;
    for node in paragraph.descendants().filter(|n| !gone(*n)) {
        let kind = node.attribute((W, "fldCharType"));
        match (node.tag_name().name(), kind) {
            ("fldSimple", _) => {
                if open.is_some() {
                    return None;
                }
                out.push(Field {
                    nodes: vec![node],
                    asks: node.attribute((W, "instr")).unwrap_or_default().into(),
                });
            }
            ("fldChar", Some("begin")) => {
                // The result of a simple field can hold another one.
                if open.is_some()
                    || (node.ancestors()).any(|a| a.tag_name().name() == "fldSimple")
                    || node.has_children()
                {
                    return None;
                }
                let nodes = vec![node];
                let asks = String::new();
                open = Some((Field { nodes, asks }, true));
            }
            ("fldChar", kind) => {
                let (field, asking) = open.as_mut()?;
                field.nodes.push(node);
                *asking = false;
                if kind == Some("end") {
                    out.push(open.take()?.0);
                }
            }
            ("instrText", _) => {
                let (field, true) = open.as_mut()? else {
                    return None;
                };
                field.nodes.push(node);
                field.asks += node.text().unwrap_or_default();
            }
            _ => {}
        }
    }
    open.is_none().then_some(out)
}

/// How many live fields and named bookmarks a passage has.
fn counts(node: Node) -> [usize; 2] {
    let all = |test: &dyn Fn(Node) -> bool| node.descendants().filter(|n| test(*n)).count();
    [
        all(&|n| {
            n.has_tag_name((W, "fldSimple"))
                || n.attribute((W, "fldCharType")) == Some("begin")
                || (n.has_attribute((W, "anchor")) && !n.has_attribute((R, "id")))
        }),
        all(&|n| n.has_tag_name((W, "bookmarkStart")) && shown(n)),
    ]
}

/// The names of Word itself start with a line.
fn shown(bookmark: Node) -> bool {
    (bookmark.attribute((W, "name"))).is_some_and(|name| !name.starts_with('_'))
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

/// One original paragraph can occupy several consecutive blocks in the editor.
pub(super) struct Group {
    pub blocks: Vec<Block>,
    pub shape: Shape,
    pub body: Vec<Piece>,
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
    /// Live fields, such as references, that became plain text. Then the named bookmarks that
    /// went.
    pub settled: [usize; 2],
    /// At least one picture that remains lost its crop or position.
    pub simplified_picture: bool,
}

#[derive(Default)]
pub(super) struct Kept {
    passages: BTreeMap<String, Passage>,
    pub(super) groups: BTreeMap<String, Group>,
    positioned: BTreeSet<String>,
    grouped: RefCell<BTreeSet<String>>,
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
    /// The same when it stands alone and has to name the headers of the sections before it.
    lone: Option<String>,
    /// The headers and footers by the name of their relationship: the kind and the XML.
    pub(super) around: BTreeMap<String, (&'static str, String)>,
    targets: Vec<Target>,
    /// How many live fields and named bookmarks each passage had, and how many the copy has.
    alive: BTreeMap<String, [usize; 2]>,
    left: Told<[usize; 2]>,
    /// What the words that name no size or font must say, where the file has another one.
    pub(super) size: Option<u16>,
    pub(super) font: Option<String>,
    /// Losses that the import named.
    pub(super) found: docx::Found,
    /// The file only lends its look to another text, and who numbers the headings of that text.
    pub(super) lends: Option<Numbering>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Numbering {
    /// The styles of the file, where they do.
    Theirs,
    Ours,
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
    live: Option<&'a References>,
    pictures: std::collections::VecDeque<Picture>,
    equations: std::collections::VecDeque<String>,
    drawings: std::collections::VecDeque<String>,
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
            live: None,
            pictures: Default::default(),
            equations: Default::default(),
            drawings: Default::default(),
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

    /// Write the part of a live reference that stands here.
    fn alive(&mut self, node: Node) -> bool {
        let live = self.live.and_then(|all| all.parts.get(&node.id()));
        self.out.extend(live.cloned().map(Piece::Live));
        live.is_some()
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
            if of == "r" && tag == "drawing" {
                if !self.drawings.is_empty()
                    && node.descendants().any(|n| n.tag_name().name() == "wsp")
                {
                    self.out.push(Piece::Shape(self.drawings.pop_front()?));
                    continue;
                }
                let picture = self.pictures.pop_front()?;
                self.out
                    .push(Piece::Drawing(drawing::layout(node, &picture)?, picture));
                continue;
            }
            if tag.starts_with("bookmark") {
                self.alive(node);
                continue;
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
                let inner = to.is_none() && self.alive(node);
                self.children(node)?;
                if to.is_some() {
                    self.write("</w:hyperlink>");
                } else if inner {
                    self.shut(node, "</w:hyperlink>");
                }
                return Some(());
            }
            "footnoteReference" => {
                // Its run has begun, and says how the number looks.
                let id = value("id")?;
                let body = *self.notes.get(id)?;
                let mut inner = Filter {
                    pictures: Default::default(),
                    equations: Default::default(),
                    drawings: Default::default(),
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
            "fldSimple" if self.alive(node) => {
                self.children(node)?;
                self.shut(node, "</w:fldSimple>");
                return Some(());
            }
            "fldChar" | "instrText" if self.alive(node) => return Some(()),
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

    /// The end of an element that is a live reference.
    fn shut(&mut self, node: Node, end: &str) {
        let first = self.live.and_then(|all| all.parts.get(&node.id()));
        self.out.extend(first.map(|first| {
            Piece::Live(Live {
                role: Role::Rest,
                number: first.number,
                xml: end.into(),
            })
        }));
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
        let edges = |all: &HashMap<NodeId, Vec<Live>>| -> Vec<_> {
            let own = all.get(&paragraph.id()).into_iter().flatten();
            own.cloned().map(Piece::Live).collect()
        };
        self.out
            .extend(self.live.map(|l| edges(&l.heads)).unwrap_or_default());
        for node in paragraph.children().filter(Node::is_element) {
            if node.has_tag_name((W, "pPr")) {
                continue;
            }
            if node.has_tag_name((super::objects::M, "oMath"))
                || node.has_tag_name((super::objects::M, "oMathPara"))
            {
                let xml = self.equations.pop_front()?;
                self.write(&xml);
                continue;
            }
            if node.tag_name().namespace() != Some(W) {
                return None;
            }
            if node.tag_name().name().starts_with("bookmark") {
                self.alive(node);
                continue;
            }
            match act("p", node.tag_name().name()) {
                Act::Keep => self.element(node)?,
                Act::Drop => {}
                Act::Open => self.under(node, "p")?,
                Act::Refuse => return None,
            }
        }
        self.out
            .extend(self.live.map(|l| edges(&l.tails)).unwrap_or_default());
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
                "sectPr" => self.section(node, &[]).map(|xml| shape.section = xml),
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

    /// The setup of a section. A header that it does not name is that of the last one in `earlier`.
    fn section(&mut self, node: Node<'a, 'i>, earlier: &[Node<'a, 'i>]) -> Option<String> {
        let before = std::mem::take(&mut self.out);
        let cover = node.children().any(|n| {
            n.has_tag_name((W, "titlePg"))
                && !matches!(n.attribute((W, "val")), Some("0" | "false" | "off"))
        });
        let mut xml = String::from("<w:sectPr>");
        let mut named = BTreeSet::new();
        let all = [node].into_iter().chain(earlier.iter().rev().copied());
        for n in all.flat_map(|n| n.children()).filter(Node::is_element) {
            let tag = n.tag_name().name();
            let kind = match tag {
                "headerReference" => "header",
                "footerReference" => "footer",
                _ => continue,
            };
            let which = n.attribute((W, "type")).unwrap_or("default");
            if !named.insert((kind, which)) {
                continue;
            }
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
            Piece::Link(_) | Piece::Note(_) | Piece::Drawing(..) | Piece::Shape(_) => return None,
            // In a note, a reference is plain text.
            Piece::Live(_) => {}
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
            .map(|(at, range)| (range.start, at.clone()))
            .collect();
        let blocks: Vec<_> = (root.descendants())
            .filter(|n| n.has_tag_name((W, "p")) || n.has_tag_name((W, "tbl")))
            .filter_map(|n| Some((n, &original[places.get(&n.range().start)?.start])))
            .filter(|(_, block)| block.style != Style::Contents)
            .collect();
        let live = kept.references(root, &blocks);
        for (node, block) in &blocks {
            let mut all = counts(*node);
            for id in (node.descendants())
                .filter(|n| n.has_tag_name((W, "footnoteReference")))
                .filter_map(|n| foot.get(n.attribute((W, "id"))?))
            {
                all[0] += counts(*id)[0];
            }
            if all != [0, 0] {
                kept.alive.insert(block.id.clone(), all);
            }
        }
        for node in root.descendants() {
            let Some(at) = places.get(&node.range().start) else {
                continue;
            };
            let table = node.has_tag_name((W, "tbl"));
            if !table && !node.has_tag_name((W, "p")) {
                continue;
            }
            let group = original.get(at.clone())?;
            let block = &group[0];
            if table != (block.style == Style::Table)
                || group.iter().any(|b| b.style == Style::Contents)
            {
                continue;
            }
            let pictured = group.iter().any(|b| matches!(b.style, Style::Image(_)));
            if pictured && (group.len() > 1 || node.descendants().any(docx::positioned)) {
                kept.positioned.extend(
                    group
                        .iter()
                        .filter(|b| matches!(b.style, Style::Image(_)))
                        .map(|b| b.id.clone()),
                );
            }
            let mut filter = Filter::new(&out, &around);
            filter.notes = foot.clone();
            filter.live = Some(&live);
            filter.even = even;
            let shape = if table {
                Shape::default()
            } else {
                match filter.shape(node) {
                    Some(shape) => shape,
                    None => continue,
                }
            };
            let grouped = pictured || group.iter().any(|b| matches!(b.style, Style::Object(_)));
            if grouped {
                if table
                    || group
                        .iter()
                        .zip(&word.blocks[at.clone()])
                        .any(|(a, b)| a.style != b.style)
                {
                    continue;
                }
                for b in &word.blocks[at.clone()] {
                    if let Style::Object(o) = &b.style
                        && let Some(data) = &o.bytes.0
                    {
                        let xml = super::objects::checked(data, o.kind, &b.text)?;
                        if o.kind == "equation" {
                            filter.equations.push_back(xml);
                        } else {
                            filter.drawings.push_back(xml);
                        }
                    }
                }
                filter.pictures = word.blocks[at.clone()]
                    .iter()
                    .filter_map(|b| match &b.style {
                        Style::Image(p) => Some(p.clone()),
                        _ => None,
                    })
                    .collect();
            } else if group.len() != 1 {
                continue;
            }
            let done = match table {
                true => filter.element(node),
                false => filter.words(node),
            };
            if grouped {
                if done.is_some()
                    && filter.pictures.is_empty()
                    && filter.equations.is_empty()
                    && filter.drawings.is_empty()
                {
                    kept.groups.insert(
                        block.id.clone(),
                        Group {
                            blocks: group.to_vec(),
                            shape,
                            body: filter.out,
                        },
                    );
                }
                continue;
            }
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
            kept.section = filter.section(last, &[]);
            let mut earlier: Vec<_> = (root.descendants())
                .filter(|n| n.has_tag_name((W, "sectPr")))
                .collect();
            earlier.retain(|n| n.range().start < last.range().start);
            kept.lone = filter.section(last, &earlier);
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

    /// Take only the look of a file: its styles, lists, headers and pages, and none of its words.
    pub(super) fn template(file: &[u8], word: &Word) -> Option<Self> {
        let mut kept = Self::read(file, &word.blocks, &word.page)?;
        kept.passages.clear();
        kept.groups.clear();
        kept.targets.clear();
        kept.alive.clear();
        (kept.size, kept.font) = (None, None);
        kept.section = kept.lone.take();
        kept.lends = Some(Numbering::Theirs);
        Some(kept)
    }

    /// Let DocGit number the headings when the styles of a template count another way.
    pub(super) fn count_ourselves(&mut self) {
        self.lends = Some(Numbering::Ours);
        for style in self.styles.values_mut() {
            let rest = &mut style.xml[1];
            while let Some(from) = rest.find("<w:numPr>") {
                let Some(to) = rest[from..].find("</w:numPr>") else {
                    break;
                };
                rest.replace_range(from..from + to + "</w:numPr>".len(), "");
            }
        }
    }

    /// Whether one of our styles brings numbers of its own in the template.
    pub(super) fn numbers(&self, ours: &str) -> bool {
        let mut id = self.style(ours);
        // A damaged file can have styles in a circle.
        for _ in 0..20 {
            let Some(style) = self.styles.get(&id) else {
                return false;
            };
            if style.xml[1].contains("<w:numPr>") {
                return true;
            }
            let below = style.xml[0].split(r#"<w:basedOn w:val=""#).nth(1);
            let Some(below) = below.and_then(|s| s.split('"').next()) else {
                return false;
            };
            let next = self.styles.keys().find(|id| escape(id) == below);
            let Some(next) = next else { return false };
            id = next.clone();
        }
        false
    }

    /// Find the references of a text that can go on working in a copy, and what they lead to.
    fn references(&mut self, root: Node, blocks: &[(Node, &Block)]) -> References {
        let mut all = References::default();
        // The references by the name they ask for: where each part stands, and what it says.
        type Part = (NodeId, Role, [String; 2]);
        let mut asked: BTreeMap<String, (bool, Vec<Part>)> = BTreeMap::new();
        let mut alone = |node: Node, role, xml: String| {
            let number = ALONE;
            all.parts.insert(node.id(), Live { role, number, xml });
        };
        let paragraphs = |node: Node<'_, '_>| -> Vec<NodeId> {
            (node.descendants().filter(|n| n.has_tag_name((W, "p"))))
                .map(|n| n.id())
                .collect()
        };
        let document = root.document();
        let get = |id: NodeId| document.get_node(id).expect("it comes from this document");
        for paragraph in blocks
            .iter()
            .flat_map(|(node, _)| paragraphs(*node))
            .map(get)
        {
            for link in (paragraph.descendants())
                .filter(|n| n.has_tag_name((W, "hyperlink")) && !n.has_attribute((R, "id")))
            {
                if let Some(name) = link.attribute((W, "anchor")) {
                    let xml = [r#"<w:hyperlink w:anchor=""#, r#"">"#].map(str::to_owned);
                    let part = (link.id(), Role::First, xml);
                    asked.entry(name.to_lowercase()).or_default().1.push(part);
                }
            }
            let seen = || -> String {
                (paragraph.descendants().filter(|n| n.has_tag_name((W, "t"))))
                    .filter_map(|n| n.text())
                    .collect()
            };
            for field in fields(paragraph).into_iter().flatten() {
                let (first, simple) = (field.nodes[0], field.nodes.len() == 1);
                let around = |[start, end]: [String; 2]| -> [String; 2] {
                    let (start, end) = (escape(&start), escape(&end));
                    match simple {
                        true => [
                            format!(r#"<w:fldSimple w:instr="{start}"#),
                            format!(r#"{end}">"#),
                        ],
                        false => [
                            format!(r#"<w:instrText xml:space="preserve">{start}"#),
                            format!("{end}</w:instrText>"),
                        ],
                    }
                };
                let edge = |n: Node| {
                    let kind = n.attribute((W, "fldCharType"));
                    kind.filter(|k| among("begin separate end", k))
                        .map(|kind| format!(r#"<w:fldChar w:fldCharType="{kind}"/>"#))
                };
                let mut said = false;
                if let Some((name, words, text)) = refers(&field.asks) {
                    let (shows, parts) = asked.entry(name).or_default();
                    *shows |= text;
                    let words = around(words);
                    for node in &field.nodes {
                        let role = if *node == first {
                            Role::First
                        } else {
                            Role::Rest
                        };
                        let xml = match edge(*node) {
                            Some(edge) => [edge, String::new()],
                            None if said => Default::default(),
                            None => words.clone(),
                        };
                        said |= edge(*node).is_none();
                        parts.push((node.id(), role, xml));
                    }
                } else if let Some(words) = sequence(&field.asks, &seen()) {
                    let words = around([words, String::new()]).concat();
                    for node in &field.nodes {
                        let xml = match edge(*node) {
                            Some(edge) => edge,
                            None if said => String::new(),
                            None => words.clone(),
                        };
                        said |= edge(*node).is_none();
                        let role = if *node == first {
                            Role::First
                        } else {
                            Role::Rest
                        };
                        alone(*node, role, xml);
                    }
                }
            }
        }

        let lines: Vec<Node> = (root.descendants())
            .filter(|n| n.has_tag_name((W, "p")))
            .collect();
        let mut starts: BTreeMap<String, Vec<Node>> = BTreeMap::new();
        let mut ends = BTreeMap::new();
        for node in root.descendants() {
            if node.has_tag_name((W, "bookmarkStart"))
                && let Some(name) = node.attribute((W, "name"))
            {
                starts.entry(name.to_lowercase()).or_default().push(node);
            } else if node.has_tag_name((W, "bookmarkEnd")) {
                ends.entry(node.attribute((W, "id"))).or_insert(node);
            }
        }
        let runs: Vec<usize> = (root.descendants())
            .filter(|n| n.has_tag_name((W, "r")))
            .map(|n| n.range().start)
            .collect();
        fn line<'a, 'i>(node: Node<'a, 'i>) -> Option<Node<'a, 'i>> {
            node.ancestors().find(|a| a.has_tag_name((W, "p")))
        }
        for (name, (shows, parts)) in asked {
            let place = || {
                let [start] = starts.get(&name)?[..] else {
                    return None;
                };
                let end = *ends.get(&start.attribute((W, "id")))?;
                let (from, to) = (start.range().start, end.range().start);
                // An edge can stand between two paragraphs, or at the start of the next one.
                let next = lines.partition_point(|p| p.range().start < from);
                let own = line(start).or_else(|| lines.get(next).copied())?;
                let last = own.range().end;
                let between = |from: usize, to: usize| {
                    runs.partition_point(|at| *at < to) > runs.partition_point(|at| *at < from)
                };
                if to < from || (to > last && between(last, to)) {
                    return None;
                }
                let wide = !between(own.range().start, from) && !between(to, last);
                let block = (blocks.iter()).find(|(node, _)| {
                    node.range().start <= own.range().start && own.range().end <= node.range().end
                })?;
                Some((
                    start,
                    end,
                    own,
                    Target {
                        block: block.1.id.clone(),
                        loose: block.1.style != Style::Table && (wide || !shows),
                        named: shown(start),
                    },
                ))
            };
            let Some((start, end, own, target)) = place() else {
                // It leads nowhere already. Only its words go on.
                for (at, role, _) in parts {
                    let (number, xml) = (NOWHERE, String::new());
                    all.parts.insert(at, Live { role, number, xml });
                }
                continue;
            };
            let number = self.targets.len();
            let called = target.name(number);
            for (at, role, [before, after]) in parts {
                let link = !before.is_empty() && !after.is_empty();
                let xml = match link {
                    true => before + &called + &after,
                    false => before,
                };
                all.parts.insert(at, Live { role, number, xml });
            }
            let inside = |node: Node| line(node) == Some(own);
            let [open, close] = [Role::Open, Role::Close].map(|role| target.edge(number, role));
            match inside(start) {
                true => drop(all.parts.insert(start.id(), open)),
                false => all.heads.entry(own.id()).or_default().push(open),
            }
            match inside(end) {
                true => drop(all.parts.insert(end.id(), close)),
                false => all.tails.entry(own.id()).or_default().push(close),
            }
            self.targets.push(target);
        }
        all
    }

    /// What stands around the words of an edited paragraph that references lead to.
    pub(super) fn edges(&self, block: &Block) -> [String; 2] {
        let own = (self.targets.iter().enumerate())
            .filter(|(_, target)| target.loose && target.block == block.id);
        let mut out = [String::new(), String::new()];
        for (number, target) in own {
            out[0] += &target.edge(number, Role::Open).waiting();
            out[1] += &target.edge(number, Role::Close).waiting();
        }
        out
    }

    /// Write the references whose place is in this copy, and only the words of the others.
    pub(super) fn settle(&self, body: &str) -> String {
        let read = |part: &str| -> Option<(char, usize)> {
            let role = part.chars().next()?;
            Some((role, part.get(1..)?.split('\u{3}').next()?.parse().ok()?))
        };
        let waiting = || body.split('\u{2}').skip(1).filter_map(read);
        let edges =
            |role| -> BTreeSet<usize> { waiting().filter(|w| w.0 == role).map(|w| w.1).collect() };
        let placed: BTreeSet<usize> = &edges('o') & &edges('c');
        let (mut opened, mut closed) = (placed.clone(), placed.clone());
        let mut left = [0, 0];
        let mut parts = body.split('\u{2}');
        let mut out = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            let (held, rest) = part.split_once('\u{4}').unwrap_or((part, ""));
            let (role, number) = read(held).unwrap_or(('?', 0));
            let fits = match role {
                // Each name stands once.
                'o' => opened.remove(&number),
                'c' => closed.remove(&number),
                _ => number == ALONE || placed.contains(&number),
            };
            if fits {
                out += held.split_once('\u{3}').map_or("", |held| held.1);
                left[0] += usize::from(role == 'f');
                left[1] += usize::from(role == 'o' && self.targets[number].named);
            }
            out += rest;
        }
        self.left.set(left);
        out
    }

    /// The live fields and named bookmarks of these passages that the copy does not have.
    pub(super) fn settled(&self, blocks: &[Block]) -> [usize; 2] {
        let mut all = [0, 0];
        for own in blocks.iter().filter_map(|b| self.alive.get(&b.id)) {
            all[0] += own[0];
            all[1] += own[1];
        }
        let left = self.left.get();
        [0, 1].map(|i| usize::saturating_sub(all[i], left[i]))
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

    pub(super) fn grouped(&self, group: &Group) {
        self.grouped
            .borrow_mut()
            .extend(group.blocks.iter().map(|b| b.id.clone()));
    }

    /// The plan treats the members separately until the writer knows whether a comment
    /// or tracked change stands in the way. Count only those actually written together.
    pub(super) fn finish(&self, blocks: &[Block], tally: &mut Tally) {
        let together = self.grouped.borrow();
        for id in together.iter() {
            if self.shapes.contains_key(id) {
                tally.shaped -= 1;
            } else {
                tally.made -= 1;
            }
            tally.kept += 1;
        }
        tally.simplified_picture = blocks.iter().any(|b| {
            matches!(b.style, Style::Image(_))
                && self.positioned.contains(&b.id)
                && !together.contains(&b.id)
        });
        tally.settled = self.settled(blocks);
    }

    /// Choose what each block of this copy takes. `old` has those that a change shows as deleted.
    pub(super) fn plan(&mut self, blocks: &[Block], old: &[Block]) -> Tally {
        self.shapes.clear();
        self.whole.clear();
        self.grouped.get_mut().clear();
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
        self.groups.clear();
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
