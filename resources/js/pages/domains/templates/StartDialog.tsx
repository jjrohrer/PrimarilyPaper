import { Form } from '@inertiajs/react';

import { Modal, ModalButtons, TextField } from '../../../ui';

/** (ai) Names the new agreement before it's created from a template (or blank), then opens it in the editor. */
export function StartDialog({
    slug,
    title,
    open,
    onClose,
}: {
    slug: string;
    title: string;
    open: boolean;
    onClose: () => void;
}) {
    return (
        <Modal open={open} onClose={onClose} title={slug === 'blank' ? 'New blank agreement' : `Start from ${title}`}>
            <Form action={`/templates/${slug}/agreements`} method="post" className="space-y-4">
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label="Name"
                            name="name"
                            defaultValue={slug === 'blank' ? '' : title}
                            placeholder="Other party – NDA (e.g. Globex – NDA)"
                            required
                            error={errors.name}
                        />
                        <p className="text-xs text-stone-500">
                            It goes into your current team, and opens in the editor. Nothing is shared until you invite
                            people or publish.
                        </p>
                        <ModalButtons processing={processing} onCancel={onClose} label="Create agreement" />
                    </>
                )}
            </Form>
        </Modal>
    );
}
