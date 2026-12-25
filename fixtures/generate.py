"""Rebuild the fictional Word documents, or verify them with --check."""
import argparse
from pathlib import Path
from xml.sax.saxutils import escape
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).parent / "documents"

# The same three sections can be reordered without losing their titles.
CASES = {
    "en-ferry": (
        "Winter ferry service agreement",
        [
            ("Timetable", "The operator shall publish departures at least {} days ahead.", "30", "45"),
            ("Funding", "The annual subsidy may not exceed €{}.", "1,145,000", "1,150,000"),
            ("Access", "All vessels must provide step-free boarding.", "", ""),
        ],
        "Passengers may request a printed timetable.",
        "Bicycles travel free of charge.",
    ),
    "fr-library": (
        "Convention des bibliothèques de Valdor",
        [
            ("Prêts", "La durée de prêt est fixée à {} jours.", "trente", "quinze"),
            ("Budget", "La dotation annuelle est plafonnée à {} euros.", "1 145 000", "1 150 000"),
            ("Accueil", "Chaque site organise une permanence le samedi.", "", ""),
        ],
        "Les cartes papier restent valables.",
        "Les ateliers sont gratuits.",
    ),
    "en-gardens": (
        "Community garden operating rules",
        [
            ("Allocation", "Each household may apply for {} plots per season.", "two", "three"),
            ("Water", "The daily allowance is {} litres per plot.", "25", "20"),
            ("Compost", "Only untreated plant material may enter the bins.", "", ""),
        ],
        "Keys are available at reception.",
        "Seed exchanges resume in April.",
    ),
    "fr-market": (
        "Règlement du marché des Saules",
        [
            ("Horaires", "Le marché ferme ses portes à {} heures.", "treize", "quatorze"),
            ("Tarif", "Le prix du mètre linéaire est fixé à {} euros.", "3,50", "4,20"),
            ("Entretien", "Les commerçants nettoient leur emplacement après la vente.", "", ""),
        ],
        "Le stationnement demeure payant.",
        "Les emballages sont recyclables.",
    ),
}


W = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
OFFICE = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
PACKAGE = "http://schemas.openxmlformats.org/package/2006"
WHO = 'w:id="1" w:author="Reviewer" w:date="2026-01-01T00:00:00Z"'


def run(text, tag="t"):
    return f'<w:r><w:{tag} xml:space="preserve">{escape(text)}</w:{tag}></w:r>'


def para(content, properties=""):
    return f"<w:p>{properties and f'<w:pPr>{properties}</w:pPr>'}{content}</w:p>"


def deleted(text):
    return f"<w:del {WHO}>{run(text, 'delText')}</w:del>"


def inserted(text):
    return f"<w:ins {WHO}>{run(text)}</w:ins>"


def lines(case, returned):
    title, sections, removed, added = case
    yield run(title)
    for number, index in enumerate([2, 0, 1] if returned else [0, 1, 2], 1):
        heading, sentence, old, new = sections[index]
        yield run(f"Article {number} · {heading}")
        # In the French library, the author marked one change and not the other.
        if returned and new == "quinze":
            before, after = sentence.split("{}")
            yield run(before) + deleted(old) + inserted(new) + run(after)
        else:
            yield run(sentence.format(new if returned else old))
    yield run(added if returned else removed)
    yield ""


def package(body, **extras):
    """The smallest package that Writer opens. Word expects the same parts."""
    kind = "application/vnd.openxmlformats-"
    word = f"{kind}officedocument.wordprocessingml."
    kinds = {"document": "document.main", **{name: name for name in extras}}
    overrides = "".join(f'<Override PartName="/word/{name}.xml" ContentType="{word}{full}+xml"/>'
                        for name, full in kinds.items())
    links = "".join(f'<Relationship Id="{name}" Type="{OFFICE}/{name}" Target="{name}.xml"/>'
                    for name in extras)
    parts = {
        "[Content_Types].xml": (
            f'<Types xmlns="{PACKAGE}/content-types">'
            f'<Default Extension="rels" ContentType="{kind}package.relationships+xml"/>'
            f'{overrides}</Types>'),
        "_rels/.rels": (
            f'<Relationships xmlns="{PACKAGE}/relationships"><Relationship Id="main" '
            f'Type="{OFFICE}/officeDocument" Target="word/document.xml"/></Relationships>'),
        "word/document.xml": (
            f'<w:document xmlns:w="{W}"><w:body>{body}</w:body></w:document>'),
    }
    if extras:
        parts["word/_rels/document.xml.rels"] = (
            f'<Relationships xmlns="{PACKAGE}/relationships">{links}</Relationships>')
    for name, content in extras.items():
        parts[f"word/{name}.xml"] = f'<w:{name} xmlns:w="{W}">{content}</w:{name}>'
    return parts


NOTES = f'<w:footnote w:id="2">{para(run("In summer only."))}</w:footnote>'
NUMBERS = ('<w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:start w:val="1"/>'
           '<w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/></w:lvl></w:abstractNum>'
           '<w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num>')


def mixed():
    """One of each thing that is read in its own way, or that cannot be read."""
    def cell(content):
        return f"<w:tc>{para(content)}</w:tc>"

    def field(kind):
        return f'<w:r><w:fldChar w:fldCharType="{kind}"/></w:r>'

    mark = f"<w:rPr><w:{{}} {WHO}/></w:rPr>"
    return "".join([
        para(run("Ferry ") + run("schedule")),
        # A paragraph split in two by the author, then two joined.
        para(run("Boats leave at noon."), mark.format("ins")),
        para(inserted("Tickets are sold on board.")),
        para(run("Dogs travel "), mark.format("del")),
        para(run("free of charge.")),
        # A paragraph deleted whole.
        para(deleted("The bar is closed."), mark.format("del")),
        para(run("First line") + "<w:r><w:br/></w:r>" + run("second line")),
        para(run("Pier") + "<w:r><w:tab/></w:r>" + run("North")),
        '<w:tbl><w:tblPr/><w:tblGrid><w:gridCol w:w="4000"/><w:gridCol w:w="4000"/></w:tblGrid>'
        f"<w:tr>{cell(run('Adult'))}{cell(run('12'))}</w:tr>"
        f"<w:tr><w:trPr><w:ins {WHO}/></w:trPr>{cell(inserted('Child'))}{cell(inserted('6'))}</w:tr>"
        "</w:tbl>",
        para(run("See the note") + '<w:r><w:footnoteReference w:id="2"/></w:r>'),
        para(run("Numbered"), '<w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr>'),
        para('<w:r><w:rPr><w:vanish/></w:rPr><w:t>Not on the page</w:t></w:r>'),
        para(field("begin") + "<w:r><w:instrText>DATE</w:instrText></w:r>" + field("separate")
             + run("1 May") + field("end")),
        para("<w:r><w:pict/></w:r>"),
        para(""),
    ])


def documents():
    for name, case in CASES.items():
        for variant in ("original", "returned"):
            body = "".join(map(para, lines(case, variant == "returned")))
            yield f"{name}-{variant}", package(body)
    yield "en-mixed", package(mixed(), footnotes=NOTES, numbering=NUMBERS)


def read(path):
    with ZipFile(path) as archive:
        return {name: archive.read(name).decode() for name in archive.namelist()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for name, parts in documents():
        path = ROOT / f"{name}.docx"
        # Compressed bytes can differ between versions of zlib. The parts cannot.
        if path.exists() and read(path) == parts:
            continue
        if args.check:
            raise SystemExit(f"Outdated fixture: {path.name}")
        with ZipFile(path, "w", ZIP_DEFLATED) as archive:
            for part, content in parts.items():
                archive.writestr(ZipInfo(part), content, ZIP_DEFLATED)


if __name__ == "__main__":
    main()
