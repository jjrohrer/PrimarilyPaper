import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { Button } from './Button';
import { Modal } from './Modal';
import { lastTouched, SESSION_TOUCHED, touchSession } from './session';

const WARN_MS = 2 * 60 * 1000;

/**
 * (ai) Warns two minutes before an idle session ends, with "Stay signed in" to renew it; once it has ended, says so
 * and offers to sign in again, instead of the next save quietly landing on the login page (A11Y-40, WCAG 2.2.1).
 * Counts from the last request any tab made to the app.
 */
export function SessionTimer({ minutes }: { minutes: number }) {
    const [state, setState] = useState<'fine' | 'warning' | 'ended'>('fine');
    const touched = useRef(Date.now());
    const [left, setLeft] = useState(minutes * 60 * 1000);
    // (ai) Where focus was before the warning opened (the last focus outside any dialog), to put it back when it
    // closes, by either button or Escape (A11Y-45).
    const lastFocus = useRef<HTMLElement | null>(null);
    useEffect(() => {
        const seen = (event: FocusEvent) => {
            const target = event.target as HTMLElement | null;
            if (target && !target.closest('dialog')) lastFocus.current = target;
        };
        document.addEventListener('focusin', seen);
        return () => document.removeEventListener('focusin', seen);
    }, []);
    const shown = useRef(false);
    useEffect(() => {
        if (state === 'warning') shown.current = true;
        if (state === 'fine' && shown.current) {
            shown.current = false;
            const back = lastFocus.current;
            if (back?.isConnected) window.setTimeout(() => back.focus(), 0);
        }
    }, [state]);

    useEffect(() => {
        const note = (at = Date.now()) => {
            touched.current = Math.max(touched.current, at);
            setState((now) => (now === 'ended' ? now : 'fine'));
        };
        touchSession();
        const off = router.on('finish', () => touchSession());
        const local = (event: Event) => note((event as CustomEvent<number>).detail);
        const other = (event: StorageEvent) => {
            if (event.key === SESSION_TOUCHED) note(Number(event.newValue) || Date.now());
        };
        window.addEventListener(SESSION_TOUCHED, local);
        window.addEventListener('storage', other);
        const tick = window.setInterval(() => {
            const since = Math.max(touched.current, lastTouched() ?? 0);
            const remaining = minutes * 60 * 1000 - (Date.now() - since);
            setLeft(remaining);
            setState((now) =>
                remaining <= 0
                    ? 'ended'
                    : remaining <= WARN_MS
                      ? now === 'ended'
                          ? now
                          : 'warning'
                      : now === 'ended'
                        ? now
                        : 'fine',
            );
        }, 5000);
        return () => {
            off();
            window.removeEventListener(SESSION_TOUCHED, local);
            window.removeEventListener('storage', other);
            window.clearInterval(tick);
        };
    }, [minutes]);

    const stay = async () => {
        try {
            const response = await fetch('/session', {
                credentials: 'same-origin',
                headers: { Accept: 'application/json' },
                redirect: 'manual',
            });
            if (response.ok) {
                touchSession();
                return;
            }
        } catch {
            // (ai) Offline: treat as ended, which offers to sign in again.
        }
        setState('ended');
    };

    if (state === 'warning') {
        const seconds = Math.max(0, Math.round(left / 1000));
        return (
            <Modal open onClose={stay} title="You’ll be signed out soon">
                <p className="text-sm text-ink-2">
                    You’ve been inactive for a while. For security, you’ll be signed out in about{' '}
                    {seconds >= 60
                        ? `${Math.ceil(seconds / 60)} minute${Math.ceil(seconds / 60) === 1 ? '' : 's'}`
                        : `${seconds} second${seconds === 1 ? '' : 's'}`}
                    .
                </p>
                <div className="mt-6 flex justify-end">
                    <Button onClick={stay} data-autofocus>
                        Stay signed in
                    </Button>
                </div>
            </Modal>
        );
    }
    if (state === 'ended') {
        // (ai) Reloading this page while signed out goes to the login page, which remembers it and returns here.
        const again = () => window.location.assign(window.location.href);
        return (
            <Modal open onClose={again} title="You’ve been signed out">
                <p className="text-sm text-ink-2">
                    Your session ended after {minutes >= 60 ? `${minutes / 60} hours` : `${minutes} minutes`} without
                    activity. Sign in again to continue. Changes that were saved automatically are kept.
                </p>
                <div className="mt-6 flex justify-end">
                    <Button onClick={again}>Sign in again</Button>
                </div>
            </Modal>
        );
    }
    return null;
}
