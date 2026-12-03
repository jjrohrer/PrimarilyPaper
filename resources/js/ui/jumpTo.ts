/**
 * (ai) Draws the eye to a section: optionally scrolls it to the middle of the screen, pulses it amber, then keeps a
 * barely-there warm tint (no border) on it while the person reads. The highlight clears on the next click or key press anywhere,
 * or when another section is highlighted. Sections render with `id="block-<block id>"`.
 * Respects "reduce motion": no smooth scroll and a shorter pulse.
 */
// (ai) The residual highlight is barely there on purpose: a faint warm tint, no border.
const HELD_BACKGROUND = 'rgb(255 252 240)';
const HELD_RING = '0 0 0 0 transparent';

let held: { element: HTMLElement; release: () => void } | null = null;

export function clearHighlight() {
    if (!held) return;
    const { element, release } = held;
    held = null;
    release();
    element.style.backgroundColor = '';
    element.style.boxShadow = '';
}

export function jumpTo(blockId: string, { scroll = true }: { scroll?: boolean } = {}) {
    const target = document.getElementById(`block-${blockId}`);
    if (!target) return;
    clearHighlight();

    const calm = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
    if (scroll) target.scrollIntoView({ behavior: calm ? 'auto' : 'smooth', block: 'center' });

    target.style.backgroundColor = HELD_BACKGROUND;
    target.style.boxShadow = HELD_RING;
    target.animate?.(
        [
            { backgroundColor: 'rgb(254 243 199)', boxShadow: '0 0 0 3px rgb(252 211 77)' },
            { backgroundColor: HELD_BACKGROUND, boxShadow: HELD_RING },
        ],
        { duration: calm ? 500 : 1400, easing: 'ease-out', delay: scroll && !calm ? 250 : 0 },
    );

    // (ai) Listen from the next tick, so the click that asked for this highlight doesn't clear it straight away.
    const moveOn = () => clearHighlight();
    const timer = window.setTimeout(() => {
        document.addEventListener('pointerdown', moveOn, { capture: true, once: true });
        document.addEventListener('keydown', moveOn, { capture: true, once: true });
    }, 0);
    held = {
        element: target,
        release: () => {
            window.clearTimeout(timer);
            document.removeEventListener('pointerdown', moveOn, { capture: true });
            document.removeEventListener('keydown', moveOn, { capture: true });
        },
    };
}
