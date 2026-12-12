#!/usr/bin/env python3
"""Check a signed agreement PDF on your own computer.

Each PDF it makes carries the agreement's exact text as an attached file, and
writes that text's SHA-256 into the PDF (a "sha256:..." keyword: the text
fingerprint). A signed copy also carries the signature record, the file saying
who signed that text and when, with its SHA-256 as "record-sha256:..." (the
record fingerprint). This script takes the attachments out, hashes them, and
says whether they agree. It also prints the verify link, where you can see
which published version the text is and which signings are recorded for it.

    python3 check_pdf.py agreement.pdf            # check
    python3 check_pdf.py agreement.pdf --save     # also save the attached text
    python3 check_pdf.py agreement.pdf --upstream # also compare the Standard Terms, word for word,
                                                  # with the publisher's own file on GitHub (downloads it)
    python3 check_pdf.py agreement.pdf --issued   # also ask the app whether this exact file is one it
                                                  # issued, and which version it is (sends only hashes
                                                  # and the title)
    python3 check_pdf.py agreement.pdf --issued --signer=sam@acme.com
                                                  # also check that this person signed it

Exit status: 0 genuine; 1 a problem; 2 usage; 3 genuine, but several agreements share its title, so check
who signed it (--signer=EMAIL does).

What the checks can and can't prove: the fingerprints prove the ATTACHED text. Comparing the pages with it reads
the text the PDF encodes, not the shapes it draws (a PDF can draw an "8" for a "5"). Only --issued, which matches
the whole file byte for byte against the files the app handed out, vouches for what the pages look like.

Standard library only (Python 3.8+). It reads the PDF; it sends nothing anywhere, unless you add --upstream, which
downloads the publisher's file from GitHub, or --issued, which sends the file's SHA-256 to the app's verify page.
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


def string_at(data, at):
    """The PDF string token starting at `at` (after any spaces): a literal "(...)", whose balanced parentheses need no
    escape (so a glyph code that happens to be "(" or ")" must not end it early), or a hex "<...>". None if neither."""
    while at < len(data) and data[at : at + 1].isspace():
        at += 1
    if data[at : at + 1] == b"<" and data[at + 1 : at + 2] != b"<":
        end = data.find(b">", at)
        return data[at : end + 1] if end != -1 else None
    if data[at : at + 1] != b"(":
        return None
    depth, i = 0, at
    while i < len(data):
        c = data[i : i + 1]
        if c == b"\\":
            i += 2
            continue
        if c == b"(":
            depth += 1
        elif c == b")":
            depth -= 1
            if depth == 0:
                return data[at : i + 1]
        i += 1
    return None


def strings(data):
    """Every PDF string token in `data`, in order."""
    found, i = [], 0
    while i < len(data):
        c = data[i : i + 1]
        if c == b"(" or (c == b"<" and data[i + 1 : i + 2] != b"<"):
            token = string_at(data, i)
            if token is None:
                break
            found.append(token)
            i += len(token)
        elif c == b"<":
            i += 2
        else:
            i += 1
    return found


def named_string(body, key):
    """The string value of `/Key` in a dictionary, or None."""
    for match in re.finditer(rb"/" + key + rb"(?![\w])", body):
        token = string_at(body, match.end())
        if token is not None:
            return token
    return None


def attachments(every):
    """(file name, bytes) for each attached file."""
    names = {}
    for number, body in every.items():
        if b"/EF" in body and b"/Filespec" in body:
            name = named_string(body, b"UF") or named_string(body, b"F")
            target = re.search(rb"/EF\s*<<\s*/F\s+(\d+)\s+\d+\s+R", body)
            if target:
                names[int(target.group(1))] = pdf_string(name) if name else "attachment"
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


# Standard Terms: the published standards an agreement can be built on, by the SHA-256 of their Standard Terms block
# (cut from the signed text by `standard_terms` below), with the publisher's file and the commit they were converted
# from. The app's own tests keep this table in step with its templates.
KNOWN_STANDARDS = {
    "bb44e3bab65dd36cf1c6a8307e33b743a6f02a83395b1f7e190ba133e3ea1529": ("Common Paper Mutual Non-Disclosure Agreement", "CommonPaper/Mutual-NDA", "Mutual-NDA.md", "2a3068b6c0ab6015c440f541d5b215bc3ac2f4cb", "51accb97035821280371ff3088871e3866927ef0ce60e64ed5244883f11b6cfe"),
    "e5e8f6568897c4932d556bd7b35bd2c1e1939309cae9b47942af4336b8101195": ("Common Paper AI Addendum", "CommonPaper/AI-Addendum", "AI-Addendum.md", "6d9b044df73a2477c177e5989fca7f8d27df9387", "49d44a8ef0d5b0cadfc75abda509683d30e6a45af4ab29c6304a1e1a4d544be7"),
    "c04e1b07fa61d6b178ede68b780add454f0bdf233e246ca88e4f96a55525e528": ("Common Paper Cloud Service Agreement", "CommonPaper/CSA", "CSA.md", "3efceb01e3c8bfb7b302a5f34975aa2b084026a3", "cd8015f5f0a2030b424acd5f3efbaef12ffc0a6e269d57db6b8aad42bb1d5e28"),
    "25eaf63b776d4722867f42944afb74dc8904555ee132b03c440b40c2751d89c7": ("Common Paper Cloud Service Agreement", "CommonPaper/CSA", "CSA.md", "3efceb01e3c8bfb7b302a5f34975aa2b084026a3", "cd8015f5f0a2030b424acd5f3efbaef12ffc0a6e269d57db6b8aad42bb1d5e28"),  # (ai) earlier import, before the "posted at <url>" fix
    "4a6193181c277a7f11fbdfcd3ff0c580d24a079bc6f08ec1dffcef85bf5dce2c": ("Common Paper Service Level Agreement", "CommonPaper/SLA", "sla.md", "5b0e6336f058a66c4976d70ecabf1f5fb9ef3af4", "6dd783192c644bdc1f00849d27e294578af11cd06148c7b566805ebef38f026a"),
    "0551e70ad2014ccd24d3b377cbceeffad93e5b0b4481192f72c19ea6c8a33d9e": ("Common Paper Service Level Agreement", "CommonPaper/SLA", "sla.md", "5b0e6336f058a66c4976d70ecabf1f5fb9ef3af4", "6dd783192c644bdc1f00849d27e294578af11cd06148c7b566805ebef38f026a"),  # (ai) earlier import, before the "posted at <url>" fix
    "b647daf667264e0c0fa02117c0ba8eb2cec81ed230bfeda714278ef01ceb2a5a": ("Common Paper Pilot Agreement", "CommonPaper/Pilot-Agreement", "Pilot-Agreement.md", "5e7cdd4678cd9d6b3178872cce4a01d632f41f14", "a7cf8decf157093a0d0acd1f35668980c7667e06de6aae3798b996397752b0c3"),
    "589c659295b7933ab5ee656bd7c2f76d759382c9762c223145026dc5284f482e": ("Common Paper Pilot Agreement", "CommonPaper/Pilot-Agreement", "Pilot-Agreement.md", "5e7cdd4678cd9d6b3178872cce4a01d632f41f14", "a7cf8decf157093a0d0acd1f35668980c7667e06de6aae3798b996397752b0c3"),  # (ai) earlier import, before the "posted at <url>" fix
    "c85b58787cc0a17029c62ef46a2e0b446a3a351079b5e6bac89ee7612e3db803": ("Common Paper Design Partner Agreement", "CommonPaper/Design-Partner-Agreement", "design-partner-agreement.md", "ab676a7a4b68ae84f1cfdba9f49a514d3aaa6694", "778f8432394241e37157cb3951a5b048edbf40aac8a6a3948a1c78bc44fc6bab"),
    "0f2636c34726eaaca445587497c56eb146cda28e797e3f0f55a22edc7fe24bb1": ("Common Paper Professional Services Agreement", "CommonPaper/PSA", "psa.md", "3fb650a72d229f6d6e6d64abebae5e83c6699535", "cc11a7dd556e0c1512aed33516dd9d283e5db276e55123a142706ef3ec7f0f1e"),
    "eaf8c8ae83773905bac4c046faeeae6742568a99dcf0b15c4dcd25ec3925394d": ("Common Paper Software License Agreement", "CommonPaper/Software-License-Agreement", "Software-License-Agreement.md", "8ea7de38148a8a0c235b7aaf31487028c2e519ca", "808bc3662d7e65b9d52ae3b76cf0a0b71a4c5be2e41191871b37453895840365"),
    "3d0f8fe9a3bea66342346669eda71711cdebfc153b3407ac47391c1aa6598456": ("Common Paper Data Processing Agreement", "CommonPaper/DPA", "DPA.md", "9f1c40d3fb0bb900397a919d058a9c0870f6b0f0", "b4aa93c94bcb4da763fc2338406d3aec2ac1f0a6e32612f114121d609dece05a"),
    "f5976340d0e9d0c88ece01fc1ca156a2f15bd402a7dc896f9e3f0f46ed0ffdef": ("Common Paper Business Associate Agreement", "CommonPaper/BAA", "BAA.md", "5f1fd992df1d0c78bf69997e1881e4107fa75695", "2f8f61068ea5284a7cc8857c3fa049ec10a12bed83aa93ed27991f917f338a8c"),
    "e8cfdbd94dc4ed9bbef30b002fb1cf6915f894111ee2612265a1a2a71970ac57": ("Common Paper Partnership Agreement", "CommonPaper/Partnership-Agreement", "Partnership-Agreement.md", "6edeb5a285206893cfd0ac482267db44d90f317c", "87400796568ab676c324b9a5f561432dd3f0f8114ef68a748ab188f642912da3"),
    "4c7a460e62ee29543dfe7cbaed6589428c8dd38f1ba43423169052c3743ad03d": ("Common Paper Independent Contractor Agreement", "CommonPaper/Independent-Contractor-Agreement", "Independent-Contractor-Agreement.md", "pending", "df9ce59a97ad3993f01fd06c6fb133b303a032075bfa6e85580b7dd7cf8ceb31"),  # (ai) from the Google Doc; GitHub copy pending
}


def standard_terms(text):
    """The Standard Terms block of a signed text: from the first top-level clause line ("1. ...") up to, not
    including, the publisher's credit line ("Based on the ..."), ending with exactly one newline."""
    lines = text.split("\n")
    start = next((i for i, line in enumerate(lines) if line.startswith("1. ")), None)
    if start is None:
        return None
    end = next((i for i in range(start, len(lines)) if lines[i].startswith("Based on the ")), None)
    if end is None:
        return None
    return "\n".join(lines[start:end]).rstrip() + "\n"


# A list or clause number at the start of a line: "1. ", "6.2 ", "(a) ", "a. ", "(ii) ", "ii. ", "- ". Numbering is computed (ours)
# or Markdown list syntax (the publisher's), so it isn't wording; every other number is.
LINE_NUMBER = re.compile(
    r"^\s*(?:[-*+]\s+)?(?:[0-9]+(?:\.[0-9]+)*\.?|\((?:[a-z]|[ivxlcdm]+)\)|(?:[a-z]|[ivxlcdm]+)\.)\s+", re.I | re.M
)


def plain_words(text, markdown=False):
    """The words of a text, for comparing wording only: Markdown and HTML markup and the numbering at the start of a
    line are left out, as are quotation marks and punctuation around words. Numbers in the text itself ("30 days",
    "4.0") are kept: changing one changes the terms."""
    if markdown:
        # (ai) Block tags end a word; inline ones (a <span> around "procured") don't.
        text = re.sub(r"<(?:br|/?p|/?div|/?li|/?ul|/?ol|/?h[1-6])\b[^>]*>", " ", text, flags=re.I)
        text = re.sub(r"<[^>]+>", "", text)
        text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text)
        text = re.sub(r"^\s*#+\s*", "", text, flags=re.M)
        text = re.sub(r"[*_`|>]", " ", text)
    text = LINE_NUMBER.sub("", text)
    text = re.sub('["\u201c\u201d]', " ", text).replace("\u2019", "'").replace("\u2018", "'")
    words = []
    for word in text.split():
        word = word.strip(".,;:()").lower()
        if word and not re.fullmatch(r"[-–—]+", word):
            words.append(word)
    return words


def upstream_comparison(standard, block):
    """Downloads the publisher's file at the pinned commit, checks it is the file we converted (its SHA-256), and
    compares its words with the Standard Terms block. Returns (ok, lines to print)."""
    import difflib
    import urllib.request

    name, repo, path, commit, file_sha = standard
    if commit == "pending":
        # (ai) Converted from the publisher's Google Doc; there's no pinned file on GitHub to compare with yet.
        return False, ["%s isn't on GitHub yet (its copy there is pending), so there's no upstream file to compare." % name]
    url = "https://raw.githubusercontent.com/%s/%s/%s" % (repo, commit, path)
    try:
        raw = fetch(url)
    except Exception as error:  # noqa: BLE001
        return False, ["Couldn't download %s: %s" % (url, error)]
    out = ["Downloaded %s" % url]
    if hashlib.sha256(raw).hexdigest() != file_sha:
        return False, out + ["BUT that file's SHA-256 isn't the one this standard was converted from."]
    out.append("Its SHA-256 is the one this standard was converted from: %s" % file_sha)
    theirs = plain_words(raw.decode("utf-8"), markdown=True)
    ours = plain_words(block)
    matcher = difflib.SequenceMatcher(None, theirs, ours, autojunk=False)
    blocks = [b for b in matcher.get_matching_blocks() if b.size]
    if not blocks:
        return False, out + ["None of these Standard Terms' words are in the publisher's file."]
    # (ai) The publisher's file also has a title and a "Standard Terms" heading before clause 1; only that text, before
    # where our block lines up, is ignored. From there to the end of the file every difference counts both ways: a
    # word added, and a word deleted (a dropped "not" reverses an obligation; a dropped "4.0" at the very end too).
    first, last = blocks[0], blocks[-1]
    span_theirs = (first.a, last.a + last.size)
    differences = []
    for tag, a0, a1, b0, b1 in matcher.get_opcodes():
        if tag == "equal":
            continue
        touches_ours = b0 != b1
        # (ai) The publisher's files end with their last clause, so a word missing at the end was deleted too.
        deleted_inside = a0 >= span_theirs[0]
        if touches_ours or deleted_inside:
            differences.append((" ".join(theirs[a0:a1]), " ".join(ours[b0:b1])))
    unmatched_start = ours[: first.b]
    unmatched_end = ours[last.b + last.size :]
    if unmatched_start or unmatched_end:
        differences.append(("", " ".join(unmatched_start + unmatched_end)))
    if not differences:
        out.append(
            "These Standard Terms are word for word %s's own file: no word added, removed or changed "
            "(formatting and clause numbers aside)." % name
        )
        return True, out
    out.append("These Standard Terms DIFFER from the publisher's file:")
    for theirs_part, ours_part in differences[:10]:
        out.append("  publisher: %s" % (theirs_part or "(nothing)"))
        out.append("  this PDF:  %s" % (ours_part or "(nothing: deleted)"))
    return False, out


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


BLOCK = re.compile(rb"BT(.*?)ET", re.S)


PART_LABEL_SIZE = 7.5
PART_LABEL = re.compile(r"COVER PAGE|CHANGES|STANDARD TERMS|TERMS|CHANGED BY CHANGE [0-9]+(, CHANGE [0-9]+)*")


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
                for token in strings(body)
            )
            text = "".join(mapping.get(int.from_bytes(raw[i : i + 2], "big"), "") for i in range(0, len(raw) - 1, 2))
            if y >= FOOTER_BAND:
                continue
            # (ai) The small labels marking where the Cover Page, Changes and Standard Terms begin, and which sections
            # a Change affects, are layout, not signed words: only these exact labels, at their own size.
            if size == PART_LABEL_SIZE and PART_LABEL.fullmatch(text):
                continue
            # (ai) The agreement ends at the signature page or the "About this copy" page (an unsigned copy has no
            # signature page).
            if size == PAGE_HEADING_SIZE and (text == "Signatures" or text.startswith("About")):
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


# (ai) Some hosts refuse Python's default "Python-urllib" client; say what we are instead.
USER_AGENT = "check_pdf.py (agreement verifier; https://github.com/jjrohrer/PrimarilyPaper)"


def fetch(url):
    import urllib.request

    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT, "Accept": "application/json"})
    return urllib.request.urlopen(request, timeout=30).read()


def email_key(email):
    """A signer's key: SHA-256 of their email address, lowercased."""
    return hashlib.sha256(email.strip().lower().encode("utf-8")).hexdigest()


def utc(iso):
    """An ISO time as "2026-12-09 13:16:38 UTC", as the verify page shows it."""
    return (iso or "")[:19].replace("T", " ") + " UTC" if iso else "an unrecorded time"


def text_parts(text):
    """The parts of a signed text, by the same rules as the app: title line ("# ..."), Cover Page, Changes (from
    "Changes. Where they conflict"), Standard Terms ("1. " up to "Based on the ...") and credit."""
    lines = text.replace("\r\n", "\n").split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    body = 1 if lines and lines[0].startswith("# ") else 0
    title = lines[0][2:] if body else ""

    def find(start, end, test):
        return next((at for at in range(start, end) if test(lines[at])), None)

    terms = find(0, len(lines), lambda line: line.startswith("1. "))
    credit = None if terms is None else find(terms, len(lines), lambda line: line.startswith("Based on the "))
    changes = find(body, len(lines) if terms is None else terms, lambda line: line.startswith("Changes. Where they conflict"))

    def join(start, end):
        return "\n".join(lines[min(start, end):end]).strip()

    end = len(lines)
    cover_end = changes if changes is not None else (terms if terms is not None else end)
    return {
        "title": title,
        "cover": join(body, cover_end),
        "changes": "" if changes is None else join(changes, end if terms is None else terms),
        "terms": "" if terms is None else join(terms, end if credit is None else credit),
        "credit": "" if credit is None else join(credit, end),
    }


PART_NAMES = {"cover": "the Cover Page", "changes": "the Changes", "terms": "the Standard Terms", "credit": "the credit line"}


def diagnosis(base, text):
    """Asks the app which published version this text is and which parts differ, sending only the title and the
    SHA-256 of each part. Returns the app's answer (a dict)."""
    import json
    import urllib.parse

    parts = text_parts(text)

    def part_hash(part):
        part = part.rstrip()
        return hashlib.sha256((part + "\n").encode("utf-8")).hexdigest() if part else ""

    words = " ".join(text.split())
    query = {
        "title": parts["title"],
        "full": hashlib.sha256(text.encode("utf-8")).hexdigest(),
        "words": hashlib.sha256(words.encode("utf-8")).hexdigest(),
    }
    for name in PART_NAMES:
        query[name] = part_hash(parts[name])
    return json.loads(fetch("%s/verify/diagnose?%s" % (base, urllib.parse.urlencode(query))).decode("utf-8"))


def main(argv):
    if len(argv) < 2 or "-h" in argv or "--help" in argv:
        print(__doc__.strip())
        return 2
    paths = [arg for arg in argv[1:] if not arg.startswith("--")]
    if not paths:
        print(__doc__.strip())
        return 2
    path = paths[0]
    with open(path, "rb") as handle:
        pdf = handle.read()
    every = objects(pdf)
    files = attachments(every)
    stated, records, signed, links = written_in(pdf, every)
    if not files:
        print("No attached text in %s, so it can't be checked this way." % path)
        return 1

    ok = True
    # (ai) What the PDF's own checks found, so the verdict can put the worst first, as the verify page does.
    problems = {"text": False, "record": False, "pages": False}
    record_emails = []
    check_signers = False
    for name, data in files:
        digest = hashlib.sha256(data).hexdigest()
        print("Attached file: %s (%d bytes)" % (name, len(data)))
        print("Its SHA-256:   %s" % digest)
        if digest in stated:
            print("This is the agreement's text. It matches the text fingerprint written into this PDF.")
            differences = printed_differences(pdf, every, data.decode("utf-8", "replace"))
            if differences:
                ok = False
                problems["pages"] = True
                print("BUT THE PRINTED PAGES DON'T SAY THE SAME THING. The fingerprint covers the attached text,")
                print("not the pages; trust the attached text. Where they differ (spaces removed):")
                for signed_part, printed_part in differences[:10]:
                    print("  signed:  ...%s..." % signed_part)
                    print("  printed: ...%s..." % printed_part)
            else:
                print("The text this PDF encodes on its pages says the same words. That's the text behind the")
                print("shapes; a PDF can draw different shapes for it, which only --issued can rule out.")
            block = standard_terms(data.decode("utf-8", "replace"))
            if block is not None:
                standard_sha = hashlib.sha256(block.encode("utf-8")).hexdigest()
                standard = KNOWN_STANDARDS.get(standard_sha)
                if standard:
                    print("Its Standard Terms match %s (sha256 %s)," % (standard[0], standard_sha))
                    if standard[3] == "pending":
                        print("  as converted from the publisher's Google Doc (its GitHub copy is pending).")
                    else:
                        print("  as converted from github.com/%s/blob/%s/%s." % (standard[1], standard[3], standard[2]))
                    if "--upstream" not in argv:
                        print("  (That fingerprint comes from the table in this script. To check against the")
                        print("  publisher's own file without trusting us, run again with --upstream.)")
                    if "--upstream" in argv:
                        upstream_ok, lines = upstream_comparison(standard, block)
                        ok = ok and upstream_ok
                        for line in lines:
                            print("  " + line)
                else:
                    print("Its Standard Terms (sha256 %s) are NOT a published standard we know:" % standard_sha)
                    print("  read them in full, not only the Cover Page and Changes.")
            if OLDER:
                print("(This PDF is from before the pages showed the sentence that introduces the Changes; it is in the")
                print("attached text, which is what was signed.)")
        elif digest in records:
            print("This is the signature record. It matches the record fingerprint written into this PDF.")
            named = [text for text in stated if text.encode() in data]
            if named:
                print("It names the text fingerprint, so these signatures are on exactly that text.")
                chain = seal_chain(named[0], data.decode("utf-8", "replace"))
                record_emails = [email for email, _, _, _ in chain]
                for email, at, key, seal in chain:
                    print("  seal for the signer who signed at %s: %s" % (at, seal))
                if chain and chain[-1][3] in signed:
                    print("Redoing the seals from it gives the signed fingerprint written into this PDF: %s" % chain[-1][3])
                elif signed:
                    ok = False
                    problems["record"] = True
                    print("BUT redoing the seals from it doesn't give the signed fingerprint written into this PDF.")
            else:
                ok = False
                problems["record"] = True
                print("BUT it doesn't name the text fingerprint of this PDF, so it isn't a record of signing this text.")
        elif stated or records:
            ok = False
            problems["text" if data.startswith(b"# ") else "record"] = True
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
    file_sha = hashlib.sha256(pdf).hexdigest()
    print("This PDF file's own SHA-256: %s" % file_sha)
    print("Its size: %s bytes (a PDF we made states its own size on its About page; a different number there" % format(len(pdf), ","))
    print("  means the file was re-saved or edited)")
    bases = sorted({link.rsplit("/verify/", 1)[0] for link in links if "/verify/" in link})
    if bases:
        lookup = "%s/verify/pdf/%s" % (bases[0], file_sha)
        if "--issued" in argv:
            import json

            text_hash = next(iter(sorted(stated)), "")
            agreement = next((data for _, data in files if data.startswith(b"# ")), None)
            try:
                answer = json.loads(fetch("%s?text=%s" % (lookup, text_hash)).decode("utf-8"))
                found = diagnosis(bases[0], agreement.decode("utf-8", "replace")) if agreement else None
            except Exception as error:  # noqa: BLE001
                # (ai) Asked for the strong check and it didn't run: that's a failure, never a pass.
                print("COULDN'T ASK THE APP (%s): %s" % (lookup, error))
                print("  The exact-file check did not run, so this result can't vouch for what the pages show.")
                return 1
            print()
            signers = (found or {}).get("signed_by") or []
            lookalikes = (found or {}).get("agreements_with_title", 0) > 1
            keys = {signer.get("key"): signer for signer in signers}
            expected = [arg.split("=", 1)[1] for arg in argv if arg.startswith("--signer=")]
            missing = [email for email in expected if email_key(email) not in keys]
            if missing and not any(problems.values()) and found and found.get("verdict") == "genuine":
                # (ai) The file is unaltered, but the person the reader expected didn't sign it: that's the verdict.
                print("VERDICT: NOT SIGNED BY %s. This file is unaltered, but it's an agreement that person didn't" % ", ".join(missing))
                print("  sign. They may have signed with another address (work or personal, or an alias); if not, it")
                print("  may be a look-alike agreement with the same title: ask them directly.")
            elif problems["text"]:
                print("VERDICT: ALTERED. The text inside this PDF isn't the text it states a fingerprint for: it was")
                print("  changed after the PDF was made. Don't rely on it; ask the person who sent it where it came from.")
            elif problems["record"]:
                print("VERDICT: ALTERED. The signature record doesn't fit this text (it names another text, or a")
                print("  signer, email or time was changed). Don't treat this copy as signed; ask for the signed copy.")
            elif problems["pages"]:
                print("VERDICT: ALTERED PAGES. The attached text is genuine, but the words on the pages differ from it.")
                print("  The app never makes such a PDF. Don't rely on the pages; read the attached text or a fresh copy.")
            elif found and found.get("verdict") == "altered" and found.get("differs") == ["credit"]:
                print("VERDICT: ONLY THE CREDIT LINE DIFFERS from version %s; every term is as published." % found.get("matched_version"))
            elif found and found.get("verdict") == "altered":
                ok = False
                print("VERDICT: ALTERED. Compared with version %s, this copy differs in %s." % (
                    found.get("matched_version"), ", ".join(PART_NAMES[part] for part in found.get("differs", []))))
                if found.get("terms_known_as"):
                    print("  Its Standard Terms are word for word %s: a different standard was swapped in." % found["terms_known_as"])
                print("  Don't rely on it; ask the other side where the change came from. A party to the agreement")
                print("  can sign in on the verify page to see the words that differ.")
            elif found and found.get("verdict") == "genuine_other_version":
                ok = False
                print("VERDICT: GENUINE VERSION %s, BUT THE SIGNED VERSION IS %s." % (found.get("matched_version"), found.get("signed_version")))
                print("  Nothing was tampered with, but it isn't what everyone signed. Rely on the signed version.")
            elif not found or found.get("verdict") == "unknown":
                ok = False
                print("VERDICT: NOT A VERSION THE APP CAN FIND. It was never published there, or its title or most")
                print("  of its text was changed.")
            elif answer.get("issued"):
                kind = "the signed copy" if answer.get("signed") else "the published version"
                print("VERDICT: GENUINE. This exact file is byte for byte one the app issued (%s, version %s)," % (kind, answer.get("version")))
                print("  so its text, signatures and what its pages show are exactly as the app made them.")
                check_signers = lookalikes
            elif answer.get("same_text_issued_at"):
                ok = False
                print("VERDICT: ODD. The words are genuine (version %s), but this isn't the file the app issued for" % found.get("matched_version"))
                print("  them (it issued one on %s). Re-saving or printing a PDF again does that, innocently;" % answer["same_text_issued_at"][:10])
                print("  so does redrawing its pages (a \"5\" drawn as an \"8\"), which no text check can see.")
                print("  Rely on the attached text, or compare the pages with a fresh copy.")
            else:
                ok = False
                print("VERDICT: WORDS GENUINE (version %s); PAGES NOT VOUCHED FOR. The app has no record of this" % found.get("matched_version"))
                print("  file or of any other file of these words: it predates the register, or was re-saved.")
            if record_emails:
                print("  Who signed, from the signature record inside this PDF:")
                for email in record_emails:
                    print("    %s  %s" % (email, "matches the app's signing record" if email_key(email) in keys else "NOT in the app's signing record"))
            elif signers:
                print("  Signed by (email shortened to first letter and domain): %s" % ", ".join(s.get("shown", "") for s in signers))
            for email in expected:
                if email in missing:
                    ok = False
                    print("  Nobody with the address %s signed this copy." % email)
                else:
                    print("  %s signed this copy (at %s)." % (email, utc(keys[email_key(email)].get("signed_at"))))
                check_signers = False
            if lookalikes:
                print("  %d different agreements in the app have this title, and anyone can publish a look-alike and" % found["agreements_with_title"])
                print("  have friends sign it. Check the signers are the people you expect (--signer=EMAIL checks one).")
        else:
            print("To check this exact file is one the app issued (which vouches for what the pages look like):")
            print("  %s   (or run again with --issued)" % lookup)
    for link in sorted(links):
        print("See what it is, and whether it was signed: %s" % link)
    print("Also compare the text fingerprint with the one printed at the foot of every page.")
    if ok and check_signers:
        return 3
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
