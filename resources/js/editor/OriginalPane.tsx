import { useEffect, useMemo, useRef, useState } from 'react';

import { jumpTo, SegmentedControl, TextButton, titled, type Section } from '../ui';

interface OriginalLine {
    text: string;
    /** (ai) A running header, footer or page number, which a conversion leaves out. */
    margin: boolean;
}

/**
 * (ai) The original file beside its conversion, for checking one against the other. It marks what the original says
 * and the agreement doesn't, and names the sections with text the original doesn't have; both follow each saved edit.
 */
export function OriginalPane({
    agreement,
    format,
    sections,
    onClose,
}: {
    agreement: string;
    format: string;
    sections: Section[];
    onClose: () => void;
}) {
    const pdf = format === 'application/pdf';
    const [show, setShow] = useState<'file' | 'text'>(pdf ? 'file' : 'text');
    const [lines, setLines] = useState<OriginalLine[] | 'failed' | null>(null);
    const list = useRef<HTMLDivElement>(null);
    const at = useRef(-1);
    const [seeking, setSeeking] = useState(0);

    useEffect(() => {
        const stop = new AbortController();
        fetch(`/agreements/${agreement}/original/lines`, {
            credentials: 'same-origin',
            headers: { Accept: 'application/json' },
            signal: stop.signal,
        })
            .then((response) => (response.ok && !response.redirected ? response.json() : Promise.reject(response)))
            .then((found: OriginalLine[]) => setLines(found.length > 0 ? found : 'failed'))
            .catch(() => !stop.signal.aborted && setLines('failed'));
        return () => stop.abort();
    }, [agreement]);

    const compared = useMemo(() => (Array.isArray(lines) ? compare(lines, sections) : null), [lines, sections]);

    // (ai) After "Next difference", once the text view is showing: the next marked line, round again after the last.
    useEffect(() => {
        if (seeking === 0) return;
        const marked = list.current?.querySelectorAll<HTMLElement>('[data-missing]') ?? [];
        if (marked.length === 0) return;
        at.current = (at.current + 1) % marked.length;
        marked[at.current].scrollIntoView({ block: 'center' });
        marked[at.current].focus({ preventScroll: true });
    }, [seeking]);

    return (
        <section
            aria-label="Original contract"
            className="mb-4 flex h-96 flex-col rounded-lg border border-line bg-surface lg:sticky lg:top-4 lg:mb-0 lg:h-[calc(100vh-2rem)]"
        >
            <div className="space-y-2 border-b border-line px-4 py-3 text-sm">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <h2 className="font-semibold">Original contract</h2>
                    <span className="flex items-center gap-3">
                        {pdf && (
                            <SegmentedControl
                                label="Show the original as"
                                value={show}
                                onChange={setShow}
                                options={[
                                    { value: 'file', label: 'PDF' },
                                    { value: 'text', label: 'Text' },
                                ]}
                            />
                        )}
                        <TextButton onClick={onClose}>Hide</TextButton>
                    </span>
                </div>
                <div role="status">
                    {lines === null && <p className="text-ink-3">Comparing the text…</p>}
                    {lines === 'failed' && (
                        <p className="text-ink-2">The text of the original couldn’t be read. Download it to compare.</p>
                    )}
                    {compared &&
                        (compared.missing.size === 0 ? (
                            <p className="text-success-ink">All of the original’s text is in the agreement.</p>
                        ) : (
                            <p className="flex flex-wrap gap-x-3">
                                <span>
                                    {compared.missing.size}{' '}
                                    {compared.missing.size === 1 ? 'passage differs' : 'passages differ'} from the
                                    agreement
                                </span>
                                <TextButton
                                    onClick={() => {
                                        setShow('text');
                                        setSeeking((count) => count + 1);
                                    }}
                                >
                                    Next difference
                                </TextButton>
                            </p>
                        ))}
                </div>
                {compared && compared.extra.length > 0 && (
                    <p className="flex flex-wrap gap-x-3">
                        <span>Not in the original:</span>
                        {compared.extra.map((section) => (
                            <TextButton key={section.id} onClick={() => jumpTo(section.id)}>
                                {nameOf(section)}
                            </TextButton>
                        ))}
                    </p>
                )}
            </div>
            {show === 'file' ? (
                <iframe
                    src={`/agreements/${agreement}/original/view#navpanes=0&view=FitH`}
                    title="Original contract, PDF"
                    className="min-h-0 w-full flex-1 rounded-b-lg"
                />
            ) : (
                <div
                    ref={list}
                    tabIndex={0}
                    role="region"
                    aria-label="Text of the original"
                    className="min-h-0 flex-1 space-y-2 overflow-y-auto px-4 py-3 text-sm leading-relaxed"
                >
                    {Array.isArray(lines) &&
                        lines.map((line, index) =>
                            line.margin ? (
                                <p key={index} className="text-ink-3">
                                    {line.text} <span className="text-xs">(header or footer, left out)</span>
                                </p>
                            ) : compared?.missing.has(index) ? (
                                <p
                                    key={index}
                                    data-missing
                                    tabIndex={-1}
                                    className="rounded-sm bg-warning-soft px-1 text-warning-ink ring-1 ring-warning-line"
                                >
                                    <span className="sr-only">Differs from the agreement: </span>
                                    {line.text}
                                </p>
                            ) : (
                                <p key={index}>{line.text}</p>
                            ),
                        )}
                </div>
            )}
        </section>
    );
}

function nameOf(section: Section) {
    if (section.reference) return section.reference;
    if (section.kind === 'title') return 'Title';
    if (section.kind === 'table') return 'Table';
    return section.heading ?? `“${section.text.split(/\s+/).slice(0, 4).join(' ')}…”`;
}

/** (ai) Letters and digits only: spacing, quotation marks, dashes and capitals aren't conversion errors. */
const letters = (text: string) =>
    text
        .normalize('NFKC')
        .toLowerCase()
        .replace(/[^\p{L}\p{N}]/gu, '');

/** (ai) A clause's own number, which the agreement numbers for itself. */
const NUMBER = /^(?:(?:(?:section|article|clause)\s+)?\d{1,3}(?:\.\d{1,3})*[.)]?|\([a-z]{1,5}\)|[a-z][.)])\s+/i;

/**
 * (ai) Finds each line of the original in the agreement, longest first, using up the text it matches: a word said
 * twice in the original has to be there twice, and what's left over at the end isn't in the original.
 */
function compare(lines: OriginalLine[], sections: Section[]) {
    const left = sections.map((section) =>
        letters(`${section.heading ? titled(section.heading) : ''} ${section.text}`),
    );
    const missing = new Set<number>();
    const find = (wanted: string) => {
        const where = left.findIndex((text) => text.includes(wanted));
        if (where >= 0) left[where] = left[where].replace(wanted, () => '\n');
        return where >= 0;
    };
    lines
        .map((line, index) => ({ index, margin: line.margin, text: line.text, size: letters(line.text).length }))
        .filter((line) => !line.margin && line.size > 0)
        .sort((a, b) => b.size - a.size)
        .forEach(({ index, text }) => {
            const bare = letters(text.replace(NUMBER, ''));
            if (!find(letters(text)) && !(bare && find(bare))) missing.add(index);
        });

    return { missing, extra: sections.filter((_, index) => left[index].replaceAll('\n', '') !== '') };
}
