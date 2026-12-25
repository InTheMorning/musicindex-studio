// The model of the export and the import of an account (ADR 0262, ADR 0042).
// This module has no Preact and no browser state. The Node tests in
// `ui-tests/move.test.mjs` examine it. Each function gives the text of a
// screen from the data of the API. The core owns the rules, for example
// `movable`, and the UI only shows them (ADR 0065).
import { sizeText } from './assets.js';
import { npubOf } from './signing.js';
import { t } from './text.js';

// The count with its noun, such as "1 draft" or "3 drafts".
function counted(count, one, many) {
  return `${count} ${count === 1 ? one : many}`;
}

const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July',
  'August', 'September', 'October', 'November', 'December'];

// The date of a time in seconds, such as "1 November 2026", in the local time
// of the browser (ADR 0093).
export function fullDay(seconds) {
  const time = new Date(seconds * 1000);
  return `${time.getDate()} ${MONTHS[time.getMonth()]} ${time.getFullYear()}`;
}

// The sheet title: the Account panel of a server, or Settings of the desktop.
export function exportTitle(server, collection = false) {
  if (server) return t('move-export-account');
  return collection ? t('move-export-collection') : t('move-export-studio');
}

// The size of an archive, such as "about 3.4 MB". The numbers are estimates.
export function aboutSize(bytes) {
  return `about ${sizeText(bytes)}`;
}

// The names of the ways that open the vault on a different server.
const VAULT_WAYS = {
  passphrase: 'your passphrase',
  recovery: 'your recovery key',
  nostr: 'your Nostr signer',
};

// The text of the row "Vault". `methods` is the list of `export-facts`.
function vaultText(methods) {
  const ways = methods.filter((m) => Object.hasOwn(VAULT_WAYS, m)).map((m) => VAULT_WAYS[m]);
  if (ways.length === 0) return t('move-does-not-open-on-a');
  const last = ways.pop();
  return `Opens with ${ways.length ? `${ways.join(', ')} and ` : ''}${last}`;
}

export const EXPORT_NOTICE = {
  get strong() { return t('move-a-person-who-has-this'); },
  get text() { return t('move-your-passwords-and-keys-stay'); },
};

export const EXPORT_WARNING = {
  get strong() { return t('move-your-vault-cannot-open-on'); },
  get text() { return t('move-only-your-passkeys-open-it'); },
};

export const EXPORT_WARNING_DESKTOP = {
  get strong() { return t('move-your-vault-cannot-open-in'); },
  get text() { return t('move-make-a-recovery-key-first'); },
};

export const ASSET_CHOICE = 'Include the audio and images';

// The facts after the user made a vault with a passphrase in the sheet.
export function factsWithVault(facts, recovery) {
  return { ...facts, vault_state: 'present', movable: true, methods: recovery ? ['passphrase', 'recovery'] : ['passphrase'] };
}

// The view of the export sheet. `facts` is the answer of `GET
// /account/export-facts`. `includeAssets` is the state of the check box. The
// `screen` is `warn` (screen 3 of the mockups), `plain` (screen 1: the
// archive has no choice) or `audio` (screen 2: the user chooses).
export function exportView(facts, { server, includeAssets = true, collection = false, closed = false }) {
  const title = exportTitle(server, collection);
  if (facts.vault_state === 'none') {
    return { screen: closed ? 'closed-no-vault' : 'no-vault', title,
      intro: closed ? t('move-open-this-collection-to-make') : t('move-this-collection-has-no-vault'),
      primary: closed ? t('move-close') : t('move-make-the-vault-and-export') };
  }
  if (!facts.movable) {
    return {
      screen: 'warn',
      title,
      intro: null,
      notice: server ? EXPORT_WARNING : EXPORT_WARNING_DESKTOP,
      error: true,
      rows: [],
      checkbox: null,
      hint: t('move-studio-shows-the-recovery-key'),
      size: null,
      primary: t('move-make-a-recovery-key'),
    };
  }
  const choice = facts.holds_assets;
  const withAssets = choice && includeAssets;
  const bytes = withAssets ? facts.archive_bytes : facts.archive_bytes_without_assets;
  const rows = [
    {
      label: t('move-feeds-and-drafts'),
      summary: [counted(facts.feeds, 'feed', 'feeds'), counted(facts.drafts, 'draft', 'drafts'),
        counted(facts.versions, 'version', 'versions')].join(' · '),
    },
    { label: t('move-people'), summary: counted(facts.people, 'person', 'people') },
    { label: t('move-vault'), summary: vaultText(facts.methods || []) },
    choice
      ? { label: t('move-audio-and-images'), summary: facts.asset_bytes > 0 ? aboutSize(facts.asset_bytes) : t('move-no-audio-and-no-images') }
      : { label: t('move-audio-and-images'), summary: t('move-this-server-keeps-no-audio') },
  ];
  return {
    screen: choice ? 'audio' : 'plain',
    title,
    intro: t('move-studio-makes-one-file-with'),
    notice: EXPORT_NOTICE,
    error: false,
    rows,
    checkbox: choice ? ASSET_CHOICE : null,
    hint: server
      ? t('move-the-export-changes-nothing-this')
      : t('move-the-export-changes-nothing-your'),
    size: `The file is ${aboutSize(bytes)}.`,
    primary: title,
  };
}

// The text of the sheet after the download starts.
export const EXPORT_DONE = {
  get strong() { return t('move-the-download-started'); },
  get text() { return t('move-a-person-who-has-this-file'); },
};

// The text above the recovery key in the export sheet.
export const RECOVERY_KEY_TEXT = 'Studio shows this key one time only. With it, you can open the vault on a different server or in a different Studio.';

// The notice of the Account panel after an import (ADR 0262 item 14,
// screen 8). `origin` is the address of this server. The session has the
// flag `imported` until the user adds a passkey or closes the notice.
export function importedNotice({ origin, passkeys }) {
  const address = `Each connected app must use the address of this server: ${origin}.`;
  return {
    strong: t('move-this-account-came-from-a'),
    text: passkeys ? `Add a passkey for this server. ${address}` : address,
  };
}

// True when the Account panel shows the notice of an import.
export function showsImportNotice(session) {
  return !!session && session.imported === true;
}

// The text of the progress row while Studio sends the file.
export function sendingText(sent, size) {
  return `Sending… ${sizeText(sent)} of ${sizeText(size)}`;
}

export const CHECKING_TEXT = 'Checking the file…';

// The facts rows of the page that opens the vault (screen 6). `check` is the
// answer of the check route.
export function importFacts(check) {
  const account = check.account || {};
  const key = (account.nostr_keys || [])[0];
  const name = account.email || (key ? npubOf(key) : null) || 'No email address';
  const counts = check.counts || {};
  const day = fullDay(check.exported_at);
  return [
    { label: 'Account', summary: name },
    { label: t('move-exported'), summary: `${day} from Studio ${check.studio_version}` },
    {
      label: t('move-content'),
      summary: [counted(counts.feeds, 'feed', 'feeds'), counted(counts.drafts, 'draft', 'drafts'),
        counted(counts.people, 'person', 'people')].join(' · '),
    },
  ];
}

// The ways to open the vault of the file, in sequence. `check.methods` has
// `passphrase`, `recovery` and `nostr`. The extension needs `hasNip07`. The
// remote signer is only on a server (ADR 0262 item 12).
export function importMethods(check, { server, hasNip07 }) {
  const has = (name) => (check.methods || []).includes(name);
  const methods = [];
  if (has('passphrase')) methods.push('passphrase');
  if (has('recovery')) methods.push('recovery');
  if (has('nostr') && (check.nostr_wrappers || []).length > 0) {
    if (hasNip07) methods.push('nip07');
    if (server) methods.push('nip46');
  }
  return methods;
}

// What the open page shows. `mode` is the method that the user selected, or
// `null` for the first method. The result has the form field of the secret
// (`passphrase` or `recovery`), the email field and the buttons.
export function importOpenView(check, { server, hasNip07, mode = null }) {
  const methods = importMethods(check, { server, hasNip07 });
  const secrets = methods.filter((m) => m === 'passphrase' || m === 'recovery');
  const current = secrets.includes(mode) ? mode : secrets[0] || null;
  const others = methods.filter((m) => m !== current);
  const labels = {
    passphrase: t('move-use-the-passphrase'),
    recovery: t('move-use-the-recovery-key'),
    nip07: t('move-use-a-signer-extension'),
    nip46: t('move-use-amber-or-a-bunker'),
  };
  // Only a server needs the email address, and only when the manifest has
  // none and the user opens the vault with a secret.
  const needsEmail = server && check.needs_email === true && current !== null;
  return {
    secret: current,
    needsEmail,
    // The desktop has no account to make. It imports the file.
    intro: server ? t('move-studio-makes-the-account-when') : t('move-studio-imports-the-file-when'),
    primary: current ? (server ? t('move-open-and-make-the-account') : t('move-open-and-import')) : null,
    others: others.map((id) => ({ id, label: labels[id] })),
    noMethod: methods.length === 0,
  };
}

const IMPORT_CAUSES = {
  get unknown_format() { return t('move-the-file-is-not-an'); },
  get newer_schema() { return t('move-the-file-comes-from-a'); },
  get unsafe_path() { return t('move-the-file-has-an-entry'); },
  get link_entry() { return t('move-the-file-has-a-link'); },
  get special_entry() { return t('move-the-file-has-an-entry-that'); },
  get unexpected_entry() { return t('move-the-file-has-an-entry-that-an'); },
  get duplicate_entry() { return t('move-the-file-has-the-same'); },
  get missing_manifest() { return t('move-the-file-has-no-manifest'); },
  get invalid_manifest() { return t('move-the-manifest-of-the-file'); },
  get missing_file() { return t('move-the-file-is-not-complete'); },
  get invalid_collection() { return t('move-the-collection-in-the-file'); },
  get too_many_entries() { return t('move-the-file-has-too-many'); },
  get too_large() { return t('move-the-file-is-larger-than'); },
  get unreadable() { return t('move-studio-cannot-read-the-file'); },
  get no_portable_method() { return t('move-the-vault-in-the-file'); },
};

// The text of a failed import step. `message` is the message of the API. For
// `archive_invalid` it starts with the cause code.
export function importErrorText(code, message = '') {
  if (code === 'archive_invalid') {
    const cause = String(message).split(/[\s:]/)[0];
    return Object.hasOwn(IMPORT_CAUSES, cause)
      ? IMPORT_CAUSES[cause]
      : t('move-studio-cannot-use-this-file');
  }
  return IMPORT_ERRORS[code] || null;
}

const IMPORT_ERRORS = {
  get account_exists() { return t('move-this-server-has-an-account'); },
  get storage_full() { return t('move-the-file-is-larger-than-the'); },
  get bad_size() { return t('move-the-file-is-empty-select'); },
  get too_many_imports() { return t('move-too-many-imports-try-again'); },
  get upload_incomplete() { return t('move-the-server-did-not-get'); },
  get email_required() { return t('move-give-an-email-address-for'); },
  get invalid_email() { return t('move-give-an-email-address'); },
  get pubkey_not_in_archive() { return t('move-this-signer-has-another-key'); },
  get no_nostr_wrapper() { return t('move-the-vault-in-the-file-has'); },
  get collection_not_empty() { return t('move-this-collection-has-feeds-import'); },
  get library_not_empty() { return t('move-the-library-folder-of-this'); },
  get wrong_key() { return t('move-the-passphrase-or-the-key'); },
  get invite_required() { return t('move-sign-up-needs-an-invite'); },
};

// True when the user can try the open step again with other input.
export function canRetryOpen(code) {
  return ['wrong_key', 'email_required', 'invalid_email', 'pubkey_not_in_archive', 'no_nostr_wrapper'].includes(code);
}

// The text above the file button of the import page, by mode.
export function importSelectText(server) {
  return server
    ? t('move-select-the-file-that-export')
    : t('move-select-the-file-that-export-account');
}

export const IMPORT_HINT = 'The import changes no feed and writes nothing to your file hosts.';

export const DESKTOP_IMPORT_HINT = 'Import the file of "Export Account" from a server, to keep your drafts, people and vault.';
