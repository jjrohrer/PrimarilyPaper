import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { execSync } from 'node:child_process';
import { defineConfig, lazyPlugins } from 'vite-plus';

// (ai) Which build a page came from, so testers can tell whether a push has deployed: the commit when git is there,
// and always the build time. Shown as <html data-build="…">.
function buildId() {
    let commit = process.env.COMMIT_SHA?.slice(0, 7) ?? '';
    try {
        commit ||= execSync('git rev-parse --short HEAD', { stdio: ['ignore', 'pipe', 'ignore'] })
            .toString()
            .trim();
    } catch {
        commit ||= 'unknown';
    }
    return `${commit} ${new Date().toISOString().slice(0, 16)}Z`;
}

export default defineConfig({
    define: { __BUILD__: JSON.stringify(buildId()) },
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            // (ai) Herd serves the app over HTTPS (https://example-app.test), so Vite uses Herd's certificate too.
            detectTls: 'example-app.test',
        }),
        inertia(),
        react(),
        tailwindcss(),
    ]),
    server: {
        host: 'example-app.test',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
