// (ai) Shapes the Rust domains send to pages. One definition each, shared by every page and component.

export interface Swatch {
    hex: string;
    color: string;
    dark: boolean;
}

export interface Fingerprint {
    hash: string;
    swatches: Swatch[];
    randomart: string;
}

export type ResolvedSpan = { type: 'text'; text: string } | { type: 'ref'; target: string; label: string };

export interface Section {
    id: string;
    kind: 'title' | 'clause' | 'paragraph' | 'field' | 'change';
    depth: number;
    parent_id: string | null;
    label: string | null;
    reference: string | null;
    heading: string | null;
    text: string;
    spans: ResolvedSpan[];
    /** (ai) On a Change: the section it changes (by id and today's number) and how. */
    amends?: { target: string; effect: 'replaces' | 'adds_to' | 'removes'; reference: string } | null;
}

export type Severity = 'info' | 'concern' | 'blocker';

export interface WordChange {
    change: 'same' | 'added' | 'removed';
    text: string;
}

export interface Viewer {
    id: number;
    name: string;
    email: string;
    /** (ai) Whether the email address has been confirmed by link. */
    email_verified: boolean;
    is_admin: boolean;
}

export interface Team {
    id: string;
    name: string;
    personal: boolean;
    role: 'owner' | 'member';
}

/** (ai) Props every page receives from HandleInertiaRequests::share. */
export interface SharedProps {
    name: string;
    status: string | null;
    /** (ai) A flashed note about something that didn't happen (a rate limit, an expired link). */
    warning: string | null;
    viewer: Viewer | null;
    current_team: Team | null;
    teams: Team[];
    /** (ai) How many inbox notes the viewer hasn't opened yet (the bell's badge). */
    inbox_unread: number;
    /** (ai) A signing link shown once to the sender, as "name\nlink". */
    fresh_link: string | null;
    [key: string]: unknown;
}
