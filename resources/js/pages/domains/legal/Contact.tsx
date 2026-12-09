import { Link } from '@inertiajs/react';

import { CopyBox } from '../../../ui';
import { LEGAL } from '../../../legal/details';
import { LegalPage } from '../../../legal/LegalPage';

/** (ai) Contact: one address for support, privacy and legal questions until JJ sets up more. */
export default function Contact() {
    return (
        <LegalPage title="Contact">
            <section>
                <h2>Email</h2>
                <div className="max-w-md">
                    <CopyBox text={LEGAL.email} />
                </div>
                <p className="mt-2">For support, privacy requests and legal notices.</p>
            </section>
            <section>
                <h2>Operator</h2>
                <p>{LEGAL.company}</p>
            </section>
            <section>
                <h2>Verifying an agreement</h2>
                <p>
                    To check a copy you received, use{' '}
                    <Link href="/verify" className="underline">
                        Verify a copy
                    </Link>
                    . No account is required.
                </p>
            </section>
        </LegalPage>
    );
}
