import { useEffect, useRef, useState, type ClipboardEvent, type KeyboardEvent } from 'react';

import { Button, tableRows, tableText, TextArea, TextButton, ToolButton } from '../ui';
import { COMMIT_OPEN } from './ClauseEditor';
import { releaseKeys } from './keyBuffer';
import { useKeeper } from './workingCopy';

/** (ai) A new table: a header row and one row, two columns, all empty. */
const EMPTY = [
    ['', ''],
    ['', ''],
];

/**
 * (ai) Edits a table in place: a box per cell, rows and columns added or removed around them. Leaving the table saves
 * it, like a clause. Cells copied from Excel, Word or Sheets paste across the grid.
 */
export function TableEditor({
    blockId,
    text,
    startAt = 0,
    onSave,
    onCancel,
}: {
    blockId: string;
    text: string;
    /** (ai) The cell to open on, counted across then down. */
    startAt?: number;
    /** (ai) The table's text; empty when every cell is. */
    onSave: (text: string) => void;
    onCancel: () => void;
}) {
    const [rows, setRows] = useState(() => {
        const existing = tableRows(text);
        return existing.length > 0 ? existing : EMPTY;
    });
    const box = useRef<HTMLDivElement>(null);
    const latest = useRef(rows);
    const finished = useRef(false);
    const keeper = useKeeper();
    const keeperRef = useRef(keeper);
    keeperRef.current = keeper;
    const columns = rows[0].length;

    const asText = (table: string[][]) =>
        table.every((row) => row.every((cell) => cell.trim() === ''))
            ? ''
            : tableText(table.filter((row, index) => index === 0 || row.some((cell) => cell.trim() !== '')));
    const change = (next: string[][]) => {
        latest.current = next;
        setRows(next);
        keeperRef.current.report(blockId, {
            content: [{ type: 'text', text: asText(next) }],
            has_heading: false,
            heading: null,
        });
    };
    const save = () => {
        if (finished.current) return;
        finished.current = true;
        keeperRef.current.done(false);
        onSave(asText(latest.current));
    };
    const cancel = () => {
        if (finished.current) return;
        finished.current = true;
        keeperRef.current.done(true);
        onCancel();
    };
    const saveRef = useRef(save);
    saveRef.current = save;

    useEffect(() => {
        keeperRef.current.open(blockId);
        const [row, column] = [Math.floor(startAt / columns), startAt % columns];
        const first = cell(box.current, row, column) ?? cell(box.current, 0, 0);
        first?.focus();
        first?.setSelectionRange(first.value.length, first.value.length);
        // (ai) Keys pressed while the table was opening go where they were meant (`keyBuffer`).
        for (const key of releaseKeys()) {
            if (key.kind === 'text') document.execCommand('insertText', false, key.text);
            else if (key.kind === 'all') first?.select();
            else document.execCommand('delete');
        }
        const commit = () => saveRef.current();
        document.addEventListener(COMMIT_OPEN, commit);
        return () => {
            document.removeEventListener(COMMIT_OPEN, commit);
            keeperRef.current.done(false);
            keeperRef.current.open(null);
        };
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [blockId]);

    // (ai) Focus goes to a cell that may only just have been added.
    const goTo = (row: number, column: number) => window.setTimeout(() => cell(box.current, row, column)?.focus(), 0);
    const addRow = () => {
        change([...latest.current, Array<string>(columns).fill('')]);
        goTo(latest.current.length - 1, 0);
    };
    const addColumn = () => {
        change(latest.current.map((row) => [...row, '']));
        goTo(0, columns);
    };

    const onKeyDown = (event: KeyboardEvent, row: number, column: number) => {
        if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
            event.preventDefault();
            save();
        } else if (event.key === 'Enter' && !event.nativeEvent.isComposing) {
            event.preventDefault();
            if (row === rows.length - 1) change([...latest.current, Array<string>(columns).fill('')]);
            goTo(row + 1, column);
        } else if (event.key === 'Escape') {
            event.preventDefault();
            if (asText(latest.current) === text) cancel();
            else box.current?.querySelector<HTMLElement>('[data-cancel]')?.focus();
        }
    };

    const onPaste = (event: ClipboardEvent, row: number, column: number) => {
        const pasted = event.clipboardData.getData('text/plain').replace(/\r/g, '').replace(/\n+$/, '');
        if (!/[\t\n]/.test(pasted)) return;
        event.preventDefault();
        const grid = pasted.split('\n').map((line) => line.split('\t'));
        const width = Math.max(columns, column + Math.max(...grid.map((line) => line.length)));
        const height = Math.max(rows.length, row + grid.length);
        change(
            Array.from({ length: height }, (_, y) =>
                Array.from({ length: width }, (_, x) => grid[y - row]?.[x - column] ?? latest.current[y]?.[x] ?? ''),
            ),
        );
    };

    const heading = (column: number) => rows[0][column].trim() || `Column ${column + 1}`;

    return (
        <div
            ref={box}
            role="group"
            aria-label="Table"
            className="rounded-md bg-surface p-2 ring-1 ring-line"
            onBlur={(event) => {
                // (ai) Switching windows isn't leaving the table; focus moving elsewhere on the page is.
                if (!document.hasFocus() || box.current?.contains(event.relatedTarget)) return;
                // (ai) A removed cell or button drops focus without anyone leaving.
                window.setTimeout(() => {
                    if (box.current && !box.current.contains(document.activeElement)) save();
                }, 100);
            }}
            // (ai) Keeps focus in the table when its padding is clicked.
            tabIndex={-1}
        >
            <div className="overflow-x-auto">
                <table className="w-full border-separate border-spacing-1">
                    <thead>
                        <tr>
                            {rows[0].map((_, column) => (
                                <td key={column} className="text-center">
                                    {columns > 1 && (
                                        <ToolButton
                                            tone="danger"
                                            aria-label={`Remove column ${heading(column)}`}
                                            title={`Remove column ${heading(column)}`}
                                            onClick={() => {
                                                change(
                                                    latest.current.map((row) => row.filter((_, at) => at !== column)),
                                                );
                                                goTo(0, Math.max(0, column - 1));
                                            }}
                                        >
                                            ✕
                                        </ToolButton>
                                    )}
                                </td>
                            ))}
                            <td />
                        </tr>
                    </thead>
                    <tbody>
                        {rows.map((row, y) => (
                            <tr key={y}>
                                {row.map((value, x) => (
                                    <td key={x} className="min-w-32 align-top">
                                        <TextArea
                                            label={y === 0 ? `Heading of column ${x + 1}` : `${heading(x)}, row ${y}`}
                                            labelHidden
                                            autoGrow
                                            rows={1}
                                            data-cell={`${y}-${x}`}
                                            value={value}
                                            placeholder={y === 0 ? 'Heading' : undefined}
                                            className={y === 0 ? 'font-semibold' : ''}
                                            onChange={(event) =>
                                                change(
                                                    latest.current.map((each, atRow) =>
                                                        atRow === y
                                                            ? each.map((old, at) =>
                                                                  at === x ? event.target.value : old,
                                                              )
                                                            : each,
                                                    ),
                                                )
                                            }
                                            onKeyDown={(event) => onKeyDown(event, y, x)}
                                            onPaste={(event) => onPaste(event, y, x)}
                                        />
                                    </td>
                                ))}
                                <td className="w-6">
                                    {rows.length > 1 && (
                                        <ToolButton
                                            tone="danger"
                                            aria-label={y === 0 ? 'Remove the heading row' : `Remove row ${y}`}
                                            title={y === 0 ? 'Remove the heading row' : `Remove row ${y}`}
                                            onClick={() => {
                                                change(latest.current.filter((_, at) => at !== y));
                                                goTo(Math.max(0, y - 1), 0);
                                            }}
                                        >
                                            ✕
                                        </ToolButton>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
            <div className="mt-2 flex flex-wrap items-center gap-4 text-sm">
                <TextButton onClick={addRow}>Add row</TextButton>
                <TextButton onClick={addColumn}>Add column</TextButton>
                <span className="text-xs text-ink-3">The first row is the heading. Enter moves down.</span>
                <span className="ml-auto flex gap-2">
                    <Button variant="quiet" onClick={cancel} data-cancel>
                        Cancel
                    </Button>
                    <Button onClick={save}>Save</Button>
                </span>
            </div>
        </div>
    );
}

function cell(box: HTMLElement | null, row: number, column: number) {
    return box?.querySelector<HTMLTextAreaElement>(`[data-cell="${row}-${column}"]`);
}
