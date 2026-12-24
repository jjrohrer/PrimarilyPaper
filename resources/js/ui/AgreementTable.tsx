/**
 * (ai) A table in an agreement is stored and hashed as text: a line per row (the header first), cells separated by "|".
 * Keep in step with `table_rows` and `table_text` in `src/domains/documents/blocks.rs`. Rows are evened out to the
 * longest one.
 */
export function tableRows(text: string): string[][] {
    const rows = text
        .split('\n')
        .filter((line) => line.trim() !== '')
        .map((line) => {
            const cells = [''];
            for (let at = 0; at < line.length; at++) {
                if (line[at] === '\\' && line[at + 1] === '|') cells[cells.length - 1] += line[++at];
                else if (line[at] === '|') cells.push('');
                else cells[cells.length - 1] += line[at];
            }
            return cells.map((cell) => cell.trim());
        });
    const columns = Math.max(0, ...rows.map((row) => row.length));
    return rows.map((row) => [...row, ...Array<string>(columns - row.length).fill('')]);
}

export function tableText(rows: string[][]): string {
    return rows
        .map((row) => row.map((cell) => cell.replace(/\s+/g, ' ').trim().replaceAll('|', '\\|')).join(' | '))
        .join('\n');
}

/** (ai) A table as it reads in the agreement (a fee schedule): header row on top, scrolling sideways on phones. */
export function AgreementTable({ text }: { text: string }) {
    const [head, ...rows] = tableRows(text);
    if (!head) return null;
    return (
        <div className="overflow-x-auto">
            <table className="w-full border-collapse text-left">
                <thead>
                    <tr>
                        {head.map((cell, column) => (
                            <th
                                key={column}
                                scope="col"
                                className="border border-line bg-surface-muted px-3 py-1.5 font-semibold"
                            >
                                {cell}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody>
                    {rows.map((row, index) => (
                        <tr key={index}>
                            {row.map((cell, column) => (
                                <td key={column} className="border border-line px-3 py-1.5 align-top">
                                    {cell}
                                </td>
                            ))}
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}
