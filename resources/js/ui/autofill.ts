/**
 * (ai) Keeps password managers and browser autofill out of the app's own fields (JJ: 1Password offered his family's
 * names for an agreement's Name). autocomplete="off" alone isn't enough: 1Password and Chrome ignore it on fields that
 * look like name, email, organization or address, so each manager's own opt-out goes with it. A field that asks for a
 * real token ("username", "current-password", "new-password", "name", "email": the account pages) keeps autofill.
 */
export function autofill(autoComplete: string | undefined) {
    if (autoComplete && autoComplete !== 'off') return { autoComplete };
    return {
        autoComplete: 'off',
        'data-1p-ignore': 'true',
        'data-lpignore': 'true',
        'data-bwignore': 'true',
        'data-form-type': 'other',
    };
}
