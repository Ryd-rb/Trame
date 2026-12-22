"""Static cross-disassembly of a fresh producer run. Never loads the code."""
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile


def disassemble(tool, out, obj):
    code = (out / "code.bin").read_bytes()
    # Minimal AMD64 COFF, one text section at offset 60, no relocation table.
    obj.write_bytes(struct.pack("<HHIIIHH", 0x8664, 1, 0, 0, 0, 0, 0)
                    + struct.pack("<8sIIIIIIHHI", b".text", 0, 0, len(code),
                                  60, 0, 0, 0, 0, 0x60000020) + code)
    listing = subprocess.check_output(
        [tool, "-d", "--x86-asm-syntax=intel", str(obj)], text=True, timeout=30)
    # This is a projection check on canonical producer output, not a wire parser.
    rows = (out / "target.trc").read_text(encoding="utf-8")
    expected = [(int(pc), mnemonic, bytes.fromhex(h)) for pc, mnemonic, h in
                re.findall(r"\[([0-9]+) ([a-z0-9]+) '?([0-9a-f]+)'?\]", rows)]
    found = []
    aliases = {"je": "jz", "sal": "shl", "setz": "sete", "setc": "setb"}
    for line in listing.splitlines():
        m = re.match(r"\s*([0-9a-fA-F]+):\s+((?:[0-9a-fA-F]{2}\s+)+)(\S+)", line)
        if m:
            op = m[3].lower()
            found.append((int(m[1], 16), aliases.get(op, op), bytes.fromhex(m[2])))
    if found != expected or b"".join(x[2] for x in found) != code:
        raise ValueError((expected, found, listing))
    print(len(found), "rows,", len(code), "bytes")


def main():
    producer, tool = (str(Path(p).resolve(strict=True)) for p in sys.argv[1:])
    split = (Path(__file__).resolve().parents[4] / "examples/split.trame").read_bytes()
    packed = (b"!u1\nconst 15 65535\nsubw 14 15 0\nmulw 13 14 0\nshl 2 0 15\n"
              b"shr 1 2 15\nult 3 0 15\nbr0 1 8\nret 13 14 15\nret 3 0 2\n")
    for src, words in [
        (split, "01010008 05020001 10020600 04030100 02040000 12060403 01050100 12050606"),
        (packed, "010fffff 040e0f00 0c0d0e00 0b02000f 0a01020f 0d03000f 10010800 120d0e0f 12030002"),
    ]:
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            u = root / "u"
            u.mkdir()
            (u / "source.trame").write_bytes(src)
            (u / "post.trame").write_bytes(src)
            (u / "source.um16").write_bytes(b"UM16\x01\x00" +
                struct.pack("<H", len(words.split())) + bytes.fromhex(words))
            (u / "plan.trc").write_bytes(
                b"!1 (base '0000000000010000' format rivo.m2/1 pins [] profile x86-64/1)")
            out = root / "out"
            subprocess.run([producer, "emit", str(u), str(out)], check=True, timeout=120)
            disassemble(tool, out, root / "image.obj")


if __name__ == "__main__":
    main()
