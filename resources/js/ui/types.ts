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
    /** (ai) The text the hash was recorded for, where the viewer may read it: the VerifiedBadge rehashes it. */
    text?: string;
}

export type ResolvedSpan = { type: 'text'; text: string } | { type: 'ref'; target: string; label: string };

export interface Section {
    id: string;
    kind: 'title' | 'clause' | 'paragraph' | 'field' | 'change' | 'table';
    depth: number;
    parent_id: string | null;
    label: string | null;
    reference: string | null;
    heading: string | null;
    text: string;
    spans: ResolvedSpan[];
    /** (ai) On a Change: the section it changes (by id and today's number) and how. */
    amends?: { target: string; effect: 'replaces' | 'adds_to' | 'removes'; reference: string } | null;
    /** (ai) On a section of the standard terms: the Changes that amend it, noted beside it (not part of the text). */
    amended_by?: { change_id: string; label: string; effect: 'replaces' | 'adds_to' | 'removes' }[];
}

export type Severity = 'info' | 'concern' | 'blocker';

export interface WordChange {
    change: 'same' | 'added' | 'removed';
    text: string;
    /** (ai) False when the run hugs the word before it (punctuation); missing means a space. */
    space_before?: boolean;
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

export interface EngagementRef {
    id: string;
    name: string;
}

/** (ai) Props every page receives from HandleInertiaRequests::share. */
export interface SharedProps {
    name: string;
    status: string | null;
    /** (ai) A flashed note about something that didn't happen (a rate limit, an expired link). */
    warning: string | null;
    viewer: Viewer | null;
    /** (ai) An admin is using the app as `viewer`. */
    impersonating: boolean;
    current_team: Team | null;
    teams: Team[];
    /** (ai) The engagement being worked in; `engagement` is null on an agreement that isn't in one. */
    workspace: { engagement: EngagementRef | null } | null;
    /** (ai) How many inbox notes the viewer hasn't opened yet (the bell's badge). */
    inbox_unread: number;
    /** (ai) How long an idle session lasts, for the warning before it ends. */
    session_minutes: number;
    [key: string]: unknown;
}
