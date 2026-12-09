import type { Fingerprint } from './types';
import { VerifiedBadge } from './VerifiedBadge';

interface Props {
    fingerprint: Fingerprint;
    /** (ai) Paper (the printout): the color strip and randomart stay, for comparing printed copies by eye. */
    paper?: boolean;
    showArt?: boolean;
    /** (ai) What the text is, for the badge's explanation ("version 1.1"). */
    what?: string;
}

/**
 * (ai) A fingerprint on screen: the verified badge (the browser rehashes the text itself) and the hash. On paper it
 * also draws eight swatches colored by their own hex and the OpenSSH-style randomart, which help people compare
 * printed copies; on screen the badge replaces them (JJ, 2026-12-09).
 */
export function HashFingerprint({ fingerprint, paper = false, showArt = true, what }: Props) {
    if (!paper) {
        return (
            <div className="flex min-w-0 flex-wrap items-center gap-2">
                <VerifiedBadge fingerprint={fingerprint} what={what} />
                <span className="font-mono text-xs break-all text-stone-500" title={fingerprint.hash}>
                    sha256 {fingerprint.hash.slice(0, 16)}…
                </span>
            </div>
        );
    }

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
                <div className="mt-2 print:hidden">
                    <VerifiedBadge fingerprint={fingerprint} what={what} above />
                </div>
            </div>
            {showArt && (
                <pre className="rounded border border-stone-300 bg-white px-2 py-1 font-mono text-[11px] leading-tight">
                    {fingerprint.randomart}
                </pre>
            )}
        </div>
    );
}

/** (ai) Where the fingerprint is reference rather than the point of the page: just the badge. */
export function FoldedFingerprint({ fingerprint, what }: { fingerprint: Fingerprint; what?: string }) {
    return <VerifiedBadge fingerprint={fingerprint} what={what} />;
}
