import { useEffect, useId, useRef, type ReactNode } from 'react';

/**
 * (ai) A form in a pop-up, over the page it edits: settings pages show their data read-only and open one of these
 * from an Edit button, so nothing is changed by accident. Built on <dialog>, so Esc closes it and focus stays inside.
 */
export function Modal({
    open,
    onClose,
    title,
    description,
    children,
}: {
    open: boolean;
    onClose: () => void;
    title: string;
    /** (ai) What the dialog is about, read out with its name when it opens (A11Y-47). */
    description?: ReactNode;
    children: ReactNode;
}) {
    const dialog = useRef<HTMLDialogElement>(null);
    const heading = useId();
    const about = useId();
    useEffect(() => {
        const element = dialog.current;
        if (!element) return;
        if (open && !element.open) {
            element.showModal();
            // (ai) <dialog> focuses its first focusable element (the close button); start in the first field instead, or
            // on whatever the content marks with data-autofocus (Cancel, in a confirmation).
            (
                element.querySelector<HTMLElement>('[data-autofocus]') ??
                element.querySelector<HTMLElement>('input:not([type=hidden]), textarea, select')
            )?.focus();
        }
        if (!open && element.open) element.close();
    }, [open]);
    // (ai) VoiceOver with Chrome doesn't read a dialog's description once focus is on a button inside, so the action
    // marked data-describe carries it too (A11Y-47).
    useEffect(() => {
        if (!open || !description) return;
        dialog.current
            ?.querySelectorAll<HTMLElement>('[data-describe]')
            .forEach((action) => action.setAttribute('aria-describedby', about));
    }, [open, description, about]);

    return (
        <dialog
            ref={dialog}
            aria-labelledby={heading}
            aria-describedby={description ? about : undefined}
            onClose={onClose}
            onClick={(event) => {
                if (event.target === dialog.current) onClose();
            }}
            className="m-auto w-full max-w-md rounded-lg border border-line bg-surface p-0 text-ink shadow-modal backdrop:bg-ink/30"
        >
            {open && (
                <div className="p-5">
                    <div className="mb-4 flex items-start justify-between gap-4">
                        <h2 id={heading} className="text-lg font-semibold">
                            {title}
                        </h2>
                        <button
                            type="button"
                            aria-label="Close"
                            onClick={onClose}
                            className="inline-flex min-h-6 min-w-6 items-center justify-center rounded-sm text-ink-3 hover:bg-surface-muted hover:text-ink"
                        >
                            ✕
                        </button>
                    </div>
                    {description && (
                        <div id={about} className="mb-3 text-sm text-ink-2">
                            {description}
                        </div>
                    )}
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
                className="rounded-md px-3 py-2 text-sm font-medium text-ink-2 hover:bg-surface-muted"
            >
                Cancel
            </button>
            <button
                type="submit"
                disabled={processing}
                className="rounded-md bg-action px-3 py-2 text-sm font-medium text-on-action hover:bg-action-hover disabled:opacity-50"
            >
                {processing ? 'Saving…' : label}
            </button>
        </div>
    );
}
