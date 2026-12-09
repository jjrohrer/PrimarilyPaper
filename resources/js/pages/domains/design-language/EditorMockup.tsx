import { useState } from 'react';

import { AgreementEditor, ViewToggle, type Block, type View } from '../../../editor/AgreementEditor';
import { Page } from '../../../ui';

/**
 * (ai) The block editor on the sample agreement with nothing saved: a place to try interaction changes before they
 * reach the real editor (`/agreements/{id}/edit`), which is the same component with persistence.
 */
export default function EditorMockup({ blocks }: { blocks: Block[] }) {
    const [view, setView] = useState<View>('editor');

    return (
        <Page
            eyebrow="Admin · Design language · Mockup"
            title="Block editor"
            aside={<ViewToggle view={view} setView={setView} />}
        >
            <p className="mb-4 rounded-md bg-warning-soft px-3 py-2 text-sm text-warning-ink ring-1 ring-warning-line">
                Mockup: nothing is saved. Hover a clause for its handle (⋮⋮) and its version (v2) for its history. Click
                text to edit it in place; Enter there starts a new clause (or splits it at the cursor), ⌘Enter saves.
                Click a heading to rename it, or use “Add heading”. Type <code className="font-mono">@</code> or{' '}
                <code className="font-mono">{'{{'}</code> to reference another section. Drag ⋮⋮ to move a section (its
                menu lists the keyboard shortcuts). Click a defined term to see its definition; click a section number
                to jump to it. ⌘Z undoes. Without a mouse: ↑↓ select a section, Enter edits, Esc steps out, and ↑↓ at
                the edge of a clause move to the next one.
            </p>
            <AgreementEditor blocks={blocks} view={view} resetTo={blocks} />
        </Page>
    );
}
