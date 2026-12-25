// The draft of an album feed (task 011, ADR 0022; task 014b, ADR 0029). The
// draft holds the typed model of the feed and saves it to the API on each
// change. Each list entry carries a client ID for the life of the page.
import { useState, useEffect, useRef, useCallback } from './vendor/htm-preact-standalone.module.js';
import { api } from './app.js';
import { withSavedCover } from './cover.js';
import { makeHistory, focusedField, isOperationStep, positions, rekey, keysOf, restoreKeys, carryCids, carryCidsByContent, clearHistories as clearHistoryMap } from './undohistory.js';
import { changedPlacesWithCids, proposalsWithCids } from './people.js';
import { indexedPath } from './changemark.js';
import { savedLiveValues } from './live.js';

const histories = new Map();

// Get the persistent edit history for one feed (ADR 0227 item 7).
function historyFor(feedId) {
  if (!histories.has(feedId)) histories.set(feedId, makeHistory());
  return histories.get(feedId);
}

// Clear the history of each feed changed by a Review route (ADR 0227 item 10).
export function clearHistories(feedIds) {
  clearHistoryMap(histories, feedIds);
}

// The last known server draft of each feed: its revision, its model with
// client IDs, and the key of each client ID. It lives as long as the undo history, so that Undo can give the
// entries of an earlier step their keys in the server draft (ADR 0022 item 5).
const serverStates = new Map();

function rememberServer(feedId, model, revision, keys) {
  serverStates.set(feedId, { model, revision, keys });
}

// The restored model of an undo or a redo step, with the keys of the server
// draft.
function withServerKeys(feedId, model) {
  const state = serverStates.get(feedId);
  return state ? restoreKeys(model, state.keys) : model;
}

// ---- Client IDs and keys ----
// Each list entry gets a client ID (`_cid`) for the life of the page. After a
// save, the position of an entry in the sent list is its new key (ADR 0022
// item 5). The client ID finds that position, also when the user changed the
// model during the save.

let nextCid = 1;

export function withCids(value) {
  if (Array.isArray(value)) {
    return value.map((entry) => (entry && typeof entry === 'object' ? { ...withCids(entry), _cid: nextCid++ } : entry));
  }
  if (value && typeof value === 'object') {
    const copy = {};
    for (const [name, field] of Object.entries(value)) copy[name] = withCids(field);
    return copy;
  }
  return value;
}

// The model without client IDs, as the API gets it.
export function strip(model) {
  return JSON.parse(JSON.stringify(model, (name, value) => (name === '_cid' ? undefined : value)));
}

// The server sets these fields of a track: the GUID of a new track (ADR 0022
// item 7) and the two track numbers (ADR 0024, ADR 0079). Copy them into the
// local model, or the next save would change them back.
//
// The core also sets the OP3 switch and the enclosure address of each track
// (ADR 0076). Copy them from the saved model when the user did not change them
// after the send. `sent` is the model that the save sent.
export function copyServerFields(local, saved, found, sent = null) {
  const sentItems = new Map((sent ? sent.items : []).map((item) => [item._cid, item]));
  const url = (item) => (item.enclosure ? item.enclosure.url : undefined);
  return {
    ...local,
    ...(sent && local.op3 === sent.op3 ? { op3: saved.op3 } : {}),
    live_items: (local.live_items || []).map((live) => {
      const index = found.get(live._cid);
      const from = index === undefined ? null : saved.live_items?.[index];
      const before = sent?.live_items?.find((entry) => entry._cid === live._cid);
      return from ? { ...live, live_values: savedLiveValues(live.live_values, withCids(from.live_values), before?.live_values) } : live;
    }),
    items: local.items.map((item) => {
      const index = found.get(item._cid);
      const from = index === undefined ? null : saved.items[index];
      if (!from) return item;
      const before = sentItems.get(item._cid);
      const next = {
        ...item,
        guid: item.guid || from.guid,
        episode: from.episode,
        itunes_episode: from.itunes_episode,
      };
      if (before && item.enclosure && from.enclosure && url(before) === url(item)) {
        next.enclosure = { ...item.enclosure, url: from.enclosure.url };
      }
      return next;
    }),
  };
}

// ---- The draft and its automatic save ----

export const SAVE_DELAY = 700;

// The long status of the draft, for the review sheet (ADR 0029 item 2). The
// toolbar shows a shorter status of its own.
export const STATUS = {
  loading: 'Loading the draft…',
  waiting: 'Changes not saved yet…',
  saving: 'Saving the draft…',
  saved: 'The draft is saved. The hosted file does not change until you write it.',
  failed: 'Studio could not save the draft.',
};

// The fields that the core found not correct: the addresses and the Nostr
// keys, each with its model path (ADR 0023, ADR 0074). The editor looks up a
// field by its path in this one list.
const badFields = (answer) => [...(answer.bad_addresses || []), ...(answer.bad_keys || []).map((entry) => ({ ...entry, key: true }))];

// The draft of one feed. A feed ID of `null` means that the selected feed
// needs no draft now, for example a feed that is not an album (ADR 0029
// item 4: the shell holds one draft and gives it to the editor).
export function useDraft(feedId) {
  const history = feedId === null ? null : historyFor(feedId);
  const [canUndo, setCanUndo] = useState(false);
  const [canRedo, setCanRedo] = useState(false);
  // The error text of an operation step that failed, or null (ADR 0228 item 5).
  const [stepError, setStepError] = useState(null);
  const [model, setModel] = useState(null);
  const [changed, setChanged] = useState(false);
  // Whether the core says that the feed is hidden from apps (ADR 0065 item 9).
  const [hidden, setHidden] = useState(false);
  // The count of the tracks with the OP3 prefix (ADR 0076 item 7).
  const [op3Tracks, setOp3Tracks] = useState(null);
  const [linkRoleValues, setLinkRoleValues] = useState({});
  // The state `grant_blocked_by_draft` of the feed, or null (ADR 0110 item
  // 42). The core gives it with each draft.
  const [grantBlocked, setGrantBlocked] = useState(null);
  // The problems of the live items, as the core gives them (ADR 0161 item
  // 6). The UI keeps no copy of the rule.
  const [liveProblems, setLiveProblems] = useState([]);
  // The stream type menu, as the core gives it (ADR 0162 item 4). The UI
  // keeps no copy of the types.
  const [streamTypes, setStreamTypes] = useState([]);
  // Whether the feed has a host, or a host choice (ADR 0067 item 6).
  const [hasHost, setHasHost] = useState(true);
  // The state of the feed list for this feed, as the core gives it with
  // each draft (ADR 0259 item 21), with the feed ID. The shell puts it in
  // the feed list. The ID stops a state of the feed before from going to
  // a different feed.
  const [draftState, setDraftState] = useState(null);
  // Each address field that is not correct, by its model path (ADR 0023).
  const [bad, setBad] = useState([]);
  const [proposals, setProposals] = useState([]);
  const [changedPlaces, setChangedPlaces] = useState({ fields: [], new_entries: [], removed_from: [] });
  const [status, setStatus] = useState(feedId === null ? 'idle' : 'loading');
  const [error, setError] = useState(null);
  // The number of user edits. After an edit, a diff is not current.
  const [edits, setEdits] = useState(0);
  const pendingChanges = useRef(new Set());
  const current = useRef(null);
  const revision = useRef(null);
  const dirty = useRef(false);
  const inflight = useRef(null);
  const timer = useRef(null);
  // The feed of the current draft. A load for a different feed that ends
  // late does not show its draft.
  const active = useRef(feedId);
  active.current = feedId;

  const show = (draft) => {
    clearTimeout(timer.current);
    // The entries of the server draft keep their client IDs, so that the
    // undo steps of an earlier visit match them. The same revision matches by
    // key. A different revision, for example after a route changed one field,
    // matches by content.
    const known = serverStates.get(feedId);
    const loaded = withCids(draft.model);
    if (!known) current.current = loaded;
    else if (known.revision === draft.revision) current.current = carryCids(loaded, known.model);
    else current.current = carryCidsByContent(loaded, known.model);
    rememberServer(feedId, current.current, draft.revision, keysOf(current.current));
    revision.current = draft.revision;
    dirty.current = false;
    setModel(current.current);
    setChanged(draft.changed);
    setHidden(draft.hidden);
    setOp3Tracks(draft.op3_tracks || null);
    setLinkRoleValues(draft.link_role_values || {});
    setGrantBlocked(draft.grant_blocked_by_draft || null);
    setLiveProblems(draft.live_problems || []);
    setStreamTypes(draft.stream_types || []);
    setHasHost(draft.has_host !== false);
    setDraftState(draft.draft_state ? { id: feedId, state: draft.draft_state } : null);
    setBad(badFields(draft));
    setProposals(proposalsWithCids(draft.proposals, current.current));
    setChangedPlaces(changedPlacesWithCids(draft.changed_places, current.current));
    setStatus('saved');
    setError(null);
    setStepError(null);
  };

  // A load after Write, Discard or a route other than the draft save clears
  // the undo history (ADR 0227 items 8 and 10). The first load of the page
  // gives `keepHistory` true, so that the history stays when the user comes
  // back to the feed (ADR 0227 item 7).
  const load = useCallback(async (keepHistory = false) => {
    if (feedId === null) {
      setStatus('idle');
      return;
    }
    if (keepHistory !== true) history.clear();
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
    setStatus('loading');
    try {
      const draft = await api(`/feeds/${feedId}/draft`);
      if (active.current === feedId) show(draft);
    } catch (e) {
      if (active.current !== feedId) return;
      setError(e);
      setStatus('failed');
    }
  }, [feedId, history]);

  useEffect(() => {
    // A new feed ID means a different draft, or no draft at all. Clear the
    // old model first, so that the page never shows the draft of the feed
    // before this one while the new draft loads.
    clearTimeout(timer.current);
    current.current = null;
    revision.current = null;
    dirty.current = false;
    setModel(null);
    setChanged(false);
    setHidden(false);
    setOp3Tracks(null);
    setLinkRoleValues({});
    setGrantBlocked(null);
    setLiveProblems([]);
    setDraftState(null);
    setBad([]);
    setProposals([]);
    setChangedPlaces({ fields: [], new_entries: [], removed_from: [] });
    setError(null);
    setEdits(0);
    load(true);
    return () => clearTimeout(timer.current);
  }, [load]);

  const saveOnce = async () => {
    dirty.current = false;
    const sent = current.current;
    setStatus('saving');
    const saved = await api(`/feeds/${feedId}/draft`, {
      method: 'PUT',
      body: { revision: revision.current, model: strip(sent) },
    });
    // The server keeps the save. When the user selected a different feed
    // during the save, this hook does not show the result.
    const found = positions(sent);
    const synchronized = copyServerFields(rekey(sent, found), saved.model, found, sent);
    rememberServer(feedId, synchronized, saved.revision, keysOf(synchronized));
    if (active.current !== feedId) return;
    revision.current = saved.revision;
    const copied = copyServerFields(rekey(current.current, found), saved.model, found, sent);
    current.current = withSavedCover(copied, sent, saved.model);
    setModel(current.current);
    setChanged(saved.changed);
    setHidden(saved.hidden);
    setOp3Tracks(saved.op3_tracks || null);
    setLinkRoleValues(saved.link_role_values || {});
    setGrantBlocked(saved.grant_blocked_by_draft || null);
    setLiveProblems(saved.live_problems || []);
    if (saved.stream_types) setStreamTypes(saved.stream_types);
    if (saved.has_host !== undefined) setHasHost(saved.has_host);
    if (saved.draft_state) setDraftState({ id: feedId, state: saved.draft_state });
    setBad(badFields(saved));
    setProposals(proposalsWithCids(saved.proposals, sent));
    setChangedPlaces(changedPlacesWithCids(saved.changed_places, sent));
  };

  // Send each change that is not saved. Only one save runs at a time.
  const flush = useCallback(async (skipChanges = false) => {
    clearTimeout(timer.current);
    try {
      if (!skipChanges) await Promise.all(pendingChanges.current);
    } catch (e) {
      setError(e);
      setStatus('failed');
      return false;
    }
    while (dirty.current || inflight.current) {
      if (inflight.current) {
        await inflight.current.catch(() => {});
        continue;
      }
      inflight.current = saveOnce();
      try {
        await inflight.current;
      } catch (e) {
        dirty.current = true;
        setError(e);
        setStatus('failed');
        return false;
      } finally {
        inflight.current = null;
      }
    }
    setError(null);
    setStatus('saved');
    return true;
  }, [feedId]);

  // Review waits for a change that saves through a separate draft route.
  const changeSaved = async (work) => {
    const promise = (async () => {
      if (!(await flush(true))) return;
      history.record(current.current, focusedField(), Date.now());
      const answer = await work();
      if (active.current !== feedId) return;
      show(answer);
      setCanUndo(history.canUndo);
      setCanRedo(history.canRedo);
      setEdits((count) => count + 1);
    })();
    pendingChanges.current.add(promise);
    try {
      return await promise;
    } finally {
      pendingChanges.current.delete(promise);
    }
  };

  const update = useCallback((change, undoField) => {
    setStepError(null);
    history.record(current.current, undoField === undefined ? focusedField() : undoField, Date.now());
    current.current = change(current.current);
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
    dirty.current = true;
    setModel(current.current);
    setEdits((n) => n + 1);
    setStatus('waiting');
    clearTimeout(timer.current);
    timer.current = setTimeout(flush, SAVE_DELAY);
  }, [flush, history]);

  const putBack = useCallback(async (path) => {
    if (feedId === null || !current.current) return false;
    if (!(await flush())) return false;
    const place = indexedPath(path, current.current);
    if (!place) {
      const error = new Error('Studio could not find this field in the draft. Load the draft again, then retry Undo. (ADR 0301 item 3).');
      error.code = 'put_back_failed';
      setError(error);
      setStatus('failed');
      return false;
    }
    const before = current.current;
    try {
      const answer = await api(`/feeds/${feedId}/draft/put-back`, {
        method: 'POST',
        body: { revision: revision.current, place },
      });
      history.record(before, path, Date.now());
      setCanUndo(history.canUndo);
      setCanRedo(history.canRedo);
      if (active.current === feedId) show(answer);
      return true;
    } catch (cause) {
      const error = cause instanceof Error ? cause : new Error(String(cause));
      error.code = error.code || 'put_back_failed';
      error.message = 'Studio could not put back this field. Load the draft again, then retry Undo. (ADR 0301 item 4).';
      setError(error);
      setStatus('failed');
      return false;
    }
  }, [feedId, flush, history]);

  // Adds a step for an operation that saves through its own route, such as
  // the menu Kind (ADR 0228 item 2). The step holds `undo` and `redo`.
  const recordOperation = useCallback((step) => {
    if (history === null) return;
    setStepError(null);
    const recorded = history.recordOperation(step);
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
    return recorded;
  }, [history]);

  // A Catalog control can complete the same operation from a different page.
  const forgetOperation = useCallback((step) => {
    history.forgetOperation(step);
    if (active.current !== feedId) return;
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
  }, [feedId, history]);

  // Runs one side of an operation step. A failure removes the step and gives
  // its error text to the bar (ADR 0228 item 5).
  const runStep = useCallback(async (step, direction) => {
    setStepError(null);
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
    try {
      await history.perform(step, direction);
    } catch (e) {
      setStepError((e && e.message) || 'Studio could not undo this action.');
    }
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
  }, [history]);

  // Restore the prior model and save it (ADR 0227 items 5 and 9).
  const undo = useCallback(() => {
    const previous = history.undo(current.current);
    if (previous === null) return;
    if (isOperationStep(previous)) return runStep(previous, 'undo');
    current.current = withServerKeys(feedId, previous);
    setModel(current.current);
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
    dirty.current = true;
    setStatus('waiting');
    clearTimeout(timer.current);
    timer.current = setTimeout(flush, SAVE_DELAY);
  }, [feedId, flush, history, runStep]);

  // Restore the next model and save it (ADR 0227 items 5 and 9).
  const redo = useCallback(() => {
    const next = history.redo(current.current);
    if (next === null) return;
    if (isOperationStep(next)) { runStep(next, 'redo'); return; }
    current.current = withServerKeys(feedId, next);
    setModel(current.current);
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
    dirty.current = true;
    setStatus('waiting');
    clearTimeout(timer.current);
    timer.current = setTimeout(flush, SAVE_DELAY);
  }, [feedId, flush, history, runStep]);

  return { model, changed, hidden, op3Tracks, linkRoleValues, grantBlocked, liveProblems, streamTypes, hasHost, draftState, bad, proposals, changedPlaces, status, error, edits, update, putBack, flush, load, show, undo, redo, canUndo, canRedo, recordOperation, forgetOperation, stepError, changeSaved };
}
