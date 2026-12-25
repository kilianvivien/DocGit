"""Small synthetic OOXML packages for Phase 00. No templates or user files."""
from xml.sax.saxutils import escape
from zipfile import ZIP_DEFLATED, ZipFile

W = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
R = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
REL = "http://schemas.openxmlformats.org/package/2006/relationships"
TYPE = "application/vnd.openxmlformats-officedocument.wordprocessingml."
EDIT_CASES = {"en-table", "fr-table", "en-notes", "fr-revisions", "en-list"}


def run(text, style=""):
    props = f"<w:rPr><w:{style}/></w:rPr>" if style else ""
    return f'<w:r>{props}<w:t xml:space="preserve">{escape(text)}</w:t></w:r>'


def para(content):
    return f"<w:p>{content}</w:p>"


def table(title, a, b):
    def cell(text, span):
        return (f'<w:tc><w:tcPr><w:gridSpan w:val="{span}"/></w:tcPr>'
                + para(run(text)) + "</w:tc>")

    return ('<w:tbl><w:tblPr/><w:tblGrid><w:gridCol w:w="4000"/>'
            '<w:gridCol w:w="4000"/></w:tblGrid>'
            f'<w:tr>{cell(title, 2)}</w:tr>'
            f'<w:tr>{cell(a, 1)}{cell(b, 1)}</w:tr></w:tbl>')


def cases():
    for lang in ("en", "fr"):
        french = lang == "fr"
        a = "Conseil" if french else "Council"
        b = "Assemblée" if french else "Assembly"
        title = "Accord sur la rivière" if french else "River agreement"
        clause = "Le délai est de 30 jours." if french else "Payment is due in 30 days."
        note = "Jours ouvrés." if french else "Working days."
        revision = 'w:author="DocGit" w:date="2025-01-01T00:00:00Z"'
        blocks = {
            "runs": para(run(a, "b") + run(" & ") + run(b, "i")),
            "spaces": para(run("  1 145 000,50 €  <  2 000 000 €  ")),
            "breaks": para(run(a) + "<w:r><w:tab/></w:r>" + run(b)
                           + "<w:r><w:br/></w:r>" + run(title)),
            "duplicates": para(run(a)) + para("") + para(run(a)),
            "table": table(title, a, b) + para(run(note)),
            "list": "".join(para(f'<w:pPr><w:numPr><w:ilvl w:val="{level}"/>'
                                 '<w:numId w:val="1"/></w:numPr></w:pPr>' + run(text))
                            for level, text in [(0, a), (1, note), (0, b)]),
            "notes": para(run(title) + '<w:r><w:footnoteReference w:id="1"/></w:r>'),
            "revisions": para(f'<w:del w:id="1" {revision}><w:r><w:delText>{a}</w:delText>'
                              f'</w:r></w:del><w:ins w:id="2" {revision}>{run(b)}</w:ins>'
                              + run(" — 2025")),
            "bookmark": para('<w:bookmarkStart w:id="0" w:name="Terms"/>' + run(title)
                             + '<w:bookmarkEnd w:id="0"/>')
                        + para('<w:hyperlink w:anchor="Terms">' + run(note) + '</w:hyperlink>'),
            "unicode": para(run("Café · Cafe\u0301 · 東京 · −45 % · Échéance № 3")),
        }
        for kind, body in blocks.items():
            name = f"{lang}-{kind}"
            yield name, clause, package(clause, body, title, note, kind)


def package(clause, body, title, note, kind):
    extras = {"header": f'<w:hdr xmlns:w="{W}">{para(run(title))}</w:hdr>'}
    if kind == "notes":
        extras["footnotes"] = (
            f'<w:footnotes xmlns:w="{W}"><w:footnote w:id="1">'
            '<w:p><w:r><w:footnoteRef/></w:r>' + run(note) +
            '</w:p></w:footnote></w:footnotes>')
    if kind == "list":
        levels = "".join(
            f'<w:lvl w:ilvl="{i}"><w:start w:val="1"/><w:numFmt w:val="decimal"/>'
            f'<w:lvlText w:val="%{i+1}."/></w:lvl>' for i in range(2))
        extras["numbering"] = (
            f'<w:numbering xmlns:w="{W}"><w:abstractNum w:abstractNumId="0">'
            f'{levels}</w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/>'
            '</w:num></w:numbering>')
    document = (f'<w:document xmlns:w="{W}" xmlns:r="{R}"><w:body>'
                + para(run(clause)) + body +
                '<w:sectPr><w:headerReference w:type="default" r:id="header"/>'
                '</w:sectPr></w:body></w:document>')
    overrides = "".join(f'<Override PartName="/word/{key}.xml" ContentType="{TYPE}{key}+xml"/>'
                        for key in extras)
    links = "".join(f'<Relationship Id="{key}" Type="{R}/{key}" Target="{key}.xml"/>'
                    for key in extras)
    return {
        "[Content_Types].xml": (
            '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
            '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
            '<Default Extension="xml" ContentType="application/xml"/>'
            f'<Override PartName="/word/document.xml" ContentType="{TYPE}document.main+xml"/>'
            f'{overrides}</Types>'),
        "_rels/.rels": (f'<Relationships xmlns="{REL}"><Relationship Id="main" '
                        f'Type="{R}/officeDocument" Target="word/document.xml"/></Relationships>'),
        "word/_rels/document.xml.rels": f'<Relationships xmlns="{REL}">{links}</Relationships>',
        "word/document.xml": document,
        **{f"word/{key}.xml": value for key, value in extras.items()},
    }


def write(path, parts):
    with ZipFile(path, "x", ZIP_DEFLATED) as archive:
        for name, value in parts.items():
            archive.writestr(name, value)
