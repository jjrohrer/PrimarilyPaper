/**
 * (ai) Draws the eye to a section: optionally scrolls it to the middle of the screen, pulses it amber, then keeps a
 * barely-there warm tint (no border) on it while the person reads. The highlight clears on the next click or key press anywhere,
 * or when another section is highlighted. Sections render with `id="block-<block id>"`.
 * Respects "reduce motion": no smooth scroll and a shorter pulse.
 *
 * When the jump is navigation (`select`, on by default when scrolling), it also announces the section on `document`
 * as a `section:go` event, so a page that keeps a selection (the editor) can move its selection there too.
 */
export const SECTION_GO = 'section:go';
// (ai) The residual highlight is barely there on purpose: a faint warm tint, no border. It never sets a lasting
// shadow, so a selection marker drawn with one (the editor's blue bar) stays visible underneath.
const HELD_BACKGROUND = 'rgb(255 252 240)';

let held: { element: HTMLElement; release: () => void } | null = null;

export function clearHighlight() {
    if (!held) return;
    const { element, release } = held;
    held = null;
    release();
    element.style.backgroundColor = '';
}

export function jumpTo(
    blockId: string,
    { scroll = true, select = scroll }: { scroll?: boolean; select?: boolean } = {},
) {
    const target = document.getElementById(`block-${blockId}`);
    if (!target) return;
    clearHighlight();

    if (select) document.dispatchEvent(new CustomEvent(SECTION_GO, { detail: { blockId } }));

    const calm = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
    if (scroll) target.scrollIntoView({ behavior: calm ? 'auto' : 'smooth', block: 'center' });

    target.style.backgroundColor = HELD_BACKGROUND;
    target.animate?.(
        [
            { backgroundColor: 'rgb(254 243 199)', boxShadow: '0 0 0 3px rgb(252 211 77)' },
            { backgroundColor: HELD_BACKGROUND, boxShadow: '0 0 0 3px transparent' },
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
