import { SectionRef } from './SectionRef';
import type { Section } from './types';

/** (ai) A clause as it reads on screen: its number, heading and text, with references as links. A Cover Page field
 * reads "Name: value". */
export function ClauseText({ section }: { section: Section }) {
    if (section.kind === 'title') {
        return <h2 className="text-xl font-semibold">{section.text}</h2>;
    }

    if (section.kind === 'field') {
        return (
            <p id={`block-${section.id}`} className="scroll-mt-6 leading-relaxed">
                <span className="mr-1 font-semibold">{section.heading}:</span>
                {section.text || <span className="text-amber-700">not filled in</span>}
            </p>
        );
    }

    if (section.kind === 'change' && section.amends) {
        const effect = { replaces: 'replaces', adds_to: 'adds to', removes: 'removes' }[section.amends.effect];
        return (
            <p id={`block-${section.id}`} className="scroll-mt-6 leading-relaxed">
                <span className="mr-1 font-semibold">{section.label}</span>(<span>{effect} </span>
                <SectionRef target={section.amends.target} label={section.amends.reference} />
                ). {section.text}
            </p>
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
