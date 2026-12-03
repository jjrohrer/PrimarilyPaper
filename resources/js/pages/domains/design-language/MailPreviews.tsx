import { Card, Page } from '../../../ui';

interface Preview {
    slug: string;
    name: string;
    subject: string;
}

/** (ai) Every email the app sends, with sample data, each in a frame the width of a phone-to-desktop inbox. */
export default function MailPreviews({ previews }: { previews: Preview[] }) {
    return (
        <Page eyebrow="Admin · Design language" title="Emails">
            <p className="mb-6 text-sm text-stone-600">
                What each email looks like, with sample data. Nothing here is sent. Emails share one frame (header,
                footer) and are written like the app: short, plain words, one button.
            </p>
            <div className="space-y-8">
                {previews.map((preview) => (
                    <Card key={preview.slug} title={preview.name}>
                        <p className="mb-3 text-sm text-stone-600">
                            Subject: <span className="font-medium text-stone-900">{preview.subject}</span>
                        </p>
                        <iframe
                            title={preview.name}
                            src={`/admin/ui/mail/${preview.slug}`}
                            className="h-[780px] w-full rounded-md border border-stone-200 bg-white"
                        />
                    </Card>
                ))}
            </div>
        </Page>
    );
}
