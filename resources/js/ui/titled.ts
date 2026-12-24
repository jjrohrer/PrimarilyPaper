/**
 * (ai) A section's heading as printed: a full stop follows it, unless it ends in its own punctuation ("Fees:").
 * Keep in step with `titled` in `src/domains/documents/blocks.rs`: it is part of the hashed text.
 */
export function titled(heading: string): string {
    return /[.:?!]$/.test(heading.trimEnd()) ? heading.trimEnd() : `${heading}.`;
}
