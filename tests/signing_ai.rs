//! (ai) Signing: a published version goes out for signature, each signer signs through their emailed link, and the
//! last signature sends everyone the signed text.

use app::domains::documents::blocks::{Block, Span};
use app::domains::signing;
use app::domains::signing::mail::{SignatureReminderEmail, SignatureRequestEmail, SignedCopyEmail};
use app::domains::{documents, inbox, teams};
use app::models::User;
use laravel::mail;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

struct Started {
    user: User,
    team: Uuid,
    id: Uuid,
}

async fn start_nda(app: &Application, publish: bool) -> laravel::Result<Started> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    app.post("/templates/common-paper-mutual-nda/agreements")
        .acting_as(&user)
        .form([("name", "Acme NDA")])
        .await
        .assert_redirect();
    let id = documents::status::list_for_team(team.id).await?[0].id;
    let started = Started {
        user,
        team: team.id,
        id,
    };
    if publish {
        fill(app, &started, "cover-party-1", "Acme, Inc.").await?;
        publish_minor(app, &started).await?;
    }

    Ok(started)
}

async fn fill(app: &Application, started: &Started, field: &str, value: &str) -> laravel::Result<()> {
    let view = documents::status::current_in_team(started.team, started.id)
        .await?
        .unwrap();
    let mut tree: Vec<Block> = documents::status::blocks_at(view.version_id).await?.unwrap();
    tree.iter_mut().find(|block| block.id == field).unwrap().content = vec![Span::Text { text: value.into() }];
    app.post(format!("/agreements/{}/drafts", started.id))
        .acting_as(&started.user)
        .json(json!({
            "base_version_id": view.version_id,
            "blocks": serde_json::to_string(&tree).unwrap(),
            "summary": format!("Filled in {field}"),
        }))
        .await
        .assert_redirect();

    Ok(())
}

async fn publish_minor(app: &Application, started: &Started) -> laravel::Result<()> {
    app.post(format!("/agreements/{}/versions", started.id))
        .acting_as(&started.user)
        .form([("bump", "minor")])
        .await
        .assert_redirect();

    Ok(())
}

async fn send(app: &Application, started: &Started) -> laravel::testing::TestResponse {
    app.post(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .from(&format!("/agreements/{}/signatures", started.id))
        .form([
            ("signers[0][party]", "Party 1"),
            ("signers[0][organization]", "Acme, Inc."),
            ("signers[0][name]", "Sam Rivera"),
            ("signers[0][email]", "sam@acme.test"),
            ("signers[1][party]", "Party 2"),
            ("signers[1][organization]", "Globex"),
            ("signers[1][name]", "Alex Kim"),
            ("signers[1][email]", "Alex@Globex.test"),
        ])
        .await
}

/// (ai) The newest request's id and its two signers' ids, from the sender's signing page.
async fn ids(app: &Application, started: &Started) -> (String, [String; 2]) {
    let page = app
        .get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia();
    let at = |path: &str| page.prop(path).and_then(|id| id.as_str()).unwrap().to_string();

    (
        at("signing.requests.0.id"),
        [
            at("signing.requests.0.signers.0.id"),
            at("signing.requests.0.signers.1.id"),
        ],
    )
}

fn token_of(url: &str) -> String {
    url.rsplit('/').next().unwrap().to_string()
}

#[laravel::test]
async fn everyone_signs_the_published_version_and_gets_the_signed_text(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app, true).await?;
    let published = documents::status::published_in_team(started.team, started.id)
        .await?
        .unwrap();

    let page = app
        .get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia();
    page.component("domains/signing/Index")
        .equals("signing.sendable.version", "1.0")
        .equals("signing.sendable.parties.0.party", "Party 1")
        .equals("signing.sendable.parties.0.organization", "Acme, Inc.")
        .equals("signing.sendable.parties.1.organization", json!(null));

    send(&app, &started).await.assert_session_has(
        "status",
        "Sent for signature. Each signer has an email with their link.",
    );
    send(&app, &started).await.assert_session_has(
        "status",
        "This agreement is already out for signature. Cancel that request to send a new one.",
    );

    let invitations = mail.queued::<SignatureRequestEmail>();
    assert_eq!(
        invitations.len(),
        2,
        "one email per signer, and none for the refused second send"
    );
    assert_eq!(invitations[0].mailable().hash, published.content_hash);
    let sam = token_of(&invitations[0].mailable().url);
    let alex = token_of(&invitations[1].mailable().url);

    app.get(format!("/sign/{sam}"))
        .await
        .assert_inertia()
        .component("domains/signing/Sign")
        .equals("signing.me.name", "Sam Rivera")
        .equals("signing.me.email", json!(null))
        .equals("signing.fingerprint.hash", published.content_hash.as_str())
        .equals("signing.state", "open")
        .equals("signing.me.state", "viewed");
    app.get("/sign/not-a-real-token").await.assert_not_found();

    // (ai) No consent, no signature.
    app.post(format!("/sign/{sam}"))
        .from(&format!("/sign/{sam}"))
        .form([("name", "Sam Rivera")])
        .await
        .assert_redirect_back_with_errors(&["consent"]);
    app.post(format!("/sign/{sam}"))
        .form([("name", "Sam Rivera"), ("consent", "1")])
        .await
        .assert_redirect();
    app.post(format!("/sign/{sam}"))
        .form([("name", "Sam Rivera"), ("consent", "1")])
        .await
        .assert_session_has("status", "You have already signed this agreement.");
    assert!(
        mail.queued::<SignedCopyEmail>().is_empty(),
        "not everyone has signed yet"
    );

    let page = app
        .get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia();
    page.equals("signing.requests.0.state", "open")
        .equals("signing.requests.0.signers.0.state", "signed")
        .equals("signing.requests.0.signers.1.state", "waiting")
        .equals("signing.requests.0.signers.1.email", "alex@globex.test");
    // (ai) Before everyone has signed, the text to sign prints and downloads, without signatures (a lawyer asked).
    app.get(format!("/sign/{sam}/printout"))
        .await
        .assert_inertia()
        .equals("printout.signed", json!(null))
        .has_count("printout.pending", 2);
    app.get(format!("/sign/{sam}/pdf")).await.assert_ok();
    app.get(format!("/sign/{sam}/files/text")).await.assert_ok();
    app.get(format!("/sign/{sam}/files/record")).await.assert_not_found();

    app.post(format!("/sign/{alex}"))
        .form([("name", "Alex Kim"), ("consent", "on")])
        .await
        .assert_redirect();

    let copies = mail.queued::<SignedCopyEmail>();
    assert_eq!(copies.len(), 3, "both signers and the sender");
    assert_eq!(copies[0].mailable().hash, published.content_hash);
    assert_eq!(copies[0].mailable().file_name, "Acme NDA v1.0.txt");
    assert!(copies[0].mailable().signatures[1].starts_with("Alex Kim for Party 2 (Globex), "));

    let page = app
        .get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia();
    page.equals("signing.requests.0.state", "completed");
    let request = page
        .prop("signing.requests.0.id")
        .and_then(|id| id.as_str())
        .unwrap()
        .to_string();

    // (ai) The signed copy: the text, the signature block and both files.
    let base = format!("/agreements/{}/signatures/{request}", started.id);
    app.get(&base)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .component("domains/signing/Show")
        .equals("copy.state", "completed")
        .equals("copy.signers.1.signed_name", "Alex Kim")
        .equals("copy.files.record_name", "Acme NDA v1.0 signatures.txt")
        .equals("copy.files.text_url", format!("{base}/files/text").as_str());
    let text = app
        .get(format!("{base}/files/text"))
        .acting_as(&started.user)
        .await
        .assert_ok()
        .text();
    assert_eq!(
        app::domains::hashing::sha256(&text),
        published.content_hash,
        "shasum of the file is the hash"
    );
    // (ai) The seal chain: one seal per signer, in the order they signed, each folding the one before; the last is
    // the signed fingerprint, which the public verify page lists too.
    let copy = app.get(&base).acting_as(&started.user).await;
    let copy = copy.assert_inertia();
    copy.has_count("copy.seals", 2);
    let seal = |path: &str| copy.prop(path).and_then(|value| value.as_str()).unwrap().to_string();
    let first_at = seal("copy.seals.0.signed_at");
    let second_at = seal("copy.seals.1.signed_at");
    assert!(first_at <= second_at, "in the order they signed");
    let expected = app::domains::signing::seals::chain(
        &published.content_hash,
        &[
            (&emails_in_signing_order(&copy, 0), &first_at),
            (&emails_in_signing_order(&copy, 1), &second_at),
        ],
    );
    assert_eq!(seal("copy.seals.0.seal"), expected[0].1);
    let signed_fingerprint = seal("copy.seals.1.seal");
    assert_eq!(signed_fingerprint, expected[1].1);
    // (ai) Anyone holding the hash sees that this version was signed by everyone, and its signature record's hash.
    app.get(format!("/verify/{}", published.content_hash))
        .await
        .assert_inertia()
        .equals("verify.matches.0.signatures.0.signers", 2)
        .equals("verify.matches.0.signatures.0.record_number", 1)
        .equals(
            "verify.matches.0.signatures.0.signed_fingerprint",
            signed_fingerprint.as_str(),
        );
    let record = app
        .get(format!("{base}/files/record"))
        .acting_as(&started.user)
        .await
        .assert_ok()
        .text();
    assert!(record.starts_with("SIGNATURE RECORD"), "{record}");
    assert!(record.contains(&format!("SHA-256:    {}", published.content_hash)));
    assert!(
        record.contains("2. Alex Kim, for Party 2 (Globex)\n   Signature:   /Alex Kim/"),
        "{record}"
    );
    assert!(record.contains("   Email:       alex@globex.test"));
    let from_link = app.get(format!("/sign/{alex}/files/record")).await.assert_ok().text();
    assert_eq!(from_link, record);
    app.get(format!("/sign/{alex}/files/nonsense")).await.assert_not_found();

    // (ai) The signed copy prints with its signature block and record, for the team and through a signer's link.
    let printed = app.get(format!("{base}/printout")).acting_as(&started.user).await;
    printed
        .assert_inertia()
        .component("domains/verification/Printout")
        .equals("printout.fingerprint.hash", published.content_hash.as_str())
        .has_count("printout.signed.signers", 2)
        .equals("printout.signed.signers.1.signed_name", "Alex Kim")
        .equals("printout.signed.record_number", 1)
        .equals("printout.text_url", format!("{base}/files/text").as_str());
    app.get(format!("/sign/{alex}/printout"))
        .await
        .assert_inertia()
        .equals("printout.signed.signers.0.email", json!(null))
        .equals("printout.text_url", format!("/sign/{alex}/files/text").as_str());
    // (ai) The signed copy as a PDF made on the server, for the team and through a signer's link.
    for (pdf, as_owner) in [(format!("{base}/pdf"), true), (format!("/sign/{alex}/pdf"), false)] {
        let request = app.get(&pdf);
        let response = if as_owner {
            request.acting_as(&started.user).await
        } else {
            request.await
        };
        response
            .assert_ok()
            .assert_header("content-type", "application/pdf")
            .assert_download("Acme NDA v1.0.pdf");
        let pdf = response.text();
        assert!(pdf.contains(&format!("sha256:{}", published.content_hash)));
        // (ai) The signature record is attached too, and its fingerprint stated beside the text's.
        let record_hash = &copies[0].mailable().record_hash;
        assert!(pdf.contains(&format!("record-sha256:{record_hash}")));
        assert!(pdf.contains("(Acme NDA v1.0 signatures.txt)"));
        assert!(pdf.contains("signed-sha256:"));
    }
    app.get(format!("{base}/printout")).await.assert_redirect();
    assert_eq!(copies[0].mailable().record_name, "Acme NDA v1.0 signatures.txt");
    app.get("/inbox")
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("items.0.title", "Everyone signed Acme NDA");

    Ok(())
}

#[laravel::test]
async fn only_a_published_version_goes_out_and_later_drafts_dont_change_it(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app, false).await?;
    send(&app, &started).await.assert_session_has(
        "status",
        "Publish a version first: only a published version can be sent for signature.",
    );

    publish_minor(&app, &started).await?;
    send(&app, &started).await.assert_redirect();
    fill(&app, &started, "cover-purpose", "Evaluating a partnership").await?;
    publish_minor(&app, &started).await?;

    let page = app
        .get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia();
    page.equals("signing.requests.0.version", "1.0")
        .equals("signing.requests.0.superseded_by", "1.1")
        .equals("signing.sendable.version", "1.1");

    // (ai) Another team can't see or withdraw it.
    let mut stranger = User::factory().create().await?;
    teams::ops::create_team(&mut stranger, "Theirs", true).await?;
    app.get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    let request = page
        .prop("signing.requests.0.id")
        .and_then(|id| id.as_str())
        .unwrap()
        .to_string();
    app.delete(format!("/agreements/{}/signatures/{request}", started.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.delete(format!("/agreements/{}/signatures/{request}", started.id))
        .acting_as(&started.user)
        .await
        .assert_redirect();

    let token = token_of(&mail.queued::<SignatureRequestEmail>()[0].mailable().url);
    app.post(format!("/sign/{token}"))
        .form([("name", "Sam Rivera"), ("consent", "1")])
        .await
        .assert_session_has("status", "This request is closed: the sender withdrew it.");

    Ok(())
}

#[laravel::test]
async fn declining_closes_the_request_and_tells_the_sender(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app, true).await?;
    send(&app, &started).await.assert_redirect();
    let invitations = mail.queued::<SignatureRequestEmail>();
    let alex = token_of(&invitations[1].mailable().url);
    let sam = token_of(&invitations[0].mailable().url);

    app.post(format!("/sign/{alex}/decline"))
        .form([("reason", "We need a longer term.")])
        .await
        .assert_session_has("status", "You declined to sign. The sender has been told.");
    app.post(format!("/sign/{sam}"))
        .form([("name", "Sam Rivera"), ("consent", "1")])
        .await
        .assert_session_has("status", "This request is closed: someone declined to sign.");

    app.get("/inbox")
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("items.0.title", "Alex Kim declined to sign Acme NDA")
        .equals("items.0.body", "“We need a longer term.”");
    app.get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("signing.requests.0.state", "declined")
        .equals("signing.requests.0.signers.1.decline_reason", "We need a longer term.");

    // (ai) A declined request no longer blocks sending again.
    send(&app, &started).await.assert_session_has(
        "status",
        "Sent for signature. Each signer has an email with their link.",
    );

    Ok(())
}

#[laravel::test]
async fn a_signer_with_an_account_signs_inside_the_app(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app, true).await?;
    let me = started.user.email.to_uppercase();
    app.post(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .form([
            ("signers[0][party]", "Party 1"),
            ("signers[0][name]", started.user.name.as_str()),
            ("signers[0][email]", me.as_str()),
            ("signers[1][party]", "Party 2"),
            ("signers[1][name]", "Alex Kim"),
            ("signers[1][email]", "alex@globex.test"),
        ])
        .await
        .assert_redirect();
    assert_eq!(
        mail.queued::<SignatureRequestEmail>().len(),
        2,
        "the email goes out too"
    );

    // (ai) The inbox note and the agreement list both lead to the signing page in the app.
    let inbox = app.get("/inbox").acting_as(&started.user).await.assert_inertia();
    inbox.equals("items.0.title", "Sign your copy of Acme NDA");
    let link = inbox
        .prop("items.0.link")
        .and_then(|link| link.as_str())
        .unwrap()
        .to_string();
    let list = app.get("/agreements").acting_as(&started.user).await.assert_inertia();
    list.equals(format!("signatures.{}.state", started.id).as_str(), "open")
        .equals("to_sign.0.title", "Acme NDA")
        .equals("to_sign.0.party", "");
    let signer = list
        .prop("to_sign.0.signer_id")
        .and_then(|id| id.as_str())
        .unwrap()
        .to_string();
    assert_eq!(link, format!("/signatures/{signer}"));
    app.get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("signing.requests.0.mine", signer.as_str());

    // (ai) Only the person it was sent to: a colleague on the same team gets nothing.
    let colleague = User::factory().create().await?;
    app.get(&link).acting_as(&colleague).await.assert_not_found();
    app.post(&link)
        .acting_as(&colleague)
        .form([("name", "Someone Else"), ("consent", "1")])
        .await
        .assert_not_found();

    app.get(&link)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .component("domains/signing/Sign")
        .equals("signing.action", link.as_str())
        .equals("signing.me.state", "viewed");
    app.post(&link)
        .acting_as(&started.user)
        .form([("name", started.user.name.as_str()), ("consent", "1")])
        .await
        .assert_session_has(
            "status",
            "Signed. You will receive the signed copy by email once all parties have signed.",
        );

    app.get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("signing.requests.0.mine", json!(null))
        .equals("signing.requests.0.signers.0.state", "signed");
    app.get("/agreements")
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("to_sign", json!([]));

    Ok(())
}

#[laravel::test]
async fn unsigned_signers_get_reminders_with_a_fresh_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app, true).await?;
    send(&app, &started).await.assert_redirect();
    let invitations = mail.queued::<SignatureRequestEmail>();
    let sam = token_of(&invitations[0].mailable().url);
    let old_alex = token_of(&invitations[1].mailable().url);
    let signatures = format!("/agreements/{}/signatures", started.id);
    let (request, [_, alex_id]) = ids(&app, &started).await;
    let remind_alex = format!("{signatures}/{request}/signers/{alex_id}/reminders");

    // (ai) Not within a day of the first email.
    app.post(&remind_alex)
        .acting_as(&started.user)
        .from(&signatures)
        .await
        .assert_session_has(
            "status",
            "Alex Kim was emailed in the last day. You can remind them once a day.",
        );
    let stranger = User::factory().create().await?;
    app.post(&remind_alex).acting_as(&stranger).await.assert_not_found();

    app.travel(25.hours());
    app.get(&signatures)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("signing.requests.0.signers.1.can_remind", true);
    app.post(&remind_alex)
        .acting_as(&started.user)
        .from(&signatures)
        .await
        .assert_session_has(
            "status",
            "Reminded Alex Kim. Their new link replaces the one in earlier emails.",
        );
    let reminders = mail.queued::<SignatureReminderEmail>();
    assert_eq!(reminders.len(), 1);
    let new_alex = token_of(&reminders[0].mailable().url);
    assert_ne!(new_alex, old_alex);
    app.get(format!("/sign/{old_alex}")).await.assert_not_found();
    app.get(format!("/sign/{new_alex}"))
        .await
        .assert_inertia()
        .equals("signing.me.name", "Alex Kim");
    app.get(&signatures)
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("signing.requests.0.signers.1.can_remind", false);

    // (ai) Sam signs; three days on, only Alex is reminded automatically, and only once per three days.
    app.post(format!("/sign/{sam}"))
        .form([("name", "Sam Rivera"), ("consent", "1")])
        .await
        .assert_redirect();
    signing::ops::send_due_reminders().await?;
    assert_eq!(
        mail.queued::<SignatureReminderEmail>().len(),
        1,
        "too soon after the last one"
    );
    app.travel(73.hours());
    signing::ops::send_due_reminders().await?;
    signing::ops::send_due_reminders().await?;
    let reminders = mail.queued::<SignatureReminderEmail>();
    assert_eq!(reminders.len(), 2);
    assert_eq!(reminders[1].mailable().party, "Party 2");

    let (_, [sam_id, _]) = ids(&app, &started).await;
    app.post(format!("{signatures}/{request}/signers/{sam_id}/reminders"))
        .acting_as(&started.user)
        .from(&signatures)
        .await
        .assert_session_has("status", "Sam Rivera has already signed or declined.");

    Ok(())
}

#[laravel::test]
async fn each_signature_record_names_the_one_before_it(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app, true).await?;
    for round in 0..2 {
        send(&app, &started).await.assert_redirect();
        let invitations = mail.queued::<SignatureRequestEmail>();
        for invitation in &invitations[round * 2..] {
            let token = token_of(&invitation.mailable().url);
            app.post(format!("/sign/{token}"))
                .form([("name", "Signed Name"), ("consent", "1")])
                .await
                .assert_redirect();
        }
    }

    let page = app
        .get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia();
    page.equals("signing.log.intact", true)
        .equals("signing.log.entries.0.number", 1)
        .equals("signing.log.entries.0.previous_record_hash", json!(null))
        .equals("signing.log.entries.1.number", 2);
    let at = |path: &str| page.prop(path).and_then(|value| value.as_str()).unwrap().to_string();
    let first_hash = at("signing.log.entries.0.record_hash");
    assert_eq!(at("signing.log.entries.1.previous_record_hash"), first_hash);
    let (first, second) = (
        at("signing.log.entries.0.request_id"),
        at("signing.log.entries.1.request_id"),
    );

    // (ai) The records people download are the logged ones: their shasum is the logged hash, and the second names
    // the first.
    let base = format!("/agreements/{}/signatures", started.id);
    let record = |id: String| {
        let app = &app;
        let user = &started.user;
        let url = format!("{base}/{id}/files/record");
        async move { app.get(url).acting_as(user).await.assert_ok().text() }
    };
    let first_record = record(first.clone()).await;
    assert_eq!(app::domains::hashing::sha256(&first_record), first_hash);
    assert!(
        first_record
            .contains("Record:     1 in this agreement's signing log\nPrevious:   none; this is the first record\n")
    );
    assert!(record(second).await.contains(&format!("Previous:   {first_hash}\n")));
    let copies = mail.queued::<SignedCopyEmail>();
    assert_eq!(
        copies.last().unwrap().mailable().record_hash,
        at("signing.log.entries.1.record_hash")
    );

    // (ai) Rewriting an earlier record breaks the log where it happened.
    laravel::db::table("signature_requests")
        .filter(laravel::db::col("id").eq(Uuid::parse_str(&first).unwrap()))
        .update(laravel::db::values! { record: "SIGNATURE RECORD\n\nsomething else" })
        .await?;
    app.get(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .await
        .assert_inertia()
        .equals("signing.log.intact", false)
        .equals(
            "signing.log.entries.0.problem",
            "This record has changed since it was sent.",
        )
        .equals("signing.log.entries.1.problem", json!(null));

    Ok(())
}

#[laravel::test]
async fn signers_with_accounts_hear_about_it_in_the_app(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let started = start_nda(&app, true).await?;
    let jordan = User::factory().create().await?;
    let alex = User::factory().create().await?;
    app.post(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .form([
            ("signers[0][party]", "Party 1"),
            ("signers[0][name]", jordan.name.as_str()),
            ("signers[0][email]", jordan.email.as_str()),
            ("signers[1][party]", "Party 2"),
            ("signers[1][name]", alex.name.as_str()),
            ("signers[1][email]", alex.email.as_str()),
        ])
        .await
        .assert_redirect();
    let please = |user: &User| {
        let user = user.clone();
        async move { inbox::status::recent(&user, 10).await.unwrap() }
    };
    let jordan_link = please(&jordan).await[0].link.clone().unwrap();
    let alex_link = please(&alex).await[0].link.clone().unwrap();

    // (ai) Signing files away that signer's "Please sign" note (it's done, so it leaves the inbox for Archived); the
    // other signer's stays.
    app.post(&jordan_link)
        .acting_as(&jordan)
        .form([("name", jordan.name.as_str()), ("consent", "1")])
        .await
        .assert_redirect();
    assert!(
        please(&jordan).await.is_empty(),
        "Please sign is filed away once they've signed"
    );
    let filed = inbox::status::archived(&jordan, 10).await?;
    assert!(filed.len() == 1 && filed[0].read);
    assert!(!please(&alex).await[0].read);

    app.post(&alex_link)
        .acting_as(&alex)
        .form([("name", alex.name.as_str()), ("consent", "1")])
        .await
        .assert_redirect();

    // (ai) Everyone signed: each signer gets a note leading to their own signed copy; the sender gets one note.
    for (signer, link) in [(&jordan, &jordan_link), (&alex, &alex_link)] {
        let notes = please(signer).await;
        assert_eq!(notes[0].title, "Everyone signed Acme NDA");
        assert_eq!(notes[0].link.as_deref(), Some(link.as_str()));
        assert!(!notes[0].read);
        assert_eq!(
            notes.len(),
            1,
            "only the news is left; the done to-do is under Archived"
        );
    }
    let sender_notes = please(&started.user).await;
    assert_eq!(
        sender_notes
            .iter()
            .filter(|note| note.title == "Everyone signed Acme NDA")
            .count(),
        1
    );

    Ok(())
}

/// (ai) The email of the signer whose seal is at `index`, from the team's copy (which shows emails).
fn emails_in_signing_order(copy: &laravel::inertia::AssertablePage, index: usize) -> String {
    let signer = copy
        .prop(&format!("copy.seals.{index}.signer_id"))
        .and_then(|id| id.as_str())
        .unwrap()
        .to_string();
    (0..2)
        .find(|each| copy.prop(&format!("copy.signers.{each}.id")).and_then(|id| id.as_str()) == Some(signer.as_str()))
        .and_then(|each| {
            copy.prop(&format!("copy.signers.{each}.email"))
                .and_then(|email| email.as_str())
        })
        .unwrap()
        .to_string()
}

#[laravel::test]
async fn someone_who_signs_up_later_finds_the_request_and_the_sender_can_fix_their_address(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app, true).await?;
    send(&app, &started).await.assert_redirect();
    let emailed = token_of(&mail.queued::<SignatureRequestEmail>()[1].mailable().url);

    // (ai) Alex has no account yet; signing up afterwards still puts the request in their inbox.
    let password = "correct-horse-battery-staple";
    app.post("/register")
        .form([
            ("name", "Alex Kim"),
            ("email", "alex@globex.test"),
            ("password", password),
            ("password_confirmation", password),
        ])
        .await
        .assert_redirect();
    let alex = User::first_where(User::email.eq("alex@globex.test")).await?.unwrap();
    let notes = inbox::status::recent(&alex, 10).await?;
    let note = notes.iter().find(|note| note.title == "Please sign Acme NDA").unwrap();
    assert_eq!(
        note.body.as_deref(),
        Some(format!("{} asks you to sign version 1.0 for Globex.", started.user.name).as_str())
    );

    // (ai) The sender fixes Alex's address: the fresh link goes to the new address, never to the sender, and the
    // old link stops working.
    let (request, [owner_id, alex_id]) = ids(&app, &started).await;
    let signatures = format!("/agreements/{}/signatures", started.id);
    let change = format!("{signatures}/{request}/signers/{alex_id}/emails");

    // (ai) A teammate who didn't send it can't move anyone's link: once one moved the owner's own slot to
    // themselves and signed as the owner.
    let teammate = User::factory().create().await?;
    teams::ops::invite(started.team, &started.user, &teammate.email, teams::TeamRole::Member).await?;
    app.post(format!("{signatures}/{request}/signers/{owner_id}/emails"))
        .acting_as(&teammate)
        .from(&signatures)
        .form([("email", teammate.email.as_str())])
        .await
        .assert_session_has(
            "status",
            format!(
                "Only {}, who sent this request, can change where a signer's link goes.",
                started.user.name
            )
            .as_str(),
        );
    assert_eq!(
        mail.queued::<SignatureRequestEmail>().len(),
        2,
        "nothing went to the teammate"
    );

    let response = app
        .post(&change)
        .acting_as(&started.user)
        .from(&signatures)
        .form([("email", "Alex.Kim@Globex.test")])
        .await;
    response.assert_session_has(
        "status",
        "Sent Alex Kim a fresh link at alex.kim@globex.test. The link at the old address no longer works.",
    );
    assert!(!response.text().contains("/sign/"), "the sender never sees a link");
    let sent = mail.queued::<SignatureRequestEmail>();
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[2].to()[0].email(), "alex.kim@globex.test");
    // (ai) The old address is told its link moved, by email and in its inbox.
    let moved = mail.queued::<signing::mail::SignerMovedEmail>();
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0].to()[0].email(), "alex@globex.test");
    assert!(
        inbox::status::recent(&alex, 10)
            .await?
            .iter()
            .any(|note| note.title == "Your signing link for Acme NDA was moved")
    );
    app.get(format!("/sign/{emailed}")).await.assert_not_found();
    let fresh = token_of(&sent[2].mailable().url);
    app.get(format!("/sign/{fresh}"))
        .await
        .assert_inertia()
        .equals("signing.me.name", "Alex Kim")
        .equals("signing.sent_by_me", false);
    let stranger = User::factory().create().await?;
    app.post(&change)
        .acting_as(&stranger)
        .form([("email", "x@example.com")])
        .await
        .assert_not_found();

    // (ai) Once they've signed, the address can't change.
    app.post(format!("/sign/{fresh}"))
        .form([("name", "Alex Kim"), ("consent", "1")])
        .await
        .assert_redirect();
    app.post(&change)
        .acting_as(&started.user)
        .from(&signatures)
        .form([("email", "elsewhere@globex.test")])
        .await
        .assert_session_has("status", "Alex Kim has already signed or declined.");

    Ok(())
}

#[laravel::test]
async fn the_last_signature_says_everyone_has_signed(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app, true).await?;
    send(&app, &started).await.assert_redirect();
    let links = mail.queued::<SignatureRequestEmail>();
    let (sam, alex) = (token_of(&links[0].mailable().url), token_of(&links[1].mailable().url));

    app.post(format!("/sign/{sam}"))
        .form([("name", "Sam Rivera"), ("consent", "1")])
        .await
        .assert_session_has(
            "status",
            "Signed. You will receive the signed copy by email once all parties have signed.",
        );
    app.post(format!("/sign/{alex}"))
        .form([("name", "Alex Kim"), ("consent", "1")])
        .await
        .assert_session_has(
            "status",
            "Signed. All parties have signed; the signed copy has been emailed to you.",
        );

    // (ai) From now on the editor and Versions say that edits make a new version that needs signing again.
    for page in ["edit", "versions"] {
        app.get(format!("/agreements/{}/{page}", started.id))
            .acting_as(&started.user)
            .await
            .assert_inertia()
            .equals("signed_version", "1.0");
    }

    Ok(())
}

#[laravel::test]
async fn signers_can_give_a_title_and_a_notice_address_and_the_record_states_the_assent(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let started = start_nda(&app, true).await?;
    app.post(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .form([
            // (ai) A party with no notice address field on the Cover Page: the address given here is used. (Where the
            // Cover Page has the field, it wins; see counterparty_ai.)
            ("signers[0][party]", "Guarantor"),
            ("signers[0][organization]", "Acme, Inc."),
            ("signers[0][name]", "Sam Rivera"),
            ("signers[0][email]", "sam@acme.test"),
            ("signers[0][title]", "CEO"),
            ("signers[0][notice_address]", "1 Main St\nSpringfield"),
            ("signers[1][party]", "Party 2"),
            ("signers[1][name]", "Alex Kim"),
            ("signers[1][email]", "alex@globex.test"),
        ])
        .await
        .assert_redirect();
    let links = mail.queued::<SignatureRequestEmail>();
    app.get(format!("/sign/{}", token_of(&links[1].mailable().url)))
        .await
        .assert_inertia()
        .equals("signing.signers.0.title", "CEO")
        .equals("signing.signers.0.notice_address", "1 Main St\nSpringfield")
        .equals("signing.signers.1.title", json!(null));
    for link in &links {
        app.post(format!("/sign/{}", token_of(&link.mailable().url)))
            .form([("name", "Signer"), ("consent", "1")])
            .await
            .assert_redirect();
    }
    let (request, _) = ids(&app, &started).await;
    let record = app
        .get(format!("/agreements/{}/signatures/{request}/files/record", started.id))
        .acting_as(&started.user)
        .await
        .assert_ok()
        .text();
    assert!(record.contains(
        "By signing, each person below agreed to enter into this agreement, version 1.0, as of its Effective Date."
    ));
    assert!(record.contains("   Title:       CEO\n"));
    assert!(record.contains("   Notices to:  1 Main St Springfield\n"));

    Ok(())
}

#[laravel::test]
async fn archiving_an_agreement_withdraws_its_open_signing_and_tells_the_signers(
    app: Application,
) -> laravel::Result<()> {
    // (ai) A shelved agreement mustn't stay signable, and its signers shouldn't keep an open "Please sign".
    let _mail = mail::fake();
    let started = start_nda(&app, true).await?;
    let alex = User::factory().create().await?;
    app.post(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .form([
            ("signers[0][party]", "Party 1"),
            ("signers[0][name]", alex.name.as_str()),
            ("signers[0][email]", alex.email.as_str()),
        ])
        .await
        .assert_redirect();
    let link = inbox::status::recent(&alex, 10).await?[0].link.clone().unwrap();

    app.post(format!("/agreements/{}/archive", started.id))
        .acting_as(&started.user)
        .await
        .assert_redirect();

    let notes = inbox::status::recent(&alex, 10).await?;
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].title.starts_with("Signing withdrawn"), "{notes:?}");
    assert_eq!(inbox::status::archived(&alex, 10).await?.len(), 1);
    app.post(&link)
        .acting_as(&alex)
        .form([("name", alex.name.as_str()), ("consent", "1")])
        .await
        .assert_redirect();
    assert!(
        inbox::status::recent(&alex, 10)
            .await?
            .iter()
            .all(|note| !note.title.starts_with("Everyone signed")),
        "a withdrawn request can't be signed"
    );

    Ok(())
}

#[laravel::test]
async fn an_unpublished_rename_doesnt_relabel_what_is_sent_for_signature(app: Application) -> laravel::Result<()> {
    // (ai) The tester renamed an agreement, didn't publish, and sent version 1.0 again: the signature then agreed to
    // the new name while the signed text carried the old one. A version is titled by its own text.
    let _mail = mail::fake();
    let started = start_nda(&app, true).await?;
    documents::ops::rename(
        started.team,
        started.id,
        &started.user,
        "Acme Confidentiality Agreement",
    )
    .await?
    .unwrap();
    let alex = User::factory().create().await?;
    app.post(format!("/agreements/{}/signatures", started.id))
        .acting_as(&started.user)
        .form([
            ("signers[0][party]", "Party 1"),
            ("signers[0][name]", alex.name.as_str()),
            ("signers[0][email]", alex.email.as_str()),
        ])
        .await
        .assert_redirect();
    let note = &inbox::status::recent(&alex, 10).await?[0];
    assert_eq!(note.title, "Please sign Acme NDA");

    Ok(())
}
