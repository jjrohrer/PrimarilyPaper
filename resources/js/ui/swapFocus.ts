import { useEffect, useRef } from 'react';

/**
 * (ai) For a button that swaps itself for a small form ("Change email", "Decline to sign"): opening puts focus in the
 * form's first field, and closing puts it back on the button, rather than leaving it on the page body (A11Y-36).
 * Give the button `id={opener}` and the form's wrapper `id={form}`.
 */
export function useSwapFocus(open: boolean, opener: string, form: string) {
    const was = useRef(open);
    useEffect(() => {
        if (open && !was.current) {
            document
                .getElementById(form)
                ?.querySelector<HTMLElement>('input:not([type=hidden]), textarea, select')
                ?.focus();
        }
        if (!open && was.current) document.getElementById(opener)?.focus();
        was.current = open;
    }, [open, opener, form]);
}
