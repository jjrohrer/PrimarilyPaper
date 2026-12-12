const KEY = 'session:touched';

/**
 * (ai) Records that the server just saw a signed-in request, which renews the session's idle lifetime. Inertia visits
 * are counted automatically (SessionTimer); a plain fetch to the app (autosave) calls this. Shared across tabs, since
 * any tab's request keeps the one session alive.
 */
export function touchSession() {
    const now = Date.now();
    try {
        window.localStorage.setItem(KEY, String(now));
    } catch {
        // (ai) Storage can be refused (private windows); this tab still counts it.
    }
    window.dispatchEvent(new CustomEvent(KEY, { detail: now }));
}

export function lastTouched(): number | null {
    try {
        const stored = Number(window.localStorage.getItem(KEY));
        return Number.isFinite(stored) && stored > 0 ? stored : null;
    } catch {
        return null;
    }
}

export const SESSION_TOUCHED = KEY;
