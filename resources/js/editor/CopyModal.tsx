import { Form } from '@inertiajs/react';

import { Modal, ModalButtons, TextField } from '../ui';

/**
 * (ai) Starts a new agreement as a copy of this one (the next contract with the same client). The copy keeps the
 * engagement and remembers its source, so the two can be compared.
 */
export function CopyModal({
    agreement,
    open,
    onClose,
}: {
    agreement: { id: string; title: string } | null;
    open: boolean;
    onClose: () => void;
}) {
    return (
        <Modal open={open} onClose={onClose} title="Start a new agreement from this">
            {agreement && (
                <Form
                    action={`/agreements/${agreement.id}/copies`}
                    method="post"
                    onSuccess={onClose}
                    className="space-y-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <p className="text-sm text-ink-2">
                                Copies the newest published version of “{agreement.title}” into a new agreement in the
                                same engagement. The original stays as it is.
                            </p>
                            <TextField
                                label="Name of the new agreement"
                                name="name"
                                defaultValue={agreement.title}
                                hint="How it's listed. The text is copied unchanged, title line included."
                                required
                                error={errors.name}
                            />
                            <ModalButtons processing={processing} onCancel={onClose} label="Start" />
                        </>
                    )}
                </Form>
            )}
        </Modal>
    );
}
