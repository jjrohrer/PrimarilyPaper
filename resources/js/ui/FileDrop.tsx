import { useId, useState } from 'react';
import type { ReactNode } from 'react';

/**
 * (ai) A dashed area to drop a file on, or click to choose one. `onFile` gets the file; nothing is uploaded unless the
 * caller does so. `accept` is passed to the file picker (".pdf,application/pdf").
 */
export function FileDrop({
    accept,
    onFile,
    children,
}: {
    accept?: string;
    onFile: (file: File) => void;
    children: ReactNode;
}) {
    const id = useId();
    const [over, setOver] = useState(false);

    return (
        <label
            htmlFor={id}
            onDragOver={(event) => {
                event.preventDefault();
                setOver(true);
            }}
            onDragLeave={() => setOver(false)}
            onDrop={(event) => {
                event.preventDefault();
                setOver(false);
                const file = event.dataTransfer.files[0];
                if (file) onFile(file);
            }}
            className={`flex cursor-pointer flex-col items-center justify-center gap-1 rounded-lg border-2 border-dashed px-4 py-8 text-center text-sm transition-colors has-focus-visible:ring-2 has-focus-visible:ring-accent has-focus-visible:ring-offset-2 ${
                over ? 'border-ink-3 bg-surface-muted' : 'border-line-strong bg-surface hover:border-ink-3'
            }`}
        >
            {children}
            <input
                id={id}
                type="file"
                accept={accept}
                className="sr-only"
                onChange={(event) => {
                    const file = event.target.files?.[0];
                    if (file) onFile(file);
                    event.target.value = '';
                }}
            />
        </label>
    );
}
