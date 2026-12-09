#!/usr/bin/env python3
"""Check a PrincipallyPaper PDF on your own computer.

Each PDF it makes carries the agreement's exact text as an attached file, and
writes that text's SHA-256 into the PDF (a "sha256:..." keyword: the text
fingerprint). A signed copy also carries the signature record, the file saying
who signed that text and when, with its SHA-256 as "record-sha256:..." (the
record fingerprint). This script takes the attachments out, hashes them, and
says whether they agree. It also prints the verify link, where you can see
which published version the text is and which signings are recorded for it.

    python3 check_pdf.py agreement.pdf            # check
    python3 check_pdf.py agreement.pdf --save     # also save the attached text

Standard library only (Python 3.8+). It reads the PDF; it sends nothing anywhere.
Open source: MIT licence. Read it before you run it; it's short. Source:
https://github.com/jjrohrer/PrimarilyPaper/blob/main/resources/checker/check_pdf.py
"""

import hashlib
import re
import sys
import zlib

OBJECT = re.compile(rb"(\d+)\s+(\d+)\s+obj\b(.*?)\bendobj", re.S)
STREAM = re.compile(rb"^(.*?)\bstream\r?\n", re.S)
FINGERPRINT = re.compile(rb"(?<![\w-])sha256:([0-9a-fA-F]{64})")
RECORD = re.compile(rb"record-sha256:([0-9a-fA-F]{64})")
SIGNED = re.compile(rb"signed-sha256:([0-9a-fA-F]{64})")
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
    hashes, records, signed, links = set(), set(), set(), set()
    for hay in haystacks:
        hashes.update(m.group(1).decode().lower() for m in FINGERPRINT.finditer(hay))
        records.update(m.group(1).decode().lower() for m in RECORD.finditer(hay))
        signed.update(m.group(1).decode().lower() for m in SIGNED.finditer(hay))
        links.update(m.group(1).decode() for m in VERIFY.finditer(hay))
    return hashes, records, signed, links


def seal_chain(text_fingerprint, record):
    """The seals for the signers a signature record lists: each signer key is sha256(email); each seal is
    sha256(previous + "\\n" + key + "\\n" + time + "\\n"), starting from the text fingerprint, in the order they signed."""
    signers = []
    for block in re.split(r"\n(?=\d+\. )", record):
        at = re.search(r"Signed at:\s+(\d{4}-\d{2}-\d{2}) (\d{2}:\d{2}:\d{2}) UTC", block)
        email = re.search(r"Email:\s+(\S+)", block)
        if at and email:
            signers.append(("%sT%sZ" % (at.group(1), at.group(2)), email.group(1).lower()))
    previous = text_fingerprint
    seals = []
    for at, email in sorted(signers, key=lambda signer: signer[0]):
        key = hashlib.sha256(email.encode()).hexdigest()
        previous = hashlib.sha256(("%s\n%s\n%s\n" % (previous, key, at)).encode()).hexdigest()
        seals.append((email, at, key, previous))
    return seals


# The words a reader sees. Our PDFs draw text as 2-byte glyph codes ("Identity-H") whose meaning is in each font's
# ToUnicode map; each draw is one word (or part of one). Footers sit in the bottom band of the page; the agreement
# ends where the "Signatures" or "About this copy" page begins (their 16-point headings).
FOOTER_BAND = 740.0
CHANGES_INTRO = "Changes. Where they conflict, these Changes control over the Cover Page and the Standard Terms."
OLDER = []
PAGE_HEADING_SIZE = 16.0


def unicode_map(cmap):
    """A ToUnicode CMap as {glyph code: text}."""
    found = {}
    for block in re.findall(rb"beginbfchar(.*?)endbfchar", cmap, re.S):
        for code, text in re.findall(rb"<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]*)>", block):
            found[int(code, 16)] = bytes.fromhex(text.decode()).decode("utf-16-be", "replace")
    for block in re.findall(rb"beginbfrange(.*?)endbfrange", cmap, re.S):
        for start, end, text in re.findall(rb"<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>", block):
            first = int(text, 16)
            for offset, code in enumerate(range(int(start, 16), int(end, 16) + 1)):
                found[code] = chr(first + offset)
    return found


def literal(token):
    """A PDF literal string "(…)" as bytes, with its escapes undone."""
    out, at, inner = bytearray(), 0, token[1:-1]
    escapes = {ord("n"): 10, ord("r"): 13, ord("t"): 9, ord("b"): 8, ord("f"): 12}
    while at < len(inner):
        byte = inner[at]
        if byte == 0x5C and at + 1 < len(inner):
            nxt = inner[at + 1]
            if 0x30 <= nxt <= 0x37:
                digits = re.match(rb"[0-7]{1,3}", inner[at + 1 : at + 4]).group(0)
                out.append(int(digits, 8) & 0xFF)
                at += 1 + len(digits)
                continue
            out.append(escapes.get(nxt, nxt))
            at += 2
            continue
        out.append(byte)
        at += 1
    return bytes(out)


STRING = re.compile(rb"\((?:\\.|[^\\)])*\)|<[0-9A-Fa-f]*>")
BLOCK = re.compile(rb"BT(.*?)ET", re.S)


def page_words(pdf, every):
    """The words drawn on the agreement's pages, in order, without footers."""
    pages = []
    root = re.search(rb"/Type\s*/Pages\b.*?/Kids\s*\[([^\]]*)\]", pdf, re.S)
    order = [int(n) for n in re.findall(rb"(\d+)\s+\d+\s+R", root.group(1))] if root else []
    words = []
    for number in order:
        page = every.get(number, b"")
        resources = re.search(rb"/Resources\s+(\d+)\s+\d+\s+R", page)
        fonts_dict = every.get(int(resources.group(1)), b"") if resources else page
        fonts = {}
        for name, ref in re.findall(rb"/(\w+)\s+(\d+)\s+\d+\s+R", fonts_dict):
            font = every.get(int(ref), b"")
            to_unicode = re.search(rb"/ToUnicode\s+(\d+)\s+\d+\s+R", font)
            if to_unicode:
                stream = stream_of(every[int(to_unicode.group(1))], every)
                if stream and stream[1]:
                    fonts[name] = unicode_map(stream[1])
        contents = re.search(rb"/Contents\s+(\d+)\s+\d+\s+R", page)
        stream = stream_of(every.get(int(contents.group(1)), b""), every) if contents else None
        if not stream or not stream[1]:
            continue
        for block in BLOCK.finditer(stream[1]):
            body = block.group(1)
            font = re.search(rb"/(\w+)\s+([\d.]+)\s+Tf", body)
            place = re.search(rb"([-\d.]+)\s+([-\d.]+)\s+Tm", body)
            if not font or not place:
                continue
            size, y = float(font.group(2)), float(place.group(2))
            mapping = fonts.get(font.group(1), {})
            raw = b"".join(
                bytes.fromhex(token[1:-1].decode()) if token.startswith(b"<") else literal(token)
                for token in STRING.findall(body)
            )
            text = "".join(mapping.get(int.from_bytes(raw[i : i + 2], "big"), "") for i in range(0, len(raw) - 1, 2))
            if y >= FOOTER_BAND:
                continue
            if size == PAGE_HEADING_SIZE and text in ("Signatures", "About"):
                return words
            words.append(text)
    return words


def printed_differences(pdf, every, text):
    """Where the words printed on the pages differ from the attached text, as (attached, printed) snippets.
    Spacing and line breaks don't count; the "not filled in" placeholder and the title's "# " are layout."""
    import difflib

    printed = re.sub(r"\s+", "", "".join(page_words(pdf, every))).replace("notfilledin", "")
    signed = re.sub(r"\s+", "", re.sub(r"(?m)^# ", "", text))
    # PDFs made before 2026-12-09 didn't print the sentence that introduces the Changes; that is a known gap, not
    # tampering.
    intro = re.sub(r"\s+", "", CHANGES_INTRO)
    if intro in signed and intro not in printed:
        signed = signed.replace(intro, "", 1)
        OLDER.append(True)
    differences = []
    matcher = difflib.SequenceMatcher(None, signed, printed, autojunk=False)
    for tag, a0, a1, b0, b1 in matcher.get_opcodes():
        if tag != "equal":
            differences.append((signed[max(0, a0 - 20) : a1 + 20], printed[max(0, b0 - 20) : b1 + 20]))
    return differences


def main(argv):
    if len(argv) < 2 or argv[1] in ("-h", "--help"):
        print(__doc__.strip())
        return 2
    path = argv[1]
    with open(path, "rb") as handle:
        pdf = handle.read()
    every = objects(pdf)
    files = attachments(every)
    stated, records, signed, links = written_in(pdf, every)
    if not files:
        print("No attached text in %s, so it can't be checked this way." % path)
        return 1

    ok = True
    for name, data in files:
        digest = hashlib.sha256(data).hexdigest()
        print("Attached file: %s (%d bytes)" % (name, len(data)))
        print("Its SHA-256:   %s" % digest)
        if digest in stated:
            print("This is the agreement's text. It matches the text fingerprint written into this PDF.")
            differences = printed_differences(pdf, every, data.decode("utf-8", "replace"))
            if differences:
                ok = False
                print("BUT THE PRINTED PAGES DON'T SAY THE SAME THING. The fingerprint covers the attached text,")
                print("not the pages; trust the attached text. Where they differ (spaces removed):")
                for signed_part, printed_part in differences[:10]:
                    print("  signed:  ...%s..." % signed_part)
                    print("  printed: ...%s..." % printed_part)
            else:
                print("The printed pages say exactly the same words.")
            if OLDER:
                print("(This PDF is from before the pages showed the sentence that introduces the Changes; it is in the")
                print("attached text, which is what was signed.)")
        elif digest in records:
            print("This is the signature record. It matches the record fingerprint written into this PDF.")
            named = [text for text in stated if text.encode() in data]
            if named:
                print("It names the text fingerprint, so these signatures are on exactly that text.")
                chain = seal_chain(named[0], data.decode("utf-8", "replace"))
                for email, at, key, seal in chain:
                    print("  seal for the signer who signed at %s: %s" % (at, seal))
                if chain and chain[-1][3] in signed:
                    print("Redoing the seals from it gives the signed fingerprint written into this PDF: %s" % chain[-1][3])
                elif signed:
                    ok = False
                    print("BUT redoing the seals from it doesn't give the signed fingerprint written into this PDF.")
            else:
                ok = False
                print("BUT it doesn't name the text fingerprint of this PDF, so it isn't a record of signing this text.")
        elif stated or records:
            ok = False
            print("DOES NOT MATCH any fingerprint written into this PDF: it was changed.")
        else:
            ok = False
            print("This PDF doesn't state a fingerprint; compare the hash above with the one printed on its pages.")
        if "--save" in argv:
            safe = re.sub(r"[/\\\x00]", "-", name)
            with open(safe, "wb") as out:
                out.write(data)
            print("Saved to %s" % safe)
        print()
    for link in sorted(links):
        print("See what it is, and whether it was signed: %s" % link)
    print("Also compare the text fingerprint with the one printed at the foot of every page.")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
