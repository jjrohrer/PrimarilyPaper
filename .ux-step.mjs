// usage: node .ux-step.mjs <persona> <shotname> <js-file-with-steps>
import { chromium } from 'playwright';
import fs from 'fs';
const [persona, shot, stepsFile] = process.argv.slice(2);
const S = '/private/tmp/claude-502/s/319237522252/scratchpad/ux';
const state = `${S}/state-${persona}.json`;
const b = await chromium.launch();
const ctx = await b.newContext({
    viewport: { width: 1280, height: 900 },
    storageState: fs.existsSync(state) ? state : undefined,
});
const p = await ctx.newPage();
const BASE = 'https://primarilypaper-preview-4gdm2a.laravel.cloud';
const errs = [];
p.on('pageerror', (e) => errs.push(String(e)));
p.on('console', (m) => m.type() === 'error' && errs.push(m.text()));
const steps = (await import(stepsFile)).default;
try {
    await steps(p, BASE);
} catch (e) {
    console.log('STEP ERROR:', e.message.split('\n')[0]);
}
await p.waitForTimeout(800);
await p.screenshot({ path: `${S}/${shot}.png`, fullPage: true });
await p.screenshot({ path: `${S}/${shot}-view.png` });
const dlg = p.locator('[role=dialog]');
if (await dlg.count()) console.log('DIALOG:', (await dlg.first().innerText()).slice(0, 4000));
await ctx.storageState({ path: state });
console.log('URL:', p.url());
console.log((await p.innerText('body')).slice(0, 5000));
console.log(
    'LINKS:',
    JSON.stringify(
        await p.$$eval('a', (as) => as.map((a) => [a.innerText.trim().slice(0, 40), a.getAttribute('href')])),
    ),
);
console.log(
    'BUTTONS:',
    JSON.stringify(await p.$$eval('button', (bs) => bs.map((x) => x.innerText.trim().slice(0, 40)))),
);
console.log(
    'INPUTS:',
    JSON.stringify(
        await p.$$eval('input,textarea,select', (is) => is.map((i) => [i.name || i.id, i.type, i.placeholder])),
    ),
);
if (errs.length) console.log('CONSOLE ERRORS:', errs.slice(0, 5));
await b.close();
