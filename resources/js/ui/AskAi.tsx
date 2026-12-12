import { CopyBox } from './CopyBox';

/**
 * (ai) How to get an AI to review or suggest changes to an agreement: connect once (browser sign-in), then paste a
 * ready-made request into Claude Code, Codex or any MCP client. The AI's work lands on this page.
 */
export function AskAi({ title, task }: { title: string; task: 'review' | 'suggest' }) {
    const endpoint = typeof window === 'undefined' ? '/api/mcp' : `${window.location.origin}/api/mcp`;
    const connect = `claude mcp add --transport http principallypaper ${endpoint}`;
    const request =
        task === 'review'
            ? `Use the principallypaper MCP server to review the agreement “${title}”. Read it with get_agreement, then call post_review with your findings: for each, name the section, say how serious it is, and explain why.`
            : `Use the principallypaper MCP server to suggest improvements to the agreement “${title}”. Read it with get_agreement, then call suggest_changes for wording that is unclear, one-sided or risky, with a short reason for each change.`;

    return (
        <div className="rounded-lg border border-accent-line bg-accent-soft/60 p-4 text-sm text-ink-2">
            <p className="mb-3 font-semibold text-ink">
                {task === 'review' ? 'Ask an AI to review this agreement' : 'Ask an AI to suggest changes'}
            </p>
            <ol className="space-y-3">
                <li>
                    <p className="mb-1">
                        1. Connect your AI tool once; approval opens in your browser. For Claude Code, run in a
                        terminal:
                    </p>
                    <CopyBox text={connect} name={`${title}: Claude Code command`} />
                    <p className="mt-2 mb-1 text-xs text-ink-3">
                        With another tool that takes MCP servers (Codex, Cursor, Claude Desktop…), add this address:
                    </p>
                    <CopyBox text={endpoint} name={`${title}: MCP server address`} />
                </li>
                <li>
                    <p className="mb-1">2. Then ask it:</p>
                    <CopyBox text={request} wrap />
                </li>
            </ol>
            <p className="mt-3 text-xs text-ink-3">
                {task === 'review' ? 'Reviews appear on this page.' : 'Suggestions appear on this page for review.'}
            </p>
        </div>
    );
}
