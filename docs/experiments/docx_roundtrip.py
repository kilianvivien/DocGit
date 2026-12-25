"""Phase 00 probe for generated DOCX files only. See docs/DEVELOPMENT.md."""
import argparse
import os
import posixpath
import shutil
import subprocess
import tempfile
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from docx_cases import EDIT_CASES, R, W, cases, write

MAIN = "word/document.xml"
NS = "{" + W + "}"


def read_parts(path):
    with ZipFile(path) as archive:
        entries = archive.infolist()
        if len(entries) > 128 or sum(e.file_size for e in entries) > 8 * 1024**2:
            raise ValueError("fixture exceeds size limit")
        if len(set(archive.namelist())) != len(entries):
            raise ValueError("duplicate package part")
        return {entry.filename: archive.read(entry) for entry in entries}


def paragraphs(root, accept):
    """Compare visible paragraph text across run splits, including both revision views."""
    def visible(node):
        if node.tag in (NS + "del", NS + "ins"):
            if (node.tag == NS + "ins") != accept:
                return ""
        if node.tag in (NS + "t", NS + "delText"):
            return node.text or ""
        if node.tag == NS + "tab":
            return "\t"
        if node.tag in (NS + "br", NS + "cr"):
            return "\n"
        if node.tag == NS + "footnoteReference":
            return "\ufffc"
        if node.tag in (NS + "pPr", NS + "rPr"):
            return ""
        return "".join(visible(child) for child in node)

    return tuple(visible(p) for p in root.iter(NS + "p"))


def parse(data):
    # The synthetic subset is UTF-8 only. Never resolve external references.
    if b"\0" in data or b"<!DOCTYPE" in data or b"<!ENTITY" in data:
        raise ValueError("unexpected XML declarations")
    return ET.fromstring(data)


def headers(parts, document):
    # Writer can emit dormant first/even header parts. Resolve effective headers
    # by relationship and section flags instead of counting files in the ZIP.
    def enabled(root, key):
        node = root.find(NS + key)
        return node is not None and node.get(NS + "val") not in ("0", "false", "off")

    sections = document.findall(".//" + NS + "sectPr")
    if len(sections) != 1:
        raise ValueError("expected a single section")
    settings = parse(parts.get("word/settings.xml", b"<settings/>"))
    kinds = ["default"]
    if enabled(settings, "evenAndOddHeaders"):
        kinds.append("even")
    if enabled(sections[0], "titlePg"):
        kinds.append("first")
    links = parse(parts["word/_rels/document.xml.rels"])
    targets = {link.get("Id"): link.attrib["Target"] for link in links
               if link.get("Type") == R + "/header" and link.get("TargetMode") != "External"}
    result = {}
    for ref in sections[0].findall(NS + "headerReference"):
        kind = ref.get(NS + "type")
        if kind in kinds:
            target = targets[ref.attrib["{" + R + "}id"]]
            path = posixpath.normpath(posixpath.join("word", target)).lstrip("/")
            result[kind] = paragraphs(parse(parts[path]), True)
    return {kind: result.get(kind, ()) for kind in kinds}


def snapshot(parts):
    """Ignore generated relationship IDs, header filenames and note separators."""
    views = {}
    for name, data in parts.items():
        if not name.startswith("word/") or not name.endswith(".xml"):
            continue
        root = parse(data)
        if name == MAIN:
            if root.tag != NS + "document" or root.find(NS + "body") is None:
                raise ValueError("missing document body")
            views["headers"] = headers(parts, root)
            views["accepted"] = paragraphs(root, True)
            views["rejected"] = paragraphs(root, False)
            views["table"] = tuple(tuple(paragraphs(cell, True)
                                         for cell in row.findall(NS + "tc"))
                                   for row in root.iter(NS + "tr"))
        elif root.tag == NS + "footnotes":
            views["notes"] = tuple(paragraphs(n, True) for n in root.findall(NS + "footnote")
                                   if n.get(NS + "type", "normal") == "normal")
    if not views.get("accepted"):
        raise ValueError("no main text")
    return views


def edit(source, destination, clause):
    """One exact text node in our synthetic packages. Preserve all other bytes."""
    parts = read_parts(source)
    original = parts[MAIN]
    target = f'<w:t xml:space="preserve">{clause}</w:t>'.encode()
    if original.count(target) != 1:
        raise ValueError("edit needs one exact match")
    parts[MAIN] = original.replace(target, target.replace(b"30", b"45"))
    write(destination, parts)
    if read_parts(destination) != parts:
        raise ValueError("export changed an unrelated part")


def generate(folder):
    folder.mkdir()
    expected = {}
    for name, clause, parts in cases():
        path = folder / f"{name}.docx"
        write(path, parts)
        views = snapshot(read_parts(path))
        if views["accepted"][0] != clause or not views["headers"]["default"]:
            raise ValueError(f"{name}: missing clause or header")
        if name.endswith("revisions") and views["accepted"] == views["rejected"]:
            raise ValueError(f"{name}: missing tracked change")
        expected[path.name] = views
        if name in EDIT_CASES:
            changed = folder / f"{name}-edited.docx"
            edit(path, changed, clause)
            intended = dict(views)
            for view in ("accepted", "rejected"):
                intended[view] = (clause.replace("30", "45"), *views[view][1:])
            if snapshot(read_parts(changed)) != intended or snapshot(read_parts(path)) != views:
                raise ValueError(f"{name}: incorrect edit or original changed")
            expected[changed.name] = intended
    if len(expected) != 25 or sum(n.endswith("-edited.docx") for n in expected) != 5:
        raise ValueError("incomplete corpus")
    return expected


def check(folder, expected):
    failures = []
    for name, baseline in expected.items():
        path = folder / name
        if not path.is_file():
            failures.append(f"{name}: missing")
            continue
        result = snapshot(read_parts(path))
        for key in sorted(baseline.keys() | result.keys()):
            if result.get(key) != baseline.get(key):
                failures.append(f"{name}: changed {key}")
    if failures:
        raise SystemExit("\n".join(failures))
    print("Verified 20 unchanged documents and 5 single-sentence edits.")


def writer(root, inputs):
    executable = shutil.which("soffice") or shutil.which("libreoffice")
    if not executable:
        raise SystemExit("Install LibreOffice Writer to run --writer.")
    output = root / "writer"
    output.mkdir()
    subprocess.run([executable, "--version"], check=True)
    subprocess.run([executable, "-env:UserInstallation=" + (root / "profile").as_uri(),
                    "--headless", "--convert-to", "docx:Office Open XML Text",
                    "--outdir", str(output), *sorted(inputs.glob("*.docx"))],
                   env={**os.environ, "XDG_CACHE_HOME": str(root)}, check=True,
                   timeout=120, stdout=subprocess.DEVNULL)
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--writer", action="store_true", help="resave all cases in Writer")
    modes.add_argument("--generate", type=Path, help="create a new folder for Word testing")
    modes.add_argument("--check", type=Path, help="check the 25 resaved fixtures")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        inputs = args.generate or root / "inputs"
        expected = generate(inputs)
        if args.writer:
            check(writer(root, inputs), expected)
        else:
            check(args.check or inputs, expected)


if __name__ == "__main__":
    main()
