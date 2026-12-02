// (ai) combine.mjs — one image per page: BEFORE on the left, AFTER on the right (JJ, 2026-12-02).
//
//      Usage: node _deployments/screenshots/combine.mjs [file-prefix]
//        e.g. node _deployments/screenshots/combine.mjs pr3_login-screens
//
//      Pairs storage/screenshots/before/<slug>.png with storage/screenshots/after/<slug>.png by name and writes
//      storage/screenshots/pairs/<file-prefix>_<slug>_before-after.jpg. Pages with only one side are listed and skipped.

import { existsSync, mkdirSync, readdirSync, readFileSync } from 'node:fs';
import { chromium } from 'playwright';

const prefix = process.argv[2] ?? 'pr';
const dir = 'storage/screenshots';
const slugs = existsSync(`${dir}/before`) ? readdirSync(`${dir}/before`).filter((file) => file.endsWith('.png')) : [];

mkdirSync(`${dir}/pairs`, { recursive: true });
const browser = await chromium.launch();
const tab = await browser.newPage({ viewport: { width: 2600, height: 400 } });

for (const file of slugs) {
    if (!existsSync(`${dir}/after/${file}`)) {
        console.log(`skipped ${file}: no AFTER shot`);
        continue;
    }
    const side = (phase) => `data:image/png;base64,${readFileSync(`${dir}/${phase}/${file}`).toString('base64')}`;
    await tab.setContent(`
        <body style="margin:0;background:#e5e7eb;display:flex;gap:24px;padding:24px;align-items:flex-start">
            <img src="${side('before')}" style="width:1280px;border:1px solid #9ca3af">
            <img src="${side('after')}" style="width:1280px;border:1px solid #9ca3af">
        </body>`);
    const out = `${dir}/pairs/${prefix}_${file.replace(/\.png$/, '')}_before-after.jpg`;
    await tab.screenshot({ path: out, fullPage: true, type: 'jpeg', quality: 80 });
    console.log(out);
}

await browser.close();
