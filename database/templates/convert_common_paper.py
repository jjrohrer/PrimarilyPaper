"""(ai) Converts Common Paper's standard agreements (Markdown, CC BY 4.0) into PrincipallyPaper block trees.

Usage: python3 -I database/templates/convert_common_paper.py <downloaded-md-dir> database/templates
Reads the files listed in SOURCES from <downloaded-md-dir> (each fetched from
https://raw.githubusercontent.com/CommonPaper/<repo>/<commit>/<path>, saved under its "file" name), and writes
one <slug>.json per agreement: metadata plus `blocks`, the tree the block compiler accepts. Numbered list items
become clauses (nested by indent), their heading comes from the header span or the leading bold phrase, and
"Section 6.3" becomes a reference to that clause so it renumbers when clauses move. An attribution paragraph
naming the source and licence closes every template (CC BY 4.0 requires credit and a note that it may be changed).
"""

import hashlib
import html
import json
import re
import sys
from pathlib import Path

SOURCES = [
    {
        "slug": "common-paper-mutual-nda",
        "path": "Mutual-NDA.md",
        "commit": "2a3068b6c0ab6015c440f541d5b215bc3ac2f4cb",
        "cover": [
            ("Party 1", ""),
            ("Party 2", ""),
            # (ai) Section 11 sends notices to "the email or postal addresses on the Cover Page".
            ("Party 1 Notice Address", ""),
            ("Party 2 Notice Address", ""),
            ("Purpose", "Evaluating whether to enter into a business relationship with the other party."),
            ("Effective Date", "The date of the last signature on this agreement"),
            ("MNDA Term", "Expires 1 year from the Effective Date."),
            ("Term of Confidentiality", "1 year from the Effective Date, but in the case of trade secrets until Confidential Information is no longer considered a trade secret under applicable laws."),
            ("Governing Law", ""),
            ("Jurisdiction", ""),
        ],
        "file": "Mutual-NDA_Mutual-NDA.md",
        "repo": "Mutual-NDA",
        "title": "Mutual Non-Disclosure Agreement",
        "summary": "Both sides share confidential information to explore working together. Short and widely used.",
        "category": "Before a deal",
    },
    {
        "slug": "common-paper-ai-addendum",
        "path": "AI-Addendum.md",
        "commit": "6d9b044df73a2477c177e5989fca7f8d27df9387",
        "cover": [
            ("Provider", ""),
            ("Customer", ""),
            ("Training Data", ""),
            ("Training Purposes", ""),
            ("Training Restrictions", ""),
            ("Improvement Restrictions", ""),
        ],
        "file": "AI-Addendum.md",
        "repo": "AI-Addendum",
        "title": "AI Addendum",
        "summary": "Adds AI terms to a services agreement: inputs and outputs, model training, ownership and disclaimers.",
        "category": "AI",
    },
    {
        "slug": "common-paper-pilot-agreement",
        "path": "Pilot-Agreement.md",
        "commit": "5e7cdd4678cd9d6b3178872cce4a01d632f41f14",
        "cover": [
            ("Provider", ""),
            ("Customer", ""),
            # (ai) Section 9 sends notices to "the Notice Address": each party's, as on Common Paper's Cover Page.
            ("Provider Notice Address", ""),
            ("Customer Notice Address", ""),
            ("Effective Date", "The date of the last signature on this agreement"),
            ("Pilot Period", ""),
            ("General Cap Amount", ""),
            ("Governing Law", ""),
            ("Chosen Courts", ""),
        ],
        "file": "Pilot-Agreement_Pilot-Agreement.md",
        "repo": "Pilot-Agreement",
        # (ai) An earlier import dropped the "posted at <url>" address; agreements made from it still read as standard.
        "earlier_imports": ["589c659295b7933ab5ee656bd7c2f76d759382c9762c223145026dc5284f482e"],
        "title": "Pilot Agreement",
        "summary": "A customer tries a product for a limited time before buying.",
        "category": "Before a deal",
    },
    {
        "slug": "common-paper-design-partner-agreement",
        "path": "design-partner-agreement.md",
        "commit": "ab676a7a4b68ae84f1cfdba9f49a514d3aaa6694",
        "cover": [
            ("Provider", ""),
            ("Partner", ""),
            ("Provider Notice Address", ""),
            ("Partner Notice Address", ""),
            ("Effective Date", "The date of the last signature on this agreement"),
            ("Program", ""),
            ("Term", ""),
            ("Fees", ""),
            ("Governing Law", ""),
            ("Chosen Courts", ""),
        ],
        "file": "Design-Partner-Agreement_design-partner-agreement.md",
        "repo": "Design-Partner-Agreement",
        "title": "Design Partner Agreement",
        "summary": "An early customer uses a product in development and gives feedback.",
        "category": "Before a deal",
    },
    {
        "slug": "common-paper-cloud-service-agreement",
        "path": "CSA.md",
        "commit": "3efceb01e3c8bfb7b302a5f34975aa2b084026a3",
        "cover": [
            ("Provider", ""),
            ("Customer", ""),
            # (ai) Lawyer round 4, item 4: the terms send notices to "the Notice Address" and leave the product, the
            # Fees and the payment terms to the Order Form, which had nowhere to put them.
            ("Provider Notice Address", ""),
            ("Customer Notice Address", ""),
            ("Effective Date", "The date of the last signature on this agreement"),
            ("Cloud Service", ""),
            ("Order Date", ""),
            ("Subscription Period", ""),
            ("Non-Renewal Notice Date", ""),
            ("Fees", ""),
            ("Payment Process", ""),
            ("Technical Support", ""),
            ("General Cap Amount", ""),
            ("Provider Covered Claims", ""),
            ("Customer Covered Claims", ""),
            ("DPA", ""),
            ("Governing Law", ""),
            ("Chosen Courts", ""),
        ],
        "file": "CSA_CSA.md",
        "repo": "CSA",
        # (ai) An earlier import dropped the "posted at <url>" address; agreements made from it still read as standard.
        "earlier_imports": ["25eaf63b776d4722867f42944afb74dc8904555ee132b03c440b40c2751d89c7"],
        "title": "Cloud Service Agreement",
        "summary": "The main terms for selling software as a service: access, payment, privacy, warranties and liability.",
        "category": "Selling software",
    },
    {
        "slug": "common-paper-professional-services-agreement",
        "path": "psa.md",
        "commit": "3fb650a72d229f6d6e6d64abebae5e83c6699535",
        "cover": [
            ("Provider", ""),
            ("Customer", ""),
            ("Provider Notice Address", ""),
            ("Customer Notice Address", ""),
            ("Effective Date", "The date of the last signature on this agreement"),
            ("SOW Term", ""),
            # (ai) Statement of Work values the terms refer to by name (lawyer round 4, item 4).
            ("Deliverables", ""),
            ("Fees", ""),
            ("Payment Period", ""),
            ("Customer Obligations", ""),
            ("Rejection Period", ""),
            ("Resubmission Period", ""),
            ("Time of Assignment", ""),
            ("General Cap Amount", ""),
            ("Increased Cap Amount", ""),
            ("Increased Claims", ""),
            ("Unlimited Claims", ""),
            ("Provider Covered Claims", ""),
            ("Customer Covered Claims", ""),
            ("Additional Warranties", ""),
            ("Insurance Minimums", ""),
            ("Security Policy", ""),
            ("Customer Policies", ""),
            ("DPA", ""),
            ("Governing Law", ""),
            ("Chosen Courts", ""),
        ],
        "file": "PSA.md",
        "repo": "PSA",
        "title": "Professional Services Agreement",
        "summary": "Terms for consulting and other services delivered under statements of work.",
        "category": "Services",
    },
    {
        "slug": "common-paper-service-level-agreement",
        "path": "sla.md",
        "commit": "5b0e6336f058a66c4976d70ecabf1f5fb9ef3af4",
        "cover": [
            ("Provider", ""),
            ("Customer", ""),
            ("Subscription Period", ""),
            ("Target Uptime", ""),
            ("Target Response Time", ""),
            ("Support Channel", ""),
            ("Scheduled Downtime", ""),
            ("Uptime Credit", ""),
            ("Response Time Credit", ""),
        ],
        "file": "SLA.md",
        "repo": "SLA",
        # (ai) An earlier import dropped the "posted at <url>" address; agreements made from it still read as standard.
        "earlier_imports": ["0551e70ad2014ccd24d3b377cbceeffad93e5b0b4481192f72c19ea6c8a33d9e"],
        "title": "Service Level Agreement",
        "summary": "Uptime and support commitments, with service credits when they're missed.",
        "category": "Selling software",
    },
    {
        "slug": "common-paper-software-license-agreement",
        "path": "Software-License-Agreement.md",
        "commit": "8ea7de38148a8a0c235b7aaf31487028c2e519ca",
        "cover": [
            ("Provider", ""),
            ("Customer", ""),
            ("Provider Notice Address", ""),
            ("Customer Notice Address", ""),
            ("Effective Date", "The date of the last signature on this agreement"),
            # (ai) Order Form values the terms refer to by name.
            ("Software", ""),
            ("Order Date", ""),
            ("Subscription Period", ""),
            ("Non-Renewal Notice Date", ""),
            ("Permitted Uses", ""),
            ("License Limits", ""),
            ("Fees", ""),
            ("Payment Process", ""),
            ("Warranty Period", ""),
            ("Deletion Procedure", ""),
            ("General Cap Amount", ""),
            ("Increased Cap Amount", ""),
            ("Increased Claims", ""),
            ("Unlimited Claims", ""),
            ("Provider Covered Claims", ""),
            ("Customer Covered Claims", ""),
            ("Additional Warranties", ""),
            ("Governing Law", ""),
            ("Chosen Courts", ""),
        ],
        "file": "Software-License-Agreement.md",
        "repo": "Software-License-Agreement",
        "title": "Software License Agreement",
        "summary": "Licenses downloadable, on-premises or self-hosted software to a customer.",
        "category": "Selling software",
    },
    {
        "slug": "common-paper-data-processing-agreement",
        "path": "DPA.md",
        "commit": "9f1c40d3fb0bb900397a919d058a9c0870f6b0f0",
        "cover": [
            ("Provider", ""),
            ("Customer", ""),
            ("Agreement", ""),
            ("Categories of Data Subjects", ""),
            ("Categories of Personal Data", ""),
            ("Special Category Data", ""),
            ("Special Category Data Restrictions or Safeguards", ""),
            ("Nature and Purpose of Processing", ""),
            ("Duration of Processing", ""),
            ("Frequency of Transfer", ""),
            ("Approved Subprocessors", ""),
            ("Provider Security Contact", ""),
            ("Security Policy", ""),
            ("Governing Member State", ""),
        ],
        "file": "DPA.md",
        "repo": "DPA",
        "title": "Data Processing Agreement",
        "summary": "How a provider handles a customer's personal data under GDPR, with the EU and UK transfer terms.",
        "category": "Privacy and data",
    },
    {
        "slug": "common-paper-business-associate-agreement",
        "path": "BAA.md",
        "commit": "5f1fd992df1d0c78bf69997e1881e4107fa75695",
        "cover": [
            ("Provider", ""),
            ("Company", ""),
            ("Agreement", ""),
            ("BAA Effective Date", ""),
            ("Breach Notification Period", ""),
            ("Limitations", ""),
        ],
        "file": "BAA.md",
        "repo": "BAA",
        "title": "Business Associate Agreement",
        "summary": "HIPAA terms for a provider that handles protected health information for a US health company.",
        "category": "Privacy and data",
    },
    {
        "slug": "common-paper-partnership-agreement",
        "path": "Partnership-Agreement.md",
        "commit": "6edeb5a285206893cfd0ac482267db44d90f317c",
        "cover": [
            ("Company", ""),
            ("Partner", ""),
            ("Company Notice Address", ""),
            ("Partner Notice Address", ""),
            ("Effective Date", "The date of the last signature on this agreement"),
            ("Obligations", ""),
            ("Territory", ""),
            ("End Date", ""),
            ("Payment Process", ""),
            ("Payment Schedule", ""),
            ("Brand Guidelines", ""),
            ("General Cap Amount", ""),
            ("Increased Cap Amount", ""),
            ("Increased Claims", ""),
            ("Unlimited Claims", ""),
            ("Company Covered Claims", ""),
            ("Partner Covered Claims", ""),
            ("Additional Warranties", ""),
            ("DPA", ""),
            ("Governing Law", ""),
            ("Chosen Courts", ""),
        ],
        "file": "Partnership-Agreement.md",
        "repo": "Partnership-Agreement",
        "title": "Partnership Agreement",
        "summary": "Referral, co-marketing and sponsorship deals between two companies.",
        "category": "Partnerships",
    },
    {
        # (ai) Pending: Common Paper publishes this one only as a Google Doc and a Word file, not on GitHub. Our
        # Markdown copy (database/templates/pending/) was made from the Google Doc's export on 2026-12-12 and is
        # meant to move to a GitHub fork of their text; until then `commit` is "pending" and the checker can't
        # compare it with an upstream file.
        "slug": "common-paper-independent-contractor-agreement",
        "path": "Independent-Contractor-Agreement.md",
        "commit": "pending",
        "local": "database/templates/pending/Independent-Contractor-Agreement.md",
        "url": "https://docs.google.com/document/d/1man8-QH7eTpgX-JUCI95iX6RfyYVe69Z9HWBowdH2n0",
        "cover": [
            ("Company", ""),
            ("Contractor", ""),
            # (ai) Section 9.6 sends notices to "the email address or address set forth in the SOW".
            ("Company Notice Address", ""),
            ("Contractor Notice Address", ""),
            ("Effective Date", "The date of the last signature on this agreement"),
            ("Services", ""),
            ("Schedule", ""),
            ("Rate", ""),
            ("Payment Terms", ""),
            ("Governing Law", ""),
            ("Chosen Courts", ""),
            ("Other Terms", ""),
        ],
        "repo": "Independent-Contractor-Agreement",
        "title": "Independent Contractor Agreement",
        "summary": "Hire a freelancer or contractor: the services, rate and payment, with the work product owned by the company.",
        "category": "Services",
    },
]

ITEM = re.compile(r"^(\s*)(\d+|[a-z]|[ivx]+)\.\s+(.*)$")
HEADER_SPAN = re.compile(r'^<span class="header_\d"[^>]*>(.*?)</span>\s*(.*)$')
LEADING_BOLD = re.compile(r"^\*\*([^*]+?)\*\*\.?\s*(.*)$")
SECTION = re.compile(r"\bSection (\d+(?:\.\d+)*)(?:\(([a-z])\))?")


def clean(text):
    # (ai) A Markdown autolink (<https://…>) is text to keep, not an HTML tag: stripping it as one left the CSA's
    # "posted at ." with no address.
    text = re.sub(r"<(https?://[^>\s]+)>", r"\1", text)
    text = re.sub(r"<[^>]+>", "", text)
    text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text)
    text = text.replace("**", "").replace("__", "")
    text = html.unescape(text)
    text = re.sub(r"\s+", " ", text).strip()
    # (ai) The editor recognises a definition by a leading straight-quoted term: "Term" means …
    return re.sub(r'^[“"]([^”"]+)[”"]\s+means', r'"\1" means', text)


def split_heading(raw):
    raw = raw.strip()
    header = HEADER_SPAN.match(raw)
    if header:
        return clean(header.group(1)).rstrip(".").strip() or None, header.group(2)
    bold = LEADING_BOLD.match(raw)
    # (ai) A short bold phrase that opens the clause is its heading; a bold definition ("Affiliate") is not.
    if bold and len(bold.group(1)) <= 60 and not bold.group(1).startswith(('"', "“")) and bold.group(2):
        return clean(bold.group(1)).rstrip(".").strip() or None, bold.group(2)
    return None, raw


def parse(markdown):
    title, preamble, roots, stack = None, [], [], []
    for line in markdown.splitlines():
        if not line.strip():
            continue
        if line.startswith("# ") and title is None:
            title = clean(line[2:])
            continue
        if line.startswith("#"):
            continue
        item = ITEM.match(line)
        if item:
            depth = len(item.group(1).expandtabs(4)) // 4
            heading, rest = split_heading(item.group(3))
            node = {"heading": heading, "text": rest, "children": []}
            while stack and stack[-1][0] >= depth:
                stack.pop()
            (stack[-1][1]["children"] if stack else roots).append(node)
            stack.append((depth, node))
        elif stack:
            stack[-1][1]["text"] += " " + line.strip()
        else:
            preamble.append(line.strip())
    return title, preamble, roots


def number(nodes, prefix=()):
    for index, node in enumerate(nodes, start=1):
        node["path"] = prefix + (index,)
        node["id"] = "s" + "-".join(map(str, node["path"]))
        number(node["children"], node["path"])


def index_by_path(nodes, into):
    for node in nodes:
        into[node["path"]] = node["id"]
        index_by_path(node["children"], into)
    return into


def spans(text, paths):
    out, at = [], 0
    for match in SECTION.finditer(text):
        path = tuple(int(part) for part in match.group(1).split("."))
        if match.group(2):
            path += (ord(match.group(2)) - ord("a") + 1,)
        target = paths.get(path)
        if not target:
            continue
        if match.start() > at:
            out.append({"type": "text", "text": text[at : match.start()]})
        out.append({"type": "ref", "target": target})
        at = match.end()
    if at < len(text):
        out.append({"type": "text", "text": text[at:]})
    return out


def blocks(nodes, paths):
    result = []
    for node in nodes:
        block = {"id": node["id"], "kind": "clause", "content": spans(clean(node["text"]), paths)}
        if node["heading"]:
            block["heading"] = node["heading"]
        block["children"] = blocks(node["children"], paths)
        result.append(block)
    return result


def convert(source, folder):
    raw = (Path(source["local"]) if source.get("local") else folder / source["file"]).read_bytes()
    title, preamble, roots = parse(raw.decode("utf-8"))
    number(roots)
    paths = index_by_path(roots, {})
    url = source.get("url") or f"https://github.com/CommonPaper/{source['repo']}"
    tree = [{"id": "title", "kind": "title", "content": [{"type": "text", "text": source["title"]}]}]
    # (ai) The Cover Page values the standard terms refer to by name (Common Paper marks them coverpage_link,
    # keyterms_link or orderform_link). Defaults follow Common Paper's own cover page; the rest start blank.
    tree += [
        {
            "id": "cover-" + re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-"),
            "kind": "field",
            "heading": name,
            "content": [{"type": "text", "text": default}] if default else [],
        }
        for name, default in source["cover"]
    ]
    tree += [
        {"id": f"intro-{n}", "kind": "paragraph", "content": [{"type": "text", "text": clean(text)}]}
        for n, text in enumerate(preamble, start=1)
    ]
    tree += blocks(roots, paths)
    tree.append(
        {
            "id": "attribution",
            "kind": "paragraph",
            "content": [
                {
                    "type": "text",
                    "text": f"Based on the Common Paper {source['title']} ({url}), used under the Creative Commons "
                    "Attribution 4.0 license (https://creativecommons.org/licenses/by/4.0/). Changes made since are "
                    "recorded in this agreement's version history.",
                }
            ],
        }
    )
    return {
        "slug": source["slug"],
        "title": source["title"],
        "summary": source["summary"],
        "category": source["category"],
        "publisher": "Common Paper",
        "source_url": url,
        # The exact upstream file this was converted from: anyone can fetch it at this commit, check its SHA-256 and
        # re-run this script to get the same template.
        "source_file": source["path"],
        "source_commit": source["commit"],
        "source_file_sha256": hashlib.sha256(raw).hexdigest(),
        "license": "CC BY 4.0",
        "license_url": "https://creativecommons.org/licenses/by/4.0/",
        "source_heading": title,
        # (ai) Standard Terms fingerprints of earlier conversions of this same source (fixed converter bugs), so
        # agreements created from them still check as the standard.
        "earlier_standard_sha256": source.get("earlier_imports", []),
        "blocks": tree,
    }


if __name__ == "__main__":
    folder, out = Path(sys.argv[1]), Path(sys.argv[2])
    for source in SOURCES:
        template = convert(source, folder)
        (out / f"{source['slug']}.json").write_text(json.dumps(template, ensure_ascii=False, indent=4) + "\n")
        clauses = sum(1 for _ in re.finditer('"kind": "clause"', json.dumps(template["blocks"], indent=1)))
        refs = json.dumps(template["blocks"]).count('"type": "ref"')
        print(f"{source['slug']}: {clauses} clauses, {refs} references")
