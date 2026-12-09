import { SectionRef } from './SectionRef';
import type { Section } from './types';

/** (ai) A clause as it reads on screen: its number, heading and text, with references as links. A Cover Page field
 * reads "Name: value". */
/** (ai) Keep in step with `CHANGES_INTRO` in `src/domains/documents/blocks.rs`: it is part of the hashed text. */
export const CHANGES_INTRO =
    'Changes. Where they conflict, these Changes control over the Cover Page and the Standard Terms.';

export function ClauseText({ section }: { section: Section }) {
    if (section.kind === 'title') {
        return <h2 className="text-lg font-semibold">{section.text}</h2>;
    }

    if (section.kind === 'field') {
        return (
            <p id={`block-${section.id}`} className="scroll-mt-6 leading-relaxed">
                <span className="mr-1 font-semibold">{section.heading}:</span>
                {section.text || <span className="text-warning-ink">not filled in</span>}
            </p>
        );
    }

    if (section.kind === 'change' && section.amends) {
        const effect = { replaces: 'replaces', adds_to: 'adds to', removes: 'removes' }[section.amends.effect];
        return (
            <>
                {/* (ai) The signed text introduces the Changes with this sentence (CHANGES_INTRO in blocks.rs). */}
                {section.label === 'Change 1' && <p className="leading-relaxed">{CHANGES_INTRO}</p>}
                <p id={`block-${section.id}`} className="scroll-mt-6 leading-relaxed">
                    <span className="mr-1 font-semibold">{section.label}</span>(<span>{effect} </span>
                    <SectionRef target={section.amends.target} label={section.amends.reference} />
                    ). {section.text}
                </p>
            </>
        );
    }

    return (
        <p id={`block-${section.id}`} className="scroll-mt-6 leading-relaxed">
            {section.label && <span className="mr-2 font-semibold tabular-nums">{section.label}</span>}
            {section.heading && <span className="mr-1 font-semibold">{section.heading}.</span>}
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
