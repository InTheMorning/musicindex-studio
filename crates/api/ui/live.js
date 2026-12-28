// The live item models (ADR 0303, ADR 0042). This module has no Preact and no
// browser state. The Node tests in `ui-tests/live.test.mjs` examine it.
//
// An entry of `live_items` in the draft model has `status`, `start`, `end`,
// `item` (the fields of an item, such as `title` and `guid`), `live_values`
// (each with `uri` and `protocol`), `content_links` (each with `href` and
// `label`) and the entry key `_cid`.

import { t } from './text.js';

// The key of a live item: its GUID, or its client ID when it has no GUID.
// The outline and the live item page use this key.
export function liveKey(live) {
  return live.item && live.item.guid ? live.item.guid : `cid-${live._cid}`;
}

// Is this live item the item of the key? The client ID stays the same when
// the GUID changes, so the old key continues to find the item.
export function isLiveItem(live, key) {
  return liveKey(live) === key || `cid-${live._cid}` === key;
}

// Remove one live item from the draft model (ADR 0303 item 38).
export function withoutLive(model, key) {
  return { ...model, live_items: (model.live_items || []).filter((live) => !isLiveItem(live, key)) };
}

// The view to show when the live show of the view is not in the model, for
// example after a discard of the draft that added it. The tab Live Shows
// replaces the page of the show. Gives null when the view needs no change.
export function viewAfterLiveGone(view, model) {
  if (!model || view.page !== 'live') return null;
  if ((model.live_items || []).some((live) => isLiveItem(live, view.track))) return null;
  return { name: 'feed', id: view.id, page: 'lives' };
}

// Set the stream type of one live item in the draft (ADR 0187 item 3).
export function setLiveStreamType(model, guid, mediaType) {
  return {
    ...model,
    live_items: (model.live_items || []).map((live) => {
      if (!live.item || live.item.guid !== guid) return live;
      const enclosure = live.item.enclosure || { url: null, length: null, media_type: null };
      return {
        ...live,
        item: { ...live.item, enclosure: { ...enclosure, media_type: mediaType } },
      };
    }),
  };
}

// The class of the type dot of a live item. Red is only for live now. A
// show that is not live now uses the feed color (musicindex ADR 0156 item 41).
export function liveDot(status) {
  return status === 'live' ? 'live' : 'feed';
}

// The label of a status in the UI.
export function statusLabel(status) {
  switch (status) {
    case 'pending': return t('live-planned');
    case 'live': return t('live-live-now');
    case 'ended': return t('live-ended');
    default: return t('live-no-status');
  }
}

// The next action of a status: the label of the button and the status that
// the status route sets (ADR 0303 item 40). An ended show has no status
// change. Its page has **Plan the Next Show…** (ADR 0380 item 56).
export function nextAction(status) {
  if (status === 'pending') return { label: t('live-go-live'), status: 'live' };
  if (status === 'live') return { label: t('live-end-the-show'), status: 'ended' };
  return null;
}

// The ended show that the sheet "Plan the next show" copies. `adding` is the
// open sheet of the editor. Gives null when the sheet adds a blank show or
// the show is not in the model.
export function showToRepeat(adding, model) {
  if (!adding || !adding.nextAfter) return null;
  return (model.live_items || []).find((live) => live.item.guid === adding.nextAfter) || null;
}

// The summary line of a live item: the status and the start time.
// `timeText` is the start time in the language of the user. The caller gives
// it, so that this module has no date formatting that depends on the browser.
export function showSummary(live, timeText) {
  const label = statusLabel(live.status);
  return timeText ? t('live-status-starts', { status: label, time: timeText }) : label;
}

// A feed grant has no time limit (ADR 0328 item 4).
export function grantActive(grant) {
  return Boolean(grant) && !grant.legacy && grant.ended_at == null;
}

const WRITE_TEXT = {
  get create() { return t('live-made-the-show'); },
  get change() { return t('live-changed-the-show'); },
  get delete() { return t('live-deleted-the-show'); },
  get status() { return t('live-changed-the-status'); },
  get go_live() { return t('live-went-live'); },
  get end() { return t('live-ended-the-show'); },
  get set_live_value() { return t('live-set-the-live-value'); },
  get remove_live_value() { return t('live-removed-the-live-value'); },
};

// What a refused change says: the change that did not happen.
const REFUSED_TEXT = {
  get create() { return t('live-show-not-made'); },
  get change() { return t('live-show-not-changed'); },
  get delete() { return t('live-show-not-deleted'); },
  get status() { return t('live-status-not-changed'); },
  get go_live() { return t('live-not-started'); },
  get end() { return t('live-not-ended'); },
  get set_live_value() { return t('live-live-value-not-set'); },
  get remove_live_value() { return t('live-live-value-not-removed'); },
};

// The cause of a refused granted write (ADR 0110 item 43). The core gives
// the cause name.
const CAUSE_TEXT = {
  get stream_not_live() { return t('live-the-stream-was-not-live'); },
  get draft_with_changes() { return t('live-the-feed-had-a-draft'); },
  get temporary_expired() { return t('live-the-temporary-area-expired'); },
  get grant_ended() { return t('live-the-grant-had-ended'); },
  get live_value_invalid() { return t('live-studio-refused-the-live-value'); },
  get vault_not_open() { return t('live-the-grant-vault-did-not'); },
};

// One granted write as a line: the app, the change and the time. A refused
// write has a `cause`, and the line gives it (screen 11).
export function grantWriteText(write, timeText, liveItems = []) {
  const live = liveItems.find((item) => item.item.guid === write.item_guid);
  const title = live?.item.title || write.item_guid || t('live-live-show-not-recorded');
  const who = `${write.app_name} · ${title}`;
  if (write.cause) {
    const what = REFUSED_TEXT[write.change] || t('live-change-not-made');
    const why = CAUSE_TEXT[write.cause] || t('live-studio-refused-the-change');
    return `${who} · ${t('live-change-and-cause', { change: what, cause: why })} · ${timeText(write.written_at)}`;
  }
  return `${who} · ${WRITE_TEXT[write.change] || write.change} · ${timeText(write.written_at)}`;
}

// Old show grant records keep the live item GUID on their parent grant.
export function grantHistory(grants = [], liveItems = [], timeText) {
  return grants.flatMap((grant) => (grant.writes || []).map((write) => ({
    ...write, item_guid: write.item_guid || grant.item_guid,
  }))).sort((a, b) => b.written_at - a.written_at)
    .map((write) => grantWriteText(write, timeText, liveItems));
}

// The host of a feed grant (ADR 0058 items 14 and 15).

// Does the host use "My signer"? An nsite or Blossom host signs with the
// signer of the user, or with a key in the vault. `connector` is a row of
// `/connectors`, and its `config` is JSON text. A host of another kind, a
// host without a row and a text that is not JSON give false.
export function hostUsesSigner(connector) {
  if (!connector || !['nsite', 'blossom'].includes(connector.kind)) return false;
  let config = connector.config;
  if (typeof config === 'string') {
    try { config = JSON.parse(config); } catch { return false; }
  }
  return Boolean(config) && config.signing !== 'vault';
}

// A host with "My signer" needs a person to sign each write.
export function grantBoxState(feedHostSigner) {
  if (feedHostSigner) {
    return {
      disabled: true,
      note: t('live-connected-apps-cannot-write-to'),
    };
  }
  return { disabled: false, note: null };
}

// The group of the live show page that shows a problem of the core (ADR 0173
// item 2): `show`, `stream`, `links` or `status`. The page of a show has the
// Stream section for each status, because a live show has no recording
// (ADR 0308 items 3 and 4).
const PROBLEM_GROUPS = { start: 'show', end: 'show', stream: 'stream', contentLink: 'links', 'socket.io': 'live-value', musicindex: 'live-value' };
export function problemGroup(problem) {
  return PROBLEM_GROUPS[problem.field] || 'status';
}

// ---- The stream type and the stream check (ADR 0162) ----

// The value of the "Other…" entry of the stream type menu. It is not a type.
export const OTHER_TYPE = '__other__';

// A type counts as selected by the user when it is not blank at page load
// (ADR 0162 item 5).
export function typeIsSelected(mediaType) {
  return Boolean(mediaType && mediaType.trim());
}

const sameType = (a, b) => a.trim().toLowerCase() === b.trim().toLowerCase();

// What the stream type menu shows. `menu` is the list that the core gives:
// `{ label, media_type }`. A blank type shows no choice. A type that is not
// in the menu shows as "Other…", and the text field shows its text. After
// the user picks "Other…" (`otherPicked`), the text field also shows when
// the text is blank. `value` is the value of the select.
export function typeMenuState(mediaType, menu, otherPicked = false) {
  const text = mediaType || '';
  if (!text.trim() && !otherPicked) return { value: '', showText: false, text };
  const entry = menu.find((option) => sameType(option.media_type, text));
  if (entry && !otherPicked) return { value: entry.media_type, showText: false, text };
  return { value: OTHER_TYPE, showText: true, text };
}

// The type after an address change or a check. The page fills the type only
// until the user selects one (ADR 0162 item 5). An empty type is not a
// selection, so it gets the fill also after an earlier selection. A
// candidate that is not there (an address with no known extension, a check
// with no type) leaves the type as it is.
export function filledType(current, selected, candidate) {
  if (!candidate || (selected && typeIsSelected(current))) return current;
  return candidate;
}

// The result line of a stream check (ADR 0162 item 1). `result` is the
// answer of the core: `{ live, server_type, fill_label, cause }`. The line
// names the type with the menu label that the core gives (item 10).
// `checkedAt` is the time of the check as text, such as "14:05". The warning
// line uses the cause that the core gives.
export function checkLine(result, checkedAt) {
  if (!result) return null;
  if (result.live) {
    const type = result.fill_label || result.server_type || t('live-type-not-given');
    return { warning: false, text: t('live-stream-checked', { type, time: checkedAt }) };
  }
  return { warning: true, text: result.cause || t('live-the-stream-is-not-live') };
}

// Whether the core marked an address field as invalid.
export function hasBadAddress(bad, path) {
  return bad.some((entry) => entry.field === path);
}

// The type warning of a stream check (ADR 0162 item 9). The core gives the
// text when the type of the stream server does not agree with the stream
// type. A type that the user did not select gets the type of the server,
// so it gets no warning.
export function checkTypeWarning(result, selected) {
  if (!selected || !result || !result.type_warning || !result.fill_type) return null;
  return { text: result.type_warning, fillType: result.fill_type, fillLabel: result.fill_label || result.fill_type };
}


// The core gives the warning. This function selects its field.
export function liveValueView(live, problems = []) {
  const values = live.live_values || [];
  return {
    fields: [
      { protocol: 'socket.io', label: t('live-socket-io-address') },
      { protocol: 'musicindex', label: t('live-music-index-address') },
    ].map((field) => ({
      ...field,
      uri: values.find((value) => value.protocol === field.protocol)?.uri || '',
      warning: problems.find((problem) => problem.guid === live.item.guid
        && problem.field === field.protocol)?.text || null,
    })),
    rows: values.filter((value) => !['socket.io', 'musicindex'].includes(value.protocol)),
  };
}

// Keep the server sequence and keys after a save, with the client IDs.
export function savedLiveValues(local = [], saved = [], sent = local) {
  const content = (value) => [value.uri, value.protocol];
  if (JSON.stringify(local.map(content)) !== JSON.stringify(sent.map(content))) return local;
  const remaining = [...local];
  return saved.map((value) => {
    const index = remaining.findIndex((old) => old.uri === value.uri && old.protocol === value.protocol);
    if (index < 0) return value;
    const [old] = remaining.splice(index, 1);
    return { ...value, _cid: old._cid };
  });
}

// Keep the alternate enclosures that the server made or moved at a save (ADR 0380 items 51 to 53).
// An old list in the next save would add the earlier stream address again. `local` and `sent` are the
// live items of the page and of the save. The core changes an entry in its place, or it adds one entry
// at the start. Thus each old entry keeps its client ID, which Undo needs, and gets the key of the server.
export function savedAlternates(local, saved = [], sent = local) {
  const list = local.alternate_enclosures || [];
  const content = (value) => JSON.stringify(value || [], (name, field) => (name === '_cid' || name === 'key' ? undefined : field));
  const added = saved.length - list.length;
  if (content(list) !== content(sent.alternate_enclosures) || content(list) === content(saved) || added < 0 || added > 1) return list;
  const withOldCids = (entries, old, offset = 0) => entries.map((entry, i) => {
    const before = old[i - offset];
    if (!before) return entry;
    return { ...entry, _cid: before._cid, ...(entry.sources ? { sources: withOldCids(entry.sources, before.sources || []) } : {}) };
  });
  const next = withOldCids(saved, list, added);
  // The user changed the address during the save. The added entry belongs to the earlier address.
  return added && local.enclosure?.url !== sent.enclosure?.url ? next.slice(1) : next;
}
