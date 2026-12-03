import { useEffect, useRef, type ReactNode } from 'react';

/**
 * (ai) A form in a pop-up, over the page it edits: settings pages show their data read-only and open one of these
 * from an Edit button, so nothing is changed by accident. Built on <dialog>, so Esc closes it and focus stays inside.
 */
export function Modal({
    open,
    onClose,
    title,
    children,
}: {
    open: boolean;
    onClose: () => void;
    title: string;
    children: ReactNode;
}) {
    const dialog = useRef<HTMLDialogElement>(null);
    useEffect(() => {
        const element = dialog.current;
        if (!element) return;
        if (open && !element.open) {
            element.showModal();
            // (ai) <dialog> focuses its first focusable element (the close button); start in the first field instead.
            element.querySelector<HTMLElement>('input:not([type=hidden]), textarea, select')?.focus();
        }
        if (!open && element.open) element.close();
    }, [open]);

    return (
        <dialog
            ref={dialog}
            onClose={onClose}
            onClick={(event) => {
                if (event.target === dialog.current) onClose();
            }}
            className="m-auto w-full max-w-md rounded-lg border border-stone-300 bg-white p-0 text-stone-900 shadow-xl backdrop:bg-stone-900/30"
        >
            {open && (
                <div className="p-5">
                    <div className="mb-4 flex items-start justify-between gap-4">
                        <h2 className="text-lg font-semibold">{title}</h2>
                        <button
                            type="button"
                            aria-label="Close"
                            onClick={onClose}
                            className="rounded px-1 text-stone-500 hover:bg-stone-100 hover:text-stone-900"
                        >
                            ✕
                        </button>
                    </div>
                    {children}
                </div>
            )}
        </dialog>
    );
}

/** (ai) The footer of a form in a Modal: Cancel on the left of the main action, as in every dialog. */
export function ModalButtons({
    processing,
    onCancel,
    label,
}: {
    processing: boolean;
    onCancel: () => void;
    label: string;
}) {
    return (
        <div className="flex justify-end gap-2 pt-2">
            <button
                type="button"
                onClick={onCancel}
                className="rounded-md px-3 py-2 text-sm font-medium text-stone-700 hover:bg-stone-100"
            >
                Cancel
            </button>
            <button
                type="submit"
                disabled={processing}
                className="rounded-md bg-stone-900 px-3 py-2 text-sm font-medium text-white hover:bg-stone-700 disabled:opacity-50"
            >
                {processing ? 'Saving…' : label}
            </button>
        </div>
    );
}
