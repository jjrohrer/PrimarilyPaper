import { useState } from 'react';

/**
 * (ai) How to get an AI to review or suggest changes to an agreement: connect once (browser sign-in), then paste a
 * ready-made request into Claude Code, Codex or any MCP client. The AI's work lands on this page.
 */
export function AskAi({ title, task }: { title: string; task: 'review' | 'suggest' }) {
    const endpoint = typeof window === 'undefined' ? '/api/mcp' : `${window.location.origin}/api/mcp`;
    const connect = `claude mcp add --transport http primarilypaper ${endpoint}`;
    const request =
        task === 'review'
            ? `Use the primarilypaper MCP server to review the agreement “${title}”. Read it with get_agreement, then call post_review with your findings: for each, name the section, say how serious it is, and explain why.`
            : `Use the primarilypaper MCP server to suggest improvements to the agreement “${title}”. Read it with get_agreement, then call suggest_changes for wording that is unclear, one-sided or risky, with a short reason for each change.`;

    return (
        <div className="rounded-lg border border-indigo-200 bg-indigo-50/60 p-4 text-sm text-stone-700">
            <p className="mb-3 font-semibold text-stone-900">
                {task === 'review' ? 'Ask an AI to review this agreement' : 'Ask an AI to suggest changes'}
            </p>
            <ol className="space-y-3">
                <li>
                    <p className="mb-1">
                        1. Connect your AI tool once (it opens your browser to approve). In a terminal, run:
                    </p>
                    <Copyable text={connect} />
                </li>
                <li>
                    <p className="mb-1">2. Then ask it:</p>
                    <Copyable text={request} wrap />
                </li>
            </ol>
            <p className="mt-3 text-xs text-stone-500">
                {task === 'review'
                    ? 'Its review appears on this page, clause by clause.'
                    : 'Its suggestions appear here for you to accept or reject; nothing changes until you do.'}
            </p>
        </div>
    );
}

function Copyable({ text, wrap = false }: { text: string; wrap?: boolean }) {
    const [copied, setCopied] = useState(false);
    return (
        <div className="flex items-start gap-2">
            <pre
                className={`min-w-0 flex-1 rounded bg-white p-2 font-mono text-xs ring-1 ring-indigo-100 ${wrap ? 'whitespace-pre-wrap' : 'overflow-x-auto'}`}
            >
                {text}
            </pre>
            <button
                type="button"
                onClick={() => {
                    void navigator.clipboard?.writeText(text).then(() => {
                        setCopied(true);
                        window.setTimeout(() => setCopied(false), 1500);
                    });
                }}
                className="shrink-0 rounded-md bg-white px-2 py-1 text-xs font-medium text-stone-700 ring-1 ring-stone-300 hover:bg-stone-50"
            >
                {copied ? 'Copied' : 'Copy'}
            </button>
        </div>
    );
}
