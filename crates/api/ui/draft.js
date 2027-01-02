// The draft of an album feed (task 011, ADR 0022; task 014b, ADR 0029). The
// draft holds the typed model of the feed and saves it to the API on each
// change. Each list entry carries a client ID for the life of the page.
import { useState, useEffect, useRef, useCallback } from './vendor/htm-preact-standalone.module.js';
import { api } from './app.js';
import { savedExplicit } from './explicit.js';
import { withSavedCover } from './cover.js';
import { makeHistory, focusedField, isOperationStep, positions, rekey, keysOf, restoreKeys, restoreGuids, carryCids, carryCidsByContent, clearHistories as clearHistoryMap } from './undohistory.js';
import { changedPlacesWithCids, proposalsWithCids } from './people.js';
import { indexedPath } from './changemark.js';
import { savedAlternates, savedLiveValues } from './live.js';
import { t } from './text.js';
import { errorLine, pageError } from './errors.js';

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

// The restored model of an undo or a redo step, with the keys and the track
// GUIDs of the server draft.
function withServerKeys(feedId, model, generatedDates) {
  const state = serverStates.get(feedId);
  return state ? restoreGuids(restoreKeys(model, state.keys), state.model, generatedDates) : model;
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
// after the send. `sent` is the model that the save sent. After a change of the
// switch, such as an Undo during the save, the addresses belong to the
// earlier switch value and stay local.
export function copyServerFields(local, saved, found, sent = null, generatedDates) {
  const sentItems = new Map((sent ? sent.items : []).map((item) => [item._cid, item]));
  const sentCategories = new Map(sent?.categories?.map((entry) => [entry._cid, entry]));
  const sameSeason = (a, b) => a?.value === b?.value && a?.name === b?.name;
  const savedDate = (item, from, before, cid) => {
    const date = { pub_date_time: from.pub_date_time, pub_date: from.pub_date };
    // Undo can use a date that the core supplied.
    if (before && before.pub_date_time == null && before.pub_date == null
      && (date.pub_date_time != null || date.pub_date != null)) {
      generatedDates?.set(cid, date);
    }
    return before && item.pub_date_time === before.pub_date_time && item.pub_date === before.pub_date ? date : {};
  };
  const url = (item) => (item.enclosure ? item.enclosure.url : undefined);
  return {
    ...local,
    ...savedExplicit(local, saved, sent),
    ...(sent && local.op3 === sent.op3 ? { op3: saved.op3 } : {}),
    ...(local.categories && { categories: local.categories.map((entry) => {
      const before = sentCategories.get(entry._cid);
      const from = saved.categories?.[found.get(entry._cid)];
      return before && from && entry.text === before.text
        && (entry.subcategory == null) === (before.subcategory == null)
        && entry.subcategory?.text === before.subcategory?.text
        ? { ...entry, subcategory: from.subcategory }
        : entry;
    }) }),
    live_items: (local.live_items || []).map((live) => {
      const index = found.get(live._cid);
      const from = index === undefined ? null : saved.live_items?.[index];
      const before = sent?.live_items?.find((entry) => entry._cid === live._cid);
      if (!from) return live;
      return {
        ...live,
        live_values: savedLiveValues(live.live_values, withCids(from.live_values), before?.live_values),
        item: {
          ...live.item,
          ...savedDate(live.item, from.item, before?.item, live._cid),
          guid: live.item.guid || from.item.guid,
          alternate_enclosures: savedAlternates(live.item, withCids(from.item.alternate_enclosures), before?.item),
        },
      };
    }),
    items: local.items.map((item) => {
      const index = found.get(item._cid);
      const from = index === undefined ? null : saved.items[index];
      if (!from) return item;
      const before = sentItems.get(item._cid);
      const next = {
        ...item,
        ...savedExplicit(item, from, before),
        ...savedDate(item, from, before, item._cid),
        guid: item.guid || from.guid,
      };
      if (saved.medium?.toLowerCase() === 'podcast') {
        if (before && item.episode_number_edit === before.episode_number_edit
          && item.episode === before.episode && item.itunes_episode === before.itunes_episode) {
          next.episode = from.episode;
          next.itunes_episode = from.itunes_episode;
          delete next.episode_number_edit;
        }
        if (before && item.season_number_edit === before.season_number_edit
          && sameSeason(item.season, before.season) && item.itunes_season === before.itunes_season) {
          next.season = from.season;
          next.itunes_season = from.itunes_season;
          delete next.season_number_edit;
        }
        if (before && item.itunes_episode_type === before.itunes_episode_type) {
          next.itunes_episode_type = from.itunes_episode_type;
        }
      } else {
        next.episode = from.episode;
        next.itunes_episode = from.itunes_episode;
      }
      if (before && local.op3 === sent.op3 && item.enclosure && from.enclosure && url(before) === url(item)) {
        next.enclosure = { ...item.enclosure, url: from.enclosure.url };
      }
      return next;
    }),
  };
}

// ---- The draft and its automatic save ----

// The work on the draft of each feed. The save of a feed that the user left
// continues, and the feed gets its work back when the user returns.
const works = new Map();

const newWork = (feedId) => ({
  feedId,
  // The draft of the page and its revision on the server.
  current: { current: null },
  revision: { current: null },
  dirty: { current: false },
  inflight: { current: null },
  timer: { current: null },
  pendingChanges: { current: new Set() },
  // The edits during a change route, or null with no such route.
  late: { current: null },
  // The number of server drafts from a save or a route. A read that started
  // before one of them is old.
  received: { current: 0 },
  // The number of edits, for a read that is in progress.
  touched: { current: 0 },
  // The number of reads. An earlier read that fails late changes nothing.
  reads: { current: 0 },
});

function workFor(feedId) {
  if (!works.has(feedId)) works.set(feedId, newWork(feedId));
  return works.get(feedId);
}

const isPending = (work) => Boolean(work.dirty.current || work.inflight.current || work.pendingChanges.current.size);

export const SAVE_DELAY = 700;

// The long status of the draft, for the review sheet (ADR 0029 item 2). The
// toolbar shows a shorter status of its own.
export const STATUS = {
  get loading() { return t('draft-loading-the-draft'); },
  get waiting() { return t('draft-changes-not-saved-yet'); },
  get saving() { return t('draft-saving-the-draft'); },
  get saved() { return t('draft-the-draft-is-saved-the'); },
  get failed() { return t('draft-studio-could-not-save-the'); },
};

// The fields that the core found not correct: the addresses and the Nostr
// keys, each with its model path (ADR 0023, ADR 0074). The editor looks up a
// field by its path in this one list.
export const badFields = (answer) => [
  ...(answer.bad_addresses || []),
  ...(answer.bad_keys || []).map((entry) => ({ ...entry, key: true })),
];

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
  // The work of the current draft. A load for a different feed that ends late
  // does not show its draft.
  const own = workFor(feedId);
  const active = useRef(own);
  active.current = own;
  const { current, revision, dirty, inflight, timer, pendingChanges, late, received, touched, reads } = own;

  const show = (draft) => {
    received.current += 1;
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
    // An answer for the feed before does not replace the page of this feed.
    if (active.current !== own) return;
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

  // The answer of a route. An edit that Studio did not save yet stays: Studio
  // saves it and reads the draft again. When the route changed the draft
  // first, that save stops with `stale_revision`, and the user selects.
  const showAnswer = (answer) => {
    if (active.current !== own) return undefined;
    if (dirty.current || inflight.current) return load(true);
    show(answer);
    return undefined;
  };

  // The answer of a route with no undo step of its own. It clears the undo
  // history (ADR 0375 item 8).
  const showRoute = (answer) => {
    if (active.current !== own) return undefined;
    history.clear();
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
    return showAnswer(answer);
  };

  // A load after Write, Discard or a route other than the draft save clears
  // the undo history (ADR 0227 items 8 and 10). The first load of the page
  // gives `keepHistory` true, so that the history stays when the user comes
  // back to the feed (ADR 0227 item 7). The answer is true when the draft shows.
  const load = useCallback(async (keepHistory = false) => {
    if (feedId === null) {
      setStatus('idle');
      return false;
    }
    if (active.current !== own) return false;
    if (keepHistory !== true) history.clear();
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
    const read = ++reads.current;
    setStatus('loading');
    // The error of an earlier read or save is not the state of this read.
    setError(null);
    try {
      let seen = received.current;
      const before = touched.current;
      let draft = await api(`/feeds/${feedId}/draft`);
      // An edit during the read stays: Studio saves it and reads the draft
      // again. A read that keeps the history also saves the edits before it.
      // After a save during the read, the answer can be the draft before that
      // save.
      while (active.current === own && (received.current !== seen
        || ((keepHistory === true || touched.current !== before) && (dirty.current || inflight.current)))) {
        if (!(await flush())) return false;
        seen = received.current;
        draft = await api(`/feeds/${feedId}/draft`);
      }
      if (active.current !== own) return false;
      show(draft);
      return true;
    } catch (e) {
      if (active.current !== own || read !== reads.current) return false;
      setError(e);
      setStatus('load_failed');
      return false;
    }
  }, [feedId, history]);

  // The draft after a route that read the file again. It clears the undo
  // history. An edit during the route stays, and Studio saves it.
  const reload = () => {
    history.clear();
    return load(true);
  };

  useEffect(() => {
    // A new feed ID means a different draft, or no draft at all. Clear the
    // page first, so that it never shows the draft of the feed before this one
    // while the new draft loads. A feed with a save in progress shows its edits.
    if (!isPending(own)) {
      current.current = null;
      revision.current = null;
    }
    setModel(current.current);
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
    setStepError(null);
    load(true);
    return () => {
      clearTimeout(timer.current);
      // The user opened a different feed or page. Studio saves each edit of
      // this one. After an error, the edits stay in the work of the feed.
      if (isPending(own)) save();
    };
  }, [load]);

  const saveOnce = async () => {
    dirty.current = false;
    const sent = current.current;
    if (active.current === own) setStatus('saving');
    acceptSaved(await api(`/feeds/${feedId}/draft`, {
      method: 'PUT',
      body: { revision: revision.current, model: strip(sent) },
    }), sent);
  };

  // Take the answer of a save of the model `sent`. An edit after the send
  // stays in the draft of the page.
  const acceptSaved = (saved, sent) => {
    const found = positions(sent);
    const synchronized = copyServerFields(rekey(sent, found), saved.model, found, sent, history.generatedDates);
    rememberServer(feedId, synchronized, saved.revision, keysOf(synchronized));
    received.current += 1;
    revision.current = saved.revision;
    const copied = copyServerFields(rekey(current.current, found), saved.model, found, sent);
    current.current = withSavedCover(copied, sent, saved.model);
    // The feed list also gets the state of a feed that the user left. The page
    // of a different feed does not show the result.
    if (saved.draft_state) setDraftState({ id: feedId, state: saved.draft_state });
    if (active.current !== own) return;
    setModel(current.current);
    setChanged(saved.changed);
    setHidden(saved.hidden);
    setOp3Tracks(saved.op3_tracks || null);
    setLinkRoleValues(saved.link_role_values || {});
    setGrantBlocked(saved.grant_blocked_by_draft || null);
    setLiveProblems(saved.live_problems || []);
    if (saved.stream_types) setStreamTypes(saved.stream_types);
    if (saved.has_host !== undefined) setHasHost(saved.has_host);
    setBad(badFields(saved));
    setProposals(proposalsWithCids(saved.proposals, sent));
    setChangedPlaces(changedPlacesWithCids(saved.changed_places, sent));
  };

  // Send each change that is not saved. Only one save runs at a time. This
  // also saves a feed that the user left. Its page shows no result.
  const save = async (skipChanges = false) => {
    clearTimeout(timer.current);
    const failed = (e) => {
      if (active.current !== own) return false;
      setError(e);
      setStatus('failed');
      return false;
    };
    try {
      if (!skipChanges) await Promise.all(pendingChanges.current);
    } catch (e) {
      return failed(e);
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
        return failed(e);
      } finally {
        inflight.current = null;
      }
    }
    if (active.current !== own) return true;
    setError(null);
    setStatus('saved');
    return true;
  };

  // Save, and tell the caller if it can continue. The action of a page does
  // not continue after the user opens a different feed.
  const flush = useCallback(async () => (await save()) && active.current === own, [feedId]);

  // A sheet covers the save error of the page. Its action stops with an error
  // that the sheet shows.
  const saveFirst = async () => {
    if (!(await flush())) throw Object.assign(new Error(t('draft-the-save-of-the-draft')), { code: 'draft_not_saved' });
    return true;
  };

  const saveSoon = () => {
    clearTimeout(timer.current);
    timer.current = setTimeout(flush, SAVE_DELAY);
  };

  const showSteps = () => {
    if (active.current !== own) return;
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
  };

  // Review waits for a change that saves through a separate draft route. The
  // route changes the draft of the server. Studio makes each edit during the
  // request again on the answer. Thus the answer replaces no edit, and the
  // edits replace no change of a different window. `field` is the undo field
  // of the change. Gives false when an earlier save failed.
  const changeSaved = async (work, field = null) => {
    const earlier = [...pendingChanges.current];
    const promise = (async () => {
      await Promise.allSettled(earlier);
      if (!(await save(true))) return false;
      const sent = current.current;
      const sentRevision = revision.current;
      const at = Date.now();
      const lateEdits = [];
      late.current = lateEdits;
      let answer;
      try {
        answer = await work();
      } catch (e) {
        for (const edit of lateEdits) history.record(edit.before, edit.field, edit.at);
        showSteps();
        if (dirty.current) saveSoon();
        throw e;
      } finally {
        late.current = null;
      }
      // The change is one undo step (ADR 0375 item 4). An undo step holds the
      // full draft. After a change of a different window, each earlier step
      // would remove that change. Thus the history then starts again.
      const previous = answer.previous_revision;
      if (previous === undefined || previous === sentRevision) history.record(sent, field, at);
      else history.clear();
      show(answer);
      for (const edit of lateEdits) {
        history.record(current.current, edit.field, edit.at);
        current.current = edit.change(current.current);
      }
      if (lateEdits.length) {
        dirty.current = true;
        saveSoon();
      }
      if (active.current !== own) return true;
      if (lateEdits.length) {
        setModel(current.current);
        setStatus('waiting');
      }
      showSteps();
      setEdits((count) => count + 1);
      return true;
    })();
    pendingChanges.current.add(promise);
    try {
      return await promise;
    } finally {
      pendingChanges.current.delete(promise);
    }
  };

  const update = useCallback((change, undoField) => {
    // A late answer for the feed before does not edit this feed.
    if (active.current !== own) return;
    const next = change(current.current);
    if (next === current.current) return;
    setStepError(null);
    const field = undoField === undefined ? focusedField() : undoField;
    if (late.current) late.current.push({ change, field, at: Date.now(), before: current.current });
    else history.record(current.current, field, Date.now());
    current.current = next;
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
    dirty.current = true;
    touched.current += 1;
    setModel(current.current);
    setEdits((n) => n + 1);
    setStatus('waiting');
    saveSoon();
  }, [feedId, flush, history]);

  // Put back one field. An edit during the request stays, as in `changeSaved`.
  const putBack = async (path) => {
    if (feedId === null || !current.current) return false;
    let place = null;
    try {
      return await changeSaved(() => {
        place = indexedPath(path, current.current);
        if (!place) throw pageError(t('draft-this-field-is-not-in'));
        return api(`/feeds/${feedId}/draft/put-back`, {
          method: 'POST',
          body: { revision: revision.current, place },
        });
      }, path);
    } catch (cause) {
      if (active.current !== own) return false;
      const error = cause instanceof Error ? cause : new Error(String(cause));
      error.code = error.code || 'put_back_failed';
      error.text = place
        ? t('draft-studio-could-not-put-back')
        : t('draft-studio-could-not-find-this');
      setError(error);
      setStatus('failed');
      return false;
    }
  };

  // Adds a step for an operation that saves through its own route, such as
  // the menu Kind (ADR 0228 item 2). The step holds `undo` and `redo`.
  const recordOperation = useCallback((step) => {
    if (history === null) return;
    const recorded = history.recordOperation(step);
    if (active.current === own) setStepError(null);
    showSteps();
    return recorded;
  }, [history]);

  // A Catalog control can complete the same operation from a different page.
  const forgetOperation = useCallback((step) => {
    history.forgetOperation(step);
    if (active.current !== own) return;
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
      if (active.current === own) setStepError(errorLine(e, t('draft-studio-could-not-undo-this')));
    }
    if (active.current !== own) return;
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
  }, [feedId, history]);

  // Undo and Redo wait for the answer of a change route. Before the draft
  // loads, there is no model that a step can replace.
  const isLoaded = () => current.current !== null && revision.current !== null;
  const afterRoute = async () => {
    while (pendingChanges.current.size) await Promise.allSettled([...pendingChanges.current]);
    return active.current === own && isLoaded();
  };

  // Restore the prior model and save it (ADR 0227 items 5 and 9).
  const undo = useCallback(async () => {
    if (!(await afterRoute())) return undefined;
    const previous = history.undo(current.current);
    if (previous === null) return;
    if (isOperationStep(previous)) return runStep(previous, 'undo');
    current.current = withServerKeys(feedId, previous, history.generatedDates);
    setModel(current.current);
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
    dirty.current = true;
    setStatus('waiting');
    saveSoon();
  }, [feedId, flush, history, runStep]);

  // Restore the next model and save it (ADR 0227 items 5 and 9).
  const redo = useCallback(async () => {
    if (!(await afterRoute())) return;
    const next = history.redo(current.current);
    if (next === null) return;
    if (isOperationStep(next)) { runStep(next, 'redo'); return; }
    current.current = withServerKeys(feedId, next, history.generatedDates);
    setModel(current.current);
    setCanUndo(history.canUndo);
    setCanRedo(history.canRedo);
    dirty.current = true;
    setStatus('waiting');
    saveSoon();
  }, [feedId, flush, history, runStep]);

  return { model, changed, hidden, op3Tracks, linkRoleValues, grantBlocked, liveProblems, streamTypes, hasHost, draftState, bad, proposals, changedPlaces, status, error, edits, update, putBack, flush, saveFirst, load, reload, show: showRoute, undo, redo, canUndo: canUndo && model !== null, canRedo: canRedo && model !== null, recordOperation, forgetOperation, stepError, changeSaved };
}
