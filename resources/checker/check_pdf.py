#!/usr/bin/env python3
"""Check a PrincipallyPaper PDF on your own computer.

Each PDF it makes carries the agreement's exact text as an attached file, and
writes that text's SHA-256 into the PDF (as a "sha256:..." keyword). This script
takes the attachment out, hashes it, and says whether the two agree. It also
prints the verify link, where you can see which published version that
fingerprint is and whether it was signed.

    python3 check_pdf.py agreement.pdf            # check
    python3 check_pdf.py agreement.pdf --save     # also save the attached text

Standard library only (Python 3.8+). It reads the PDF; it sends nothing anywhere.
Open source: MIT licence. Read it before you run it; it's short.
"""

import hashlib
import re
import sys
import zlib

OBJECT = re.compile(rb"(\d+)\s+(\d+)\s+obj\b(.*?)\bendobj", re.S)
STREAM = re.compile(rb"^(.*?)\bstream\r?\n", re.S)
FINGERPRINT = re.compile(rb"sha256:([0-9a-fA-F]{64})")
VERIFY = re.compile(rb"verify:(https?://[^\s)<>\\]+)")


def objects(pdf):
    """Every top-level object, as {number: body bytes}."""
    return {int(m.group(1)): m.group(3) for m in OBJECT.finditer(pdf)}


def stream_of(body, every):
    """A stream object's dictionary and its (decoded) data, or None."""
    m = STREAM.match(body)
    if not m:
        return None
    dictionary = m.group(1)
    start = m.end()
    length = re.search(rb"/Length\s+(\d+)(\s+\d+\s+R)?", dictionary)
    if length and not length.group(2):
        data = body[start : start + int(length.group(1))]
    elif length and length.group(2):
        referenced = every.get(int(length.group(1)), b"").strip()
        data = body[start : start + int(referenced)] if referenced.isdigit() else body[start:]
    else:
        data = body[start:]
        data = data[: data.rfind(b"endstream")].rstrip(b"\r\n")
    if b"/FlateDecode" in dictionary:
        try:
            data = zlib.decompress(data)
        except zlib.error:
            return dictionary, None
    return dictionary, data


def pdf_string(raw):
    """A PDF string token, literal (...) or hex <...>, as text."""
    raw = raw.strip()
    if raw.startswith(b"<"):
        data = bytes.fromhex(raw[1:-1].decode("ascii"))
    else:
        inner = raw[1:-1]
        data = re.sub(rb"\\([\\()])", rb"\1", inner)
    if data.startswith(b"\xfe\xff"):
        return data[2:].decode("utf-16-be")
    return data.decode("latin-1")


def attachments(every):
    """(file name, bytes) for each attached file."""
    names = {}
    for number, body in every.items():
        if b"/EF" in body and b"/Filespec" in body:
            name = re.search(rb"/UF\s*(\((?:\\.|[^\\)])*\)|<[0-9A-Fa-f]*>)", body) or re.search(
                rb"/F\s*(\((?:\\.|[^\\)])*\)|<[0-9A-Fa-f]*>)", body
            )
            target = re.search(rb"/EF\s*<<\s*/F\s+(\d+)\s+\d+\s+R", body)
            if target:
                names[int(target.group(1))] = pdf_string(name.group(1)) if name else "attachment"
    found = []
    for number, body in every.items():
        if b"/EmbeddedFile" in body.split(b"stream", 1)[0]:
            stream = stream_of(body, every)
            if stream and stream[1] is not None:
                found.append((names.get(number, "attachment-%d" % number), stream[1]))
    return found


def written_in(pdf, every):
    """The fingerprints and verify links the PDF states about itself (in its info and XMP metadata)."""
    haystacks = [pdf]
    for body in every.values():
        stream = stream_of(body, every)
        if stream and stream[1]:
            haystacks.append(stream[1])
    hashes, links = set(), set()
    for hay in haystacks:
        hashes.update(m.group(1).decode().lower() for m in FINGERPRINT.finditer(hay))
        links.update(m.group(1).decode() for m in VERIFY.finditer(hay))
    return hashes, links


def main(argv):
    if len(argv) < 2 or argv[1] in ("-h", "--help"):
        print(__doc__.strip())
        return 2
    path = argv[1]
    with open(path, "rb") as handle:
        pdf = handle.read()
    every = objects(pdf)
    files = attachments(every)
    stated, links = written_in(pdf, every)
    if not files:
        print("No attached text in %s, so it can't be checked this way." % path)
        return 1

    ok = True
    for name, data in files:
        digest = hashlib.sha256(data).hexdigest()
        print("Attached file: %s (%d bytes)" % (name, len(data)))
        print("Its SHA-256:   %s" % digest)
        if digest in stated:
            print("Matches the fingerprint written into this PDF.")
        elif stated:
            ok = False
            print("DOES NOT MATCH the fingerprint written into this PDF: %s" % ", ".join(sorted(stated)))
        else:
            ok = False
            print("This PDF doesn't state a fingerprint; compare the hash above with the one printed on its pages.")
        if "--save" in argv:
            safe = re.sub(r"[/\\\x00]", "-", name)
            with open(safe, "wb") as out:
                out.write(data)
            print("Saved to %s" % safe)
    for link in sorted(links):
        print("See what it is, and whether it was signed: %s" % link)
    print("Also compare the hash with the one printed at the foot of every page.")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
