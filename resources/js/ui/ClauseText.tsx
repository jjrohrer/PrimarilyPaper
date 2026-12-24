import { SectionRef } from './SectionRef';
import { AgreementTable } from './AgreementTable';
import { titled } from './titled';
import type { Section } from './types';

/** (ai) A clause as it reads on screen: its number, heading and text, with references as links. A Cover Page field
 * reads "Name: value". */
/** (ai) Keep in step with `CHANGES_INTRO` in `src/domains/documents/blocks.rs`: it is part of the hashed text. */
export const CHANGES_INTRO =
    'Changes. Where they conflict, these Changes control over the Cover Page and the Standard Terms.';

/**
 * (ai) `titleLevel` is the heading level of the agreement's title on this page: 2 where the page's h1 is something
 * else, 1 on the printout where the title is the h1. Sections sit one level per depth below it (A11Y-10, A11Y-24).
 */
/**
 * (ai) "Removed by Change 3" beside a standard section a Change amends, linking to it, so the body never reads as if
 * the section still applies as printed (lawyer round 4, item 6). A note on the page, not part of the agreement text.
 */
function AmendedBy({ section }: { section: Section }) {
    if (!section.amended_by?.length) return null;
    const verb = { replaces: 'Replaced by', adds_to: 'Added to by', removes: 'Removed by' };
    return (
        <>
            {section.amended_by.map((by) => (
                <a
                    key={by.change_id}
                    href={`#block-${by.change_id}`}
                    className="mr-1 inline-block rounded-sm bg-warning-soft px-1.5 text-xs font-medium text-warning-ink no-underline ring-1 ring-warning-line hover:underline"
                >
                    {verb[by.effect]} {by.label}
                </a>
            ))}{' '}
        </>
    );
}

/**
 * (ai) A section's words with its references as links. On standard terms that includes a "Section 5" typed into a
 * Cover Page field or a Change, which the server recognised (ED-19): it looks like a reference because it is one.
 */
function Spans({ section }: { section: Section }) {
    if (!section.spans?.length) return <>{section.text}</>;
    return (
        <>
            {section.spans.map((span, index) =>
                span.type === 'ref' ? (
                    <SectionRef key={index} target={span.target} label={span.label} />
                ) : (
                    <span key={index}>{span.text}</span>
                ),
            )}
        </>
    );
}

export function ClauseText({ section, titleLevel = 2 }: { section: Section; titleLevel?: number }) {
    if (section.kind === 'title') {
        return <h2 className="text-lg font-semibold">{section.text}</h2>;
    }

    if (section.kind === 'table') {
        return (
            <div id={`block-${section.id}`} className="scroll-mt-6">
                <AgreementTable text={section.text} />
            </div>
        );
    }

    if (section.kind === 'field') {
        return (
            <p id={`block-${section.id}`} className="scroll-mt-6 leading-relaxed wrap-anywhere">
                <span className="mr-1 font-semibold">{section.heading}:</span>
                {section.text ? <Spans section={section} /> : <span className="text-warning-ink">not filled in</span>}
            </p>
        );
    }

    if (section.kind === 'change' && section.amends) {
        const effect = { replaces: 'replaces', adds_to: 'adds to', removes: 'removes' }[section.amends.effect];
        return (
            <>
                {/* (ai) The signed text introduces the Changes with this sentence (CHANGES_INTRO in blocks.rs). */}
                {section.label === 'Change 1' && (
                    // (ai) Same words as the signed text; "Changes." set bold like every other section heading.
                    <p className="mb-3 leading-relaxed">
                        <span className="font-semibold">Changes.</span> {CHANGES_INTRO.slice('Changes. '.length)}
                    </p>
                )}
                <p id={`block-${section.id}`} className="scroll-mt-6 leading-relaxed wrap-anywhere">
                    <span className="font-semibold">{section.label}</span> (<span>{effect} </span>
                    <SectionRef target={section.amends.target} label={section.amends.reference} />
                    ). <Spans section={section} />
                </p>
            </>
        );
    }

    return (
        <p id={`block-${section.id}`} className="scroll-mt-6 leading-relaxed wrap-anywhere">
            {/* (ai) A titled section is a heading for screen readers (jump section by section), though it still reads
                as inline bold; real spaces keep "1. Introduction. This…" from running together (A11Y-10). */}
            {section.heading ? (
                <span
                    role="heading"
                    aria-level={Math.min(6, titleLevel + Math.max(1, section.depth))}
                    className="font-semibold tabular-nums"
                >
                    {/* (ai) One text node, so VoiceOver reads "1.3 User Accounts." in one go, not in pieces (A11Y-42). */}
                    {titled([section.label, section.heading].filter(Boolean).join(' '))}
                </span>
            ) : (
                section.label && <span className="mr-1 font-semibold tabular-nums">{section.label}</span>
            )}{' '}
            <AmendedBy section={section} />
            {section.spans.map((span, index) =>
                span.type === 'ref' ? (
                    <SectionRef key={index} target={span.target} label={span.label} />
                ) : (
                    <span key={index}>{span.text}</span>
                ),
            )}
        </p>
    );
}
