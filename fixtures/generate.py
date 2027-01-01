"""Rebuild the fictional Word documents, or verify them with --check."""
import argparse
from pathlib import Path
from xml.sax.saxutils import escape
from zipfile import ZIP_DEFLATED, ZIP_STORED, ZipFile, ZipInfo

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


def look(text, properties):
    return f"<w:r><w:rPr>{properties}</w:rPr>" + run(text)[len("<w:r>"):]


def style(kind, name, properties="", base="", identifier=""):
    base = base and f'<w:basedOn w:val="{base}"/>'
    default = ' w:default="1"' if name == "Normal" else ""
    return (f'<w:style w:type="{kind}"{default} w:styleId="{identifier or name}">'
            f'<w:name w:val="{name}"/>{base}{properties}</w:style>')


def level(number, form, words):
    return (f'<w:lvl w:ilvl="{number}"><w:start w:val="1"/><w:numFmt w:val="{form}"/>'
            f'<w:lvlText w:val="{words}"/></w:lvl>')


def in_list(number, depth=0):
    return f'<w:numPr><w:ilvl w:val="{depth}"/><w:numId w:val="{number}"/></w:numPr>'


# French Word: the styles have French identifiers and English names.
STYLES = "".join([
    style("paragraph", "Normal"),
    style("paragraph", "Title", "<w:rPr><w:b/></w:rPr>", "Normal", "Titre"),
    style("paragraph", "heading 1", '<w:pPr><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:b/></w:rPr>',
          "Normal", "Titre1"),
    style("paragraph", "heading 2",
          f'<w:pPr>{in_list(1)}<w:outlineLvl w:val="1"/></w:pPr>', "Titre1", "Titre2"),
    style("paragraph", "Clause", "", "Titre2"),
    style("paragraph", "Quote", "<w:rPr><w:i/></w:rPr>", "Normal", "Citation"),
    style("character", "Strong", "<w:rPr><w:b/></w:rPr>", "", "lev"),
    style("character", "Hyperlink", '<w:rPr><w:u w:val="single"/></w:rPr>', "", "Lien"),
])
LISTS = "".join([
    f'<w:abstractNum w:abstractNumId="0">{level(0, "decimal", "Article %1")}</w:abstractNum>',
    f'<w:abstractNum w:abstractNumId="1">{level(0, "bullet", "•")}{level(1, "bullet", "–")}</w:abstractNum>',
    f'<w:abstractNum w:abstractNumId="2">{level(0, "lowerLetter", "%1)")}</w:abstractNum>',
    *(f'<w:num w:numId="{n + 1}"><w:abstractNumId w:val="{n}"/></w:num>' for n in range(3)),
])


def styled():
    """A document with the structure that DocGit keeps."""
    def named(identifier, more=""):
        return f'<w:pStyle w:val="{identifier}"/>{more}'

    def cell(content, properties=""):
        return f"<w:tc><w:tcPr>{properties}</w:tcPr>{content}</w:tc>"

    note = '<w:r><w:footnoteReference w:id="{}"/></w:r>'
    return "".join([
        para(run("Convention des îles"), named("Titre")),
        para(run("Dispositions"), named("Titre1")),
        para(run("Horaires"), named("Titre2")),
        para(run("Le premier bateau part à ") + look("7 heures", '<w:rStyle w:val="lev"/>')
             + run(" ") + look("précises", "<w:i/>") + note.format(2) + run(".")),
        para(run("Tarifs"), named("Clause")),
        para(run("Voir ") + f'<w:hyperlink r:id="site" xmlns:r="{OFFICE}">'
             + look("le site", '<w:rStyle w:val="Lien"/>') + "</w:hyperlink>"
             + run(" ou ") + f'<w:hyperlink r:id="local" xmlns:r="{OFFICE}">'
             + run("le fichier") + "</w:hyperlink>" + run(".")),
        para(run("Vélos"), in_list(2)),
        para(run("pliants"), in_list(2, 1)),
        para(run("Chiens"), in_list(3)),
        para(run("La mer est à tous."), named("Citation")),
        para(run("Droit") + look(" et souligné", '<w:u w:val="single"/>'), named("Citation")),
        '<w:tbl><w:tblPr/><w:tblGrid><w:gridCol w:w="3000"/><w:gridCol w:w="3000"/></w:tblGrid>'
        f"<w:tr><w:trPr><w:tblHeader/></w:trPr>{cell(para(run('Passager')))}{cell(para(run('Prix')))}</w:tr>"
        f"<w:tr>{cell(para(run('Adulte')) + para(run('plein tarif')))}{cell(para(look('12', '<w:b/>')))}</w:tr>"
        f"<w:tr>{cell(para(run('Gratuit le dimanche')), '<w:gridSpan w:val=' + chr(34) + '2' + chr(34) + '/>')}</w:tr>"
        "</w:tbl>",
        para(""),
    ])


def pictures():
    ns = "http://schemas.openxmlformats.org/drawingml/2006"

    def picture(number, floating=False):
        frame = "anchor" if floating else "inline"
        position = (
            ' simplePos="0" relativeHeight="12" behindDoc="0" locked="0" layoutInCell="1" allowOverlap="1">'
            '<wp:simplePos x="0" y="0"/><wp:positionH relativeFrom="column"><wp:posOffset>-1270</wp:posOffset>'
            '</wp:positionH><wp:positionV relativeFrom="paragraph"><wp:align>top</wp:align></wp:positionV>'
        ) if floating else ">"
        wrap = '<wp:wrapSquare wrapText="bothSides"/>' if floating else ""
        return (
            f'<w:r><w:drawing xmlns:r="{OFFICE}" xmlns:wp="{ns}/wordprocessingDrawing" '
            f'xmlns:a="{ns}/main" xmlns:pic="{ns}/picture"><wp:{frame}{position}'
            f'<wp:extent cx="635000" cy="317500"/>{wrap}'
            f'<wp:docPr id="{number}" name="SECRET" descr="Red boat"/><a:graphic>'
            f'<a:graphicData uri="{ns}/picture"><pic:pic><pic:nvPicPr>'
            f'<pic:cNvPr id="{number}" name="SECRET"/><pic:cNvPicPr/></pic:nvPicPr>'
            '<pic:blipFill><a:blip r:embed="SECRETimage"><a:extLst><a:ext uri="SECRET"/></a:extLst>'
            '</a:blip><a:srcRect l="1234"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>'
            '<pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="635000" cy="317500"/></a:xfrm>'
            '<a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic>'
            f'</a:graphicData></a:graphic></wp:{frame}></w:drawing></w:r>'
        )

    parts = package(para(picture(78) + run("East") + picture(79) + run("bound"))
                    + para(picture(80, True)) + para(run("The ferry sails daily.")))
    parts["[Content_Types].xml"] = parts["[Content_Types].xml"].replace(
        "<Override", '<Default Extension="png" ContentType="image/png"/><Override')
    parts["word/media/SECRET.png"] = (ROOT.parent / "pictures/logo.png").read_bytes()
    parts["word/_rels/document.xml.rels"] = (
        f'<Relationships xmlns="{PACKAGE}/relationships"><Relationship Id="SECRETimage" '
        f'Type="{OFFICE}/image" Target="media/SECRET.png"/></Relationships>')
    return parts


def objects():
    math = "http://schemas.openxmlformats.org/officeDocument/2006/math"
    def term(value):
        return f'<m:r><m:t>{value}</m:t></m:r>'
    equation = (f'<m:oMath xmlns:m="{math}" w:author="SECRET"><m:f>'
                f'<m:num>{term("12")}</m:num><m:den>{term("5")}</m:den></m:f></m:oMath>')
    hidden = '<w:r><w:rPr><w:vanish/></w:rPr><w:t>SECRET</w:t></w:r>'
    box = ('<w:r><w:pict><v:shape xmlns:v="urn:schemas-microsoft-com:vml">'
           '<v:textbox><w:txbxContent>' + para(run("Cabin fare") + hidden)
           + '</w:txbxContent></v:textbox></v:shape></w:pict></w:r>')
    drawing = '<w:r><w:pict><v:rect xmlns:v="urn:schemas-microsoft-com:vml" id="SECRET"/></w:pict></w:r>'
    embedded = '<w:r><w:object><o:OLEObject xmlns:o="urn:schemas-microsoft-com:office:office" ProgID="SECRET"/></w:object></w:r>'
    return package(para(run("Ferry")) + para(run("Price ") + equation + run(" euros"))
                   + para(box) + para(drawing) + para(embedded) + para(run("End")))


def documents():
    yield "en-objects", objects()
    yield "en-pictures", pictures()
    for name, case in CASES.items():
        for variant in ("original", "returned"):
            body = "".join(map(para, lines(case, variant == "returned")))
            yield f"{name}-{variant}", package(body)
    yield "en-mixed", package(mixed(), footnotes=NOTES, numbering=NUMBERS)
    notes = f'<w:footnote w:id="2">{para(run(" Sauf en ") + look("hiver", "<w:i/>") + run("."))}</w:footnote>'
    links = "".join(f'<Relationship Id="{name}" Type="{OFFICE}/hyperlink" Target="{to}" TargetMode="External"/>'
                    for name, to in (("site", "https://example.org/iles"), ("local", "file:///C:/secret")))
    parts = package(styled(), footnotes=notes, numbering=LISTS, styles=STYLES)
    relations = "word/_rels/document.xml.rels"
    parts[relations] = parts[relations].replace("</Relationships>", f"{links}</Relationships>")
    yield "fr-styled", parts
    body = parts["word/document.xml"]
    for old, new in (("7 heures", "8 heures"), (">12<", ">14<"),
                     ("</w:tbl>", "</w:tbl>" + para(run("Horaires d’hiver"), '<w:pStyle w:val="Titre1"/>'))):
        body = body.replace(old, new)
    yield "fr-styled-returned", {**parts, "word/document.xml": body}


def read(path):
    with ZipFile(path) as archive:
        return {name: archive.read(name) if name.endswith(".png") else archive.read(name).decode() for name in archive.namelist()}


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
                archive.writestr(ZipInfo(part), content, ZIP_STORED if name == "en-pictures" else ZIP_DEFLATED)


if __name__ == "__main__":
    main()
