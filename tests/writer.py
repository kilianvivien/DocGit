"""Accept, then refuse, every tracked change in LibreOffice Writer, and compare the text.

The folder holds the copies and expected lines written by `cargo test --test tracked`.
"""

import json
import pathlib
import subprocess
import sys
import time

import uno
from com.sun.star.beans import PropertyValue

folder = pathlib.Path(sys.argv[1]).resolve()
address = "socket,host=127.0.0.1,port=2002;urp;"
writer = subprocess.Popen(
    [
        "soffice",
        "--headless",
        "--norestore",
        f"-env:UserInstallation={(folder / 'profile').as_uri()}",
        f"--accept={address}",
    ],
    stdout=subprocess.DEVNULL,
    stderr=subprocess.DEVNULL,
)


def connect():
    local = uno.getComponentContext().ServiceManager
    resolver = local.createInstance("com.sun.star.bridge.UnoUrlResolver")
    for _ in range(60):
        try:
            return resolver.resolve(f"uno:{address}StarOffice.ComponentContext")
        except Exception:
            time.sleep(0.5)
    raise SystemExit("Writer did not start.")


def items(source):
    found = source.createEnumeration()
    while found.hasMoreElements():
        yield found.nextElement()


def lines(document):
    out = []
    for block in items(document.Text):
        if block.supportsService("com.sun.star.text.TextTable"):
            out += [block.getCellByName(name).String for name in block.CellNames]
        else:
            # Without the numbers of the footnotes.
            runs = [run.String for run in items(block) if run.TextPortionType == "Text"]
            out.append("".join(runs))
    return [line.replace("\n", "\u2028") for line in out]


context = connect()
make = context.ServiceManager.createInstanceWithContext
desktop = make("com.sun.star.frame.Desktop", context)
dispatcher = make("com.sun.star.frame.DispatchHelper", context)
hidden = PropertyValue()
hidden.Name, hidden.Value = "Hidden", True
wrong = blank = 0
copies = sorted([*folder.glob("*.docx"), *folder.glob("*.odt")])
for copy in copies:
    expected = json.loads(copy.with_name(copy.name + ".json").read_text())
    for reading, command in ("accepted", "Accept"), ("rejected", "Reject"):
        document = desktop.loadComponentFromURL(copy.as_uri(), "_blank", 0, (hidden,))
        frame = document.CurrentController.Frame
        dispatcher.executeDispatch(frame, f".uno:{command}AllTrackedChanges", "", 0, ())
        found, wanted = lines(document), expected[reading]
        # Writer adds or drops blank lines beside tables and changes in OpenDocument files.
        if copy.suffix == ".odt" and found != wanted and list(filter(None, found)) == list(filter(None, wanted)):
            blank += 1
        elif found != wanted:
            wrong += 1
            print("Different", copy.name, reading, found, wanted)
        document.close(True)
try:
    desktop.terminate()
except Exception:
    pass
writer.wait(20)
print(len(copies), "copies,", wrong, "differences,", blank, "with other blank lines only")
sys.exit(wrong > 0 or not copies)
