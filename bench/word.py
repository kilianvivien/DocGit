"""Run on a Mac with Word. Use fictional test documents only, with Word closed."""
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile
import zipfile

SCRIPT = """
on run argv
    set sourcePath to item 1 of argv
    set pdfPath to item 2 of argv
    set decision to item 3 of argv
    tell application "Microsoft Word"
        open file name sourcePath
        set specimen to active document
        try
            if decision is "accept" then accept all revisions specimen
            if decision is "reject" then reject all revisions specimen
            save specimen
            save as specimen file name pdfPath file format format PDF
            close specimen saving no
        on error errText number errNumber
            close specimen saving no
            error errText number errNumber
        end try
    end tell
end run
"""


def check(source, output):
    # Word must never save over an input or a previous run.
    with zipfile.ZipFile(source) as package:
        if "word/document.xml" not in package.namelist():
            raise ValueError("Expected a Word document")
    for mode in ("save", "accept", "reject"):
        copy = output / f"{source.stem}-{mode}.docx"
        pdf = copy.with_suffix(".pdf")
        shutil.copyfile(source, copy)
        subprocess.run(["osascript", "-", copy, pdf, mode], input=SCRIPT,
                       text=True, check=True, timeout=180)
        with zipfile.ZipFile(copy) as package:
            if package.testzip() or not pdf.read_bytes().startswith(b"%PDF"):
                raise ValueError("Invalid Word output")
        print(source.name, mode, "saved")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    args = parser.parse_args()
    files = sorted(args.folder.resolve().glob("*.docx"))
    if not files:
        parser.error("No .docx files")
    output = Path(tempfile.mkdtemp(prefix="word-", dir=args.folder.resolve()))
    print(output)
    version = subprocess.check_output(
        ["osascript", "-e", 'tell application "Microsoft Word" to get version'],
        text=True)
    (output / "version.txt").write_text(version)
    for source in files:
        check(source, output)
