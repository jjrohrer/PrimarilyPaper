import { Link, usePage } from '@inertiajs/react';

import { LEGAL } from '../../../legal/details';
import { LegalPage } from '../../../legal/LegalPage';
import type { SharedProps } from '../../../ui';

/** (ai) Terms of Service. A draft for legal review: placeholders come from `legal/details.ts`. */
export default function Terms() {
    const { name } = usePage<SharedProps>().props;
    return (
        <LegalPage title="Terms of Service">
            <section>
                <h2>1. Agreement</h2>
                <p>
                    These terms govern your use of {name} (the &ldquo;Service&rdquo;), operated by {LEGAL.company}{' '}
                    (&ldquo;we&rdquo;, &ldquo;us&rdquo;). By creating an account, or by reviewing or signing an
                    agreement through the Service, you accept these terms.
                </p>
            </section>
            <section>
                <h2>2. The Service</h2>
                <p>
                    The Service lets you prepare agreements from standard templates, share them for review, collect
                    electronic signatures and verify copies. It is a prototype: features may change or be withdrawn, and
                    it may be unavailable at times.
                </p>
            </section>
            <section>
                <h2>3. Not legal advice</h2>
                <p>
                    We are not a law firm and do not provide legal advice. Templates, suggestions and AI reviews are
                    provided for convenience. You are responsible for whether an agreement suits your situation and is
                    enforceable where you are. Consider having counsel review agreements that matter to you.
                </p>
            </section>
            <section>
                <h2>4. Accounts and teams</h2>
                <ul>
                    <li>Provide accurate information and keep your password and access tokens secure.</li>
                    <li>You are responsible for activity under your account and for the members you add to a team.</li>
                    <li>Team owners control the team&apos;s agreements and membership.</li>
                </ul>
            </section>
            <section>
                <h2>5. Your content</h2>
                <p>
                    You keep all rights in the agreements and other content you create. You grant us a license to store,
                    process, display and transmit that content as needed to run the Service, including sending it to the
                    people you invite to review or sign.
                </p>
                <p>
                    Templates from Common Paper are licensed under CC BY 4.0. Their attribution must stay in agreements
                    made from them.
                </p>
            </section>
            <section>
                <h2>6. Electronic signatures</h2>
                <ul>
                    <li>
                        Before signing, each signer consents to signing electronically. A typed name, with the time, IP
                        address and browser of the signer, is recorded in a signature record that every signer receives.
                    </li>
                    <li>
                        Only a published, fixed version can be signed. A signed version stays in effect until all
                        parties sign a newer one.
                    </li>
                    <li>
                        You are responsible for confirming that the people you send an agreement to are authorized to
                        sign it.
                    </li>
                </ul>
            </section>
            <section>
                <h2>7. Verification</h2>
                <p>
                    Fingerprints (SHA-256) show whether a copy&apos;s text matches a version published on the Service. A
                    matching fingerprint does not by itself prove who a signer is.
                </p>
            </section>
            <section>
                <h2>8. AI tools</h2>
                <p>
                    You may connect AI tools to the Service. The tool&apos;s provider receives the agreement text the
                    tool reads, under that provider&apos;s terms. AI tools can propose changes but cannot publish or
                    accept them; a person on your team decides.
                </p>
            </section>
            <section>
                <h2>9. Acceptable use</h2>
                <p>
                    Do not use the Service to break the law, to impersonate anyone, to send unsolicited messages, or to
                    interfere with the Service or other users.
                </p>
            </section>
            <section>
                <h2>10. Disclaimers and limitation of liability</h2>
                <p>
                    The Service is provided &ldquo;as is&rdquo; without warranties of any kind. To the extent the law
                    allows, we are not liable for indirect or consequential damages, or for lost profits or data, and
                    our total liability is limited to the amount you paid us in the twelve months before the claim.
                </p>
            </section>
            <section>
                <h2>11. Ending your use</h2>
                <p>
                    You may stop using the Service at any time. We may suspend or close accounts that break these terms.
                    Signed agreements and their signature records may be kept as evidence for the parties.
                </p>
            </section>
            <section>
                <h2>12. Changes</h2>
                <p>
                    We may update these terms. The date above shows the latest version. Material changes will be
                    announced in the Service before they take effect.
                </p>
            </section>
            <section>
                <h2>13. Governing law</h2>
                <p>These terms are governed by the laws of {LEGAL.governingLaw}.</p>
            </section>
            <section>
                <h2>14. Contact</h2>
                <p>
                    {LEGAL.email} ·{' '}
                    <Link href="/contact" className="underline">
                        Contact
                    </Link>
                </p>
            </section>
        </LegalPage>
    );
}
