import type { Fingerprint } from './types';

interface Props {
    fingerprint: Fingerprint;
    showArt?: boolean;
}

/**
 * (ai) A hash people can compare at a glance: eight swatches coloured by their own hex, the full hash,
 * and the OpenSSH-style randomart stamp. The server computes all of it; this only draws it.
 */
export function HashFingerprint({ fingerprint, showArt = true }: Props) {
    return (
        <div className="flex flex-wrap items-start gap-4">
            <div className="min-w-0">
                <div className="grid grid-cols-4 gap-1">
                    {fingerprint.swatches.map((swatch) => (
                        <span
                            key={swatch.hex}
                            className="rounded px-1.5 py-1 text-center font-mono text-xs font-semibold"
                            style={{ backgroundColor: swatch.color, color: swatch.dark ? '#fff' : '#111' }}
                        >
                            {swatch.hex}
                        </span>
                    ))}
                </div>
                <p className="mt-1 font-mono text-[11px] break-all text-stone-500">sha256 {fingerprint.hash}</p>
            </div>
            {showArt && (
                <pre className="rounded border border-stone-300 bg-white px-2 py-1 font-mono text-[11px] leading-tight">
                    {fingerprint.randomart}
                </pre>
            )}
        </div>
    );
}

/**
 * (ai) The fingerprint folded behind a one-line summary: for pages where it's reference, not the point (AI review,
 * suggestions, the sign page), so a newcomer isn't met with a block of hex.
 */
export function FoldedFingerprint({ fingerprint }: { fingerprint: Props['fingerprint'] }) {
    return (
        <details className="text-sm text-stone-600">
            <summary className="cursor-pointer">Fingerprint of this version</summary>
            <div className="mt-2">
                <HashFingerprint fingerprint={fingerprint} showArt={false} />
            </div>
        </details>
    );
}
