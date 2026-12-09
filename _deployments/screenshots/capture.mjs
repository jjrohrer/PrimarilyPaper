// (ai) capture.mjs — before/after screenshots of every page, for pull requests (JJ, 2026-12-02).
//
//      Usage (the dev server must be running, with `cargo run -- db:seed` data):
//        SCREENSHOT_PHASE=BEFORE SCREENSHOT_EFFORT="login screens" node _deployments/screenshots/capture.mjs [page-slug ...]
//        (switch to the PR branch) SCREENSHOT_PHASE=AFTER ... same command
//        node _deployments/screenshots/combine.mjs   → one BEFORE|AFTER image per page
//
//      Opt-in: does nothing unless SCREENSHOT_PHASE is BEFORE or AFTER. It is a capture tool, not a check, so no test
//      suite runs it. Shots go to storage/screenshots/<phase>/<page-slug>.png (gitignored). Name page slugs to capture
//      only those; with none, every page below is captured. BEFORE gets a red banner, AFTER a green one.

import { mkdirSync } from 'node:fs';
import { chromium } from 'playwright';

const phase = process.env.SCREENSHOT_PHASE;
if (phase !== 'BEFORE' && phase !== 'AFTER') {
    console.log('SCREENSHOT_PHASE is not BEFORE or AFTER; nothing to capture.');
    process.exit(0);
}

const effort = process.env.SCREENSHOT_EFFORT ?? 'ui change';
const baseUrl = process.env.APP_URL ?? 'https://example-app.test';
const email = process.env.SCREENSHOT_EMAIL ?? 'test@example.com';
const password = process.env.SCREENSHOT_PASSWORD ?? 'password';
const date = new Date().toISOString().slice(0, 10);
const outDir = `storage/screenshots/${phase.toLowerCase()}`;
const only = process.argv.slice(2);

// (ai) `find` names a page whose URL holds an id: open `from`, then follow the first link matching the pattern.
// `swap` rewrites the found path (a sibling page with no link of its own). `prepare` runs on the loaded page before the shot, for a state one click away (an open panel); keep it to clicks.
const pages = [
    { slug: 'welcome', title: 'Welcome', path: '/', guest: true },
    { slug: 'login', title: 'Sign in', path: '/login', guest: true },
    { slug: 'register', title: 'Sign up', path: '/register', guest: true },
    { slug: 'forgot-password', title: 'Forgot password', path: '/forgot-password', guest: true },
    { slug: 'agreements', title: 'Agreements', path: '/agreements' },
    {
        slug: 'reviews',
        title: 'Reviews',
        find: { from: '/agreements', link: /\/agreements\/[^/]+\/edit$/, swap: [/edit$/, 'reviews'] },
    },
    {
        slug: 'suggestions',
        title: 'Suggestions',
        find: { from: '/agreements', link: /\/agreements\/[^/]+\/edit$/, swap: [/edit$/, 'suggestions'] },
    },
    {
        slug: 'agreement-edit',
        title: 'Edit agreement',
        find: { from: '/agreements', link: /\/agreements\/[^/]+\/edit$/ },
    },
    {
        slug: 'section-history',
        title: 'Edit agreement › Section history (an AI change)',
        find: { from: '/agreements', link: /\/agreements\/[^/]+\/edit$/ },
        prepare: async (tab) => {
            const row = tab.locator('#block-ai-permitted-retention');
            await row.hover();
            await row.getByRole('button', { name: 'history' }).click();
            await tab.getByText('Version history').waitFor();
            await tab.getByText('Loading…').waitFor({ state: 'detached' });
        },
    },
    { slug: 'versions', title: 'Versions', find: { from: '/agreements', link: /\/agreements\/[^/]+\/versions$/ } },
    { slug: 'template-preview', title: 'Templates › Mutual NDA', path: '/templates/common-paper-mutual-nda' },
    // (ai) Starts a new agreement from the template each run (archive or delete it afterwards).
    { slug: 'template-agreement-edit', title: 'Agreement from a template › Editor', start: 'common-paper-mutual-nda' },
    { slug: 'profile', title: 'Profile', path: '/profile' },
    { slug: 'teams', title: 'Teams', path: '/teams' },
    { slug: 'team', title: 'Team', find: { from: '/teams', link: /\/teams\/[0-9a-f-]{36}$/ } },
    { slug: 'admin-users', title: 'Admin › Users', path: '/admin/users' },
    { slug: 'admin-ui', title: 'Admin › Design language', path: '/admin/ui' },
    { slug: 'editor-mockup', title: 'Admin › Block editor mockup', path: '/admin/ui/editor' },
    { slug: 'admin-mail', title: 'Admin › Design language › Emails', path: '/admin/ui/mail' },
    { slug: 'inbox', title: 'Inbox', path: '/inbox' },
    { slug: 'verify', title: 'Verify a copy', path: '/verify', guest: true },
    { slug: 'terms', title: 'Terms', path: '/terms', guest: true },
    {
        slug: 'signing',
        title: 'Signatures',
        find: { from: '/agreements', link: /\/agreements\/[^/]+\/signatures$/ },
    },
    { slug: 'sign', title: 'Sign', find: { from: '/inbox', link: /^\/signatures\/[^/]+$/ } },
    {
        slug: 'review-request',
        title: 'Review request',
        find: { from: '/inbox', link: /^\/review-requests\/[^/]+$/ },
    },
].filter((page) => only.length === 0 || only.includes(page.slug));

mkdirSync(outDir, { recursive: true });

const browser = await chromium.launch();
const viewport = { width: 1280, height: 800 };
const guest = await browser.newContext({ viewport });
const member = await browser.newContext({ viewport });
await signIn(await member.newPage());

for (const page of pages) {
    const tab = await (page.guest ? guest : member).newPage();
    let url;
    try {
        url = page.path ?? (page.start ? await start(tab, page.start) : await resolve(tab, page.find));
    } catch (error) {
        if (!page.find) throw error;
        console.log(`skipped ${page.slug}: ${error.message}`);
        await tab.close();
        continue;
    }
    await tab.goto(baseUrl + url, { waitUntil: 'networkidle' });
    await page.prepare?.(tab);
    await addBanner(tab, `${phase} — ${effort} — ${date} — ${page.title}`);
    await tab.screenshot({ path: `${outDir}/${page.slug}.png`, fullPage: true });
    await tab.close();
    console.log(`${phase} ${page.slug} ← ${url}`);
}

await browser.close();

async function signIn(tab) {
    await tab.goto(`${baseUrl}/login`, { waitUntil: 'networkidle' });
    await tab.fill('input[name=email]', email);
    await tab.fill('input[name=password]', password);
    await Promise.all([tab.waitForURL((url) => !url.pathname.startsWith('/login')), tab.click('button[type=submit]')]);
    await tab.close();
}

async function start(tab, template) {
    await tab.goto(`${baseUrl}/templates/${template}`, { waitUntil: 'networkidle' });
    await tab.getByRole('button', { name: 'Use this template' }).click();
    await tab.fill('dialog input[name=name]', 'Acme – Mutual NDA');
    await Promise.all([
        tab.waitForURL((url) => url.pathname.endsWith('/edit')),
        tab.press('dialog input[name=name]', 'Enter'),
    ]);
    return new URL(tab.url()).pathname;
}

async function resolve(tab, { from, link, swap }) {
    await tab.goto(baseUrl + from, { waitUntil: 'networkidle' });
    const hrefs = await tab.$$eval('a[href]', (anchors) => anchors.map((a) => new URL(a.href).pathname));
    const found = hrefs.find((href) => link.test(href));
    if (!found) throw new Error(`no link matching ${link} on ${from}; is the database seeded?`);
    return swap ? found.replace(...swap) : found;
}

async function addBanner(tab, text) {
    await tab.evaluate(
        ({ text, colour }) => {
            const banner = document.createElement('div');
            banner.textContent = text;
            banner.style.cssText = `background:${colour};color:#fff;font:600 18px/1.4 system-ui,sans-serif;padding:10px 16px;`;
            document.body.prepend(banner);
        },
        { text, colour: phase === 'BEFORE' ? '#dc2626' : '#15803d' },
    );
}
