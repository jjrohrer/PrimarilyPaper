import { usePage } from '@inertiajs/react';

import { LEGAL } from '../../../legal/details';
import { LegalPage } from '../../../legal/LegalPage';
import type { SharedProps } from '../../../ui';

/**
 * (ai) Privacy Policy. Describes what the app actually stores and shares (checked against the code on 2026-12-09):
 * keep it in step when that changes.
 */
export default function Privacy() {
    const { name } = usePage<SharedProps>().props;
    return (
        <LegalPage title="Privacy Policy">
            <section>
                <p>
                    This policy explains what personal information {LEGAL.company} collects through {name}, how it is
                    used and who receives it.
                </p>
            </section>
            <section>
                <h2>Information we collect</h2>
                <ul>
                    <li>
                        <strong>Account:</strong> name, email address and password (stored hashed), team memberships,
                        and access tokens you create.
                    </li>
                    <li>
                        <strong>Agreements:</strong> the text you write, versions, comments, suggestions and reviews,
                        with who made each change and when.
                    </li>
                    <li>
                        <strong>Signers and reviewers:</strong> name, email address, organization, title and notice
                        address entered by the sender; and, when someone signs, the typed name, time, IP address and
                        browser (user agent).
                    </li>
                    <li>
                        <strong>Connected AI tools:</strong> the authorization granted to each tool and which AI
                        proposed a change.
                    </li>
                    <li>
                        <strong>Technical:</strong> server logs and the cookies needed to keep you signed in and protect
                        forms. We do not use advertising or analytics cookies.
                    </li>
                </ul>
            </section>
            <section>
                <h2>How we use it</h2>
                <p>
                    To run the Service: to show agreements to the people you share them with, send review and signing
                    emails and reminders, record signatures, verify copies, secure accounts and prevent abuse. We do not
                    sell personal information.
                </p>
            </section>
            <section>
                <h2>Who receives it</h2>
                <ul>
                    <li>
                        <strong>Other parties to an agreement:</strong> every signer receives the signature record,
                        which includes each signer&apos;s name, email address, signing time, IP address and browser.
                    </li>
                    <li>
                        <strong>Anyone verifying a copy:</strong> the public verify page shows whether a fingerprint
                        matches a published version, when it was signed and how many signed. Signer email addresses
                        appear only masked, with a one-way hash that confirms an address someone already knows.
                        Agreement text is never shown.
                    </li>
                    <li>
                        <strong>Service providers:</strong> hosting (Laravel Cloud), email delivery (Amazon SES) and web
                        fonts (Bunny Fonts), only as needed to provide the Service.
                    </li>
                    <li>
                        <strong>AI tools you connect:</strong> the agreement text a tool reads is sent to that
                        tool&apos;s provider.
                    </li>
                    <li>When required by law.</li>
                </ul>
            </section>
            <section>
                <h2>Files you verify</h2>
                <p>
                    PDFs and text checked on the verify page are processed in your browser. Only fingerprints are sent
                    to us, not the file.
                </p>
            </section>
            <section>
                <h2>Retention</h2>
                <p>
                    Account and agreement data is kept while your account is open. Archived agreements are kept until
                    deleted. Signed agreements and signature records may be kept after an account closes, as evidence
                    for the parties.
                </p>
            </section>
            <section>
                <h2>Your choices</h2>
                <p>
                    You can update your profile in the Service. To request access to, correction of or deletion of your
                    information, email {LEGAL.email}. Some records, such as signature records shared with other parties,
                    may need to be kept.
                </p>
            </section>
            <section>
                <h2>Security</h2>
                <p>
                    Connections use HTTPS, passwords are hashed and signing links are unguessable. No system is
                    completely secure; report concerns to {LEGAL.email}.
                </p>
            </section>
            <section>
                <h2>Children</h2>
                <p>The Service is not intended for anyone under 18.</p>
            </section>
            <section>
                <h2>Changes</h2>
                <p>We may update this policy. The date above shows the latest version.</p>
            </section>
        </LegalPage>
    );
}
