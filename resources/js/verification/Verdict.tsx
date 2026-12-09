import { type ReactNode, useEffect, useState } from 'react';

import type { PdfCheck } from './checkPdf';
import { type Diagnosis, PART_LABELS, type PartName, sha256Hex, textParts, wordDifference } from './diagnose';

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
    /** (ai) The label above the headline, when the level's general one would undersell it. */
    label?: string;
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
    caution: 'Genuine, but check one thing',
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

/** (ai) "version 1.0, the signed version" or "version 1.1 (the signed version is 1.0)" or "version 1.0". */
const versionPhrase = (diagnosis: Diagnosis) => {
    const matched = `version ${diagnosis.matched_version}`;
    if (!diagnosis.signed_version) return matched;
    return diagnosis.signed_version === diagnosis.matched_version
        ? `${matched}, the signed version`
        : `${matched} (the signed version is ${diagnosis.signed_version})`;
};

/**
 * (ai) One verdict for a copy, with how worried to be and what to do next: built from the diagnosis (which published
 * version it is, which parts differ, who signed it), the PDF's own checks (stated fingerprints, signature record, the
 * text behind the pages) and whether we issued this exact file. Pasted text has only the diagnosis.
 */
export function findingFor(diagnosis: Diagnosis | null, check: PdfCheck | null, issued: Issued | null): Finding {
    const party = Boolean(diagnosis?.agreement_url);
    const openAgreement = diagnosis?.agreement_url ? (
        <a key="open" href={diagnosis.agreement_url} className="font-medium underline">
            Open your agreement and download the signed copy
        </a>
    ) : null;
    const signIn = (why: string) => (
        <span key="sign-in">
            If you&apos;re a party to this agreement,{' '}
            <a href="/login" className="font-medium underline">
                sign in
            </a>{' '}
            and check it again here: {why}
        </span>
    );
    const toParty = (why: string) => (openAgreement ? [openAgreement] : [signIn(why)]);
    const seeWords = 'you’ll see exactly which words differ, with a link to the signed copy.';
    const getSigned = 'you’ll get a link to download the signed copy.';

    // (ai) 1. The PDF contradicts itself: its text or its signature record isn't what it states.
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
            next: [
                'Don’t sign or rely on this copy. Ask the person who sent it where it came from.',
                ...toParty(seeWords),
            ],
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
                ...toParty(getSigned),
            ],
        };
    }

    // (ai) 2. Which agreement it is.
    if (diagnosis?.lookalike) {
        return {
            level: 'altered',
            headline: 'This isn’t your agreement: it’s a different agreement with the same title.',
            explain: (
                <>
                    Compared with your agreement ({versionPhrase(diagnosis)}), this copy differs in{' '}
                    {list(diagnosis.differs)}. It is word for word another agreement published here under the same
                    title, by someone else, and signed by other people. Anyone can publish an agreement that looks like
                    yours.
                </>
            ),
            next: [
                'Don’t rely on this copy. Your agreement is the one in your account; ask whoever sent this where it came from.',
                ...toParty(seeWords),
            ],
        };
    }
    if (!diagnosis || diagnosis.verdict === 'unknown') {
        return {
            level: 'unknown',
            headline: 'This isn’t a version of any agreement we can find.',
            explain: diagnosis?.no_title
                ? 'This text doesn’t start with the agreement’s title line (“# …”). Text copied out of a PDF viewer picks up page headers and loses line breaks, so it can’t be matched.'
                : 'Either it was never published here, or its title or most of its text was changed. We can’t say what it differs from.',
            next: diagnosis?.no_title
                ? ['Drop the PDF itself on this page, or use the plain-text copy attached inside it.']
                : [
                      'Ask the person who sent it for the agreement’s verify link, or check the fingerprint printed at the foot of its pages.',
                  ],
        };
    }
    if (diagnosis.verdict === 'altered') {
        if (diagnosis.differs.length === 1 && diagnosis.differs[0] === 'credit') {
            return {
                level: 'caution',
                label: 'Every term as published; only the credit line differs',
                headline: `Only the credit line differs from ${versionPhrase(diagnosis)}.`,
                explain:
                    'Every term is word for word as published; the line that credits the standard’s publisher was changed or left out. That doesn’t change what was agreed, but it isn’t an exact copy.',
                next: toParty(seeWords),
            };
        }
        const swapped = diagnosis.differs.includes('terms') && diagnosis.terms_known_as;
        return {
            level: 'altered',
            headline: `Altered: this copy differs from ${versionPhrase(diagnosis)} in ${list(diagnosis.differs)}.`,
            explain: (
                <>
                    Every other part is word for word as published, so this looks like a published copy that someone
                    edited.
                    {swapped &&
                        ` Its Standard Terms are word for word ${diagnosis.terms_known_as}: a different standard was swapped in.`}
                    {check &&
                        ' Its fingerprints were redone to match, so only a comparison with what was published shows it.'}
                </>
            ),
            next: [
                'Don’t sign or rely on this copy. Talk to the other side: ask where the change came from, and agree on the published text.',
                ...toParty(seeWords),
            ],
        };
    }
    if (diagnosis.verdict === 'genuine_other_version') {
        return {
            level: 'caution',
            label: 'Genuine, but not the signed version',
            headline: `Genuine version ${diagnosis.matched_version}, but the signed version is ${diagnosis.signed_version}.`,
            explain: `Every word is version ${diagnosis.matched_version} as published, so nothing was tampered with. But it isn’t what everyone signed: even a “minor” version can change what you agreed to.`,
            next: [
                `Rely on version ${diagnosis.signed_version}. Ask the other side why they sent ${diagnosis.matched_version}.`,
                ...toParty(getSigned),
            ],
        };
    }

    // (ai) 3. The words are genuine. Is it the agreement the reader thinks, and do the pages show those words?
    const lookalikesExist = !party && diagnosis.agreements_with_title > 1;
    const whoSigned = lookalikesExist
        ? [
              `${diagnosis.agreements_with_title} different agreements here have this title, and anyone can publish a look-alike and have friends sign it. Check that it was signed by the people you expect: type an email address you know into the box above.`,
          ]
        : [];
    if (check?.printed && check.printed !== 'same') {
        return {
            level: 'altered',
            headline: 'The pages say different words from the signed text.',
            explain: (
                <>
                    The text attached inside is word for word {versionPhrase(diagnosis)}, but the words on the pages are
                    different. Our app never makes a PDF like this: the pages were edited after we made it.
                </>
            ),
            next: ['Don’t rely on these pages. Read the attached text, or a fresh copy.', ...toParty(getSigned)],
        };
    }
    if (!check) {
        return {
            level: lookalikesExist || !diagnosis.signed_version ? 'caution' : 'genuine',
            label: lookalikesExist
                ? 'Genuine words, but check who signed'
                : !diagnosis.signed_version
                  ? 'Genuine, but not signed yet'
                  : undefined,
            headline: lookalikesExist
                ? `Word for word ${versionPhrase(diagnosis)} of one of ${diagnosis.agreements_with_title} agreements with this title. Make sure it’s the one you mean.`
                : `Word for word ${versionPhrase(diagnosis)}.`,
            explain: diagnosis.signed_version
                ? 'Every part of this text is exactly what was published and signed.'
                : 'Every part of this text is exactly what was published. Nobody has signed it yet.',
            next: whoSigned,
        };
    }
    if (issued?.issued) {
        return {
            level: lookalikesExist ? 'caution' : 'genuine',
            label: lookalikesExist ? 'Unaltered, but check who signed' : undefined,
            headline: lookalikesExist
                ? `An unaltered file we issued, for one of ${diagnosis.agreements_with_title} agreements with this title. Make sure it’s the one you mean.`
                : `Genuine: this is the exact file we issued for ${versionPhrase(diagnosis)}.`,
            explain: lookalikesExist
                ? 'Every byte matches a PDF we handed out, so nobody changed it after we made it. That doesn’t tell you it’s the agreement you expect: only who signed it does.'
                : 'Every byte matches a PDF we handed out, so its text, its signatures and what its pages show are exactly as we made them.',
            next: whoSigned,
        };
    }
    if (issued?.same_text_issued_at) {
        return {
            level: 'odd',
            headline: 'The words are genuine, but this isn’t the file we issued for them.',
            explain: (
                <>
                    We issued a PDF of {versionPhrase(diagnosis)} on {day(issued.same_text_issued_at)}, and this file is
                    different from it. Re-saving or printing a PDF again does that, innocently. So does redrawing its
                    pages (making a “5” look like an “8”), which no text check can see. We can vouch for its words, not
                    for what its pages show.
                </>
            ),
            next: [
                'Rely on the attached text, or compare the pages with a fresh copy, before you act on them.',
                ...whoSigned,
                ...toParty(getSigned),
            ],
        };
    }
    return {
        level: 'caution',
        label: 'Genuine words; the pages can’t be vouched for',
        headline: `The words are genuine: ${versionPhrase(diagnosis)}.`,
        explain:
            'This PDF file predates our register of issued files (or is a re-saved copy of one), so we can vouch for its words but not for what its pages show.',
        next: ['If the pages matter, compare them with a fresh copy.', ...whoSigned, ...toParty(getSigned)],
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
            <p className="text-xs font-semibold tracking-wide uppercase">{finding.label ?? SEVERITY[finding.level]}</p>
            <p className="font-semibold">{finding.headline}</p>
            <p>{finding.explain}</p>
            {diagnosis && diagnosis.signed_by.length > 0 && (
                <WhoSigned signers={diagnosis.signed_by} inPdf={check?.signers ?? []} />
            )}
            {published &&
                diagnosis?.differs.map((part) => {
                    const difference = wordDifference(published[part], copy[part]);
                    return (
                        difference && (
                            <div key={part} className="space-y-1 rounded bg-white/70 p-2 text-xs">
                                <p className="font-semibold">In {PART_LABELS[part]}:</p>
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

/**
 * (ai) Who signed an exact copy, in a way a third party can rely on. Masked emails alone can't tell a look-alike's
 * throwaway signers from the real ones, so: the full addresses from the PDF's own signature record (the visitor
 * already holds them), each matched with the app's record by its key; and a box to check an address you expect,
 * hashed here and compared with the signers' keys, so the app never reveals an address you didn't already know.
 */
function WhoSigned({ signers, inPdf }: { signers: Diagnosis['signed_by']; inPdf: { email: string; at: string }[] }) {
    const [fromPdf, setFromPdf] = useState<{ email: string; matches: boolean }[]>([]);
    const [expected, setExpected] = useState('');
    const [answer, setAnswer] = useState<{ email: string; signedAt: string | null | undefined } | null>(null);
    const keyOf = (email: string) => sha256Hex(email.trim().toLowerCase());

    useEffect(() => {
        let current = true;
        void Promise.all(
            inPdf.map(async ({ email }) => {
                const key = await keyOf(email);
                return { email, matches: signers.some((signer) => signer.key === key) };
            }),
        ).then((rows) => {
            if (current) setFromPdf(rows);
        });
        return () => {
            current = false;
        };
    }, [inPdf, signers]);

    useEffect(() => {
        const email = expected.trim();
        if (!email.includes('@')) {
            setAnswer(null);
            return;
        }
        let current = true;
        void keyOf(email).then((key) => {
            if (current) setAnswer({ email, signedAt: signers.find((signer) => signer.key === key)?.signed_at });
        });
        return () => {
            current = false;
        };
    }, [expected, signers]);

    return (
        <div className="space-y-2 rounded bg-white/70 p-2">
            <p className="font-medium">Who signed it</p>
            {fromPdf.length > 0 ? (
                <ul className="list-disc pl-5 text-xs">
                    {fromPdf.map((row) => (
                        <li key={row.email}>
                            <span className="font-mono">{row.email}</span>{' '}
                            {row.matches ? '✓ matches our signing record' : '✗ not in our signing record'}
                        </li>
                    ))}
                </ul>
            ) : (
                <ul className="list-disc pl-5 font-mono text-xs">
                    {signers.map((signer) => (
                        <li key={signer.key}>{signer.shown}</li>
                    ))}
                </ul>
            )}
            <label className="block text-xs">
                <span className="font-medium">Check an email address you expect to have signed</span>
                <input
                    type="email"
                    value={expected}
                    onChange={(event) => setExpected(event.target.value)}
                    placeholder="name@company.com"
                    className="mt-1 block w-full max-w-sm rounded border border-stone-300 bg-white px-2 py-1 text-sm"
                />
            </label>
            {answer &&
                (answer.signedAt !== undefined ? (
                    <p className="text-xs text-emerald-800">
                        ✓ {answer.email} signed this copy
                        {answer.signedAt ? ` at ${answer.signedAt.slice(0, 19).replace('T', ' ')} UTC` : ''}.
                    </p>
                ) : (
                    <p className="text-xs text-red-800">
                        ✗ Nobody with the address {answer.email} signed this copy. They may have signed with another
                        address (a work or personal one, or an alias); if not, it may be a look-alike: ask them
                        directly.
                    </p>
                ))}
            <p className="text-xs opacity-80">
                The address you type is checked in this browser against the signers&apos; keys (a SHA-256 of each
                email); it isn&apos;t sent to us.
            </p>
        </div>
    );
}
