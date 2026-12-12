# Deploying to Laravel Cloud

<!-- (ai) Written from the framework's own guide (laravel-rust 0.1.4, docs/deployment.md) and this app's settings. -->

The app compiles to one binary, `example-app`. Cloud builds it from GitHub, runs the migrations once per deploy, and
serves it over HTTPS.

## 1. Create the application

1. In [Laravel Cloud](https://cloud.laravel.com), choose **New application**, connect GitHub, and pick
   `jjrohrer/PrimarilyPaper`, branch `main` (or `build/next` to try unmerged work), and a region.
2. **Resources → Database:** add a **Postgres** database and attach it to the environment. Cloud sets the connection
   variables for it.

## 2. Build and deploy commands

Under the environment's **Deployments** settings:

```shell
# Build commands
cargo build --release
npm ci && npm run build

# Deploy commands
example-app migrate --force
```

## 3. Environment variables

Cloud sets `APP_KEY`, `APP_ENV` and the database. Add:

| Variable | Value | Why |
|---|---|---|
| `APP_NAME` | `Principled Paper` | The product name, set only here: header wordmark, page titles, email sender, footers, PDF metadata. Unset or blank falls back to "Principled Paper" (`config::product_name`) |
| `APP_URL` | `https://<your Cloud or own domain>` | Links in emails (sign, verify, reset) and OAuth metadata |
| `APP_DEBUG` | `false` | Never show error details to visitors |
| `SESSION_DRIVER`, `CACHE_STORE` | `database` | Shared by every instance; the reminders task locks through the cache |
| `QUEUE_CONNECTION` | `cloud` | Every email is queued; Cloud's managed queues run the workers |
| `MAIL_MAILER` | `resend` (or `ses`) | Herd Mail exists only on your Mac |
| `RESEND_API_KEY` | from Resend | For `resend` |
| `MAIL_FROM_ADDRESS` | an address on a domain you've verified with the mail provider | Unverified senders are rejected |
| `LOG_CHANNEL` | `stderr` | Shows in Cloud's Logs page |

## 4. Queues and the scheduler

- **Queues:** enable managed queues for the environment. Without a worker, no email goes out: no verification links,
  signing links or signed copies.
- **Scheduler:** turn on **Scheduler** on the App cluster. It sends signing reminders every hour
  (`signing-reminders`, which runs on one instance only).

## 5. Deploy and check

1. Deploy, then open `/up` (it should say OK) and the landing page.
2. Register, and confirm the verification email arrives.
3. Send an agreement for signature to yourself, then sign it; the signature record should show your own IP address,
   not Cloud's.

## Notes

- **Proxies.** `src/app.rs` trusts loopback only when `APP_ENV=local` (Herd). Anywhere else it lists none, so on Cloud
  the framework trusts Cloud's load balancer. That gives the visitor's real IP address and `https` URLs.
- **Hosts.** In production the app answers only for the host in `APP_URL` (and its subdomains); others get `400`.
  Update `APP_URL` when you add a custom domain.
- **Test accounts on a preview.** Outside production, the "Check your inbox" page has a small "Confirm without the
  email" link, so testers can sign up with addresses nobody reads. Cloud sets `APP_ENV=production` by default; set
  `APP_ENV=preview` (or `staging`) on a preview environment to turn the link on. Never on the real site.
- **Admins.** There is no command to make the first admin. Set `users.is_admin = true` for your account in Cloud's
  database console. Admins see `/admin/users` and the design pages under `/admin/ui`.
- **Files.** The app keeps nothing on local disk: templates are compiled into the binary, and signed files are
  generated from the database.
