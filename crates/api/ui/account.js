// The account models (ADR 0204 items 31 and 34, ADR 0056 items 6 to 11, ADR
// 0042). This module has no Preact and no browser state. The Node tests in
// `ui-tests/account.test.mjs` examine it.
import { npubOf } from './signing.js';
import { t } from './text.js';
import { pageError } from './errors.js';

export function signInRows({ signer = false, remote = false, passkey = false } = {}) {
  const methods = [signer && 'signer', remote && 'remote', passkey && 'passkey'].filter(Boolean);
  return ['email', ...(methods.length ? ['or', ...methods] : [])];
}

const OTHER_SIGN_IN_TEXT = 'Did you make your account in a different way?';
const SIGN_IN_LABELS = {
  get email() { return t('account-sign-in-with-email'); },
  get signer() { return t('account-sign-in-with-a-signer'); },
  get remote() { return t('account-sign-in-with-amber-or'); },
  get passkey() { return t('account-sign-in-with-a-passkey'); },
};

export function otherSignInMethods(methods = [], attempted = 'email') {
  return {
    text: OTHER_SIGN_IN_TEXT,
    buttons: [...new Set(methods)].filter((id) => id !== attempted && Object.hasOwn(SIGN_IN_LABELS, id))
      .map((id) => ({ id, label: SIGN_IN_LABELS[id] })),
  };
}

export function accountPassphraseRow(settings) {
  return settings?.has_passphrase
    ? { label: t('account-passphrase'), button: t('account-change-the-passphrase') } : null;
}

// Which view does the page show at the start? `session` is the answer of
// `GET /auth/v1/session`. In the mode "server", a locked vault does not stop
// the boot: a route that needs the vault asks for the unlock (ADR 0056 item 9).
// `status` is the answer of `GET /api/v1/status`, or `null`.
export function bootView(session, status) {
  if (!session || session.mode === 'local') return 'local';
  // The vault state of `status` does not change the result on a server.
  void status;
  if (!session.signed_in) return 'sign_in';
  // A session from a recovery sign-in must add a sign-in method first
  // (ADR 0056 item 3).
  return session.recovery ? 'add_method' : 'shell';
}

// Whether two sessions belong to the same account. A user can change the email
// address or the Nostr key, but a change replaces only one of them.
export function sameAccount(before, after) {
  return Boolean((before.email && before.email === after.email)
    || (before.pubkey && before.pubkey === after.pubkey));
}

// The kind of an HTTP authorization event (NIP-98).
export const KIND_HTTP_AUTH = 27235;

// The unsigned sign-in event (ADR 0056 item 6). `origin` is the public
// origin of the server, `challenge` comes from `POST /auth/v1/challenge`,
// and `createdAt` is in seconds.
export function signInEvent(origin, challenge, createdAt) {
  return {
    kind: KIND_HTTP_AUTH,
    created_at: createdAt,
    tags: [
      ['u', `${String(origin).replace(/\/+$/, '')}/auth/v1/nostr`],
      ['method', 'POST'],
      ['challenge', challenge],
    ],
    content: '',
  };
}

// The text of a failed signer call. `text` says what the signer did not
// do. The error of the signer extension follows it, because only that error
// tells a refusal from a closed prompt or a locked signer. The function
// keeps the first 200 characters of the error.
export function signerFailText(text, error) {
  const said = String(error?.message ?? (typeof error === 'string' ? error : '')).trim().slice(0, 200);
  return said ? `${text} The signer said: ${said}` : text;
}

// An email address in lowercase with no space at the start or the end.
export function normalEmail(text) {
  return String(text ?? '').trim().toLowerCase();
}

const AUTH_ERRORS = {
  get sign_in_vault_failed() { return t('account-the-sign-in-method-does'); },
  get sign_in_vault_changed() { return t('account-the-vault-changed-during-the'); },
  get sign_in_failed() { return t('account-the-email-address-or-the'); },
  get email_in_use() { return t('account-another-account-has-this-email'); },
  get invite_required() { return t('account-sign-up-needs-an-invite'); },
  get challenge_invalid() { return t('account-the-sign-in-request-is'); },
  get too_many_attempts() { return t('account-too-many-sign-in-attempts'); },
  get busy() { return t('account-the-server-is-busy-try'); },
  get session_ended() { return t('account-your-session-ended-sign-in'); },
  get wrong_key() { return t('account-the-key-does-not-open'); },
  get no_signer() { return t('account-studio-found-no-signer-extension'); },
  get method_required() { return t('account-add-a-new-sign-in'); },
  get method_not_usable() { return t('account-this-method-cannot-sign-in'); },
  get passkey_no_prf() { return t('account-this-passkey-manager-cannot-open'); },
  get passkey_invalid() { return t('account-the-passkey-was-not-accepted'); },
  get passkey_cancelled() { return t('account-the-passkey-request-was-cancelled'); },
  get passkey_unsupported() { return t('account-this-browser-cannot-give-the'); },
  get passkey_exists() { return t('account-this-passkey-is-already-in'); },
  get last_method() { return t('account-this-is-the-last-way'); },
  get invalid_name() { return t('account-give-the-passkey-a-name'); },
  get vault_locked() { return t('account-unlock-the-vault-first'); },
  get unlock_required() { return t('account-this-change-needs-a-new'); },
};

export const REPLACED_RECOVERY_TEXT = 'Your first recovery key does not open this vault.';

// The recovery sign-in uses the public identity from the sign-in.
export function signInRecovery(error, account = '') {
  if (error?.code !== 'sign_in_vault_failed') return null;
  return { label: t('account-use-the-recovery-key'), account: error.recoveryAccount || error.details?.account || account };
}

// Studio decrypts a new Nostr wrapper before it saves the wrapper.
export async function checkedNostrWrapper(signer, pubkey, key) {
  const ciphertext = await signer.nip44.encrypt(pubkey, key);
  const plain = await signer.nip44.decrypt(pubkey, ciphertext);
  if (plain !== key) throw pageError(t('account-the-signer-did-not-give'));
  return ciphertext;
}

// A NIP-07 sign-in proves that the signer can decrypt its wrapper.
export async function finishNostrSignIn(result, signer, send) {
  const ciphertext = result.key ? await checkedNostrWrapper(signer, result.pubkey, result.key) : result.ciphertext;
  const key = result.key || await signer.nip44.decrypt(result.pubkey, ciphertext);
  return send({ sign_in_token: result.sign_in_token, key, ciphertext: result.key ? ciphertext : null });
}

// The text of the unlock sheet after the answer 401 `unlock_required`
// (ADR 0106 item 4).
export const UNLOCK_AGAIN_TEXT = 'Unlock Studio again to change how you sign in.';

// True for the answer that asks for a recent unlock (ADR 0106 item 2).
export function needsRecentUnlock(error) {
  return !!error && error.status === 401 && error.code === 'unlock_required';
}

const NIP46_ERRORS = {
  get address_not_public() { return t('account-the-server-cannot-connect-to'); },
  get signer_timeout() { return t('account-the-signer-gave-no-answer'); },
  get signer_unavailable() { return t('account-studio-cannot-reach-the-relay'); },
  get bunker_invalid() { return t('account-this-is-not-a-bunker'); },
  get signer_rejected() { return t('account-the-signer-refused-the-request'); },
  get signer_invalid() { return t('account-the-signer-gave-an-answer'); },
  get connection_unknown() { return t('account-the-connection-ended-start-a'); },
  get connection_not_ready() { return t('account-the-signer-is-not-connected'); },
  get connection_busy() { return t('account-a-sign-in-with-this'); },
  get signer_not_connected() { return t('account-this-session-has-no-connected'); },
  get no_nostr_wrapper() { return t('account-the-vault-has-no-key'); },
};

// The text for an error code of the NIP-46 routes. A code of the other auth
// routes gives the text of `authErrorText`.
export function nip46ErrorText(code) {
  return Object.hasOwn(NIP46_ERRORS, code) ? NIP46_ERRORS[code] : authErrorText(code);
}

// The view of an answer of `GET /auth/v1/nip46/{connection}`. `phase` is
// `waiting` while the signer has not answered, `connected` or `failed`. An
// answer that Studio does not know is a failure.
export function nip46State(answer) {
  const state = answer && typeof answer.state === 'string' ? answer.state : '';
  if (state === 'pending') return { phase: 'waiting', pubkey: null, npub: null, error: null };
  if (state === 'connected') {
    const pubkey = typeof answer.pubkey === 'string' ? answer.pubkey : null;
    return { phase: 'connected', pubkey, npub: npubOf(pubkey), error: null };
  }
  const error = state === 'failed' && typeof answer.error === 'string' && answer.error
    ? answer.error
    : 'signer_invalid';
  return { phase: 'failed', pubkey: null, npub: null, error };
}

// True when the text looks like a bunker address of a signer. The server
// does the full check.
export function isBunkerAddress(text) {
  return /^bunker:\/\/[0-9a-f]{64}\?\S+$/i.test(String(text ?? '').trim());
}

// The `src` of an `img` for the SVG text of a QR code from the server.
export function qrSource(svg) {
  return svg ? `data:image/svg+xml;utf8,${encodeURIComponent(svg)}` : '';
}

// The text for an error code of the auth routes. An unknown code gives a
// general text.
export function authErrorText(code) {
  return Object.hasOwn(AUTH_ERRORS, code) ? AUTH_ERRORS[code] : t('account-something-went-wrong-try-again');
}

// The methods of the unlock sheet, in order (ADR 0056 items 7, 10, 15 and
// 24). `session` is the answer of `GET /auth/v1/session`. `hasNip07` is true
// when the browser has `window.nostr`. `hasPasskeys` is true when the browser
// has `PublicKeyCredential`. The method `nip46` shows when the session has a
// connected remote signer (`session.signer`).
export function unlockMethods(session, hasNip07, hasPasskeys = false) {
  // The desktop has one vault with a passphrase and no account (ADR 0106 item 7).
  if (session && session.mode === 'local') return ['passphrase'];
  if (session && session.recovery) return ['recovery'];
  const methods = [];
  if (session && session.email) methods.push('passphrase');
  if (session && session.pubkey && hasNip07) methods.push('nip07');
  if (session && session.pubkey && session.signer) methods.push('nip46');
  if (session && session.passkeys > 0 && hasPasskeys) methods.push('passkey');
  return methods;
}

// The name of an account for the Account panel: the email address, or the
// `npub` of the Nostr key.
export function accountName(session) {
  if (session && session.email) return session.email;
  return (session && npubOf(session.pubkey)) || '';
}

// The text that `POST /auth/v1/account/delete` needs as `confirm`, or `null`
// when the typed text is not the email address or the `npub` of the account.
export function deleteConfirmation(session, typed) {
  const text = String(typed ?? '').trim();
  if (!text || !session) return null;
  if (session.email) return normalEmail(text) === session.email ? session.email : null;
  const npub = npubOf(session.pubkey);
  return npub && text === npub ? npub : null;
}

// The text for a failed recovery sign-in. The server gives `sign_in_failed`
// for an unknown account and for a key that is not correct.
export function recoveryErrorText(code) {
  if (code === 'sign_in_failed') return t('account-the-account-or-the-recovery');
  return authErrorText(code);
}

// The account text of the recovery page (ADR 0056 item 3). It gives an email
// address in lowercase, an `npub`, or `null` for other text. It does no
// bech32 check. The server does that check.
export function recoveryAccount(text) {
  const value = String(text ?? '').trim().toLowerCase();
  if (/^npub1\S+$/.test(value)) return { kind: 'npub', value };
  if (/^[^\s@]+@[^\s@]+$/.test(value)) return { kind: 'email', value };
  return null;
}

// The methods that the page "Add a sign-in method" offers, in order.
// `session` is the answer of `GET /auth/v1/session`. `hasNip07` is true when
// the browser has `window.nostr`. `hasPasskeys` is true when the browser has
// `PublicKeyCredential`.
export function addMethodChoices(session, hasNip07, hasPasskeys = false) {
  const choices = [];
  if (session && session.email) choices.push('passphrase');
  if (session && session.pubkey && hasNip07) choices.push('nip07');
  if (session && session.pubkey) choices.push('nip46');
  if (session && hasPasskeys) choices.push('passkey');
  return choices;
}

// ---- Passkeys with PRF (ADR 0056 items 20 to 24) ----

// The text of a byte array in base64url, with no padding. `bytes` is an
// `ArrayBuffer` or a typed array.
export function toBase64Url(bytes) {
  const view = bytes instanceof ArrayBuffer
    ? new Uint8Array(bytes)
    : new Uint8Array(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let binary = '';
  for (let i = 0; i < view.length; i += 0x8000) {
    binary += String.fromCharCode(...view.subarray(i, i + 0x8000));
  }
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

// The bytes of a base64url text, as a `Uint8Array`.
export function fromBase64Url(text) {
  const base = String(text ?? '').replace(/-/g, '+').replace(/_/g, '/');
  const binary = atob(base + '='.repeat((4 - (base.length % 4)) % 4));
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i);
  return bytes;
}

// The COSE number of ES256. Studio accepts this algorithm only.
export const ES256 = -7;

const PASSKEY_TIMEOUT = 300000;

function prfExtension(options) {
  return { prf: { eval: { first: fromBase64Url(options.prf_salt) } } };
}

// The `publicKey` object for `navigator.credentials.create`. `options` is
// the answer of `POST /auth/v1/passkeys/options`.
export function creationOptions(options) {
  return {
    challenge: fromBase64Url(options.challenge),
    rp: { id: options.rp_id, name: 'Music Index Studio' },
    user: {
      id: fromBase64Url(options.user_handle),
      name: options.user_name,
      displayName: options.user_name,
    },
    pubKeyCredParams: [{ type: 'public-key', alg: ES256 }],
    authenticatorSelection: { residentKey: 'required', requireResidentKey: true, userVerification: 'required' },
    excludeCredentials: (options.exclude || []).map((id) => ({ type: 'public-key', id: fromBase64Url(id) })),
    attestation: 'none',
    timeout: PASSKEY_TIMEOUT,
    extensions: prfExtension(options),
  };
}

// The `publicKey` object for `navigator.credentials.get`. `options` is the
// answer of `POST /auth/v1/passkey/options`. For the assertion after a
// registration, the caller sets `challenge` to `assertion_challenge` and
// `allow` to the new credential.
export function requestOptions(options) {
  return {
    challenge: fromBase64Url(options.challenge),
    rpId: options.rp_id,
    userVerification: 'required',
    allowCredentials: (options.allow || []).map((id) => ({ type: 'public-key', id: fromBase64Url(id) })),
    timeout: PASSKEY_TIMEOUT,
    extensions: prfExtension(options),
  };
}

// The part of a registration that `POST /auth/v1/passkeys` needs, or `null`
// when the browser cannot give the public key or the algorithm.
export function registrationPayload(credential) {
  const response = credential && credential.response;
  if (!response || typeof response.getPublicKey !== 'function'
    || typeof response.getAuthenticatorData !== 'function'
    || typeof response.getPublicKeyAlgorithm !== 'function') return null;
  const key = response.getPublicKey();
  if (!key) return null;
  return {
    client_data: toBase64Url(response.clientDataJSON),
    authenticator_data: toBase64Url(response.getAuthenticatorData()),
    public_key: toBase64Url(key),
    algorithm: response.getPublicKeyAlgorithm(),
  };
}

// The part of an assertion that the passkey routes need.
export function assertionPayload(credential) {
  const response = credential.response;
  return {
    credential_id: toBase64Url(credential.rawId),
    client_data: toBase64Url(response.clientDataJSON),
    authenticator_data: toBase64Url(response.authenticatorData),
    signature: toBase64Url(response.signature),
  };
}

// The PRF output of an assertion in base64url, or `null` when the passkey
// manager gave none.
export function prfOutputOf(credential) {
  const results = credential && typeof credential.getClientExtensionResults === 'function'
    ? credential.getClientExtensionResults()
    : null;
  const first = results && results.prf && results.prf.results && results.prf.results.first;
  return first ? toBase64Url(first) : null;
}

// The error code for a failure of `navigator.credentials`. The user can
// cancel the request, and the request can time out.
export function passkeyBrowserCode(error) {
  if (error && (error.name === 'NotAllowedError' || error.name === 'AbortError')) return 'passkey_cancelled';
  if (error && error.name === 'InvalidStateError') return 'passkey_exists';
  return 'passkey_unsupported';
}

// A name for a new passkey, such as "Passkey 2". `list` is the answer of
// `GET /auth/v1/passkeys`.
export function defaultPasskeyName(list) {
  const names = new Set((list || []).map((item) => item.name));
  for (let n = (list || []).length + 1; ; n += 1) {
    if (!names.has(`Passkey ${n}`)) return `Passkey ${n}`;
  }
}

export function strengthAdvice(strength) {
  return [strength.warning, ...(strength.suggestions || [])].filter(Boolean);
}

export function nip46WaitText(phase) {
  return phase === 'waiting' ? t('account-waiting-for-the-signer-the') : null;
}
