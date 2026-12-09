import type { ReactNode } from 'react';

import type { PdfCheck } from './checkPdf';
import { type Diagnosis, PART_LABELS, type PartName, textParts, wordDifference } from './diagnose';

/** (ai) What `/verify/pdf/{sha}` says about the exact file. */
export interface Issued {
    sha: string;
    /** (ai) The dropped file's size in bytes; our PDFs state their own on the About page. */
    size: number;
    issued: boolean;
    version: string | null;
    signed: boolean;
    same_text_issued_at: string | null;
}

type Level = 'genuine' | 'caution' | 'odd' | 'altered' | 'unknown';

interface Finding {
    level: Level;
    headline: string;
    explain: ReactNode;
    next: ReactNode[];
}

const STYLE: Record<Level, string> = {
    genuine: 'bg-emerald-50 text-emerald-950 ring-emerald-300',
    caution: 'bg-amber-50 text-amber-950 ring-amber-300',
    odd: 'bg-orange-50 text-orange-950 ring-orange-300',
    altered: 'bg-red-50 text-red-950 ring-red-400',
    unknown: 'bg-stone-50 text-stone-900 ring-stone-300',
};

const SEVERITY: Record<Level, string> = {
    genuine: 'Genuine',
    caution: 'Genuine, but check which version',
    odd: 'Odd: probably innocent, but don’t rely on the pages',
    altered: 'Altered: don’t rely on this copy',
    unknown: 'Not one we can vouch for',
};

const list = (parts: PartName[]) => {
    const names = parts.map((part) => PART_LABELS[part]);
    return names.length <= 1 ? names.join('') : `${names.slice(0, -1).join(', ')} and ${names[names.length - 1]}`;
};

const day = (iso: string) =>
    new Date(iso).toLocaleDateString(undefined, { day: 'numeric', month: 'long', year: 'numeric' });

/**
 * (ai) One verdict for a copy, with how worried to be and what to do next: built from the diagnosis (which published
 * version it is, and which parts differ), the PDF's own checks (stated fingerprints, signature record, the text behind
 * the pages) and whether we issued this exact file. A copy with no PDF (pasted text) has only the diagnosis.
 */
export function findingFor(diagnosis: Diagnosis | null, check: PdfCheck | null, issued: Issued | null): Finding {
    const partyNext: ReactNode[] = diagnosis?.agreement_url
        ? [
              <a key="open" href={diagnosis.agreement_url} className="font-medium underline">
                  Open the agreement and download the signed copy
              </a>,
          ]
        : [
              <span key="sign-in">
                  If you&apos;re a party to this agreement,{' '}
                  <a href="/login" className="font-medium underline">
                      sign in
                  </a>{' '}
                  and check it again here: you&apos;ll see exactly which words differ, with a link to the signed copy.
              </span>,
          ];

    const textAttachment = check?.attachments.find((each) => check.stated.includes(each.hash));
    if (check && check.stated.length > 0 && !textAttachment && check.text) {
        return {
            level: 'altered',
            headline: 'The text inside this PDF was changed after the PDF was made.',
            explain: (
                <>
                    The PDF states one fingerprint for its text, and the text inside it has another
                    {diagnosis?.verdict === 'altered' && diagnosis.differs.length > 0
                        ? `. Compared with version ${diagnosis.matched_version}, it differs in ${list(diagnosis.differs)}.`
                        : '.'}{' '}
                    Our app never makes a PDF like this.
                </>
            ),
            next: ['Don’t sign or rely on this copy. Ask the person who sent it where it came from.', ...partyNext],
        };
    }

    const records = check?.attachments.filter((each) => check.records.includes(each.hash)) ?? [];
    const badRecord = records.find(
        (record) => record.names.length === 0 || (record.signed !== null && !check?.signed.includes(record.signed)),
    );
    if (badRecord || (check && check.records.length > 0 && records.length === 0)) {
        return {
            level: 'altered',
            headline: 'The signature record doesn’t fit this text.',
            explain: badRecord
                ? badRecord.names.length === 0
                    ? 'The signature record inside names a different text: the signatures aren’t on these words.'
                    : 'Redoing the signers’ seals from the record doesn’t give the signed fingerprint: a signer, an email or a time in the record was changed, added or removed.'
                : 'The PDF states a signature record, but the record inside isn’t it: it was edited.',
            next: [
                'Don’t treat this copy as signed. Ask the other side for the signed copy from the app.',
                ...partyNext,
            ],
        };
    }

    if (!diagnosis || diagnosis.verdict === 'unknown') {
        return {
            level: 'unknown',
            headline: 'This isn’t a version of any agreement we can find.',
            explain:
                'Either it was never published here, or its title or most of its text was changed. We can’t say what it differs from.',
            next: [
                'Ask the person who sent it for the agreement’s verify link, or check the fingerprint printed at the foot of its pages.',
            ],
        };
    }

    if (diagnosis.verdict === 'altered') {
        const swapped = diagnosis.differs.includes('terms') && diagnosis.terms_known_as;
        return {
            level: 'altered',
            headline: `Altered: this copy differs from version ${diagnosis.matched_version} in ${list(diagnosis.differs)}.`,
            explain: (
                <>
                    Every other part is word for word version {diagnosis.matched_version}
                    {diagnosis.signed_version ? ` (the signed version is ${diagnosis.signed_version})` : ''}, so this
                    looks like a published copy that someone edited.
                    {swapped &&
                        ` Its Standard Terms are word for word ${diagnosis.terms_known_as}: a different standard was swapped in.`}
                    {check &&
                        ' Its fingerprints were redone to match, so only a comparison with what was published shows it.'}
                </>
            ),
            next: [
                'Don’t sign or rely on this copy. Talk to the other side: ask where the change came from, and agree on the published text.',
                ...partyNext,
            ],
        };
    }

    if (diagnosis.verdict === 'genuine_other_version') {
        return {
            level: 'caution',
            headline: `Genuine version ${diagnosis.matched_version}, but the signed version is ${diagnosis.signed_version}.`,
            explain: `Every word is version ${diagnosis.matched_version} as published, so nothing was tampered with. But it isn’t what everyone signed: even a “minor” version can change what you agreed to.`,
            next: [
                `Rely on version ${diagnosis.signed_version}. Ask the other side why they sent ${diagnosis.matched_version}.`,
                ...partyNext,
            ],
        };
    }

    // (ai) The words are genuine. What's left is whether the pages show them.
    const signedNote = diagnosis.signed_version ? `, the signed version` : '';
    if (check?.printed && check.printed !== 'same') {
        return {
            level: 'odd',
            headline: 'The text inside is genuine, but the pages are written with different words.',
            explain: (
                <>
                    The text attached inside is word for word version {diagnosis.matched_version}
                    {signedNote}, but the text behind the pages says something else. Our app never makes a PDF like
                    this, so the pages were edited, or the file was rebuilt by another program. Either way, what the
                    pages show isn&apos;t what was signed.
                </>
            ),
            next: ['Read the attached text, or a fresh copy, rather than these pages.', ...partyNext],
        };
    }
    if (!check) {
        return {
            level: diagnosis.signed_version ? 'genuine' : 'caution',
            headline: `Word for word version ${diagnosis.matched_version}${signedNote}.`,
            explain: diagnosis.signed_version
                ? 'Every part of this text is exactly what was published and signed.'
                : 'Every part of this text is exactly what was published. Nobody has signed it yet.',
            next: [],
        };
    }
    if (issued?.issued) {
        return {
            level: 'genuine',
            headline: `Genuine: this is the exact file we issued for version ${diagnosis.matched_version}${signedNote}.`,
            explain:
                'Every byte matches a PDF we handed out, so its text, its signatures and what its pages show are exactly as we made them.',
            next: [],
        };
    }
    if (issued?.same_text_issued_at) {
        return {
            level: 'odd',
            headline: 'The words are genuine, but this isn’t the file we issued for them.',
            explain: (
                <>
                    We issued a PDF of version {diagnosis.matched_version}
                    {signedNote} on {day(issued.same_text_issued_at)}, and this file is different from it. Re-saving or
                    printing a PDF again does that, innocently. So does redrawing its pages (making a “5” look like an
                    “8”), which no text check can see. We can vouch for its words, not for what its pages show.
                </>
            ),
            next: [
                'Rely on the attached text, or compare the pages with a fresh copy, before you act on them.',
                ...partyNext,
            ],
        };
    }
    return {
        level: 'caution',
        headline: `The words are genuine: version ${diagnosis.matched_version}${signedNote}.`,
        explain:
            'This PDF file predates our register of issued files (or is a re-saved copy of one), so we can vouch for its words but not for what its pages show.',
        next: ['If the pages matter, compare them with a fresh copy.', ...partyNext],
    };
}

export function Verdict({
    diagnosis,
    check,
    issued,
    text,
}: {
    diagnosis: Diagnosis | null;
    check: PdfCheck | null;
    issued: Issued | null;
    text: string;
}) {
    const finding = findingFor(diagnosis, check, issued);
    const published = diagnosis?.compare_text ? textParts(diagnosis.compare_text) : null;
    const copy = textParts(text);
    return (
        <div className={`space-y-2 rounded-md px-4 py-3 ring-1 ${STYLE[finding.level]}`}>
            <p className="text-xs font-semibold tracking-wide uppercase">{SEVERITY[finding.level]}</p>
            <p className="font-semibold">{finding.headline}</p>
            <p>{finding.explain}</p>
            {published &&
                diagnosis?.differs.map((part) => {
                    const difference = wordDifference(published[part], copy[part]);
                    return (
                        difference && (
                            <div key={part} className="space-y-1 rounded bg-white/70 p-2 text-xs">
                                <p className="font-semibold capitalize">In {PART_LABELS[part]}:</p>
                                <p>
                                    <span className="text-stone-500">Published: </span>…{difference.before}{' '}
                                    <del className="bg-red-100">{difference.published || '(nothing)'}</del>{' '}
                                    {difference.after}…
                                </p>
                                <p>
                                    <span className="text-stone-500">This copy: </span>…{difference.before}{' '}
                                    <ins className="bg-emerald-100 no-underline">{difference.copy || '(nothing)'}</ins>{' '}
                                    {difference.after}…
                                </p>
                            </div>
                        )
                    );
                })}
            {finding.next.length > 0 && (
                <div>
                    <p className="font-medium">What to do next</p>
                    <ul className="list-disc space-y-1 pl-5">
                        {finding.next.map((step, index) => (
                            <li key={index}>{step}</li>
                        ))}
                    </ul>
                </div>
            )}
        </div>
    );
}
