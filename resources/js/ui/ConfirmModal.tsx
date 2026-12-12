import { type ReactNode } from 'react';

import { Button } from './Button';
import { Modal } from './Modal';

/**
 * (ai) "Are you sure?" in the app's own dialog, never the browser's confirm() box: a title, a sentence on what will
 * happen, Cancel, and the action named on its button. Focus starts on Cancel, so Enter alone doesn't destroy anything.
 */
export function ConfirmModal({
    open,
    title,
    children,
    confirm,
    danger = false,
    onConfirm,
    onCancel,
}: {
    open: boolean;
    title: string;
    children: ReactNode;
    /** (ai) The action, as the button says it: "Remove Change 2". */
    confirm: string;
    danger?: boolean;
    onConfirm: () => void;
    onCancel: () => void;
}) {
    return (
        <Modal open={open} onClose={onCancel} title={title}>
            <div className="text-sm text-ink-2">{children}</div>
            <div className="mt-6 flex justify-end gap-2">
                <Button variant="secondary" onClick={onCancel} data-autofocus>
                    Cancel
                </Button>
                <Button variant={danger ? 'danger' : undefined} onClick={onConfirm}>
                    {confirm}
                </Button>
            </div>
        </Modal>
    );
}
