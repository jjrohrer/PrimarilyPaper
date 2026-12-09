import { jumpTo } from './jumpTo';

/**
 * (ai) A reference to another clause, shown as a plain link (semibold, blue, solid underline: "this goes somewhere").
 * Clicking scrolls to the clause and pulses it. On paper it is plain words ("Section 2.1").
 */
export function SectionRef({ target, label }: { target: string; label: string }) {
    return (
        <a
            href={`#block-${target}`}
            onClick={(event) => {
                if (!document.getElementById(`block-${target}`)) return;
                event.preventDefault();
                jumpTo(target);
            }}
            className="font-semibold whitespace-nowrap text-accent underline decoration-accent-line underline-offset-2 hover:text-accent-strong hover:decoration-accent"
        >
            {label}
        </a>
    );
}
