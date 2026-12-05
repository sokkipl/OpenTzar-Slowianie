"""Synthetic toolbar resource fixture; never contains or executes original Tzar code."""
from pathlib import Path
import struct
import sys

out = Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
w, h = 32, 16
pixels = (bytes((0, 0, 255))*16 + bytes((0, 255, 0))*16)*h
header = struct.pack("<IiiHHIIiiII", 40, w, h, 1, 24, 0, len(pixels), 0, 0, 0, 0)
(out / "toolbar.bmp").write_bytes(struct.pack("<2sIHHI", b"BM", 54+len(pixels), 0, 0, 54)+header+pixels)
(out / "fixture.rc").write_text("""
128 BITMAP "toolbar.bmp"
128 TOOLBAR 16, 16
BEGIN
    BUTTON 33001
    SEPARATOR
    BUTTON 33002
END
128 MENU
BEGIN
    POPUP "&File"
    BEGIN
        MENUITEM "&New...", 33001
        MENUITEM "&Open...", 33002
    END
END
""", encoding="ascii")
(out / "fixture.cs").write_text(
    'class Fixture { static void Main() { throw new System.Exception("Resource fixture must never run"); } }\n',
    encoding="ascii")
