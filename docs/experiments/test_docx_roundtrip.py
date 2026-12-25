"""Regression cases for the synthetic DOCX experiment, without an office install."""
import tempfile
import unittest
from pathlib import Path

from docx_cases import R, W, cases, write
from docx_roundtrip import MAIN, check, edit, generate, read_parts, snapshot


def fixture(name):
    for case, clause, parts in cases():
        if case == name:
            return clause, {key: value.encode() for key, value in parts.items()}
    raise ValueError(name)


class RoundTripTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)

    def test_complete_corpus_and_missing_output(self):
        inputs = self.root / "inputs"
        expected = generate(inputs)
        self.assertEqual(len(expected), 25)
        check(inputs, expected)
        with self.assertRaisesRegex(SystemExit, "en-table.docx: missing"):
            check(self.root, {"en-table.docx": expected["en-table.docx"]})

    def test_headers_follow_enabled_sections(self):
        _, parts = fixture("en-runs")
        expected = snapshot(parts)
        self.assertEqual(expected["headers"], {"default": ("River agreement",)})
        # Writer emits extra first/even parts with inactive references.
        rels = "word/_rels/document.xml.rels"
        parts[rels] = parts[rels].replace(
            b'</Relationships>',
            (f'<Relationship Id="extra" Type="{R}/header" Target="header2.xml"/>'
             '</Relationships>').encode())
        parts["word/header2.xml"] = parts["word/header.xml"].replace(b"River", b"Winter")
        parts[MAIN] = parts[MAIN].replace(
            b"<w:sectPr>", b'<w:sectPr><w:headerReference w:type="even" r:id="extra"/>')
        self.assertEqual(snapshot(parts), expected)
        parts["word/settings.xml"] = (
            f'<w:settings xmlns:w="{W}"><w:evenAndOddHeaders/></w:settings>').encode()
        self.assertEqual(snapshot(parts)["headers"]["even"], ("Winter agreement",))
        parts["word/header.xml"] = parts["word/header.xml"].replace(b"River", b"Lost")
        self.assertEqual(snapshot(parts)["headers"]["default"], ("Lost agreement",))

    def test_insertions_and_deletions_are_not_flattened(self):
        _, parts = fixture("fr-revisions")
        views = snapshot(parts)
        self.assertEqual(views["accepted"][1], "Assemblée — 2025")
        self.assertEqual(views["rejected"][1], "Conseil — 2025")

    def test_structured_text(self):
        def read(name):
            return snapshot(fixture(name)[1])

        self.assertEqual(read("fr-notes")["notes"], (("Jours ouvrés.",),))
        self.assertEqual(read("en-breaks")["accepted"][1], "Council\tAssembly\nRiver agreement")
        self.assertEqual(read("fr-table")["table"][1], (("Conseil",), ("Assemblée",)))
        self.assertEqual(read("en-duplicates")["accepted"][1:], ("Council", "", "Council"))

    def test_single_edit_preserves_other_parts_and_detects_text_loss(self):
        clause, parts = fixture("en-notes")
        source, target = self.root / "original.docx", self.root / "edited.docx"
        write(source, parts)
        edit(source, target, clause)
        self.assertEqual(read_parts(source), parts)
        parts[MAIN] = parts[MAIN].replace(b"30 days", b"45 days")
        self.assertEqual(read_parts(target), parts)
        with self.assertRaisesRegex(SystemExit, "changed accepted"):
            check(self.root, {target.name: snapshot(read_parts(source))})
        with self.assertRaises(FileExistsError):
            edit(source, target, clause)

    def test_reject_ambiguous_edits_and_xml_declarations(self):
        clause, parts = fixture("en-runs")
        source, target = self.root / "original.docx", self.root / "edited.docx"
        parts[MAIN] = parts[MAIN].replace(b"Council", clause.encode())
        write(source, parts)
        with self.assertRaisesRegex(ValueError, "exact match"):
            edit(source, target, clause)
        self.assertFalse(target.exists())
        parts[MAIN] = b"<!DOCTYPE doc>" + parts[MAIN]
        with self.assertRaisesRegex(ValueError, "XML declarations"):
            snapshot(parts)


if __name__ == "__main__":
    unittest.main()
