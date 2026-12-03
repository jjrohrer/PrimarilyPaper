import { jumpTo } from './jumpTo';

/**
 * (ai) A reference to another clause, shown as a chip on screen. Clicking scrolls to the clause and flashes it.
 * On paper it is plain words ("Section 2.1").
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
            className="rounded bg-indigo-50 px-1 py-0.5 font-medium whitespace-nowrap text-indigo-800 ring-1 ring-indigo-200 hover:bg-indigo-100"
        >
            {label}
        </a>
    );
}
