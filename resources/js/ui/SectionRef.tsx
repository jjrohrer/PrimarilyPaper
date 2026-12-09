import { jumpTo } from './jumpTo';

const look =
    'cursor-pointer font-semibold whitespace-nowrap text-accent underline decoration-accent-line underline-offset-2 hover:text-accent-strong hover:decoration-accent';

/**
 * (ai) A reference to another clause, shown as a plain link (semibold, blue, solid underline: "this goes somewhere").
 * Clicking scrolls to the clause and pulses it. On paper it is plain words ("Section 2.1").
 */
export function SectionRef({
    target,
    label,
    onGo,
}: {
    target: string;
    label: string;
    onGo?: (target: string) => void;
}) {
    // (ai) `onGo` is for places that show the section somewhere else (the Changes list opens the Standard Terms).
    if (onGo) {
        return (
            <button
                type="button"
                onClick={(event) => {
                    event.stopPropagation();
                    onGo(target);
                }}
                className={look}
            >
                {label}
            </button>
        );
    }
    return (
        <a
            href={`#block-${target}`}
            onClick={(event) => {
                if (!document.getElementById(`block-${target}`)) return;
                event.preventDefault();
                jumpTo(target);
            }}
            className={look}
        >
            {label}
        </a>
    );
}
