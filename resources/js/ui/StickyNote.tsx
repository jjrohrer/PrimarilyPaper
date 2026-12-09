import type { CSSProperties, ReactNode } from 'react';

/** (ai) A reviewer's note stuck beside the text, in the explainers' pictures. Click to highlight what it is about. */
export function StickyNote({
    chosen,
    onClick,
    style,
    className = '',
    children,
}: {
    chosen: boolean;
    onClick: () => void;
    style?: CSSProperties;
    className?: string;
    children: ReactNode;
}) {
    return (
        <button
            type="button"
            aria-pressed={chosen}
            onClick={onClick}
            style={style}
            className={`w-36 rotate-3 rounded-sm bg-warning-line p-2 text-left text-xs leading-snug text-warning-ink shadow-pop transition hover:-translate-y-0.5 motion-reduce:transition-none ${chosen ? 'ring-2 ring-warning-ink' : ''} ${className}`}
        >
            {children}
        </button>
    );
}
