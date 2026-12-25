import { useState } from 'react';

import { Button, Page } from '../../../ui';
import { StartDialog } from './StartDialog';
import { TemplatePreview, type Preview } from './TemplatePreview';

/** (ai) A template on its own page (a shared link); from the list it opens in a slide-over instead. */
export default function TemplateShow({ preview }: { preview: Preview }) {
    const { template } = preview;
    const [starting, setStarting] = useState(false);

    return (
        <Page
            eyebrow={`Template · ${template.publisher}`}
            title={template.title}
            aside={<Button onClick={() => setStarting(true)}>Use this template…</Button>}
        >
            <TemplatePreview preview={preview} />
            <StartDialog
                slug={template.slug}
                title={template.title}
                open={starting}
                onClose={() => setStarting(false)}
            />
        </Page>
    );
}
