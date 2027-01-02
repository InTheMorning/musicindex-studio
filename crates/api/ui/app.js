import { DownloadNotice, SaveNotice } from './savenoticeview.js';
// Music Index Studio UI (ADR 0016). Preact and htm, with no build step.
import { addressAfterBlur } from './address.js';
import { missingRequired, requiredError } from './required.js';
import { html, render, useState, useEffect, useLayoutEffect, useCallback, useRef, useContext, createContext } from './vendor/htm-preact-standalone.module.js';
import { requestFilePicker, findingTarget, releaseChecklist, feedCheckRow, narrowFeedCheckLine, narrowReleaseChecklistLine, repairAddresses, OPEN_ACTIONS } from './feedcheck.js';
import { pageSequence, settingsTabs, feedTabChangeCounts } from './pages.js';
import { useFieldList, RowList, PickerLayout, SearchResults } from './pickers.js';
import { uiScales, SCALE_KEY, normalizeScale, measureWindowUnits } from './uiscale.js';
import { quietBarLabel, quietBarHint, quietBarOn, storeQuietBar } from './quietbar.js';
import { lockHint, startHint, lockedVaultUnlock, lockChoiceText, unlockView, vaultStepFor, lockCredentialRows } from './vaultlock.js';
import { filesOf, pageLanguage, setTexts, textLanguage, t, tNodes } from './text.js';
import { serverFilesRows, sizeText, serverFilesNote } from './assets.js';
import { failedLine, hostOf } from './failures.js';
import { mergeIsNecessary, OPEN_REVIEW, OPEN_VERSIONS, OPEN_MERGE, OPEN_FEED_MOVE, PublisherPath, MoveAllSheet, MoveRefusal, HostFolderTree, PageChangeSheet, GatherPagesSheet, AlbumEditor, DraftToolbar, VersionsSheet, useOpenVersions, OpenChangeSetContext, useSheet, DiffView, OutsideReview, IndexWarning, signPlanned, currentSignerChoice, ANNOUNCE_RELOAD, OUTSIDE_RECHECK, OUTSIDE_TAKE, restoreDeletedFile, AnnounceChoice, useAnnounceChoice, InvalidValues, GuidChangePanel, UndoButtons, useUndoKeys, DeleteUndoBar, DeleteUndoLine, removeFeedFromCollection, ManualUploadSheet, LinkRefusal, HostAddressReview, HostOperations, breakableText } from './editor.js';
import { removeLabel, folderWriteReview } from './writeresult.js';
import {
  recipientKey,
  outcomeText, blockedText, operationLine, nameOf, writableIds, firstOpenId, initialStatuses, refreshedStatuses, startWrite,
  finishWrite, nextToWrite, retryStatuses, statusText, statusError, writeLabel, hasWrittenFeed, setAfterWrite, requiredWritePending, pendingWriteDependencies,
} from './recipients.js';
import {
  bootView, sameAccount, signInEvent, normalEmail, authErrorText, unlockMethods, accountName, deleteConfirmation,
  recoveryAccount, addMethodChoices, recoveryErrorText,
  toBase64Url, creationOptions, requestOptions, registrationPayload, assertionPayload,
  prfOutputOf, passkeyBrowserCode, defaultPasskeyName,
  nip46State, nip46ErrorText, isBunkerAddress, qrSource, unlockAgainText, needsRecentUnlock,
  signerFailText, signInRows, otherSignInMethods, accountPassphraseRow,
  checkedNostrWrapper, finishNostrSignIn, signInRecovery, replacedRecoveryText,
  strengthAdvice, nip46WaitText,
} from './account.js';
import { addMenuEntries, addSearchRows, addPageSearchGroups, pageSearchPickStep, makePageStep, foundReleaseStep, addRowIsArtist, addSheetRows, addResultMark, addFoundValues, makeHostSelection, releaseFindSummary, foundPageAction, foundPageInCollection, foundPageValues, foundPages, foundIndexPage, findLabel, makeTypes, releaseKinds, makeFields, makeTitle, IMPORT_TITLES, feedFileStart, freeFeedFile, parentCard, shouldAddTracksAfterNewRelease, makeTypeVisible, folderMatchReport, deepFolderReport, skippedFolderReport, startSelection as startFeedSelection, feedsLeft, toggleSelection, copyValueLabel, sourceHostValueIds, sourceHostLine, sourceHostTitle, copyLine, hiddenFeedSelection, bringFilesLabel, missingRecipientLine, copyNoticeText, openReleaseLinkError } from './addfeeds.js';
import { conflictNotice } from './conflict.js';
import { HostPicker, hostPickerGroups } from './hostpicker.js';
import { dropResult, sources } from './picker.js';
import { hostCardModel, hostLinkNotice, hostTestModel, layoutOptions, layoutPatternOf, hostFilesTree, hostFolderFiles, hostFileMenu, hostNamedPath, hostRenamePath, hostMovePath, hostFolderPaths, hostFolderLine, foundListPlace, hostFileUploadErrorTitle, refreshHostFileChanges } from './hostcard.js';
import { HOST_STEPS, S3_PROVIDERS, s3ProviderFields, sftpLoginOptions } from './hoststeps.js';
import { WELCOME, HOST_STEP, showWelcome, welcomeSteps, pathTexts, hostStepModel, hostTypeOptions, HOST_ROWS, uploadHostModel, suggestedHostAddress, firstPageModel, makeWelcomePages, releaseAdd, releaseArtistChoices, libraryResult } from './welcome.js';
import { isLiveItem } from './live.js';
import { appRowLines, pairingPhase, pairingNotice, doneRemovesApp, pairingNext } from './apps.js';
import { CONFIRMS, askSheetOnEscape, confirmButtons, cancelOnEnter } from './confirms.js';
import { changeTitle, afterDiscard, changeLine, changeSetView } from './people.js';
import { makeSettingsDraft, changeSetting, settingsDraftView, discardSettings, saveSettings, draftAfterSave, errorsAfterSave, asksSettingsLeave, lockStartMenu, SETTING_TABS } from './settingsdraft.js';
import { changedFieldButton, changeCountLabel, changeCountName } from './changemark.js';
import { makeHistory, catalogUndoButtons, catalogRecordExists, pruneCatalogRecords } from './undohistory.js';
import { DeleteUndoProvider, useDeleteUndo, undoNoticeText, UNDO_COMPLETE } from './undonotice.js';

// The undo history of the Settings draft. It stays when the user opens a
// different page and comes back (ADR 0227 item 7).
const settingsHistory = makeHistory();
import { InboxPage } from './inboxpage.js';
import { PeoplePage, PersonPage, CheckPage, WalletPage, PersonArt, useLookup, useReviewFindings, ReviewPanels, ReviewCorrectSheet } from './peoplepages.js';
import { deletedNotice } from './feeddelete.js';
import { addressDifferenceRows, checkingMark, OUTSIDE_LIMIT, outsideSettingLabel, outsideSettingHint, NOT_SAVED_MARK, notWrittenPages, outsideMark, outsideNotice, noticeCheck, readOnlyHostNotice, indexNotice, releaseMusicIndexLink, musicIndexLineEmpty, moveNotice, moveAgainDelay, writeNotice, writeNoticeMenu, writeWaitView, nextNoticeLoad, reloadChecksIndex, limiter, panelSet, stateMark, feedsToCheck, newerStudioNotice, startNotice, startsNow, conflictFeedView, mergeFeedView, canRefreshFeed, followMoveReview } from './outsidecheck.js';
import { collectionMark, collectionRow, collectionSectionActions, collectionSheet, collectionAction, switchCollectionRows, closedExportHint, collectionsHint, openingText } from './collectionlist.js';
import { localInputToIso, isoToLocalInput, zoneHint, nowInput, unreadDateHint, splitLocalInput, joinLocalInput, hourOptions, minuteOptions, displayDate, displayDateTime, clockTime } from './datetime.js';
import { durationText, readDuration, durationError, unreadDurationHint } from './duration.js';
import { coverOf } from './cover.js';
import { heldMap, imageSource } from './media.js';
import { SignerConnect } from './signer.js';
import { dropHandlers, watchFileDrags, accountDropResult } from './filedrop.js';
import { badValuesView, guidText, guidTextKey, reviewCheckToken, reviewGuidBlocked } from './review.js';
import { useDraft, clearHistories } from './draft.js';
import { NOT_FOUND, creditKey, roleFinder, roleNames, setRoleNames, menuChoice, fromChoice, roleOptions, groupChoice, rolePlaceholder, otherRole, otherHint, noRoleHint } from './roles.js';
import { RETRY_DELAYS, findUpload, missingParts, partCount, partRange, receivedBytes } from './upload.js';
import { canTryAgain, errorStep, noticeParts, pageError, retryHelps, writeFailParts } from './errors.js';
import {
  exportView, exportTitle, factsWithVault, assetChoice, EXPORT_DONE, recoveryKeyText, importedNotice, showsImportNotice, sendingText, checkingText,
  importFacts, importOpenView, importErrorText, importSelectText, importHint, desktopImportHint,
} from './move.js';
import {
  mediumKind, feedKind, FIRST_CLASS_ROLES, roleWord, kindGlow, isEditable, isReadOnly, isPublisher, isPlaylist, isPodcast, isPersonFeed, noFileNotice, trackIndexOf,
  placeText, draftLabel, toolbarStatus, leftPanel, releasesList, artistNameGroups, artistMenuItems, overviewModel, sameGuidGroups, overviewFilter, notWrittenFeeds, legacyNav, addressSearch, sortLabel, sortEntries, mosaicCells, otherFeedText, mediumProblemView, mediumProblemCause, feedCover,
  startNav, pushView, backNav, forwardNav, overviewView, canBack, canForward, setScroll,
  isFeedView, openFeedView, newFeedView, navAtWidth, toggleRow, revealRows, pageTabs, tabsFit, tabEdgeFades, narrowHeadText, hasRole, showsRootButtons, rootNav, segmentKey, isTabChange, pageStateView, makeRequestOrder, readAgainClass, discoveredHostView } from './shell.js';
import { pageActions, catalogRowMenu, headMenuItems, narrowHeadMenuItems, catalogReview,
  pageDropRows, pageDropDecision, topDropChanges, leaveAllBody, previewPath, startSelection, pageChangeBody } from './movepages.js';
import {
  eventsToSign, changeSetEventsToSign, signerChoice, signerNeed, signSummary, signErrorText,
  npubOf, addressLines, linesText, blossomDefaultName, siteAddress, siteNameFromGuid, isNsec,
} from './signing.js';
import { onTreeKey } from './listkeys.js';
import { MenuControl } from './menu.js';
export { MenuControl } from './menu.js';

// ---- Access token (ADR 0017) ----
// The API gives the UI address with the token in the fragment. The UI keeps
// it in session storage and removes it from the address bar.

const TOKEN_KEY = 'studio-token';

function takeToken() {
  const match = location.hash.match(/token=([0-9a-f]+)/);
  if (match) {
    try { sessionStorage.setItem(TOKEN_KEY, match[1]); } catch (_) {}
    history.replaceState(null, '', location.pathname + location.search);
    return match[1];
  }
  try { return sessionStorage.getItem(TOKEN_KEY); } catch (_) { return null; }
}

const token = takeToken();

class ApiError extends Error {
  constructor(status, code, message, details, text = message) {
    super(message);
    this.status = status;
    this.code = code;
    // The sentence for the user, in the language of the page. A server error
    // with no such sentence has null.
    this.text = text;
    // The data that the core gives with the error, such as the hops of
    // `bad_move_link` (ADR 0126 item 10).
    this.details = details;
  }
}

// ---- The mode of the server (ADR 0204 items 34, 36 and 39) ----
// `GET /auth/v1/session` tells the UI which shell serves it. On a server,
// `api()` sends the CSRF token of the session in `X-Studio-CSRF` and sends no
// `Authorization` header. The CSRF token stays in memory only.

let serverMode = false;
let csrfToken = null;
// False for a server with `--hold-assets off` (ADR 0105). `Studio` sets it
// from the status route before it shows the shell.
let holdAssets = true;
// True in the desktop app, which has many collections (ADR 0149 item 5).
let hasCollections = false;
// True when the desktop app gives the save sheet (ADR 0305 item 105).
let hasFileSaver = false;
let hasFolderReveal = false;

export function canShowFolder() {
  return !serverMode && hasFolderReveal;
}

// True when Export People opens the save sheet. A browser and the server
// mode download the file (ADR 0305 item 108).
export function canSavePeople() {
  return !serverMode && hasFileSaver;
}
// `App` sets these two functions. `onUnlockNeeded(reason)` gives a promise
// that is true after an unlock and false when the user closes the unlock
// sheet. `reason` is a text for the sheet, or null.
let onUnlockNeeded = null;
let onSessionLost = null;
let unlocking = null;
// A lock from Lock Studio stays until the user unlocks. A timed lock reads the keyring again (ADR 0340 item 8).
let lockedByUser = false;

// True in the desktop app, which has the route of the folder dialog of the
// system (ADR 0180 item 8).
export function inDesktopApp() {
  return !serverMode && hasCollections;
}

// Keep the mode and the CSRF token of a session response.
function applySession(session) {
  serverMode = session.mode === 'server';
  hasCollections = session.collections === true;
  hasFileSaver = session.file_saver === true;
  hasFolderReveal = session.show_folder === true;
  csrfToken = serverMode && session.signed_in !== false ? session.csrf || null : null;
}

// The mode of the server for the pages: `server` is true on a server, and
// `holdAssets` is false when the server keeps no audio and no images, and
// `collections` is true when the shell has a list of collections.
export function assetMode() {
  return { server: serverMode, holdAssets: !serverMode || holdAssets, collections: hasCollections };
}

// Ask for an unlock. Parallel requests share one sheet.
function askUnlock(reason = null, vaultStep = null) {
  if (!onUnlockNeeded) return Promise.resolve(false);
  if (!unlocking) unlocking = onUnlockNeeded(reason, vaultStep).finally(() => { unlocking = null; });
  return unlocking;
}

const unlockLockedVault = lockedVaultUnlock({
  desktop: () => !serverMode,
  unlockDevice: () => api('/vault/unlock-device', { method: 'POST' }),
  ask: (reason) => askUnlock(reason),
});

// Run a request. The answer 423 `vault_locked` opens the unlock sheet (ADR 0142 item 6), and after an unlock the request runs one more time. The answer 401
// `unlock_required` does the same, in both shells, and the sheet says why (ADR 0106 items 4 and 7). If the user
// closes the sheet, the request gives its error. The answer 401
// `session_required` or `session_ended` shows the sign-in page.
async function withUnlock(work) {
  for (let attempt = 0; ; attempt += 1) {
    try {
      return await work();
    } catch (error) {
      // The release of this request exists. A second request makes it again.
      if (error.details?.release_id != null) throw error;
      if (!serverMode && vaultStepFor(error) && attempt === 0 && await askUnlock(null, 'create')) continue;
      if (error.status === 423 && error.code === 'vault_locked' && attempt === 0 && await unlockLockedVault()) continue;
      if (needsRecentUnlock(error) && attempt === 0 && await askUnlock(unlockAgainText())) continue;
      if (serverMode && error.status === 401 && (error.code === 'session_required' || error.code === 'session_ended') && onSessionLost) {
        onSessionLost();
      }
      throw error;
    }
  }
}

// Loads the texts of the page language (musicindex ADR 0162 R-LANG-2). It is
// the one request that does not go through `exchange`: a text file has its
// language in its name.
async function loadTexts() {
  const tag = pageLanguage(navigator.languages ?? []);
  const sources = await Promise.all(filesOf(tag).map(async (file) => {
    const response = await fetch(`/ui/texts/${file}.ftl`);
    if (!response.ok) throw new Error(`texts/${file}.ftl: status ${response.status}`);
    return [file, await response.text()];
  }));
  setTexts(tag, sources);
  document.documentElement.lang = tag;
}

// One request and its answer. `raw` is true for a response that is not JSON,
// such as an image (ADR 0025). It then gives the body as a `Blob` instead of
// parsed JSON. A `File` or `Blob` body, such as the body of an upload (task
// 018d), goes to the route as-is, with no JSON wrapper and no Content-Type
// header of this function. The browser sets the Content-Type header of a
// `Blob` body.
async function exchange(url, headers, { method = 'GET', body, raw = false, signal }) {
  const isBlob = body instanceof Blob;
  if (body !== undefined && !isBlob) headers['Content-Type'] = 'application/json';
  headers['Accept-Language'] = textLanguage();
  let response;
  try {
    response = await fetch(url, {
      method,
      headers,
      signal,
      body: body === undefined ? undefined : isBlob ? body : JSON.stringify(body),
    });
  } catch (_) {
    throw new ApiError(0, 'offline', t('app-studio-does-not-answer-make'));
  }
  if (raw && response.ok) return response.blob();
  const data = await response.json().catch(() => null);
  if (!response.ok) {
    const error = data && data.error ? data.error : { code: 'unknown', message: response.statusText };
    throw new ApiError(response.status, error.code, error.message, error.details, error.text || null);
  }
  return data;
}

// Save the file of a media ticket to this device (ADR 0105 item 15, ADR
// 0107 item 7). The link has the `download` attribute, so the tab does not
// navigate. A navigation stops each request of the page that has not ended,
// and Studio then shows "Studio does not answer". The server gives the file
// name, and `name` is only a start value for the browser.
export function saveTicket(ticket, name = '') {
  const link = document.createElement('a');
  link.href = `/media/download?ticket=${encodeURIComponent(ticket)}`;
  link.download = name;
  link.hidden = true;
  document.body.appendChild(link);
  link.click();
  link.remove();
}

export function api(path, options = {}) {
  // A change can add or remove a file that only Studio holds (ADR 0109
  // item 5), so the next read of that list asks again.
  if (options.method && options.method !== 'GET') { heldCache = null; heldImages.clear(); }
  const request = () => {
    const headers = serverMode ? { 'X-Studio-CSRF': csrfToken || '' } : { Authorization: `Bearer ${token}` };
    return exchange(`/api/v1${path}`, headers, options);
  };
  return !serverMode && path.startsWith('/vault/unlock') ? request() : withUnlock(request);
}

// ADR 0279 item 13: when the focus leaves an address field, the core gives
// the repair of a short address. `apply` gets the repair only while the field
// holds the text that Studio sent. A failed request keeps the text.
export async function repairOnBlur(event, apply) {
  const input = event.currentTarget;
  const sent = input.value;
  if (!sent) return;
  try {
    const answer = await api('/address/repair', { method: 'POST', body: { text: sent } });
    // The field can have a newer text when the answer arrives.
    const repair = addressAfterBlur(input.value, sent, answer);
    if (repair !== null) apply(repair);
  } catch (_) {
    // The field keeps the typed text.
  }
}

// ---- Uploads in parts (ADR 0059 items 1 to 6) ----

const wait = (milliseconds) => new Promise((resolve) => { setTimeout(resolve, milliseconds); });

// Send one file to a feed in parts, and finish the upload. The result is the
// facts of the import, as the full upload route gave them before. An open
// upload of the same file continues from its first missing part, also after
// a closed page. A failed part is sent again 3 times, after 1, 2 and 4
// seconds. `onProgress(bytes)` gets the bytes that Studio has, and
// `onRetry(true)` and `onRetry(false)` tell that a part waits for a new try.
// An aborted `signal` stops the upload, removes its parts and gives an error.
// With `stage`, the result is the facts and the ID of the upload, with no import.
export async function sendInParts(feedId, file, { replace = false, replaces = null, place = null, stage = false, signal, onProgress = () => {}, onRetry = () => {} } = {}) {
  const open = await api(`/feeds/${feedId}/uploads`, { signal });
  let upload = findUpload(open.filter((u) => !sendingUploads.has(u.upload) && u.replace === replace && (u.replaces || null) === replaces), file.name, file.size);
  if (!upload) {
    const started = await api(`/feeds/${feedId}/uploads`, { method: 'POST', body: { name: file.name, size: file.size, replace, replaces } });
    upload = { upload: started.upload, part_size: started.part_size, received: [] };
  }
  sendingUploads.add(upload.upload);
  try {
    await sendMissingParts(upload, file, { signal, onProgress, onRetry });
  } finally {
    sendingUploads.delete(upload.upload);
  }
  if (stage) {
    const result = await api(`/uploads/${upload.upload}?facts=true`);
    return { ...result.facts, upload: upload.upload };
  }
  return finishPartUpload(upload.upload, place);
}

// The uploads that this page sends now. A second upload of the same file does
// not continue one of them, because the stop of one would stop the two.
const sendingUploads = new Set();

async function sendMissingParts(upload, file, { signal, onProgress, onRetry }) {
  const endIfStopped = () => {
    if (!signal?.aborted) return;
    // The field does not wait for this answer.
    api(`/uploads/${upload.upload}`, { method: 'DELETE' }).catch(() => {});
    signal.throwIfAborted();
  };
  endIfStopped();
  let received = upload.received;
  onProgress(receivedBytes(file.size, upload.part_size, received));
  for (const n of missingParts(file.size, upload.part_size, received)) {
    const range = partRange(n, file.size, upload.part_size);
    for (let attempt = 0; ; attempt += 1) {
      try {
        const state = await api(`/uploads/${upload.upload}/parts/${n}`, { method: 'PUT', body: file.slice(range.start, range.end), signal });
        received = state.received;
        onRetry(false);
        break;
      } catch (error) {
        endIfStopped();
        // A part is sent again only after a failure that a new try can fix.
        if (!canTryAgain(error) || attempt >= RETRY_DELAYS.length) throw error;
        onRetry(true);
        await wait(RETRY_DELAYS[attempt]);
      }
    }
    onProgress(receivedBytes(file.size, upload.part_size, received));
  }
  endIfStopped();
}

export function finishPartUpload(upload, place) {
  const query = place ? `?${new URLSearchParams({ place: JSON.stringify(place) })}` : '';
  return api(`/uploads/${upload}/finish${query}`, { method: 'POST' });
}

// A request to the auth routes of a server. It sends no access token.
function authCall(path, options = {}) {
  const headers = csrfToken ? { 'X-Studio-CSRF': csrfToken } : {};
  return exchange(`/auth/v1${path}`, headers, { method: 'POST', ...options });
}

// ADR 0241 item 2: sign out and load the sign-in page.
async function signOutSession(reload) {
  await authCall('/signout');
  await reload();
}

// ADR 0241 item 6: open a collection through the existing Settings action.
function openCollection(folder) {
  return api(`/collections/${folder}/open`, { method: 'POST' });
}

// ---- Images and audio from their hosts (ADR 0109) ----
// The browser loads an image from its `https` address. A file that only
// Studio holds is the exception: it has no host copy yet, so the UI reads it
// through the API with the access token and shows it as a `data:` address.
// `media.js` chooses the source.

// The library files that Studio holds and that no host has, as a map from
// their planned address to the file ID. `null` after a change, so that the
// next read asks again.
let heldCache = null;

function loadHeld() {
  if (!heldCache) {
    const entry = { map: null, promise: null };
    entry.promise = api('/media/held').then((answer) => {
      entry.map = heldMap(answer);
      return entry.map;
    }, () => {
      entry.map = new Map();
      return entry.map;
    });
    heldCache = entry;
  }
  return heldCache;
}

// The map of the held files, when it is ready (ADR 0109 item 5).
export function heldFilesNow() {
  return loadHeld().promise;
}

// The map of the held files, or `null` while it loads. `key` makes the hook
// read the map again when it changes, for example the address of a file.
export function useHeldFiles(key) {
  const [map, setMap] = useState(() => (heldCache && heldCache.map) || null);
  useEffect(() => {
    let current = true;
    const entry = loadHeld();
    if (entry.map) setMap(entry.map);
    else entry.promise.then((loaded) => { if (current) setMap(loaded); });
    return () => { current = false; };
  }, [key]);
  return map;
}

// Each held image that the page already read, by its file ID, for the life
// of the page.
const heldImages = new Map();

// Check that the browser can load an image from its host, so that a broken
// image shows the mark and not the broken-image icon.
function probeImage(src) {
  return new Promise((resolve) => {
    const image = new Image();
    image.onload = () => resolve(true);
    image.onerror = () => resolve(false);
    image.src = src;
  });
}

// The image at an address: `{ src, failed }`. An `http` address loads from its
// `https` form. `src` can also be a `data:` address of a held file, or `null`
// while the image loads or when the image does not load.
export function useImage(url) {
  const [result, setResult] = useState(null);
  useEffect(() => {
    // A new address has no result yet, even when the old address had one.
    setResult(null);
    if (!url) return undefined;
    let current = true;
    const finish = (found) => { if (current) setResult(found); };
    loadHeld().promise.then((held) => {
      const source = imageSource(url, held);
      if (source.kind === 'direct') {
        probeImage(source.src).then((ok) => finish({ src: ok ? source.src : null, failed: !ok }));
      } else if (source.kind === 'held') {
        const cached = heldImages.get(source.file);
        if (cached) { finish(cached); return; }
        api(`/images?file=${source.file}`, { raw: true }).then((blob) => {
          const reader = new FileReader();
          reader.onload = () => {
            const found = { src: reader.result, failed: false };
            heldImages.set(source.file, found);
            finish(found);
          };
          reader.onerror = () => finish({ src: null, failed: true });
          reader.readAsDataURL(blob);
        }, () => finish({ src: null, failed: true }));
      } else {
        finish({ src: null, failed: false });
      }
    });
    return () => { current = false; };
  }, [url]);
  return result || { src: null, failed: false };
}

// An image at an address, in a box of `className` (ADR 0025). With no
// address, or with an image that Studio cannot read, it shows the current
// mark, tinted with `glow`. For an image that Studio cannot read, the title
// of the box gives its address. `always` keeps the box, with the mark, when
// there is no address: the compact header always shows a cover, but a field
// preview with no address shows nothing (ADR 0032 items 13 and 14). With
// `onOpen`, the box is the content of a button with the name `label` (ADR
// 0070 items 1 to 3).
export function ImageThumb({ url, glow = 'var(--c-feed)', className, always = false, onOpen, label }) {
  const { src, failed } = useImage(url);
  if (!url && !always) return null;
  const box = src
    ? html`<div class=${className}><img src=${src} alt="" /></div>`
    : html`<div class=${className} title=${failed ? url : undefined}>
      <span class="mark" style=${{ '--glow': glow }}></span>
    </div>`;
  if (!onOpen) return box;
  return html`<button type="button" class="cover-button" aria-label=${label} title=${t('app-change-the-artwork')} onClick=${onOpen}>${box}</button>`;
}

// Art with its type dot on the bottom right corner (musicindex ADR 0038
// R-DOT-3 and R-DOT-4). The art is the child.
export function ArtWithDot({ dot, children }) {
  return html`<span class="art-dot">${children}<span class=${`dot ${dot}`} aria-hidden="true"></span></span>`;
}

// The art of a publisher feed in the left panel (musicindex ADR 0021 R-ART-3
// item 2, musicindex ADR 0038 R-DOT-3). One image shows as it is. More
// images show as a mosaic in the logo shape. No image shows the logo shape
// in `glow`. `dot` puts the type dot on the bottom right corner.
function FeedArt({ art, glow, dot, className = 'panel-art' }) {
  const cells = mosaicCells(art || []);
  return html`<span class=${className} aria-hidden="true">
    <span class=${`art-box${cells.length > 1 ? ' mosaic' : ''}`}>
      ${cells.length === 0
        ? html`<span class="mark" style=${{ '--glow': glow }}></span>`
        : cells.map((url, i) => html`<${ArtCell} key=${i} url=${url} />`)}
    </span>
    ${dot && html`<span class=${`dot ${dot}`}></span>`}
  </span>`;
}

// One image of FeedArt. An image that Studio cannot read leaves the fill.
function ArtCell({ url }) {
  const { src } = useImage(url);
  return src ? html`<img src=${src} alt="" />` : html`<span class="art-empty"></span>`;
}

// ---- Small parts ----

function ThemeToggle() {
  const [theme, setTheme] = useState(document.documentElement.dataset.theme);
  const next = theme === 'dark' ? 'light' : 'dark';
  const toggle = () => {
    document.documentElement.dataset.theme = next;
    try { localStorage.setItem('studio-theme', next); } catch (_) {}
    setTheme(next);
  };
  // The same icons as musicindex.org search.html.
  return html`<button class="theme-toggle" type="button" onClick=${toggle}
    aria-label=${t('app-use-the-theme', { theme: next })} title=${t('app-use-the-theme', { theme: next })}>
    <svg class="icon-sun" aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
      <circle cx="12" cy="12" r="4.2"></circle>
      <path d="M12 2.5v2.2M12 19.3v2.2M2.5 12h2.2M19.3 12h2.2M5.3 5.3l1.6 1.6M17.1 17.1l1.6 1.6M5.3 18.7l1.6-1.6M17.1 6.9l1.6-1.6"></path>
    </svg>
    <svg class="icon-moon" aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round">
      <path d="M20 14.5A8.5 8.5 0 0 1 9.5 4a8.5 8.5 0 1 0 10.5 10.5Z"></path>
    </svg></button>`;
}

// The Music Index lockup, as on musicindex.org, with the product name.
function Brand() {
  return html`<span class="brand"><img src="/ui/assets/musicindex-lockup-horizontal.svg" alt="Music Index" />
    <span class="product">Studio</span></span>`;
}

// One drop target for files (ADR 0125). `handlers` go on its element.
export function useFileDrop({ busy, onFiles, stop = false }) {
  const [over, setOver] = useState(false);
  const handlers = dropHandlers({ isBusy: () => busy, setOver, onFiles, stop });
  return { over, handlers };
}

// The class of a drop area of a sheet (ADR 0125 item 2).
export function dropAreaClass(over, busy) {
  return `import-pick drop-area${busy ? '' : ' drop-target'}${over ? ' drop-over' : ''}`;
}

// One Catalog operation for all selected releases (ADR 0322 items 20 and 21).
// `musicIndex` has the releases of Music Index (ADR 0383 item 151).
export function addReleasesToArtist(artistId, releaseIds, musicIndex = []) {
  return api(`/feeds/${artistId}/releases`, { method: 'POST', body: { releases: releaseIds,
    ...(musicIndex.length > 0 ? { music_index: musicIndex } : {}) } });
}

// The errors of the relays are English text of the connection, so only
// "Details" shows them.
const relayErrors = (state) => state.relays.filter((r) => r.error).map((r) => `${r.url}: ${r.error}`).join(' ');

export function ErrorNotice({ error, action, onRetry, alwaysRetry = false, children }) {
  if (!error) return null;
  const { step, details } = noticeParts(error, action);
  return html`<div class="notice error" role="alert"><strong>${action || title(error)}</strong><p>${step}</p>
    ${details && html`<details class="disclosure"><summary class="link-row"><span class="summary">${t('app-details')}</span></summary><p>${details}</p></details>`}
    ${children}
    ${onRetry && (alwaysRetry || retryHelps(error)) && html`<div class="actions"><button class="button action" type="button" onClick=${onRetry}>${t('app-try-again')}</button></div>`}</div>`;
}

// A list that cannot load: one line in the place of the list, and "Try
// Again" (ADR 0222 item 5).
export function LoadErrorNotice({ list, onRetry }) {
  return html`<div class="notice error" role="alert">${t('app-could-not-load', { list })}<div class="actions"><button class="button action" type="button" onClick=${onRetry}>${t('app-try-again')}</button></div></div>`;
}

// The message of an API error that belongs to one field (ADR 0018). The
// form shows it as red text below that field, not as a notice.
const FIELD_MESSAGES = {
  get wrong_key() { return t('app-the-passphrase-is-not-correct'); },
  get passphrase_too_short() { return t('app-the-passphrase-is-too-short'); },
  get passphrase_too_weak() { return t('app-the-passphrase-is-too-easy'); },
  get not_found() { return t('app-studio-did-not-find-this'); },
  get invalid_path() { return t('app-this-path-is-not-in'); },
  get invalid_feed() { return t('app-this-file-is-not-a'); },
  get invalid_config() { return t('app-give-the-full-path-of'); },
  get folder_not_found() { return t('app-studio-did-not-find-this-folder'); },
  get folder_unreadable() { return t('app-studio-cannot-read-this-folder'); },
  get no_public_address() { return t('app-give-this-file-host-a'); },
  get file_exists() { return t('app-a-file-exists-at-this'); },
  get invalid_address() { return t('app-give-a-full-address-start'); },
};

// Split an API error into a field message and an error for a notice.
export function splitError(error, codes) {
  const field = error && codes.includes(error.code) ? FIELD_MESSAGES[error.code] ?? error.text : null;
  if (field) return { field, other: null };
  return { field: null, other: error };
}

function title(error) {
  switch (error.code) {
    case 'wrong_key': return t('app-the-passphrase-is-not-correct');
    case 'passphrase_too_short': return t('app-the-passphrase-is-too-short');
    case 'passphrase_too_weak': return t('app-the-passphrase-is-too-easy');
    case 'invalid_path': return t('app-that-path-is-not-in');
    case 'not_found': return t('app-studio-did-not-find-the');
    case 'invalid_feed': return t('app-that-file-is-not-a');
    case 'offline': return t('app-no-connection-to-studio');
    // The title of the crate for a field error (musicindex ADR 0118 R-QUERY-8).
    case 'query_field': return t('app-this-search-cannot-run');
    case 'index_answer': return t('app-music-index-gave-a-bad');
    case 'index_unreachable': return t('app-music-index-did-not-answer');
    case 'no_index_match': return t('app-studio-did-not-find-the-guid');
    case 'stream_not_live': return t('app-go-live-refused');
    default: return t('app-studio-could-not-finish-this');
  }
}

// A labelled input. `error` is a line of red text below the field (ADR 0018).
// The label and the input sit in one body div, so that a field in a group
// can put the label at the left at a wide width (ADR 0029, task 014c).
export function Field({ id, label, hint, error, children, rootProps, select = false, hintAfter = false, labelHidden = false, mark = true, ...input }) {
  const required = !!input.required;
  const [visited, setVisited] = useState(false);
  const missing = required && missingRequired(input.value, visited);
  const missingError = missing ? requiredError(label) : null;
  const shownError = error || missingError;
  const described = [hint && `${id}-hint`, error && `${id}-error`, missingError && `${id}-required-error`, input['aria-describedby']].filter(Boolean).join(' ');
  const fieldLabel = required && mark ? html`${label} <span class="required-mark" aria-hidden="true">*</span>` : label;
  const onBlur = (event) => { setVisited(true); input.onBlur?.(event); };
  const onInput = (event) => { setVisited(event.target.value === ''); input.onInput?.(event); };
  const onInvalid = (event) => { event.preventDefault(); setVisited(true); input.onInvalid?.(event); };
  const control = { ...input, required: required || undefined, onBlur, onInput, onInvalid, 'aria-invalid': shownError ? 'true' : undefined, 'aria-describedby': described || undefined };
  return html`<div class="field" ...${rootProps}>
    <label for=${id} class=${labelHidden ? 'visually-hidden' : undefined}>${fieldLabel}</label>
    <div class="field-body">
      ${hint && !hintAfter && html`<span class="hint" id=${`${id}-hint`}>${hint}</span>`}
      ${select
        ? html`<select id=${id} ...${control}>${children}</select>`
        : input.type === 'search'
          ? html`<${SearchInput} id=${id} ...${control} />`
          : html`<input id=${id} ...${control} />`}
      ${hint && hintAfter && html`<span class="hint" id=${`${id}-hint`}>${hint}</span>`}
      ${error && html`<span class="field-error" id=${`${id}-error`}>${error}</span>`}
      ${missingError && html`<span class="field-error" id=${`${id}-required-error`}>${missingError}</span>`}
      ${!select && children}
    </div>
  </div>`;
}

// The submit button of a form (musicindex ADR 0120 R-REQUIRED-8). While
// `off` is true, the button looks off but keeps the focus and takes a press.
// A press or an Enter in the form does no action. Each empty required field
// of the form then shows its red, and the focus moves to the first of them.
// `busy` turns the button off fully while the action runs.
export function showMissing(form) {
  if (!form) return;
  form.checkValidity();
  const first = [...form.elements].find((el) => el.willValidate && !el.validity.valid);
  // A hidden input of a required selection names the control that gets the focus.
  const target = first?.dataset.focus ? document.getElementById(first.dataset.focus) : first;
  target?.focus();
}

export function SubmitButton({ off = false, busy = false, className = 'button primary', children, ...rest }) {
  const ref = useRef(null);
  useEffect(() => {
    if (!off || busy) return undefined;
    const guard = (event) => {
      const form = ref.current?.form;
      if (!form || event.target !== form) return;
      event.preventDefault();
      event.stopPropagation();
      showMissing(form);
    };
    document.addEventListener('submit', guard, true);
    return () => document.removeEventListener('submit', guard, true);
  }, [off, busy]);
  const press = (event) => {
    if (!off || busy) return;
    event.preventDefault();
    showMissing(event.currentTarget.form);
  };
  return html`<button ...${rest} ref=${ref} class=${className} type="submit" disabled=${busy || undefined}
    aria-disabled=${off && !busy ? 'true' : undefined} onClick=${press}>${children}</button>`;
}

// A search input with a search icon at its start and the button "Clear" at
// its end, as on musicindex.org (musicindex ADR 0026 R-SEARCH-1 item 1).
// Each search input uses it, so that each search shows the same parts.
// The button shows only while the input has text. It sends an `input` event,
// so the owner of the value gets the empty text as from a key.
export function SearchInput(input) {
  const ref = useRef(null);
  const clear = () => {
    const field = ref.current;
    if (!field) return;
    field.value = '';
    field.dispatchEvent(new Event('input', { bubbles: true }));
    field.focus();
  };
  return html`<span class="search-input"><${Icon} name="search" /><input ...${input} ref=${ref} type="search" />
    ${String(input.value ?? '') !== '' && html`<button type="button" class="search-clear" aria-label=${t('app-clear')} title=${t('app-clear')} onClick=${clear}>
      <${Icon} name="x" /></button>`}</span>`;
}

// The search field of a list: one input with the label as its placeholder
// (ADR 0223 item 9). People and Releases use it.
export function SearchField({ label, value, onInput }) {
  return html`<div class="field search-field"><div class="field-body">
    <${SearchInput} aria-label=${label} placeholder=${label} value=${value} onInput=${onInput} /></div></div>`;
}

// A field for a date and a time (ADR 0093). It shows local time with the
// native picker. `value` and `onChange` use RFC 3339 text, or null for no
// time. `sourceText` is the date text of the feed that the core cannot read.
// `note` is an optional hint below the zone hint.
// `releaseDate` is the release date that the core gives. With it, the field
// has **Use the Release Date** (UI finding 111). The children come last, for
// example the changed mark.
export function DateTimeField({ id, label, value, onChange, required = false, mark = true, sourceText = null, note = null, changed = false, releaseDate = null, children = null }) {
  const unread = !value && sourceText;
  const hint = unread
    ? unreadDateHint(sourceText)
    : zoneHint(value, Intl.DateTimeFormat().resolvedOptions().timeZone, new Date());
  // The date has the native calendar. The time is two select menus, because
  // the time part of a native field fails in WebKitGTK (ADR 0310 item 1).
  const local = splitLocalInput(isoToLocalInput(value));
  const set = (date, hour, minute) => onChange(localInputToIso(joinLocalInput(date, hour, minute)));
  const zone = `${id}-zone`;
  const timeMenu = (part, name, options) => html`<select class="datetime-menu" aria-label=${name} aria-describedby=${zone}
      value=${local[part]} disabled=${!local.date}
      onChange=${(e) => set(local.date, part === 'hour' ? e.target.value : local.hour, part === 'minute' ? e.target.value : local.minute)}>
      ${!local.date && html`<option value="">--</option>`}
      ${options.map(([v, text]) => html`<option value=${v}>${text}</option>`)}
    </select>`;
  const classes = ['field', 'datetime-field', changed && 'changed-field'].filter(Boolean).join(' ');
  return html`<${Field} id=${id} label=${label} rootProps=${{ class: classes }} type="date" value=${local.date}
    required=${required} mark=${mark} aria-describedby=${zone}
    onInput=${(e) => {
      // A value that the user has not completed is empty. It must not remove the time.
      if (e.target.validity.badInput) return;
      set(e.target.value, local.hour, local.minute);
    }}>
    <span class="datetime-time">
      ${timeMenu('hour', t('app-label-hour', { label }), hourOptions())}
      <span aria-hidden="true">:</span>
      ${timeMenu('minute', t('app-label-minute', { label }), minuteOptions())}
    </span>
    <span class="hint" id=${zone}>${hint}</span>
    ${note && html`<span class="hint">${note}</span>`}
    <div class="datetime-actions">
      ${!required && html`<button class="button" type="button" disabled=${!value && sourceText == null} onClick=${() => onChange(null)}>${t('app-clear')}</button>`}
      ${releaseDate && html`<button class="button" type="button" onClick=${() => onChange(releaseDate)}>${t('app-use-the-release-date')}</button>`}
      <button class="button" type="button" onClick=${() => onChange(localInputToIso(nowInput(new Date())))}>${t('app-now')}</button>
    </div>
    ${children}
  <//>`;
}

// The field "Duration" of a track (ADR 0094). `value` is the number of
// seconds, or null. `sourceText` is the `itunes:duration` text that the core
// cannot read. `notice` is a hint that replaces the other hints. The field
// keeps the typed text while the user types, and shows `value` again when it
// loses the focus.
export function DurationField({ id, value, onChange, sourceText = null, label = t('app-duration'), changed = false }) {
  const [typed, setTyped] = useState(null);
  const [error, setError] = useState(null);
  useEffect(() => {
    if (typed === null) return;
    const seconds = typed.trim() === '' ? null : readDuration(typed);
    if (error || seconds !== value) {
      setTyped(null);
      setError(null);
    }
  }, [value]);
  let hint = t('app-minutes-and-seconds-for-example');
  if (value == null && sourceText) hint = unreadDurationHint(sourceText);
  return html`<${Field} id=${id} label=${label} rootProps=${{ class: changed ? 'field changed-field' : 'field' }} type="text" autocomplete="off"
    value=${typed == null ? durationText(value) : typed} hint=${hint} error=${error}
    onInput=${(e) => {
      const text = e.target.value;
      setTyped(text);
      if (text.trim() === '') { setError(null); onChange(null); return; }
      const seconds = readDuration(text);
      if (seconds == null) { setError(durationError()); return; }
      setError(null);
      onChange(seconds);
    }}
    onBlur=${() => {
      // Text that is not a duration stays with its error, so that the user
      // sees it. Correct text shows again in the form of the model.
      if (error) return;
      setTyped(null);
    }} />`;
}

// The eye button of a secret value (ADR 0078 item 3). `secret` is the code of
// the value, such as `recovery_key`. The messages `app-show-secret` and
// `app-hide-secret` give the name of the button for each code.
function EyeButton({ shown, secret, controls, onToggle }) {
  return html`<button class="button quiet icon-button" type="button" aria-label=${shown ? t('app-hide-secret', { secret }) : t('app-show-secret', { secret })}
    aria-pressed=${shown ? 'true' : 'false'} aria-controls=${controls} onClick=${onToggle}>
    <svg aria-hidden="true" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
      <path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12z"></path><circle cx="12" cy="12" r="3"></circle>
      ${shown && html`<path d="M3 3l18 18"></path>`}
    </svg>
  </button>`;
}

// The control of a secret value with its eye button (ADR 0078). The value
// is hidden until the user selects the button. With `rows`, the control is a
// text area for a value with more than one line, and CSS masks its text
// (item 5). Without `rows`, it is a password field while it hides the value.
export function SecretInput({ id, secret, rows, ...input }) {
  const [shown, setShown] = useState(false);
  const control = rows
    ? html`<textarea id=${id} rows=${rows} spellcheck="false" class=${shown ? undefined : 'masked'} ...${input}></textarea>`
    : html`<input id=${id} spellcheck="false" ...${input} type=${shown ? 'text' : 'password'} />`;
  return html`<div class="secret">
    ${control}
    <${EyeButton} shown=${shown} secret=${secret} controls=${id} onToggle=${() => setShown(!shown)} />
  </div>`;
}

// A field of a secret value: a Field with a SecretInput (ADR 0078 item 7).
// `secret` is the code of the value for the name of the eye button.
export function SecretField({ id, label, secret, hint, error, children, rootProps, mark = true, ...input }) {
  const required = !!input.required;
  const [visited, setVisited] = useState(false);
  const missingError = required && missingRequired(input.value, visited) ? requiredError(label) : null;
  const shownError = error || missingError;
  const described = [hint && `${id}-hint`, error && `${id}-error`, missingError && `${id}-required-error`].filter(Boolean).join(' ');
  const onBlur = (event) => { setVisited(true); input.onBlur?.(event); };
  const onInput = (event) => { setVisited(event.target.value === ''); input.onInput?.(event); };
  const onInvalid = (event) => { event.preventDefault(); setVisited(true); input.onInvalid?.(event); };
  return html`<div class="field" ...${rootProps}>
    <label for=${id}>${label}${required && mark && html` <span class="required-mark" aria-hidden="true">*</span>`}</label>
    <div class="field-body">
      ${hint && html`<span class="hint" id=${`${id}-hint`}>${hint}</span>`}
      <${SecretInput} id=${id} secret=${secret}
        ...${input} required=${required || undefined} aria-invalid=${shownError ? 'true' : undefined} aria-describedby=${described || undefined} onBlur=${onBlur} onInput=${onInput} onInvalid=${onInvalid} />
      ${error && html`<span class="field-error" id=${`${id}-error`}>${error}</span>`}
      ${missingError && html`<span class="field-error" id=${`${id}-required-error`}>${missingError}</span>`}
      ${children}
    </div>
  </div>`;
}

// A display of a value that Studio shows one time only (ADR 0078 item 6).
// It shows dots until the user selects the eye button.
export function SecretText({ id, secret, value, className, label }) {
  const [shown, setShown] = useState(false);
  return html`<div class="secret">
    <div id=${id} class=${className} aria-label=${label} data-fit-allow-break>${shown ? value : '•'.repeat(value.length)}</div>
    <${EyeButton} shown=${shown} secret=${secret} controls=${id} onToggle=${() => setShown(!shown)} />
    <${CopyButton} text=${value} label=${t('app-secret-name', { secret })} />
  </div>`;
}

// One feed that Studio could not read: its name, its site and the reason
// (musicindex ADR 0085 R-MSG-1).
function FailedLine({ failed }) {
  const line = failedLine(failed);
  return html`<li><strong>${line.name === failed.url ? breakableText(line.name) : line.name}</strong>${line.site && html` · <span class="mono" data-fit-allow-break>${line.site}</span>`}
    <br />${line.text}</li>`;
}

// Run an API action with a busy state and an error state.
export function useAction() {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(null);
  const lastWork = useRef(null);
  const lastRun = useRef(null);
  const run = useCallback(async (work) => {
    lastWork.current = work;
    const thisRun = {};
    lastRun.current = thisRun;
    setBusy(true);
    setError(null);
    try {
      return await work();
    } catch (e) {
      // An old run changes neither the error nor the busy state of a new run.
      if (lastRun.current === thisRun) setError(e);
      return undefined;
    } finally {
      if (lastRun.current === thisRun) setBusy(false);
    }
  }, []);
  const retry = useCallback(() => lastWork.current && run(lastWork.current), [run]);
  // An action of a child sheet clears the old error of its parent.
  const clear = useCallback(() => setError(null), []);
  return { busy, error, run, retry, clear };
}

const withoutHold = (work) => work();

// The number of sheets that wait for an answer. Browser Back waits for them.
let heldSheets = 0;
const HELD_EVENTS = ['cancel', 'keydown', 'click', 'mousedown', 'beforeinput', 'drop', 'submit'];

// Hold the sheet of `ref` while it sends a change that closes it or opens a
// page. Without it, a late answer closes a different sheet or changes the page.
// The sheet takes no input until the answer comes, and Tab still moves the
// focus. A dialog above it, such as the unlock question, works as usual.
// `held` turns off the buttons that close the sheet.
export function useHold(ref) {
  const [held, setHeld] = useState(false);
  const hold = useCallback(async (work) => {
    const sheet = ref.current;
    if (!sheet) return work();
    const stop = (event) => {
      if (event.target.closest('dialog') !== sheet || event.key === 'Tab') return;
      event.preventDefault();
      event.stopPropagation();
    };
    // The listeners start before the next event, not after the next render.
    HELD_EVENTS.forEach((name) => sheet.addEventListener(name, stop, true));
    heldSheets += 1;
    setHeld(true);
    try {
      return await work();
    } finally {
      HELD_EVENTS.forEach((name) => sheet.removeEventListener(name, stop, true));
      heldSheets -= 1;
      setHeld(false);
    }
  }, [ref]);
  return [held, hold];
}

// The source of a feed address (ADR 0021). `editor.js` uses this for the
// Feed facts row of the album page.
export function addressSource(source) {
  switch (source) {
    case 'read': return t('app-studio-read-the-feed-at');
    case 'self_link': return t('app-the-self-link-in-the');
    case 'folder': return t('app-the-public-address-of-the');
    case 'new_feed_url': return t('app-the-new-feed-address-in');
    default: return t('app-not-known');
  }
}

// Each address that is different from the public address. Studio shows
// them and does not select silently (ADR 0021).
function AddressDifferences({ feed }) {
  const { results } = useContext(OutsideContext);
  if (results[feed.id]?.state === 'moved') return null;
  // The core reads the feed at the folder address. The same file there gives
  // no folder line (ADR 0291 item 20).
  const differences = (feed.address_differences || []).filter((d) => !(feed.folder_agrees && d.source === 'folder'));
  if (differences.length === 0) return null;
  return html`<div class="notice" role="status">
    <strong>${t('app-other-sources-give-a-different')}</strong>
    <ul class="address-list">
      ${differences.map((d) => html`<li>${addressSource(d.source)}: <span class="mono" data-fit-allow-break>${d.url}</span></li>`)}
    </ul>
    ${t('app-studio-uses-the-public-address')}
  </div>`;
}

// ---- First-run wizard (ADR 0005) ----

const MIN_CHARS = 12;

// Ask the API for the strength when the user stops typing (ADR 0018).
function useStrength(passphrase, signedOut = false) {
  const [strength, setStrength] = useState(null);
  useEffect(() => {
    setStrength(null);
    if (!passphrase) return undefined;
    let current = true;
    const timer = setTimeout(async () => {
      try {
        const body = { passphrase };
        const result = signedOut ? await authCall('/strength', { body }) : await api('/vault/strength', { method: 'POST', body });
        if (current) setStrength(result);
      } catch (_) {
        // The vault still checks the passphrase when the user submits it.
      }
    }, 300);
    return () => { current = false; clearTimeout(timer); };
  }, [passphrase, signedOut]);
  return strength;
}

function Meter({ strength }) {
  if (!strength) return null;
  return html`<div class=${`meter${strength.acceptable ? '' : ' weak'}`} aria-live="polite">
    <div class="bars" aria-hidden="true">
      ${[1, 2, 3, 4].map((n) => html`<span class=${strength.score >= n ? 'on' : ''}></span>`)}
    </div>
    <span class="label">${t('app-strength', { score: strength.score })}</span>
    ${strengthAdvice(strength).map((text) => html`<span class="label">${text}</span>`)}
  </div>`;
}

function passphraseError(passphrase, strength) {
  if (!passphrase) return null;
  const chars = [...passphrase].length;
  if (chars < MIN_CHARS) return t('app-too-short', { count: chars, minimum: MIN_CHARS });
  if (strength && !strength.acceptable) {
    return t('app-too-easy-to-guess');
  }
  return null;
}

function CreateVault({ onDone, heading = t('app-protect-your-keys'), text = t('app-this-step-keeps-a-secret'), buttonLabel = t('app-make-the-vault'), route = '/vault', recoveryChoice = true, onSave = null, extra = null, onWork = null, hold = withoutHold }) {
  const [passphrase, setPassphrase] = useState('');
  const [confirm, setConfirm] = useState('');
  const [recovery, setRecovery] = useState(true);
  const [device, setDevice] = useState(true);
  const [created, setCreated] = useState(null);
  const { busy, error, run } = useAction();
  // A sheet around the form stays open while Studio makes the vault, and
  // while a warning shows before the recovery key.
  const working = busy || Boolean(created);
  useLayoutEffect(() => { onWork?.(working); return () => onWork?.(false); }, [working]);
  const strength = useStrength(passphrase);
  const vaultError = splitError(error, ['passphrase_too_short', 'passphrase_too_weak']);
  const passError = passphraseError(passphrase, strength) || vaultError.field;
  const confirmError = confirm && confirm !== passphrase ? t('app-the-passphrases-are-not-the') : null;
  const ready = strength && strength.acceptable && passphrase === confirm;
  const submit = (event) => {
    event.preventDefault();
    if (!ready) return;
    run(async () => {
      if (onSave) { await onSave(passphrase); return; }
      const result = await hold(() => api(route, { method: 'POST', body: { passphrase, recovery_key: recovery, device: !serverMode && device } }));
      if (result.warning) setCreated(result);
      else onDone(result.recovery_key);
    });
  };
  if (created) return html`<div class="form"><${ErrorNotice} error=${created.warning} action=${created.warning.text} />
    <div class="actions"><button class="button" type="button" onClick=${() => onDone(created.recovery_key)}>${t('app-continue')}</button></div></div>`;
  return html`<form class="form" onSubmit=${submit} noValidate>
    ${heading && html`<h1>${heading}</h1>`}${text && html`<p>${text}</p>`}
    <${SecretField} id="passphrase" secret="passphrase" label=${t('app-passphrase')} autocomplete="new-password" required
      value=${passphrase} onInput=${(e) => setPassphrase(e.target.value)} error=${passError}>
      <${Meter} strength=${strength} />
    <//>
    <${SecretField} id="confirm" label=${t('app-type-the-passphrase-again')} secret="second_passphrase" autocomplete="new-password" required
      value=${confirm} onInput=${(e) => setConfirm(e.target.value)} error=${confirmError} />
    ${!serverMode && !onSave && html`<label class="check"><input type="checkbox" checked=${device}
      onChange=${(e) => setDevice(e.target.checked)} />${t('app-unlock-on-this-computer')}</label>`}
    ${recoveryChoice && html`<label class="check"><input type="checkbox" checked=${recovery} onChange=${(e) => setRecovery(e.target.checked)} />
      ${t('app-make-a-recovery-key-in')}</label>`}
    ${extra}
    <${ErrorNotice} error=${vaultError.other} />
    <div class="actions">
      <${SubmitButton} busy=${busy} off=${!ready}>${busy ? (onSave ? t('app-saving') : t('app-making-the-vault')) : buttonLabel}<//>
    </div>
  </form>`;
}

function ShowRecoveryKey({ recoveryKey, onDone }) {
  const [kept, setKept] = useState(false);
  return html`<div class="form">
    <div><h1>${t('app-write-down-your-recovery-key')}</h1>
      <p>${t('app-studio-shows-this-key-one')}</p></div>
    <${SecretText} id="recovery-key-shown" className="recovery" label=${t('app-recovery-key')} secret="recovery_key" value=${recoveryKey} />
    <label class="check"><input type="checkbox" checked=${kept} onChange=${(e) => setKept(e.target.checked)} />
      ${t('app-i-wrote-down-the-recovery')}</label>
    <div class="actions"><button class="button" type="button" disabled=${!kept} onClick=${onDone}>${t('app-continue')}</button></div>
  </div>`;
}

function HostSetupLayout({ setup, children }) {
  const title = t('app-steps-for', { name: setup.name });
  // The UI text check reads an unescaped backtick as a template delimiter.
  const inlineMarks = /(\*\*[^*]+\*\*|\x60[^\x60]+\x60)/;
  const instructions = () => html`<ol>
    ${setup.steps.map((step) => html`<li key=${step}>${step.split(inlineMarks).map((part) => {
      if (part.startsWith('**')) return html`<strong>${part.slice(2, -2)}</strong>`;
      if (part.startsWith('`')) return html`<code data-fit-allow-break>${part.slice(1, -1)}</code>`;
      return part;
    })}</li>`)}
  </ol>
  <ul class="host-setup-sources">
    ${setup.sources.map(([label, address]) => html`<li key=${address}>
      <a href=${address} target="_blank" rel="noopener noreferrer">${label}</a></li>`)}
  </ul>`;
  return html`<div class="host-setup">
    <div class="host-setup-layout">
      <details class="disclosure host-setup-disclosure"><summary>${title}</summary>${instructions()}</details>
      ${children}
      <aside class="host-setup-panel"><h3>${title}</h3>${instructions()}</aside>
    </div>
  </div>`;
}

function useHostAddressSuggestion(enabled, fieldValue) {
  const [answer, setAnswer] = useState(null);
  useEffect(() => {
    if (!enabled) {
      setAnswer(null);
      return;
    }
    let current = true;
    api('/connectors/suggested-address')
      .then((suggestion) => { if (current) setAnswer(suggestion); })
      .catch(() => {});
    return () => { current = false; };
  }, [enabled]);
  return suggestedHostAddress(enabled ? answer : null, fieldValue);
}

// The upload form serves the two shells (ADR 0339 items 6 to 9).
function ManualHostForm({ onAdded, startRoot = '', submitLabel = t('app-add-the-file-host'), busyLabel = t('app-adding'), beforeSubmit, onBusy }) {
  const [name, setName] = useState('');
  const [keepsNames, setKeepsNames] = useState(true);
  const [keepsAddress, setKeepsAddress] = useState(false);
  const [root, setRoot] = useState(startRoot);
  const [addressInput, setAddressInput] = useState();
  const action = useAction();
  useEffect(() => { onBusy?.(action.busy); return () => onBusy?.(false); }, [action.busy, onBusy]);
  const model = uploadHostModel(serverMode, keepsNames);
  const address = useHostAddressSuggestion(model.publicAddress, addressInput);
  const baseUrl = address.value;
  useEffect(() => { if (startRoot) setRoot((current) => current || startRoot); }, [startRoot]);
  const chooseFolder = () => action.run(async () => {
    const result = await api('/choose-folder', { method: 'POST', body: { start: root } });
    if (result.path) setRoot(result.path);
  });
  const submit = (event) => {
    event.preventDefault();
    // An answer that arrives after the submit does not change the field.
    setAddressInput(baseUrl);
    action.run(async () => onAdded(await api('/connectors', { method: 'POST', body: {
      kind: model.kind, name: name.trim(),
      ...(model.kind === 'local' ? { root, base_url: baseUrl.trim() || null }
        : { keeps_names: keepsNames, keeps_address_on_replace: keepsNames || keepsAddress,
            base_url: keepsNames ? baseUrl.trim() || null : null, root: model.folder ? root : null }),
    } })));
  };
  const hostError = splitError(action.error, ['invalid_config', 'folder_not_found', 'folder_unreadable']);
  return html`<${HostSetupLayout} setup=${HOST_STEPS.manual}><form class="form" onSubmit=${submit}>
    <p class="hint">${model.intro}</p>
    <${Field} id="manual-host-name" label=${t('app-name')} required value=${name} onInput=${(event) => setName(event.target.value)} />
    <${ChoiceSelect} id="manual-host-names" label=${t('app-does-your-site-keep-your')} value=${keepsNames ? 'yes' : 'no'}
      options=${[['yes', t('app-yes-my-site-keeps-them')], ['no', t('app-no-it-renames-them')]]} onChange=${(value) => setKeepsNames(value === 'yes')} />
    ${model.folder && html`<${Field} id="manual-host-folder" label=${t('app-folder')} required error=${hostError.field} value=${root} onInput=${(event) => setRoot(event.target.value)}>
      ${inDesktopApp() && html`<button class="button" type="button" disabled=${action.busy} onClick=${chooseFolder}>${t('app-choose-folder')}</button>`}<//>`}
    ${model.publicAddress && html`<${Field} id="manual-host-url" label=${t('app-public-address-of-the-folder')} type="url"
      hint=${html`${model.hint}${address.line && html`<br />${address.line}`}`}
      value=${baseUrl} onInput=${(event) => setAddressInput(event.target.value)} />`}
    ${model.keepsAddress && html`<label class="check"><input type="checkbox" checked=${keepsAddress} onChange=${(event) => setKeepsAddress(event.target.checked)} />
      ${t('app-this-site-keeps-the-address')}</label>`}
    <${ErrorNotice} error=${hostError.other} action=${t('app-studio-could-not-add-the')} onRetry=${action.retry} />
    <div class="actions">${beforeSubmit}<${SubmitButton} busy=${action.busy} off=${!name.trim() || (model.folder && !root.trim())}>
      ${action.busy ? busyLabel : submitLabel}<//></div>
  </form><//>`;
}

// The secret fields are shared by the add form and the replacement sheet.
function HostSecretFields({ kind, values, set, idPrefix = kind, keyError, onKeyChange }) {
  if (kind === 's3') return html`
    <${SecretField} id=${`${idPrefix}-key`} secret="access_key" label=${t('app-access-key-id')} required autocomplete="off"
      value=${values.access_key_id} onInput=${set('access_key_id')} />
    <${SecretField} id=${`${idPrefix}-secret`} secret="secret_key" label=${t('app-secret-access-key')} required autocomplete="off"
      hint=${t('app-studio-keeps-this-key-in')}
      value=${values.secret_access_key} onInput=${set('secret_access_key')} />
  `;
  if (kind === 'sftp') return html`
    ${values.login === 'key' && html`<${SecretField} id=${`${idPrefix}-key`} secret="private_key" label=${t('app-private-key')} rows="6" required autocomplete="off"
      hint=${t('app-paste-the-text-of-the')}
      value=${values.private_key} onInput=${set('private_key')} />`}
    ${values.login === 'key' && html`<${SecretField} id=${`${idPrefix}-passphrase`} secret="key_passphrase" label=${t('app-passphrase-of-the-key-optional')}
      autocomplete="off" value=${values.passphrase} onInput=${set('passphrase')} />`}
    ${values.login === 'password' && html`<${SecretField} id=${`${idPrefix}-password`} secret="password" label=${t('app-password')} required
      autocomplete="off" hint=${t('app-studio-keeps-it-in-your')}
      value=${values.password} onInput=${set('password')} />`}
  `;
  return html`    <${SecretField} id=${`${idPrefix}-secret`} secret="site_key" label=${t('app-private-key-of-the-site')}
      autocomplete="off" hint=${t('app-paste-the-nsec-of-the')}
      error=${keyError} value=${values.secret_key} onInput=${set('secret_key')}
      onChange=${onKeyChange} />`;
}

function HostKeySheet({ connector, onSaved, onClose }) {
  const config = typeof connector.config === 'string' ? JSON.parse(connector.config) : connector.config;
  const [values, setValues] = useState({
    access_key_id: '', secret_access_key: '', private_key: '', passphrase: '', password: '', secret_key: '',
    login: config.login,
  });
  const action = useAction();
  const ref = useSheet(true);
  const close = () => { if (!action.busy) onClose(); };
  const set = (key) => (event) => {
    const value = event.target.value;
    setValues((current) => ({ ...current, [key]: value }));
  };
  const ready = connector.kind === 's3' ? values.access_key_id.trim() && values.secret_access_key
    : connector.kind === 'sftp' ? (config.login === 'key' ? values.private_key.trim() : values.password)
      : values.secret_key.trim();
  const send = (event) => {
    event.preventDefault();
    action.run(async () => {
      await api(`/connectors/${connector.id}/secret`, { method: 'PUT', body: values });
      await onSaved();
      onClose();
    });
  };
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="host-key-title"
    onClose=${close} onCancel=${(event) => { if (action.busy) event.preventDefault(); }}>
    <header><h2 id="host-key-title">${t('app-enter-the-key')}</h2></header>
    <div class="body"><p>${connector.name}</p>
    <form class="form" onSubmit=${send}>
      <${HostSecretFields} kind=${connector.kind} values=${values} set=${set} idPrefix=${`host-key-${connector.id}`} />
      <${ErrorNotice} error=${action.error} action=${t('app-studio-could-not-save-the')} onRetry=${action.retry} />
      <div class="actions">
        <button class="button" type="button" disabled=${action.busy} onClick=${onClose}>${t('app-cancel')}</button>
        <${SubmitButton} busy=${action.busy} off=${!ready}>${action.busy ? t('app-testing') : t('app-test-and-save')}<//>
      </div>
    </form></div>
  </dialog>`;
}

// The fields of an S3 or R2 bucket (ADR 0046). The secret access key goes
// to the vault. The form never shows it again.
function S3HostForm({ onAdded, submitLabel = t('app-add-the-bucket'), busyLabel = t('app-testing-the-bucket'), beforeSubmit, onBusy }) {
  const [providerId, setProviderId] = useState('r2');
  const [values, setValues] = useState({
    name: '', endpoint: '', bucket: '', prefix: '',
    url_style: 'path', base_url: '', access_key_id: '', secret_access_key: '',
  });
  const provider = S3_PROVIDERS[providerId];
  const fields = s3ProviderFields(provider, values);
  const [needVault, setNeedVault] = useState(false);
  const [recoveryKey, setRecoveryKey] = useState(null);
  const { busy, error, run, retry } = useAction();
  useEffect(() => { onBusy?.(busy); return () => onBusy?.(false); }, [busy, onBusy]);
  // A functional update, so that two input events before the next render
  // keep both values, as when a password manager fills the form.
  const set = (key) => (e) => {
    const { value } = e.target;
    setValues((current) => ({ ...current, [key]: value }));
  };
  const send = () => run(async () => {
    let connector;
    try {
      connector = await api('/connectors', {
        method: 'POST',
        // An empty name takes the bucket name.
        body: {
          kind: 's3',
          name: values.name.trim() || values.bucket.trim(),
          endpoint: values.endpoint.trim(),
          region: fields.region.trim() || provider.region,
          bucket: values.bucket.trim(),
          prefix: values.prefix.trim(),
          url_style: values.url_style,
          base_url: values.base_url.trim() || null,
          access_key_id: values.access_key_id.trim(),
          secret_access_key: values.secret_access_key,
        },
      });
    } catch (e) {
      if (e.code === 'vault_required') { setNeedVault(true); return; }
      throw e;
    }
    await onAdded(connector);
  });
  const submit = (event) => {
    event.preventDefault();
    send();
  };
  const ready = values.endpoint.trim() && values.bucket.trim() && values.access_key_id.trim() && values.secret_access_key;
  // An invalid address belongs to the endpoint field or to the public
  // address field. The route gives the field.
  const addressError = error && error.code === 'invalid_address' ? FIELD_MESSAGES.invalid_address : null;
  const publicAddressError = addressError && error.details?.field === 'public_address' ? addressError : null;
  const endpointError = addressError && !publicAddressError ? addressError : null;
  let notice = null;
  if (error && !addressError) {
    switch (error.code) {
      case 'no_conditions':
        notice = html`<div class="notice error" role="alert"><strong>${t('app-studio-cannot-write-to-this')}</strong>${errorStep(error)}</div>`;
        break;
      case 'host_unauthorized':
        notice = html`<div class="notice error" role="alert"><strong>${t('app-the-provider-refused-the-access')}</strong></div>`;
        break;
      case 'host_unavailable':
        notice = html`<div class="notice error" role="alert"><strong>${t('app-studio-cannot-connect-to-the')}</strong></div>`;
        break;
      case 'vault_locked':
        notice = html`<div class="notice error" role="alert"><strong>${t('app-unlock-the-vault-first')}</strong></div>`;
        break;
      default:
        notice = html`<${ErrorNotice} error=${error} action=${t('app-studio-could-not-connect-the')} onRetry=${retry} />`;
    }
  }

  if (recoveryKey) {
    return html`<${ShowRecoveryKey} recoveryKey=${recoveryKey} onDone=${() => { setRecoveryKey(null); send(); }} />`;
  }
  if (needVault) {
    return html`<${CreateVault} onDone=${(key) => { setNeedVault(false); if (key) setRecoveryKey(key); else send(); }} />`;
  }
  return html`<${HostSetupLayout} setup=${provider}><form class="form" onSubmit=${submit}>
    <${ChoiceSelect} id="s3-provider" label=${t('app-provider')} value=${providerId} onChange=${setProviderId}
      options=${Object.entries(S3_PROVIDERS).map(([id, { name }]) => [id, name])} />
    <${Field} id="s3-name" label=${t('app-name-optional')} hint=${t('app-studio-uses-the-bucket-name')}
      value=${values.name} onInput=${set('name')} />
    <${Field} id="s3-endpoint" label=${t('app-endpoint-address')} type="url" required
      placeholder=${fields.endpointPlaceholder}
      hint=${t('app-the-s3-api-address-that')}
      error=${endpointError} value=${fields.endpoint} onInput=${set('endpoint')} />
    <${Field} id="s3-region" label=${t('app-region')}
      hint=${t('app-use-the-region-code-from')}
      value=${fields.region} onInput=${set('region')} />
    <${Field} id="s3-bucket" label=${t('app-bucket')} required value=${values.bucket} onInput=${set('bucket')} />
    <${Field} id="s3-prefix" label=${t('app-folder-in-the-bucket-optional')} placeholder="feeds/"
      value=${values.prefix} onInput=${set('prefix')} />
    <div class="field"><label for="s3-style">${t('app-address-style')}</label>
      <div class="field-body">
        <select id="s3-style" class="button" value=${values.url_style} onChange=${set('url_style')}>
          <option value="path">${t('app-path-style')}</option>
          <option value="virtual">${t('app-virtual-host-style')}</option>
        </select>
      </div></div>
    <${Field} id="s3-url" label=${t('app-public-address-of-the-bucket')} type="url"
      hint=${t('app-the-https-address-that-publishes')}
      error=${publicAddressError} value=${values.base_url} onInput=${set('base_url')} />
    <${HostSecretFields} kind="s3" values=${values} set=${set} />
    ${notice}
    <div class="actions">${beforeSubmit}<${SubmitButton} busy=${busy} off=${!ready}>${busy ? busyLabel : submitLabel}<//></div>
  </form><//>`;
}

// The fields of an SFTP server (ADR 0047). Step 1 asks for the server and
// gets its host key fingerprint. Step 2 shows the fingerprint. Studio adds
// the host only after the user accepts it. After the add, Studio does not
// show a secret again.
function SftpHostForm({ onAdded, submitLabel = t('app-accept-and-add-the-server'), busyLabel = t('app-adding'), beforeSubmit, onBusy }) {
  const [values, setValues] = useState({
    name: '', host: '', port: '22', user: '', root: '', base_url: '',
    login: 'key', private_key: '', passphrase: '', password: '',
  });
  const [step, setStep] = useState(1);
  const [fingerprint, setFingerprint] = useState('');
  const [needVault, setNeedVault] = useState(false);
  const [recoveryKey, setRecoveryKey] = useState(null);
  const { busy, error, run, retry } = useAction();
  useEffect(() => { onBusy?.(busy); return () => onBusy?.(false); }, [busy, onBusy]);
  // A functional update, so that two input events before the next render
  // keep both values, as when a password manager fills the form.
  const set = (key) => (e) => {
    const { value } = e.target;
    setValues((current) => ({ ...current, [key]: value }));
  };
  const hostName = values.host.trim();
  const port = Number(values.port) || 22;
  const connect = () => run(async () => {
    const result = await api('/connectors/fingerprint', { method: 'POST', body: { host: hostName, port } });
    setFingerprint(result.fingerprint);
    setStep(2);
  });
  const send = () => run(async () => {
    let connector;
    try {
      connector = await api('/connectors', {
        method: 'POST',
        // An empty name takes the host name.
        body: {
          kind: 'sftp',
          name: values.name.trim() || hostName,
          host: hostName,
          port,
          user: values.user.trim(),
          root: values.root.trim(),
          base_url: values.base_url.trim() || null,
          login: values.login,
          private_key: values.login === 'key' ? values.private_key : null,
          passphrase: values.login === 'key' && values.passphrase ? values.passphrase : null,
          password: values.login === 'password' ? values.password : null,
          host_key: fingerprint,
        },
      });
    } catch (e) {
      if (e.code === 'vault_required') { setNeedVault(true); return; }
      // A field error belongs to a field of step 1.
      if (['invalid_address', 'invalid_config', 'folder_not_found'].includes(e.code)) setStep(1);
      throw e;
    }
    await onAdded(connector);
  });
  const submit = (event) => {
    event.preventDefault();
    if (step === 1) connect(); else send();
  };
  const secretReady = values.login === 'key' ? values.private_key.trim()
    : values.login === 'password' ? values.password : true;
  const ready = hostName && values.user.trim() && values.root.trim() && secretReady;
  const addressError = error && error.code === 'invalid_address' ? FIELD_MESSAGES.invalid_address : null;
  const rootError = error && error.code === 'invalid_config' ? FIELD_MESSAGES.invalid_config
    : error && error.code === 'folder_not_found' ? t('app-studio-did-not-find-this-folder-on') : null;
  let notice = null;
  if (error && !addressError && !rootError) {
    switch (error.code) {
      case 'no_conditions':
        notice = html`<div class="notice error" role="alert"><strong>${t('app-studio-cannot-write-to-this-server')}</strong>${errorStep(error)}</div>`;
        break;
      case 'host_permission_denied':
        notice = html`<div class="notice error" role="alert"><strong>${errorStep(error)}</strong></div>`;
        break;
      case 'host_unauthorized':
        notice = html`<div class="notice error" role="alert"><strong>${t('app-the-server-refused-the-login')}</strong></div>`;
        break;
      case 'host_unavailable':
        notice = html`<div class="notice error" role="alert"><strong>${t('app-studio-cannot-connect-to-the-server')}</strong></div>`;
        break;
      case 'vault_locked':
        notice = html`<div class="notice error" role="alert"><strong>${t('app-unlock-the-vault-first')}</strong></div>`;
        break;
      default:
        notice = html`<${ErrorNotice} error=${error} action=${t('app-studio-could-not-connect-the')} onRetry=${retry} />`;
    }
  }

  if (recoveryKey) {
    return html`<${ShowRecoveryKey} recoveryKey=${recoveryKey} onDone=${() => { setRecoveryKey(null); send(); }} />`;
  }
  if (needVault) {
    return html`<${CreateVault} onDone=${(key) => { setNeedVault(false); if (key) setRecoveryKey(key); else send(); }} />`;
  }
  if (step === 2) {
    return html`<form class="form" onSubmit=${submit}>
      <p>${t('app-studio-connected-to', { name: hostName })}</p>
      <p class="mono" data-fit-allow-break aria-label=${t('app-host-key-fingerprint')}>${fingerprint}</p>
      ${notice}
      <div class="actions">
        ${beforeSubmit && html`<button class="button" type="button" disabled=${busy} onClick=${() => setStep(1)}>${t('app-back')}</button>`}
        <${SubmitButton} busy=${busy}>${busy ? busyLabel : submitLabel}<//>
        ${!beforeSubmit && html`<button class="button" type="button" disabled=${busy} onClick=${() => setStep(1)}>${t('app-back')}</button>`}
      </div>
    </form>`;
  }
  return html`<${HostSetupLayout} setup=${HOST_STEPS.sftp}><form class="form" onSubmit=${submit}>
    <${Field} id="sftp-name" label=${t('app-name-optional')} hint=${t('app-studio-uses-the-host-name')}
      value=${values.name} onInput=${set('name')} />
    <${Field} id="sftp-host" label=${t('app-server')} required placeholder="sftp.example.com" autocomplete="off"
      value=${values.host} onInput=${set('host')} />
    <${Field} id="sftp-port" label=${t('app-port')} type="number" min="1" max="65535"
      value=${values.port} onInput=${set('port')} />
    <${Field} id="sftp-user" label=${t('app-user-name')} required autocomplete="off"
      value=${values.user} onInput=${set('user')} />
    <${Field} id="sftp-root" label=${t('app-folder-on-the-server')} required placeholder="/home/me/public_html/feeds"
      hint=${t('app-the-folder-that-holds-your')}
      error=${rootError} value=${values.root} onInput=${set('root')} />
    <${Field} id="sftp-url" label=${t('app-public-address-of-the-folder-optional')} type="url"
      hint=${t('app-the-web-address-that-publishes')}
      error=${addressError} value=${values.base_url} onInput=${set('base_url')} />
    <${ChoiceSelect} id="sftp-login" label=${t('app-login')} value=${values.login}
      options=${sftpLoginOptions(serverMode)}
      onChange=${(login) => setValues((current) => ({ ...current, login }))} />
    <${HostSecretFields} kind="sftp" values=${values} set=${set} />
    ${values.login === 'agent' && html`<p class="hint">${t('app-studio-uses-the-keys-of')}</p>`}
    ${notice}
    <div class="actions">${beforeSubmit}<${SubmitButton} busy=${busy} off=${!ready}>${busy ? t('app-connecting') : beforeSubmit ? submitLabel : t('app-connect')}<//></div>
  </form><//>`;
}

// A text area with a label, a hint and a line of red text, as `Field` does
// for an input.
export function AreaField({ id, label, hint, error, rows = 3, ...input }) {
  const described = [hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' ');
  return html`<div class="field">
    <label for=${id}>${label}</label>
    <div class="field-body">
      ${hint && html`<span class="hint" id=${`${id}-hint`}>${hint}</span>`}
      <textarea id=${id} rows=${rows} autocomplete="off" spellcheck="false" aria-invalid=${error ? 'true' : undefined}
        aria-describedby=${described || undefined} ...${input}></textarea>
      ${error && html`<span class="field-error" id=${`${id}-error`}>${error}</span>`}
    </div>
  </div>`;
}

const noticeText = (text) => html`<div class="notice error" role="alert"><strong>${text}</strong></div>`;

// The key of an nsite or Blossom host (ADR 0050 item 1). The key comes from
// a NIP-07 signer or from a pasted private key. Studio reads the lists of the
// key and gives them to `onLists`. The private key stays in this state only.
// It is not in the browser storage or the address.
function useNostrKey(onLists) {
  const [mode, setMode] = useState('signer');
  const [secret, setSecret] = useState('');
  const [key, setKey] = useState(null);
  const [noLists, setNoLists] = useState(false);
  const signer = useAction();
  const lists = useAction();
  const lookup = (text) => lists.run(async () => {
    const result = await api('/connectors/nostr-lists', { method: 'POST', body: { key: text } });
    setKey({ public_key: result.public_key, npub: result.npub });
    setNoLists(result.relays.length === 0 && result.servers.length === 0);
    onLists(result);
  });
  // The key of a signer, from a NIP-07 signer or a NIP-46 signer.
  const takeSignerKey = async (hex) => {
    setKey({ public_key: hex, npub: npubOf(hex) });
    setNoLists(false);
    await lookup(hex);
  };
  // With no NIP-07 signer, the form uses the NIP-46 signer of the
  // workspace, or it opens the connection of one (ADR 0056 item 17).
  const [connecting, setConnecting] = useState(false);
  const askSigner = () => signer.run(async () => {
    if (window.nostr) {
      await takeSignerKey(await window.nostr.getPublicKey());
      return;
    }
    const remote = await api('/signer');
    if (remote.state === 'connected' && remote.pubkey) {
      await takeSignerKey(remote.pubkey);
      return;
    }
    setConnecting(true);
  });
  const connected = (hex) => {
    setConnecting(false);
    signer.run(() => takeSignerKey(hex));
  };
  const choose = (next) => {
    setMode(next);
    setSecret('');
    setKey(null);
    setNoLists(false);
    setConnecting(false);
  };
  const typeSecret = (text) => {
    setSecret(text);
    setKey(null);
  };
  const ready = mode === 'signer' ? !!key : !!secret.trim();
  // The key fields of a new host.
  const fields = () => ({
    signing: mode,
    public_key: key ? key.public_key : null,
    secret_key: mode === 'vault' ? secret : null,
  });
  return { mode, secret, key, noLists, signer, lists, lookup, askSigner, connecting, connected, cancelConnect: () => setConnecting(false), choose, typeSecret, ready, fields, clear: () => setSecret('') };
}

// The "Signing" fieldset and the key of the host.
function SigningStep({ nk, idPrefix, keyError }) {
  return html`<${ChoiceSelect} id=${`${idPrefix}-signing`} label=${t('app-signing')} value=${nk.mode}
      options=${[['signer', t('app-my-signer')], ['vault', t('app-key-in-the-vault')]]} onChange=${nk.choose} />
    ${nk.mode === 'signer' && html`<div class="actions">
      <button class="button action" type="button" disabled=${nk.signer.busy} onClick=${nk.askSigner}>
        ${nk.signer.busy ? t('app-asking-your-signer') : t('app-use-my-signer')}</button>
    </div>`}
    ${nk.mode === 'signer' && nk.connecting && html`<${SignerConnect} onConnected=${nk.connected} onCancel=${nk.cancelConnect} />`}
    ${nk.mode === 'signer' && nk.signer.error && (nk.signer.error.code === 'no_signer'
      ? noticeText(errorStep(nk.signer.error))
      : html`<${ErrorNotice} error=${nk.signer.error} />`)}
    ${nk.mode === 'vault' && html`<${HostSecretFields} kind="nostr" idPrefix=${idPrefix}
      values=${{ secret_key: nk.secret }} set=${() => (e) => nk.typeSecret(e.target.value)} keyError=${keyError}
      onKeyChange=${(e) => { if (isNsec(e.target.value)) nk.lookup(e.target.value.trim()); }} />`}
    ${nk.key && html`<p class="mono" data-fit-allow-break aria-label=${t('app-public-key')}>${nk.key.npub}</p>`}
    ${nk.noLists && html`<p class="hint" role="status">${t('app-the-key-has-no-list')}</p>`}
    <${ErrorNotice} error=${nk.lists.error} />`;
}

// The errors of an nsite or Blossom form. `shown` names the fields of the
// form. An error of a field shows at the field, and the other errors give a
// notice (ADR 0050 item 3).
function nostrFormErrors(error, shown) {
  const out = { fields: {}, notice: null };
  if (!error) return out;
  const at = (field, text) => {
    if (!shown.includes(field)) return false;
    out.fields[field] = text;
    return true;
  };
  switch (error.code) {
    case 'invalid_config': {
      if (error.text && at(error.details?.field, error.text)) return out;
      break;
    }
    case 'invalid_address':
      if (at('servers', FIELD_MESSAGES.invalid_address)) return out;
      break;
    case 'key_mismatch':
      if (at('secret_key', t('app-this-private-key-is-not'))) return out;
      break;
    case 'host_unavailable':
      out.notice = noticeText(t('app-studio-cannot-connect-to-the-relays'));
      return out;
    case 'vault_locked':
      out.notice = noticeText(t('app-unlock-the-vault-first'));
      return out;
    default:
  }
  out.notice = html`<${ErrorNotice} error=${error} />`;
  return out;
}

// The add step that both forms share. `makeBody` gives the request body.
// `vault_required` opens `CreateVault`, as the S3 form does. After a
// successful add, `nk.clear` removes the private key from the form state.
function useNostrHostAdd(nk, makeBody, onAdded) {
  const [needVault, setNeedVault] = useState(false);
  const [recoveryKey, setRecoveryKey] = useState(null);
  const { busy, error, run } = useAction();
  const send = () => run(async () => {
    const body = makeBody();
    let connector;
    try {
      connector = await api('/connectors', { method: 'POST', body });
    } catch (e) {
      if (e.code === 'vault_required') { setNeedVault(true); return; }
      throw e;
    }
    nk.clear();
    await onAdded(connector);
  });
  const gate = (form) => {
    if (recoveryKey) {
      return html`<${ShowRecoveryKey} recoveryKey=${recoveryKey} onDone=${() => { setRecoveryKey(null); send(); }} />`;
    }
    if (needVault) {
      return html`<${CreateVault} onDone=${(key) => { setNeedVault(false); if (key) setRecoveryKey(key); else send(); }} />`;
    }
    return form;
  };
  return { busy, error, send, gate };
}

// The fields of an nsite site (ADR 0048, ADR 0050).
function NsiteHostForm({ feeds, onAdded, submitLabel = t('app-add-the-site'), busyLabel = t('app-adding'), beforeSubmit, onBusy }) {
  const [values, setValues] = useState({
    name: '', feed_id: '', d: '', relays: '', servers: '', gateway: 'nsite.lol', title: '',
  });
  // A functional update, so that two input events before the next render
  // keep both values.
  const set = (key) => (e) => {
    const { value } = e.target;
    setValues((current) => ({ ...current, [key]: value }));
  };
  const nk = useNostrKey((result) => setValues((current) => ({
    ...current, relays: linesText(result.relays), servers: linesText(result.servers),
  })));
  const relays = addressLines(values.relays);
  const servers = addressLines(values.servers);
  const add = useNostrHostAdd(nk, () => {
    const d = values.d.trim();
    // With no site name, the core takes the site name from the GUID of the
    // release, as `siteNameFromGuid` does.
    const feed = (feeds || []).find((f) => String(f.id) === values.feed_id);
    const siteName = d || (feed && feed.podcast_guid ? siteNameFromGuid(feed.podcast_guid) : '');
    return {
      kind: 'nsite',
      name: values.name.trim() || (siteName ? `nsite ${siteName}` : 'nsite'),
      ...nk.fields(),
      d: d || null,
      feed_id: values.feed_id ? Number(values.feed_id) : null,
      relays,
      servers,
      gateway: values.gateway.trim() || null,
      title: values.title.trim() || null,
    };
  }, onAdded);
  const submit = (event) => {
    event.preventDefault();
    add.send();
  };
  useEffect(() => { onBusy?.(add.busy); return () => onBusy?.(false); }, [add.busy, onBusy]);
  const ready = nk.ready && relays.length > 0 && servers.length > 0;
  const errors = nostrFormErrors(add.error, ['relays', 'servers', 'gateway', 'd', 'secret_key']);
  return add.gate(html`<${HostSetupLayout} setup=${HOST_STEPS.nsite}><form class="form" onSubmit=${submit}>
    <${SigningStep} nk=${nk} idPrefix="nsite" keyError=${errors.fields.secret_key} />
    <${Field} id="nsite-name" label=${t('app-name-optional')} hint=${t('app-studio-uses-nsite-and-the')}
      value=${values.name} onInput=${set('name')} />
    <div class="field"><label for="nsite-feed">${t('app-release-optional')}</label>
      <div class="field-body">
        <select id="nsite-feed" class="button" value=${values.feed_id} onChange=${set('feed_id')}>
          <option value="">${t('app-no-release')}</option>
          ${(feeds || []).map((f) => html`<option key=${f.id} value=${String(f.id)}>${f.title || f.path}</option>`)}
        </select>
      </div></div>
    <${Field} id="nsite-d" label=${t('app-site-name')} placeholder=${t('app-from-the-release')} autocomplete="off"
      hint=${t('app-1-to-13-characters-a')}
      error=${errors.fields.d} value=${values.d} onInput=${set('d')} />
    <${AreaField} id="nsite-relays" label=${t('app-relays')} error=${errors.fields.relays}
      value=${values.relays} onInput=${set('relays')} />
    <${AreaField} id="nsite-servers" label=${t('app-blossom-servers')} error=${errors.fields.servers}
      value=${values.servers} onInput=${set('servers')} />
    <${Field} id="nsite-gateway" label=${t('app-gateway')} autocomplete="off" error=${errors.fields.gateway}
      value=${values.gateway} onInput=${set('gateway')} />
    <${Field} id="nsite-title" label=${t('app-title-of-the-site-optional')} value=${values.title} onInput=${set('title')} />
    ${errors.notice}
    <div class="actions">${beforeSubmit}<${SubmitButton} busy=${add.busy} off=${!ready}>${add.busy ? busyLabel : submitLabel}<//></div>
  </form><//>`);
}

// The fields of a Blossom host (ADR 0048, ADR 0050).
function BlossomHostForm({ onAdded }) {
  const [values, setValues] = useState({ name: '', servers: '' });
  const set = (key) => (e) => {
    const { value } = e.target;
    setValues((current) => ({ ...current, [key]: value }));
  };
  const nk = useNostrKey((result) => setValues((current) => ({ ...current, servers: linesText(result.servers) })));
  const servers = addressLines(values.servers);
  const add = useNostrHostAdd(nk, () => ({
    kind: 'blossom',
    // An empty name takes the host name of the first server.
    name: values.name.trim() || blossomDefaultName(servers),
    ...nk.fields(),
    servers,
  }), onAdded);
  const submit = (event) => {
    event.preventDefault();
    add.send();
  };
  const ready = nk.ready && servers.length > 0;
  const errors = nostrFormErrors(add.error, ['servers', 'secret_key']);
  return add.gate(html`<form class="form" onSubmit=${submit}>
    <p class="hint">${t('app-a-blossom-file-host-keeps')}</p>
    <${SigningStep} nk=${nk} idPrefix="blossom" keyError=${errors.fields.secret_key} />
    <${Field} id="blossom-name" label=${t('app-name-optional')} hint=${t('app-studio-uses-the-host-name-of')}
      value=${values.name} onInput=${set('name')} />
    <${AreaField} id="blossom-servers" label=${t('app-blossom-servers')} error=${errors.fields.servers}
      value=${values.servers} onInput=${set('servers')} />
    ${errors.notice}
    <div class="actions"><${SubmitButton} busy=${add.busy} off=${!ready}>${add.busy ? t('app-adding') : t('app-add-the-blossom-file-host')}<//></div>
  </form>`);
}

// One setting with a small number of values, as a select menu in one row.
// Each menu entry has a value, a label, and an optional disabled flag.
// A `placeholder` adds a first entry with an empty value, for a setting that
// has no value yet.
export function ChoiceSelect({ id, label, value, options, placeholder, hint, onChange, pending = false, disabled = false, hintAfter = false, placeholderDisabled = false, changed = false, children }) {
  return html`<div class=${changed ? 'field changed-field' : 'field'}>
    <label for=${id}>${label}</label>
    <div class="field-body">
      ${hint && !hintAfter && html`<span class="hint" id=${`${id}-hint`}>${hint}</span>`}
      <select id=${id} value=${value} disabled=${disabled} class=${pending ? 'pending' : undefined} aria-describedby=${hint ? `${id}-hint` : undefined} onChange=${(e) => onChange(e.target.value)}>
        ${placeholder && html`<option value="" disabled=${placeholderDisabled}>${placeholder}</option>`}
        ${options.map(([option, text, unavailable]) => html`<option value=${option} disabled=${unavailable}>${text}</option>`)}
      </select>
      ${hint && hintAfter && html`<span class="hint" id=${`${id}-hint`}>${hint}</span>`}
      ${children}
    </div>
  </div>`;
}

// The role list of musicindex-lib, from the core (ADR 0378 item 14). The UI reads it one time for each page load and
// keeps it in memory (ADR 0112). A failed read gives an empty list, and the
// menu then offers only "Other role…".
// A menu that got the empty list takes the list of a later read.
let roleListRequest = null;
let roleList = null;
function loadRoleList() {
  roleListRequest ??= api('/roles').then((r) => { foundRoles.addList(r.groups); roleList = r.groups; return r.groups; }, () => { roleListRequest = null; return []; });
  return roleListRequest;
}
export function useRoleList() {
  const [list, setList] = useState(null);
  useEffect(() => {
    let live = true;
    loadRoleList().then((groups) => { if (live) setList(groups); });
    return () => { live = false; };
  }, []);
  return roleList ?? list;
}

const foundRoles = roleFinder(async (credits) => (await api('/roles/find', { method: 'POST', body: { credits } })).found);

// The names of the list in each line and sentence (musicindex ADR 0162
// R-LANG-10 item 4). `App` gives the function that draws the page again.
let drawPage = () => {};
setRoleNames(roleNames(loadRoleList, foundRoles, () => drawPage()));

// Gives the function that finds a role and a group in the role list. Its
// result is `undefined` until the core answers. After a failed request, each
// unknown credit shows as "Other role…" with the text of the feed.
export function useFoundRoles(credits, list) {
  const [, setAnswers] = useState(0);
  const [failed, setFailed] = useState(null);
  const missing = list && list.length > 0 ? credits.filter((c) => foundRoles.get(c.role, c.group) === undefined) : [];
  const asked = missing.map((c) => creditKey(c.role, c.group)).join();
  useEffect(() => {
    if (missing.length === 0) return undefined;
    let live = true;
    foundRoles.ask(missing).then(() => { if (live) setAnswers((n) => n + 1); }, () => { if (live) setFailed(asked); });
    return () => { live = false; };
  }, [asked]);
  return (role, group) => foundRoles.get(role, group) ?? (failed === asked || (list && list.length === 0) ? NOT_FOUND : undefined);
}

// The role of a credit, or the usual role of a person: a menu of the role
// list, then "Other role…" with a text field and a group menu (ADR 0112).
// `onChange(role, group)` gets the feed values, or empty text. The text of
// "Other role" goes to `onChange` when the field loses the focus, as the
// other text fields do. `hint` replaces the hint of an empty role. `status`
// is an optional `{ text, error }` below the menu.
// `mark` is the Undo button of a changed role (ADR 0301 item 1). The editor
// gives it, because only the editor knows the changed place.
export function RoleMenu({ id, label = t('app-role'), role, group, hint, status, pending = false, changed = false, mark = null, creditRoles = [], onChange }) {
  const list = useRoleList();
  const [own, setOwn] = useState(null);
  const [otherText, setOtherText] = useState(role ?? '');
  useEffect(() => { setOtherText(role ?? ''); }, [role]);
  const found = useFoundRoles([{ role, group }], list)(role, group);
  const choice = menuChoice(role, group, found, own);
  if (list === null || choice === undefined) return html`<${ChoiceSelect} id=${id} label=${label} value="" placeholder=${t('app-loading-the-roles')} options=${[]} onChange=${() => {}} />`;
  const options = roleOptions(list, creditRoles);
  const groups = groupChoice(group, list, found);
  const give = (nextRole, nextGroup, other = own !== null && own.other) => {
    setOwn({ key: creditKey(nextRole, nextGroup), other });
    onChange(nextRole, nextGroup);
  };
  const pick = (value) => {
    if (value === 'other') return give('', group ?? '', true);
    const picked = fromChoice(value, list);
    give(picked ? picked.role : '', picked ? picked.group : '', false);
  };
  return html`<div class=${`field${changed ? ' changed-field' : ''}`}>
      <label for=${id}>${label}</label>
      <div class="field-body">
        ${choice === '' && (hint || noRoleHint()) && html`<span class="hint" id=${`${id}-hint`}>${hint || noRoleHint()}</span>`}
        <select id=${id} value=${choice} class=${pending ? 'pending' : undefined} aria-describedby=${choice === '' ? `${id}-hint` : undefined} onChange=${(e) => pick(e.target.value)}>
          <option value="">${rolePlaceholder()}</option>
          ${options.groups.map((g) => html`<optgroup label=${g.label}>
            ${g.options.map(([value, text]) => html`<option value=${value}>${text}</option>`)}</optgroup>`)}
          <option value=${options.other[0]}>${otherRole()}</option>
        </select>
        ${changed && mark}
        ${status && status.text && html`<span class=${status.error ? 'field-error' : 'hint'} role="status">${status.text}</span>`}
      </div>
    </div>
    ${choice === 'other' && html`<${Field} id=${`${id}-other`} label=${t('app-other-role')} hint=${otherHint()} value=${otherText}
      onInput=${(e) => setOtherText(e.target.value)} onChange=${(e) => give(e.target.value, group ?? '')} />
      <${ChoiceSelect} id=${`${id}-group`} label=${t('app-group')} value=${groups.value} placeholder=${t('app-no-group')}
        options=${groups.options} onChange=${(value) => give(role ?? '', value)} />`}`;
}

// The first choice is the type of the host. The form below it follows the
// type (ADR 0045 item 4). A server has no folder host (ADR 0204).
// `start` is the type that the form opens with (ADR 0260 item 6). `showType`
// hides the choice when the sheet shows the rows of step 2 (ADR 0122 item 2).
// `startRoot` and `submitLabel` go to the folder form (ADR 0122 item 3).
function AddHostForm(props) {
  const groups = hostPickerGroups('types', props.connectors || [], HOST_ROWS(serverMode));
  const [value, setValue] = useState(`type:${props.start || groups[0].rows[0].type}`);
  const type = value.slice(5);
  return html`<div class="form">
    ${props.showType !== false && html`<${HostPicker} groups=${groups} value=${value} Icon=${Icon}
      label=${t('app-type-of-file-host')} onChange=${(entry) => setValue(entry.id)} />`}
    <${HostTypeForm} key=${type} ...${props} start=${type} showType=${false} />
  </div>`;
}

function HostTypeForm({ feeds, connectors = [], onAdded, start, showType = true, startRoot = '', submitLabel = null, busyLabel = null, beforeSubmit, onBusy }) {
  const options = hostTypeOptions(serverMode, connectors);
  const type = start || options[0][0];
  const temporary = useAction();
  useEffect(() => { onBusy?.(temporary.busy); return () => onBusy?.(false); }, [temporary.busy, onBusy]);
  const addTemporary = (event) => {
    event.preventDefault();
    temporary.run(async () => onAdded(await api('/connectors', { method: 'POST', body: { kind: 'temporary' } })));
  };
  return html`<div class="form">

    ${type === 'temporary'
      ? html`<form class="form" onSubmit=${addTemporary}>
          ${showType && html`<p class="hint">${HOST_STEP.temporary}</p>`}
          <${ErrorNotice} error=${temporary.error} action=${t('app-studio-could-not-add-the-temporary')} />
          <div class="actions">${beforeSubmit}<${SubmitButton} busy=${temporary.busy}>${temporary.busy ? (busyLabel || t('app-adding')) : (submitLabel || t('app-add-the-temporary-area'))}<//></div>
        </form>`
      : type === 's3'
      ? html`<${S3HostForm} onAdded=${onAdded} beforeSubmit=${beforeSubmit} onBusy=${onBusy} submitLabel=${submitLabel || t('app-add-the-bucket')}
          busyLabel=${busyLabel || t('app-testing-the-bucket')} />`
      : type === 'sftp'
        ? html`<${SftpHostForm} onAdded=${onAdded} beforeSubmit=${beforeSubmit} onBusy=${onBusy} submitLabel=${submitLabel || t('app-accept-and-add-the-server')}
            busyLabel=${busyLabel || t('app-adding')} />`
        : type === 'nsite'
          ? html`<${NsiteHostForm} feeds=${feeds} onAdded=${onAdded} beforeSubmit=${beforeSubmit} onBusy=${onBusy} submitLabel=${submitLabel || t('app-add-the-site')}
              busyLabel=${busyLabel || t('app-adding')} />`
          : type === 'blossom'
            ? html`<${BlossomHostForm} onAdded=${onAdded} />`
            : html`<${ManualHostForm} startRoot=${startRoot} onAdded=${onAdded} beforeSubmit=${beforeSubmit} onBusy=${onBusy} submitLabel=${submitLabel || t('app-add-the-file-host')} busyLabel=${busyLabel || t('app-adding')} />`}
  </div>`;
}

// The card of the parent page of a new release (ADR 0261 items 9 and 10). With
// no parent, it says so, and the button selects one.
// The artist page card of a new release. The card is a required selection:
// a press on the off submit button gives it the red edge and an error line,
// and the focus moves to its button (musicindex ADR 0120 R-REQUIRED-8). A
// hidden required input carries the state into the form validation.
function ParentCard({ card, onChange }) {
  const [shown, setShown] = useState(false);
  const missing = shown && !card;
  return html`<section class="page-section"><div class=${missing ? 'group rows missing-card' : 'group rows'}><div class="link-row static parent-card">
    ${card && html`<${FeedArt} art=${card.art} glow=${card.glow} dot=${card.dot} />`}
    <span class="text"><span class="label">${card ? card.title : t('app-no-artist-page')}</span>
      ${!card || card.typeLabel ? html`<span class="summary">${card ? card.typeLabel : t('app-a-release-needs-an-artist')}</span>` : null}</span>
    <button id="release-parent-select" class="button" type="button" aria-invalid=${missing ? 'true' : undefined}
      aria-describedby=${missing ? 'release-parent-error' : undefined} onClick=${onChange}>${card ? t('app-change') : t('app-select')}</button>
  </div></div>
  <input class="visually-hidden" tabIndex="-1" aria-hidden="true" required value=${card ? String(card.title || 'page') : ''}
    data-focus="release-parent-select" onInput=${() => {}} onInvalid=${(event) => { event.preventDefault(); setShown(true); }} />
  ${missing && html`<span class="field-error card-error" id="release-parent-error">${t('app-select-an-artist-page')}</span>`}</section>`;
}

// The sheet that selects the parent of a new release. The list has the
// artist pages that can receive the release (ADR 0261 item 9).
function ParentSheet({ choices, onChoose, onClose }) {
  const ref = useSheet(true);
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="release-parent-title" onClose=${onClose}>
    <header><h2 id="release-parent-title">${t('app-select-an-artist-page-2')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body">
      ${choices.length > 0
        ? html`<div class="field"><label for="release-parent">${t('app-artist-page')}</label>
            <select id="release-parent" value="" onChange=${(event) => {
              const choice = choices.find((row) => row[0] === event.target.value);
              if (choice) { onChoose(Number(choice[0])); ref.current.close(); }
            }}>
              <option value="">${t('app-select-an-artist-page-2')}</option>
              ${choices.map(([id, title]) => html`<option value=${id}>${title}</option>`)}</select>
          </div>`
        : html`<p class="hint">${t('app-no-artist-page-is-available')}</p>`}
    </div>
  </dialog>`;
}

// One sheet supplies the missing parts of a page (ADR 0350 items 9 and 10).
function MakePageStepSheet({ feed, role, connectors, onDone, onConnect, onClose }) {
  const ref = useSheet(true);
  const model = makePageStep(feed, role, hostPickerGroups('hosts', connectors));
  const [hostId, setHostId] = useState(null);
  const { busy, error, run } = useAction();
  const submit = () => run(async () => {
    if (model.roleLine) await api(`/feeds/${feed.id}/role`, { method: 'PUT', body: { roles: [role] } });
    if (model.hostPicker) await api(`/feeds/${feed.id}/feed-host`, { method: 'PUT', body: { connector_id: Number(hostId) } });
    await onDone(feed.id);
    ref.current?.close();
  });
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="make-page-step-title" onClose=${onClose}
    onCancel=${(event) => { if (busy) event.preventDefault(); }}>
    <header><h2 id="make-page-step-title">${model.title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} disabled=${busy} onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body form">
      ${model.roleLine && html`<p>${model.roleLine}</p>`}
      ${model.hostPicker && html`<${HostPicker} groups=${model.hostGroups} value=${hostId} Icon=${Icon} disabled=${busy}
        onChange=${(entry) => {
          if (entry.id === model.connect.id) { ref.current.close(); onConnect(); }
          else setHostId(entry.id);
        }} />`}
      <${ErrorNotice} error=${error} />
    </div>
    <footer><button class="button primary" type="button" disabled=${busy || (model.hostPicker && hostId == null)} onClick=${submit}>${model.button}</button>
      <button class="button" type="button" disabled=${busy} onClick=${() => ref.current.close()}>${t('app-cancel')}</button></footer>
  </dialog>`;
}

function AddFindSheet({ open, type, role, title, parent, feeds = [], connectors, connectorId, onPick, onAdded, onImported, onOpen, onImport, onConnect, onClose, embedded = false, parentOpen, fields: sharedFields }) {
  const ref = useSheet(open && !embedded);
  const [stepFeed, setStepFeed] = useState(null);
  const [localQuery, setQuery] = useState('');
  const ownFields = useFieldList({ id: 'add-find-query', value: localQuery, setValue: setQuery });
  // The Add sheet of a page has the search field and its field list.
  const fields = embedded ? sharedFields : ownFields;
  const query = embedded ? fields.query : localQuery;
  const [artist, setArtist] = useState(null);
  // ADR 0297 item 17: the pages that a found feed names.
  const [pages, setPages] = useState(null);
  const [problem, setProblem] = useState(null);
  const [busy, setBusy] = useState(false);
  const search = useLookup(fields.query, '/musicindex/search');
  const address = /^https?:\/\//i.test(query.trim());
  const selection = useRef(0);
  const invalidate = () => { selection.current += 1; };
  useLayoutEffect(() => {
    if (open) { setArtist(null); setPages(null); setProblem(null); setBusy(false); }
    return invalidate;
  }, [open]);
  const close = () => {
    invalidate();
    if (!embedded) ref.current?.close();
  };
  const working = async (step) => {
    const number = ++selection.current;
    const current = () => selection.current === number && (embedded ? parentOpen() : ref.current?.open === true);
    if (!current()) return;
    setProblem(null);
    setBusy(true);
    try {
      await step(current);
    } catch (error) {
      if (current()) setProblem(error);
    } finally {
      if (current()) setBusy(false);
    }
  };
  // ADR 0297 items 4 and 6: an address, or a found feed that is yours, is added as it is.
  const importAddress = async (url, current) => {
    const result = await api('/feeds/import', { method: 'POST', body: { urls: [url] } });
    const added = result.added?.[0];
    // ADR 0249 item 10: an address of the collection with a different GUID gives its Notice.
    if (!added) throw pageError(result.notices?.[0] || (result.failed?.[0] ? failedLine(result.failed[0]).text : t('app-studio-could-not-add-the-feed')));
    await onImported();
    if (!current()) return;
    await onAdded(added, { type, copied: true, collectionLoaded: true });
    if (current()) close();
  };
  const addAddress = (url) => working((current) => importAddress(url, current));
  const readValues = async (row) => {
    try {
      return await api(`/musicindex/values/${encodeURIComponent(row.feed_guid)}`);
    } catch (_) {
      return {};
    }
  };
  // ADR 0297 items 8 and 14: a different feed is copied. When Studio cannot
  // read its feed file, the form gets the values of Music Index.
  const copy = (row) => working(async (current) => {
    const readFirst = !row.feed_url || !row.artist;
    let values = readFirst ? await readValues(row) : {};
    if (!current()) return;
    const url = row.feed_url || values.feed_url;
    const title = row.title || values.title || url || '';
    let preview;
    try {
      if (!url) throw Object.assign(new Error('no address'), { code: 'copy_failed' });
      const hostQuery = connectorId == null ? '' : `&connector_id=${encodeURIComponent(connectorId)}`;
      preview = { ...(await api(`/feeds/copy-preview?url=${encodeURIComponent(url)}${hostQuery}`)), title };
      if (!current()) return;
      if (preview.yours) { await importAddress(url, current); return; }
    } catch (error) {
      if (error.code !== 'copy_failed') throw error;
      if (!current()) return;
      if (!readFirst) values = await readValues(row);
      preview = { author: row.artist || '', title: row.title || values.title || url || '', failed: true };
    }
    if (!current()) return;
    onPick({ row: { ...row, feed_url: url }, preview, values });
    close();
  });
  // ADR 0297 items 16, 17 and 22: in a page form, a found feed makes a new page
  // of the role. A page that the feed names shows first.
  const found = (row) => working(async (current) => {
    // Music Index also gives the page of the feed (ADR 0381 item 66).
    const values = await readValues(row);
    if (!current()) return;
    const url = row.feed_url || values.feed_url;
    const title = row.title || values.title || url || '';
    let preview;
    try {
      if (!url) throw Object.assign(new Error('no address'), { code: 'copy_failed' });
      preview = { ...(await api(`/feeds/copy-preview?found=true&url=${encodeURIComponent(url)}`)), title, url };
    } catch (error) {
      if (error.code !== 'copy_failed') throw error;
      preview = { author: row.artist || '', title, url, failed: true };
    }
    if (!current()) return;
    const picked = { found: { url, guid: row.feed_guid, title, artist: row.artist || '', author: preview.author }, preview, values };
    const indexPage = foundIndexPage(values, row.artist || preview.author);
    const named = indexPage && (preview.pages || []).some((page) => page.feed_guid === indexPage.feed_guid);
    const list = foundPages([...(indexPage && !named ? [indexPage] : []), ...(preview.pages || [])], role);
    const cardIndex = list.findIndex((page) => page.feed_guid);
    const page = list[cardIndex];
    if (page) {
      const collectionPage = foundPageInCollection(page, feeds);
      const indexTitle = page.feed_guid === indexPage?.feed_guid ? indexPage.title : '';
      const needsValues = !collectionPage || !(collectionPage.title || page.title || indexTitle);
      const detail = needsValues ? (page.feed_guid === row.feed_guid ? values : await readValues(page)) : {};
      if (!current()) return;
      list[cardIndex] = {
        ...page,
        indexTitle: detail.title || indexTitle,
        ...(!collectionPage ? {
          image_url: detail.image_url,
          host: hostOf(detail.feed_url),
          feed_url: detail.feed_url || page.feed_url,
        } : {}),
      };
    }
    setPages({ list, picked });
  });
  const pageSearch = type === 'publisher' && role;
  const pick = (row, isFeed, group = 'releases') => {
    // ADR 0381 item 57: an artist row of the form of a release gives the
    // releases of that artist, also with the mark "Yours" or "In Studio".
    if (!isFeed && type === 'album' && addRowIsArtist(row)) {
      working(async (current) => {
        const { feeds } = await api(`/musicindex/releases/${encodeURIComponent(row.feed_guid)}`);
        if (current()) setArtist({ row, feeds: feeds || [] });
      });
      return;
    }
    const next = pageSearch && isFeed ? pageSearchPickStep(group, row) : null;
    if (next === 'found') { found(row); return; }
    if (embedded && row.in_studio_id != null) { working(() => onOpen(Number(row.in_studio_id))); return; }
    if (embedded && row.yours && row.feed_url) { addAddress(row.feed_url); return; }
    if (next) {
      if ((row.yours || next === 'add') && row.feed_url) addAddress(row.feed_url);
      else copy(row);
      return;
    }
    if (row.in_studio_id != null) { close(); onOpen(Number(row.in_studio_id)); return; }
    if (row.yours && row.feed_url) { addAddress(row.feed_url); return; }
    copy(row);
  };
  const shown = artist
    ? { rows: [], feeds: artist.feeds, note: null, searched: true, searchedFor: fields.query, error: null }
    : { ...search, rows: search.rows === null ? null : addSearchRows(search.rows, type, role) };
  const step = pages && pageSearch ? foundReleaseStep(role, pages.picked.found, pages.list, feeds) : null;
  // The Add sheet of a page has its own group "In your collection", so the
  // group of the collection pages does not show there (ADR 0298 item 14).
  const searchGroups = (pageSearch && !pages && search.rows !== null
    ? addPageSearchGroups(search.rows, search.feeds, feeds, role, fields.query) : [])
    .filter((group) => !(embedded && group.id === 'collection'));
  const openPage = (id) => working(async (current) => {
    await onOpen(Number(id));
    if (current()) close();
  });
  const useNamedPage = (page) => {
    const action = foundPageAction(page, feeds);
    if (action.type === 'step') {
      invalidate();
      setStepFeed(action.feed);
    } else if (action.type === 'open') {
      openPage(action.id);
    } else {
      copy(page);
    }
  };
  const backToResults = (clear) => {
    invalidate();
    clear(null);
    setProblem(null);
    setBusy(false);
  };
  const content = html`
      ${step && html`<section class="page-section"><div class="group rows"><button class="link-row" type="button" onClick=${() => backToResults(setPages)}>
        <span class="text"><span class="label">${step.back.label}</span><span class="summary">${step.back.summary}</span></span></button></div>
        ${step.line && html`<p class="hint">${step.line}</p>`}
        ${step.card && html`<div class="group rows"><button class="link-row" type="button" disabled=${busy}
          onClick=${() => useNamedPage(step.card)}>
          <${PersonArt} person=${{ img: step.card.image_url, name: step.card.title || '' }} />
          <span class="text"><span class="label" data-fit-allow-break>${step.card.title}</span><span class="summary" data-fit-allow-break>${[step.card.roleLabel, step.card.host, step.card.stateLine].filter(Boolean).join(' · ')}</span></span><span class="go" aria-hidden="true">›</span></button></div>`}
        ${step.button && html`<div class="group rows"><button class="link-row" type="button" disabled=${busy} onClick=${() => {
          if (step.typeName) onPick({ ...pages.picked, typeName: true });
          else onPick({ ...pages.picked, startTitle: step.startTitle });
          close();
        }}><span class="text"><span class="label">${step.button}</span></span><span class="go" aria-hidden="true">›</span></button></div>`}
      </section>`}
      ${pages ? null : artist
        ? html`<section class="page-section"><${RowList}><button class="link-row" type="button" onClick=${() => backToResults(setArtist)}>
            <span class="text"><span class="label">${t('app-results')}</span><span class="summary">${artist.row.title || ''}</span></span></button><//></section>`
        : !embedded && html`<section class="page-section pinned-form"><div class="group rows"><${Field} id="add-find-query" label=${t('app-name-or-feed-address')} type="search" autofocus value=${query} ...${fields.input}>${fields.list}<//></div>
          ${address && html`<div class="actions"><button class="button" type="button" disabled=${busy} onClick=${() => addAddress(query.trim())}>${t('app-add-this-address')}</button></div>`}</section>`}
      <${ErrorNotice} error=${problem} />
      ${busy && html`<p class="empty" role="status">${t('app-reading-the-feed')}</p>`}
      ${!pages && pageSearch && (search.rows === null || search.error || search.note || (search.rows.length === 0 && search.feeds.length === 0)) && html`<${SearchResults} query=${fields.query} search=${{ ...search, rows: search.rows && [], feeds: [] }} listOpen=${fields.open} disabled=${busy} markOf=${addResultMark} onPick=${pick} />`}
      ${!pages && pageSearch && searchGroups.map((group) => html`<section class="page-section add-find-group" key=${group.id}><h2>${group.title}</h2>
        <${SearchResults} query=${fields.query} search=${{ rows: [], feeds: group.rows, note: null, error: null, searched: true, searchedFor: fields.query }}
          listOpen=${fields.open} disabled=${busy} markOf=${addResultMark}
          renderFeed=${group.id === 'collection' ? (row) => html`<button class="link-row" type="button" key=${row.id} disabled=${busy} onClick=${() => {
            if (row.action === 'make-page-step') { invalidate(); setStepFeed(row); }
            else openPage(row.id);
          }}>
            <span class="text"><span class="label">${row.title}</span>${(row.stateLine || row.typeLabel) && html`<span class="summary">${row.stateLine || row.typeLabel}</span>`}
              ${row.button && html`<span class="summary">${row.button}</span>`}</span><span class="go" aria-hidden="true">›</span></button>`
            : group.id === 'publishers' ? (row) => html`<button class="link-row" type="button" key=${row.feed_guid} disabled=${busy} onClick=${() => pick(row, true, group.id)}>
              <${PersonArt} person=${{ img: row.image_url, name: row.title || '' }} /><span class="text"><span class="label">${row.title?.trim() || t('app-untitled-page')}</span>
                ${!row.title?.trim() && row.feed_url && html`<span class="summary mono" data-fit-allow-break>${row.feed_url}</span>`}
                <span class="summary">${[row.roleLabel, addResultMark(row)].filter(Boolean).join(' · ')}</span>
                ${row.line && html`<span class="summary">${row.line}</span>`}</span><span class="go" aria-hidden="true">›</span></button>`
              : (row) => html`<button class="link-row" type="button" key=${row.feed_guid} disabled=${busy} onClick=${() => pick(row, true)}>
                <${PersonArt} person=${{ img: row.image_url, name: row.title || '' }} /><span class="text"><span class="label">${row.label}</span>
                  ${row.address && html`<span class="summary mono" data-fit-allow-break>${row.address}</span>`}
                  ${row.summary && html`<span class="summary">${row.summary}</span>`}</span><span class="go" aria-hidden="true">›</span></button>`} />
      </section>`)}
      ${!pages && !pageSearch && html`<${SearchResults} query=${artist ? 'artist' : fields.query} search=${shown} listOpen=${!artist && fields.open} disabled=${busy}
        noun=${type === 'album' ? 'Release' : 'Feed'} markOf=${addResultMark} onPick=${pick} />`}
      ${!embedded && !pages && html`<section class="page-section"><${RowList}>
        ${addSheetRows(connectors.length > 0).map((row) => html`<button key=${row.id} class="link-row" type="button"
          onClick=${() => { onImport(row.id); close(); }}><span class="text"><span class="label">${row.title}</span></span><span class="go" aria-hidden="true">›</span></button>`)}
      <//></section>`}`;
  const stepSheet = stepFeed && html`<${MakePageStepSheet} feed=${stepFeed} role=${role} connectors=${connectors}
    onClose=${() => setStepFeed(null)} onConnect=${() => { close(); onConnect(); }}
    onDone=${openPage} />`;
  if (embedded) return html`${stepSheet}${address && html`<button class="button" type="button" disabled=${busy}
      onClick=${() => addAddress(query.trim())}>${t('app-add-this-address')}</button>`}${content}`;
  return html`${stepSheet}<dialog ref=${ref} class="sheet search-sheet" aria-labelledby="add-find-title" onClose=${() => { invalidate(); onClose(); }}>
    <header><h2 id="add-find-title">${title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} onClick=${close}>✕</button></header>
    <div class="body">${content}</div>
    <footer><button class="button" type="button" onClick=${close}>${t('app-cancel')}</button></footer>
  </dialog>`;
}

export function FeedFileFold({ path, error, onPath, id = 'make-path' }) {
  const [open, setOpen] = useState(false);
  useEffect(() => { if (error) setOpen(true); }, [error]);
  return html`<div class="group rows"><details class="disclosure" open=${open} onToggle=${(e) => setOpen(e.currentTarget.open)}>
    <summary class="link-row"><span class="label">${t('app-feed-file')}</span>
      <span class="summary">${path || t('app-from-the-title')}</span></summary>
    <div class="form">
      <${Field} id=${id} label=${t('app-path')} required hint=${t('app-the-path-of-the-new')}
        error=${error} value=${path} onInput=${(e) => onPath(e.target.value)} />
    </div>
  </details></div>`;
}

// One form makes each new page or release, as a draft with no file on the host
// yet (ADR 0212 items 6, 7, 9, 10 and 12, ADR 0032 items 6 to 9, ADR 0303 item 2, ADR 0053
// item 2). "Feed file" starts from the title until the user types in it.
// `start` gives `title`, `author`, `role` and `publisher_id` (ADR 0260 item 8, ADR 0256 item 7,
// ADR 0218 item 6). A release shows the parent card first, and the row "Find on
// Music Index" fills the form from a release (ADR 0261 items 9 to 15).
// `onKind` gets the type, the role and the name of the parent, for the title of the sheet.
function MakeFeedForm({ connectors, feeds, startType, start = {}, onAdded, onKind, importMode, onImport, onConnect, held, hold }) {
  const { reloadCollection } = useContext(NavContext);
  const [type, setType] = useState(startType);
  const [preferredHost, setConnectorId] = useState(null);
  const { id: connectorId, showPicker } = makeHostSelection(connectors, preferredHost);
  const [title, setTitle] = useState(start.title || '');
  const parentStart = parentCard(feeds, start.publisher_id);
  const [author, setAuthor] = useState(start.author || (parentStart ? parentStart.title : ''));
  const [releaseKind, setReleaseKind] = useState(start.kind || '');
  const [role, setRole] = useState(start.role || null);
  const [typedPath, setTypedPath] = useState(null);
  const [authorTyped, setAuthorTyped] = useState(false);
  const [parentId, setParentId] = useState(start.publisher_id ?? null);
  const [choosing, setChoosing] = useState(false);
  const [finding, setFinding] = useState(false);
  const [copyFrom, setCopyFrom] = useState(null);
  const [copyPreview, setCopyPreview] = useState(null);
  const [leaveOut, setLeaveOut] = useState([]);
  const [bringFiles, setBringFiles] = useState(true);
  // ADR 0297 items 20 and 21: the found feed that starts a page.
  const [foundPage, setFoundPage] = useState(null);
  const [typeNameFocus, setTypeNameFocus] = useState(false);
  const [typeNameLine, setTypeNameLine] = useState('');
  const [foundValues, setFoundValues] = useState({});
  const { busy, error, run, retry } = useAction();
  const card = parentCard(feeds, parentId);
  const isRelease = type === 'album';
  const podcast = type === 'podcast';
  const selectedFileHost = connectors.find((connector) => Number(connector.id) === Number(connectorId))?.name;
  const bringFilesText = bringFilesLabel(copyPreview && { ...copyPreview, file_host: selectedFileHost });
  useEffect(() => { if (onKind) onKind({ type, role, parent: card ? card.title : null }); }, [type, role, card && card.title]);
  const fields = makeFields(type);
  useEffect(() => {
    if (typeNameFocus) document.getElementById('make-title')?.focus();
  }, [typeNameFocus]);
  const path = typedPath ?? freeFeedFile(title, feeds, connectorId);
  const formError = splitError(error, ['no_public_address', 'file_exists']);
  const changeParent = (id) => {
    setParentId(id);
    const chosen = parentCard(feeds, id);
    if (chosen && !authorTyped) setAuthor(chosen.title);
  };
  const pick = ({ row, preview, values: indexValues, found, typeName = false, startTitle = '' }) => {
    setTypeNameFocus(false);
    setTypeNameLine('');
    if (found) {
      // ADR 0297 items 19 and 21: the page takes the values of its role. It
      // copies no tracks and keeps no copy address.
      const page = foundPageValues(role, preview, { artist: found.artist });
      setTitle(typeName ? '' : startTitle || page.title);
      setAuthorTyped(true);
      setCopyFrom(null);
      setCopyPreview(null);
      setFoundValues(page.website ? { website: page.website } : {});
      setFoundPage({ found, page });
      // ADR 0298 item 12: **Type the Name** keeps the link of the found feed,
      // and puts the line that asks for the name next to the field "Name".
      if (typeName) {
        setTypeNameLine(page.emptyLine || foundPageValues(role, { title: found.title }, {}).emptyLine);
        setTypeNameFocus(true);
      }
      return;
    }
    setFoundPage(null);
    const values = addFoundValues(row, preview, indexValues);
    if (values.title) setTitle(values.title);
    if (isRelease && values.kind) setReleaseKind(values.kind);
    if (values.author) { setAuthor(values.author); setAuthorTyped(true); }
    setCopyFrom(row.feed_url);
    setCopyPreview(preview);
    setLeaveOut(sourceHostValueIds(preview.source_values));
    setBringFiles(true);
    setFoundValues(values);
  };
  // The Add sheet can supply the same result as the search of this form.
  useEffect(() => { if (start.pick) pick(start.pick); }, []);
  const submit = (event) => {
    event.preventDefault();
    if (isRelease && parentId === null) return;
    const name = title;
    run(() => hold(async () => {
      const body = { connector_id: connectorId, path, title: name, author: fields.authorLabel === null ? name : author, medium: fields.medium };
      if (fields.role) body.role = role;
      if (fields.role && start.below_id != null) body.below_id = start.below_id;
      if (isRelease) {
        body.kind = releaseKind || null;
        body.publisher_id = parentId;
      }
      if (!podcast) {
        for (const key of ['description', 'image', 'website']) if (foundValues[key]) body[key] = foundValues[key];
        if (copyFrom) {
          body.copy_from = copyFrom;
          body.leave_out = leaveOut;
          body.bring_files = bringFiles;
        }
      }
      // ADR 0297 items 16 and 21: the address and the Music Index values of the found feed.
      if (!podcast && foundPage) {
        if (foundPage.found.url) body.from_found = foundPage.found.url;
        body.found_guid = foundPage.found.guid;
        body.found_title = foundPage.found.title;
      }
      let result;
      try {
        result = await api('/feeds/new', { method: 'POST', body });
      } catch (error) {
        if (error.details?.release_id == null) throw error;
        await onAdded(null, { linkError: error, artistId: error.details.artist_id, title: title.trim(),
          copyFailed: error.details.copy_failed === true, copyTitle: copyPreview?.title, filesRefusal: error.details.files_refusal });
        return;
      }
      await onAdded(result, { type, copied: !podcast && Boolean(copyFrom), copyFailed: result.copy_failed === true, copyTitle: copyPreview?.title });
    }));
  };
  const ready = connectorId !== null && path.trim() && title.trim()
    && (fields.authorLabel === null || author.trim()) && (!fields.role || role !== null)
    && (!isRelease || parentId !== null);
  const hostField = (showPicker || podcast) && html`<${HostPicker} groups=${hostPickerGroups('hosts', connectors)} value=${connectorId} Icon=${Icon}
    onChange=${(entry) => setConnectorId(Number(entry.id))} />`;
  const feedFile = html`<${FeedFileFold} path=${path} error=${formError.field} onPath=${setTypedPath} />`;
  const submitRow = html`<${ErrorNotice} error=${formError.other} action=${t('app-studio-could-not-make-it')} onRetry=${retry} />
    ${!podcast && foundPage && html`<p class="hint">${foundPage.page.line}</p>`}
    ${!podcast && foundPage && foundPage.page.copiesRecipients && html`<p class="hint">${t('app-the-payments-go-to', { title: foundPage.found.title })}</p>`}
    ${!podcast && foundPage && foundPage.page.emptyLine && !typeNameLine && html`<p class="hint">${foundPage.page.emptyLine}</p>`}
    ${!podcast && copyPreview && !copyPreview.failed && html`<p class="hint">${copyLine(copyPreview, type === 'publisher')}</p>`}
    ${!podcast && copyPreview && !copyPreview.failed && copyPreview.op3 && html`<p class="hint">${sourceHostLine()}</p>`}
    ${!podcast && copyPreview && !copyPreview.failed && bringFilesText && html`<label class="link-row">
      <span class="text"><span class="label">${bringFilesText.label}</span><span class="summary">${bringFilesText.line}</span></span>
      <input type="checkbox" checked=${bringFiles} onChange=${(event) => setBringFiles(event.target.checked)} />
    </label>`}
    ${!podcast && copyPreview && !copyPreview.failed && copyPreview.source_values?.length > 0 && html`<section class="page-section">
      <h3>${sourceHostTitle(copyPreview.source_values.length, copyPreview.source_host)}</h3>
      <div class="group rows">${copyPreview.source_values.map((value) => html`<label class="link-row copy-value-row" key=${value.id}>
        <span class="text"><span class="label">${breakableText(copyValueLabel(value).label)}</span>${copyValueLabel(value).line && html`<span class="summary">${breakableText(copyValueLabel(value).line)}</span>`}</span>
        <input type="checkbox" checked=${leaveOut.includes(value.id)} onChange=${() => setLeaveOut(leaveOut.includes(value.id) ? leaveOut.filter((id) => id !== value.id) : [...leaveOut, value.id])} />
      </label>`)}</div></section>`}
    ${!podcast && copyPreview && !copyPreview.failed && missingRecipientLine(copyPreview, leaveOut) && html`<p class="hint">${missingRecipientLine(copyPreview, leaveOut)}</p>`}
    ${!podcast && copyPreview && copyPreview.failed && html`<p class="hint">${t('addfeeds-studio-could-not-read-the-file-of', { title: copyPreview.title || '' })}</p>`}
    ${!podcast && copyPreview && !copyPreview.failed && card && copyPreview.author && copyPreview.author !== card.title
      && html`<p class="hint">${t('app-the-payments-go-to', { title: copyPreview.title || '' })}</p>`}
    <div class="actions"><${SubmitButton} busy=${busy} off=${!ready}>
      ${busy ? fields.busyLabel : fields.button}<//></div>`;
  const titleField = html`<${Field} id="make-title" label=${fields.titleLabel} required
      hint=${typeNameFocus ? typeNameLine : undefined} autofocus=${typeNameFocus}
      value=${title} onInput=${(e) => setTitle(e.target.value)} />`;
  const authorField = fields.authorLabel !== null && html`<${Field} id="make-author" label=${fields.authorLabel} required
      value=${author} onInput=${(e) => { setAuthorTyped(true); setAuthor(e.target.value); }} />`;
  if (importMode) return html`<div class="form"><button class="button link" type="button" onClick=${() => onImport(null)}>${t('app-form')}</button>
    ${importMode === 'folder' ? html`<${AddFeedForm} hold=${hold} connectors=${connectors} onAdded=${onAdded} />`
      : html`<${MspImport} held=${held} hold=${hold} onAdded=${(result) => onAdded(result.added[0])} />`}</div>`;
  const find = findLabel(type, role, isRelease);
  const findRow = find && html`<button class="link-row" type="button" onClick=${() => setFinding(true)}>
    <${Icon} name="search" />
    <span class="text"><span class="label">${find.button}</span></span><span class="go">›</span></button>`;
  const findSheet = find && html`<${AddFindSheet} open=${finding} type=${type} role=${role} title=${find.title} parent=${card?.title} feeds=${feeds} connectors=${connectors} connectorId=${connectorId}
    onPick=${pick} onAdded=${onAdded} onImported=${reloadCollection} onConnect=${onConnect} onOpen=${(id) => onAdded({ id }, { openId: id })}
    onImport=${onImport} onClose=${() => setFinding(false)} />`;
  if (isRelease) {
    return html`<${PickerLayout} id="make-release-form" formClass="form" onSubmit=${submit}
        lead=${html`<${ParentCard} card=${card} onChange=${() => setChoosing(true)} />`}
        musicindexFirst=${true}
        musicindex=${{ title: find.button, summary: releaseFindSummary(), onOpen: () => setFinding(true) }}
        fields=${html`<div class="form">${titleField}
          <${ChoiceSelect} id="make-kind" label=${t('app-kind')} value=${releaseKind} options=${releaseKinds()}
            hint=${t('app-studio-shows-this-kind-the')} onChange=${setReleaseKind} />
          ${authorField}${hostField}${feedFile}</div>`}
        notice=${submitRow} lists=${[]} />
      ${choosing && html`<${ParentSheet} choices=${releaseArtistChoices(feeds)} onChoose=${changeParent} onClose=${() => setChoosing(false)} />`}
      ${findSheet}`;
  }
  return html`<form class="form" onSubmit=${submit}>
    ${findRow && html`<div class="group rows">${findRow}</div>`}
    ${makeTypeVisible(type, start.role) && html`<${ChoiceSelect} id="make-type" label=${t('app-type')} value=${type} options=${makeTypes()} onChange=${(value) => {
      setTypeNameFocus(false);
      setTypeNameLine('');
      setType(value);
    }} />`}
    ${!podcast && hostField}
    ${titleField}
    ${authorField}
    ${podcast && hostField}
    ${fields.role && html`<${ChoiceSelect} id="make-role" label=${t('app-role')} value=${role ?? ''} placeholder=${t('app-select-a-role')}
      options=${FIRST_CLASS_ROLES.map((r) => [r, roleWord(r)])} onChange=${(value) => setRole(value || null)} />`}
    ${feedFile}
    ${submitRow}
  </form>${findSheet}`;
}

// Choose a feed file from the host, or type its path (ADR 0019).
function AddFeedForm({ connectors, onAdded, hold }) {
  const [connectorId, setConnectorId] = useState(connectors[0] ? connectors[0].id : null);
  const [found, setFound] = useState(null);
  const [listError, setListError] = useState(null);
  const [selected, setSelected] = useState('');
  const [typing, setTyping] = useState(false);
  const [path, setPath] = useState('');
  const { busy, error, run, retry } = useAction();

  useEffect(() => {
    if (connectorId === null) return undefined;
    setFound(null);
    setListError(null);
    setSelected('');
    // A late answer of an earlier file host does not change the list.
    let current = true;
    api(`/connectors/${connectorId}/feeds`).then((result) => {
      if (!current) return;
      setFound(result);
      if (result.feeds.every((f) => f.in_collection)) setTyping(true);
    }, (e) => { if (current) setListError(e); });
    return () => { current = false; };
  }, [connectorId]);

  const target = typing ? path : selected;
  const submit = (event) => {
    event.preventDefault();
    if (!target) return;
    run(() => hold(async () => {
      await onAdded(await addFeedOfHost(connectorId, target));
    }));
  };
  if (connectors.length === 0) {
    return html`<div class="notice">${t('app-add-a-file-host-first')}</div>`;
  }
  const feedError = splitError(error, ['not_found', 'invalid_path', 'invalid_feed']);
  const available = found ? found.feeds.filter((f) => !f.in_collection) : [];
  return html`<form class="form" onSubmit=${submit}>
    ${html`<${HostPicker} groups=${hostPickerGroups('hosts', connectors)} value=${connectorId} Icon=${Icon}
      onChange=${(entry) => setConnectorId(Number(entry.id))} />`}
    ${!typing && html`<div class="field">
      <label for="feed-choice">${t('app-feed-files-in-this-folder')}</label>
      <div class="field-body">
        ${listError && html`<${ErrorNotice} error=${listError} />`}
        ${!found && !listError && html`<p class="empty" role="status">${t('app-looking-for-feed-files')}</p>`}
        ${found && found.feeds.length === 0 && html`<p class="empty">${t('app-studio-found-no-feed-files')}</p>`}
        ${found && found.feeds.length > 0 && html`<select id="feed-choice" value=${selected}
          aria-describedby=${feedError.field ? 'feed-choice-error' : undefined}
          onChange=${(e) => setSelected(e.target.value)}>
          <option value="">${t('app-choose-a-feed-file')}</option>
          ${found.feeds.map((f) => html`<option value=${f.path} disabled=${f.in_collection}>
            ${[f.title || f.path, feedKind(f).label, f.blocked && t('app-blocked'), f.path, f.in_collection && t('app-in-your-collection')].filter(Boolean).join(' · ')}</option>`)}
        </select>`}
        ${found && found.truncated && html`<p class="hint">${t('app-the-folder-has-more-files')}</p>`}
        ${feedError.field && html`<span class="field-error" id="feed-choice-error">${feedError.field}</span>`}
      </div>
    </div>`}
    ${typing
      ? html`<${Field} id="feed-path" label=${t('app-feed-file')} required mark=${connectors.length > 1} placeholder="album/feed.xml"
          hint=${t('app-the-path-of-the-feed')}
          error=${feedError.field} value=${path} onInput=${(e) => setPath(e.target.value)} />`
      : html`<button class="button link" type="button" onClick=${() => setTyping(true)}>${t('app-the-file-is-not-in')}</button>`}
    ${typing && available.length > 0 && html`<button class="button link" type="button" onClick=${() => setTyping(false)}>${t('app-select-from-the-list')}</button>`}
    <${ErrorNotice} error=${feedError.other} action=${t('app-studio-could-not-add-the-2')} onRetry=${retry} />
    <div class="actions"><${SubmitButton} busy=${busy} off=${!target}>${busy ? t('app-reading-the-file') : t('app-add-to-studio')}<//></div>
  </form>`;
}

// ---- Find feeds by address or name (ADR 0020) ----

// Pasted addresses and musicindex search results, with one action at the
// end that uses both (ADR 0020).
function FindFeeds({ onFound }) {
  const [addresses, setAddresses] = useState('');
  const [query, setQuery] = useState('');
  const [hits, setHits] = useState(null);
  const [searchedFor, setSearchedFor] = useState(null);
  const fields = useFieldList({ id: 'search', value: query, setValue: setQuery });
  const [note, setNote] = useState(null);
  const [guids, setGuids] = useState([]);
  const search = useAction();
  const find = useAction();
  const lines = addresses.split('\n').map((l) => l.trim()).filter(Boolean);
  const count = lines.length + guids.length;
  const hiddenSelection = hiddenFeedSelection(guids, hits || []);

  const runSearch = (event) => {
    event.preventDefault();
    const submitted = fields.submission;
    if (!submitted) return;
    setHits(null);
    setNote(null);
    search.run(async () => {
      const found = await api(`/search?q=${encodeURIComponent(submitted)}`);
      setHits(found.feeds);
      setSearchedFor(submitted);
      setNote(found.note);
    });
  };
  const toggle = (guid) => setGuids(guids.includes(guid) ? guids.filter((g) => g !== guid) : [...guids, guid]);
  const runFind = () => find.run(async () => onFound(await api('/discover', { method: 'POST', body: { addresses: lines, guids } })));
  return html`<div class="form">
    <div class="field">
      <label for="addresses">${t('app-addresses')}</label>
      <span class="hint" id="addresses-hint">${t('app-one-on-each-line-an')}</span>
      <textarea id="addresses" rows="3" aria-describedby="addresses-hint" placeholder="https://music.example/feed.xml"
        value=${addresses} onInput=${(e) => setAddresses(e.target.value)}></textarea>
    </div>
    <form class="form" onSubmit=${runSearch} role="search">
      <div class="field">
        <label for="search">${t('app-or-search-music-index-by')}</label>
        <div class="inline"><${SearchInput} id="search" value=${query} ...${fields.input}
          placeholder=${t('app-artist-or-release-name')} />
          <${SubmitButton} busy=${search.busy} off=${!fields.submission} className="button">${search.busy ? t('app-searching') : t('app-search')}<//></div>
        ${fields.list}
      </div>
      <${SearchResults} query=${query} listOpen=${fields.open}
        search=${{ rows: [], feeds: hits || [], note, error: search.error, searched: hits !== null, searchedFor }}
        selection=${{ legend: t('app-select-the-ones-to-add'), selected: guids, toggle }} />
      ${hiddenSelection && html`<p class="hint" role="status">${hiddenSelection}</p>`}
    </form>
    <${ErrorNotice} error=${find.error} />
    <div class="actions"><button class="button primary" type="button" disabled=${find.busy || count === 0} onClick=${runFind}>
      ${find.busy ? t('app-reading-the-addresses') : count > 0 ? t('app-find-them-count', { count }) : t('app-find-them-2')}</button></div>
  </div>`;
}

// The feeds that discovery found, grouped by host (ADR 0020 items 7 to 12).
function FoundFeeds({ found, onAdded, onConnect, onNothingToAdd, held, hold }) {
  const addable = found.feeds.filter((f) => !f.in_collection);
  const [chosen, setChosen] = useState(addable.map((f) => f.url));
  const { busy, error, run } = useAction();
  const groups = [];
  for (const feed of found.feeds) {
    const host = feed.host || t('app-unknown-host');
    let group = groups.find((g) => g.host === host);
    if (!group) groups.push(group = { host, service: feed.service, feeds: [] });
    group.feeds.push(feed);
  }
  const toggle = (url) => setChosen(chosen.includes(url) ? chosen.filter((u) => u !== url) : [...chosen, url]);
  const add = () => run(() => hold(async () => {
    const result = await api('/feeds/import', { method: 'POST', body: { urls: chosen } });
    await onAdded(result, groups);
  }));
  return html`<div class="form">
    <p>${found.feeds.length === 0 ? t('app-studio-found-no-feeds') : t('app-studio-found-feeds', { count: found.feeds.length })}</p>
    ${groups.map((g) => {
      const host = discoveredHostView(g);
      return html`<fieldset class="choices">
      <legend data-fit-allow-break>${g.host}</legend>
      <p class="hint">${host.text}</p>
      ${host.connect && html`<div class="actions"><button class="button action" type="button" disabled=${held || busy} onClick=${onConnect}>${t('app-connect-a-file-host')}</button></div>`}
      ${g.feeds.map((f) => {
        const kind = feedKind(f);
        const summary = [kind.label, f.medium_problem && mediumProblemCause(f.medium_problem), f.in_collection && t('app-in-your-collection')].filter(Boolean).join(' · ');
        return html`<label class=${`choice${f.in_collection ? ' taken' : ''}`}>
          <input type="checkbox" disabled=${f.in_collection} checked=${f.in_collection || chosen.includes(f.url)}
            onChange=${() => toggle(f.url)} />
          <span class=${`dot ${kind.dot}`}></span>
          <span class="text"><span class=${f.title ? 'title' : 'title breakable-value'} data-fit-allow-break>${f.title || f.url}</span>
            ${summary && html`<span class="sub">${summary}</span>`}
            ${f.guid_notice && html`<span class="sub" role="status">${breakableText(f.guid_notice)}</span>`}</span></label>`;
      })}
    </fieldset>`; })}
    ${found.truncated && html`<p class="hint">${t('app-studio-stopped-at-100-feeds')}</p>`}
    ${found.failed.length > 0 && html`<div class="field"><span class="field-error">${t('app-studio-could-not-read')}</span>
      <ul class="failed">${found.failed.map((f) => html`<${FailedLine} failed=${f} />`)}</ul></div>`}
    <${ErrorNotice} error=${error} />
    ${addable.length === 0 && found.feeds.length > 0
      ? html`<p role="status">${t('app-each-of-these-feeds-is')}</p>
        ${onNothingToAdd && html`<div class="actions"><button class="button primary" type="button" disabled=${held} onClick=${onNothingToAdd}>${t('app-open-studio')}</button></div>`}`
      : addable.length > 0 && html`<div class="actions"><button class="button primary" type="button" disabled=${busy || chosen.length === 0} onClick=${add}>
          ${busy ? t('app-adding') : t('app-add-count-to-studio', { count: chosen.length })}</button></div>`}
  </div>`;
}

// Import MSP 2.0 backup files (ADR 0020). The edit tokens are secrets, so
// Studio makes the vault first when it does not exist.
function MspImport({ onAdded, held, hold }) {
  const [backups, setBackups] = useState([]);
  const [fileError, setFileError] = useState(null);
  const [needVault, setNeedVault] = useState(false);
  const [recoveryKey, setRecoveryKey] = useState(null);
  const [result, setResult] = useState(null);
  const { busy, error, run } = useAction();

  const [names, setNames] = useState([]);
  const read = async (files) => {
    setFileError(null);
    const parsed = [];
    setNames(files.map((file) => file.name));
    for (const file of files) {
      try {
        parsed.push(JSON.parse(await file.text()));
      } catch (_) {
        setFileError(file.name);
      }
    }
    setBackups(parsed);
  };
  const backupDrop = useFileDrop({ busy: false, onFiles: read, stop: true });
  const send = () => run(() => hold(async () => {
    try {
      const done = await api('/import/msp', { method: 'POST', body: { backups } });
      setResult(done);
    } catch (e) {
      if (e.code === 'vault_required') { setNeedVault(true); return; }
      throw e;
    }
  }));

  if (recoveryKey) {
    return html`<${ShowRecoveryKey} recoveryKey=${recoveryKey} onDone=${() => { setRecoveryKey(null); send(); }} />`;
  }
  if (needVault) {
    return html`<${CreateVault} hold=${hold} onDone=${(key) => { setNeedVault(false); if (key) setRecoveryKey(key); else send(); }} />`;
  }
  if (result) {
    return html`<div class="form">
      <p>${t('app-studio-added-feeds-and-keeps', { count: result.added.length })}</p>
      ${result.failed.length > 0 && html`<div class="field"><span class="field-error">${t('app-studio-could-not-import')}</span>
        <ul class="failed">${result.failed.map((f) => html`<${FailedLine} failed=${f} />`)}</ul></div>`}
      <${ErrorNotice} error=${error} />
      <div class="actions"><button class="button" type="button" disabled=${held}
        onClick=${() => run(() => hold(async () => { await onAdded(result); }))}>${t('app-continue')}</button></div>
    </div>`;
  }
  return html`<div class="form">
    <div class=${`field ${dropAreaClass(backupDrop.over, false)}`} data-drop-many="" ...${backupDrop.handlers}>
      <p class="hint drop-text">${t('app-drop-the-backup-files-here')}</p>
      <span class="hint" id="msp-files-hint">${t('app-the-json-files-that-msp')}</span>
      <input id="msp-files" class="visually-hidden" type="file" accept=".json,application/json" multiple aria-describedby="msp-files-hint"
        aria-invalid=${fileError ? 'true' : undefined} onChange=${(e) => read(Array.from(e.target.files))} />
      <label for="msp-files" class="button action">${t('app-choose-backup-files')}</label>
      ${names.length > 0 && html`<p class="hint mono" data-fit-allow-break>${names.join(', ')}</p>`}
      ${fileError && html`<span class="field-error">${tNodes('app-is-not-a-json-backup', {
        file: (words) => html`<span class="breakable-value" data-fit-allow-break>${words}</span>`,
      }, { name: fileError })}</span>`}
    </div>
    <${ErrorNotice} error=${error} />
    <div class="actions"><button class="button primary" type="button" disabled=${busy || backups.length === 0} onClick=${send}>
      ${busy ? t('app-importing') : t('app-import-backups', { count: backups.length })}</button></div>
  </div>`;
}

// ---- The library folder (ADR 0036 items 1 to 6) ----
// Studio keeps one folder for each release: its feed file, its images and
// its audio files. The app asks for this folder once, after the vault and
// before the editor, and runs with no Shell yet.

function LibrarySheet({ defaultRoot, onDone }) {
  const [path, setPath] = useState(defaultRoot || '');
  const [report, setReport] = useState(null);
  const { busy, error, run, retry } = useAction();
  const chooseFolder = () => run(async () => {
    // The dialog starts at the typed folder (ADR 0226 items 1 to 4).
    const result = await api('/choose-folder', { method: 'POST', body: { start: path } });
    if (result.path) setPath(result.path);
  });
  const submit = (event) => {
    event.preventDefault();
    run(async () => {
      setReport(await api('/library', { method: 'PUT', body: { root: path.trim() } }));
    });
  };
  if (report) {
    const result = libraryResult(report);
    return html`<main class="center"><div class="card">
      <${Brand} />
      <div><h1>${t('app-studio-set-up-your-library')}</h1></div>
      ${result.empty
        ? html`<p>${t('app-the-folder-has-no-releases')}</p>`
        : html`<dl class="facts">${result.rows.flatMap((row) => [html`<dt>${row.label}</dt>`, html`<dd>${row.count}</dd>`])}</dl>`}
      ${report.errors.length > 0 && html`<div class="notice error" role="alert">
        <strong>${t('app-studio-could-not-move-each')}</strong>
        <ul class="failed">${report.errors.map((e) => html`<li key=${e.feed_id}>${e.title}
          <details class="disclosure"><summary class="link-row"><span class="summary">${t('app-details')}</span></summary><p>${e.message}</p></details></li>`)}</ul>
      </div>`}
      <div class="actions"><button class="button" type="button" onClick=${onDone}>${t('app-continue')}</button></div>
    </div></main>`;
  }
  return html`<main class="center"><form class="card" onSubmit=${submit}>
    <${Brand} />
    <div><h1>${t('app-where-studio-keeps-your-releases')}</h1>
      <p>${t('app-studio-keeps-one-folder-for')}</p></div>
    <${Field} id="library-path" label=${t('app-folder')} required mark=${false} value=${path} onInput=${(e) => setPath(e.target.value)}>
      ${inDesktopApp() && html`<button class="button" type="button" onClick=${chooseFolder} disabled=${busy}>${t('app-choose-folder')}</button>`}
    </${Field}>
    <${ErrorNotice} error=${error} action=${t('app-studio-could-not-set-up')} onRetry=${retry} />
    <div class="actions"><${SubmitButton} busy=${busy} off=${!path.trim()}>
      ${busy ? t('app-using-this-folder') : t('app-use-this-folder')}<//></div>
  </form></main>`;
}

// ---- Unlock and no-token screens ----

function SetPassphraseSheet({ onDone }) {
  const ref = useSheet(true);
  const [held, hold] = useHold(ref);
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="new-passphrase-title" onClose=${onDone}>
    <header><h2 id="new-passphrase-title">${t('app-set-a-new-passphrase')}</h2></header>
    <div class="body"><${CreateVault} heading=${null} text=${t('app-the-new-passphrase-opens-this')}
      buttonLabel=${t('app-save-the-passphrase')} recoveryChoice=${false}
      onSave=${(passphrase) => hold(async () => {
        await api('/vault/passphrase', { method: 'POST', body: { passphrase } });
        await onDone();
      })} /></div>
    <footer><button class="button" type="button" disabled=${held} onClick=${onDone}>${t('app-keep-the-old-passphrase')}</button></footer>
  </dialog>`;
}

function ChangePassphraseSheet({ onClose }) {
  const ref = useSheet(true);
  const [held, hold] = useHold(ref);
  const [verified, setVerified] = useState(serverMode);
  if (verified) return html`<${SetPassphraseSheet} onDone=${onClose} />`;
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="change-passphrase-title" onClose=${onClose}>
    <header><h2 id="change-passphrase-title">${t('app-change-the-passphrase')}</h2></header>
    <div class="body"><${DesktopUnlockForm} hold=${hold} changePassphrase fieldId="unlock-change" onTitle=${() => {}} onUnlocked=${() => setVerified(true)} /></div>
    <footer><button class="button" type="button" disabled=${held} onClick=${onClose}>${t('app-cancel')}</button></footer>
  </dialog>`;
}

async function makeRecoveryKey() {
  const made = await api('/vault/recovery-key', { method: 'POST' });
  return made.recovery_key;
}

function RecoveryKeySheet({ row, onMade, onClose }) {
  const ref = useSheet(true);
  const [key, setKey] = useState(null);
  const { busy, error, run } = useAction();
  const make = () => run(async () => {
    const key = await makeRecoveryKey();
    setKey(key);
    onMade();
  });
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="settings-recovery-title" onClose=${onClose}
    onCancel=${(event) => { if (busy || key) event.preventDefault(); }}>
    <header><h2 id="settings-recovery-title">${t('app-recovery-key')}</h2></header>
    <div class="body">${key
      ? html`<${ShowRecoveryKey} recoveryKey=${key} onDone=${onClose} />`
      : html`<p>${row.text}</p>${row.hint && html`<p class="hint">${row.hint}</p>`}
        <${ErrorNotice} error=${error} />
        <div class="actions"><button class="button" type="button" disabled=${busy} onClick=${onClose}>${t('app-cancel')}</button>
          <button class="button primary" type="button" disabled=${busy} onClick=${make}>${busy ? t('app-making-the-key') : row.button}</button></div>`}
    </div>
  </dialog>`;
}

// The title of each mode. The unlock screen shows it as its heading, and
// the unlock sheet shows it in its header.
const UNLOCK_TITLES = { get replace() { return t('app-make-a-new-vault'); }, get create() { return t('app-protect-your-keys'); } };

// `fieldId` is the ID of the secret field. A sheet can open over the page
// form of Unlock, and the label of each form must name its own field.
function DesktopUnlockForm({ onUnlocked, startUnlockFailed, initialMode = 'passphrase', onTitle = null, changePassphrase = false, fieldId = 'unlock', hold = withoutHold }) {
  const [mode, setMode] = useState(initialMode);
  const [secret, setSecret] = useState('');
  const [recoveryKey, setRecoveryKey] = useState(null);
  const { busy, error, run } = useAction();
  const view = unlockView(mode);
  const title = mode === 'collections' ? t('app-collections') : UNLOCK_TITLES[mode] || t('app-unlock-studio');
  useEffect(() => { if (onTitle) onTitle(title); }, [title]);
  const heading = onTitle ? null : html`<h1>${title}</h1>`;
  const submit = (event) => {
    event.preventDefault();
    run(() => hold(async () => {
      await api(view.path, { method: 'POST', body: { [view.field]: secret } });
      setSecret('');
      if (mode === 'recovery' && !changePassphrase) setMode('new-passphrase');
      else onUnlocked();
    }));
  };
  const select = async (next) => {
    const show = () => { setSecret(''); setMode(next); };
    if (next !== 'replace') { show(); return; }
    // The vault can be locked for a long time, so read the grants now.
    await run(async () => {
      const status = await api('/status');
      if (await askConfirm(CONFIRMS.replaceVault(status.has_app_grants))) show();
    });
  };
  const unlockError = splitError(error, ['wrong_key']);
  if (mode === 'collections') return html`${heading}<${CollectionsPanel} />
    <button class="button link" type="button" onClick=${() => setMode('passphrase')}>${t('app-back-to-unlock')}</button>`;
  if (mode === 'new-passphrase') return html`<${SetPassphraseSheet} onDone=${onUnlocked} />`;
  if (recoveryKey) return html`<${ShowRecoveryKey} recoveryKey=${recoveryKey} onDone=${onUnlocked} />`;
  if (mode === 'replace' || mode === 'create') return html`${heading}<${CreateVault}
    heading=${null} text=${mode === 'replace' ? t('app-your-passphrase-opens-the-new') : undefined}
    buttonLabel=${mode === 'replace' ? t('app-make-the-new-vault') : t('app-make-the-vault')}
    route=${mode === 'replace' ? '/vault/replace' : '/vault'}
    onDone=${(key) => { if (key) setRecoveryKey(key); else onUnlocked(); }} />`;
  return html`${heading}<form class="form" onSubmit=${submit}>
    <p>${changePassphrase ? t('app-type-the-current-passphrase-or') : t('app-your-passphrase-or-recovery-key')}</p>
    ${startUnlockFailed && html`<p class="notice" role="status">${t('app-studio-could-not-open-the')}</p>`}
    <${SecretField} id=${fieldId} key=${mode} secret=${mode === 'recovery' ? 'recovery_key' : 'passphrase'} label=${view.label} autocomplete=${mode === 'recovery' ? 'off' : 'current-password'} required mark=${false} autofocus
      error=${unlockError.field ? (mode === 'recovery' ? t('app-the-recovery-key-is-not') : unlockError.field) : null}
      value=${secret} onInput=${(event) => setSecret(event.target.value)} />
    <${ErrorNotice} error=${unlockError.other} />
    <div class="actions"><${SubmitButton} busy=${busy} off=${!secret}>${busy ? (changePassphrase ? t('app-checking') : t('app-unlocking')) : changePassphrase ? t('app-continue') : view.button}<//></div>
    <div class="auth-links">${view.links.filter((link) => changePassphrase ? link.mode === 'recovery' || link.mode === 'passphrase' : link.mode !== 'collections' || hasCollections).map((link) => html`<button class="button link" type="button" disabled=${busy}
      onClick=${() => select(link.mode)}>${link.label}</button>`)}</div>
  </form>`;
}

function Unlock({ onUnlocked, startUnlockFailed }) {
  return html`<main class="center"><div class="card"><${Brand} />
    <${DesktopUnlockForm} onUnlocked=${onUnlocked} startUnlockFailed=${startUnlockFailed} /></div></main>`;
}

function NoToken() {
  return html`<main class="center"><div class="card">
    <${Brand} />
    <div><h1>${t('app-open-studio-from-its-address')}</h1>
      <p>${t('app-for-your-safety-studio-accepts')}</p></div>
  </div></main>`;
}

// ---- Shell ----

// Does a media query apply? This follows each change, such as a resize or a
// turn of the device.
export function useMedia(query) {
  const [matches, setMatches] = useState(() => matchMedia(query).matches);
  useEffect(() => {
    const media = matchMedia(query);
    const onChange = () => setMatches(media.matches);
    media.addEventListener('change', onChange);
    return () => media.removeEventListener('change', onChange);
  }, [query]);
  return matches;
}

// Is the window 760 px wide or less (ADR 0029 item 15)?
export function useNarrow() {
  return useMedia('(max-width: 760px)');
}

// The back and forward state of the shell, for each Bar (ADR 0318 item 10).
export const NavContext = createContext(null);

// The toolbar of a screen. Each screen gives its own content, such as a
// title or a breadcrumb, after the back control. The root page has no back
// control (ADR 0318 item 13), so `back` is false there. The kind of pointer
// sets the back control: `‹ ›` with a mouse, and one circular `‹` named
// "Back" by touch (musicindex ADR 0080 R-NAV-2 and R-NAV-3, ADR 0068
// R-PROFILE-1).
// A chevron icon of the back control, of the forward control and of the tab
// menu, with the path of the Lucide icons "chevron-left", "chevron-right" and
// "chevron-down" (musicindex ADR 0022). Its size is the line height of its
// text (musicindex ADR 0068 R-ICON-1).
const CHEVRON_PATHS = { back: 'm15 18-6-6 6-6', forward: 'm9 18 6-6-6-6', down: 'm6 9 6 6 6-6' };
function Chevron({ direction }) {
  return html`<svg class="chevron" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor"
    stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
    <path d=${CHEVRON_PATHS[direction] || CHEVRON_PATHS.forward}></path>
  </svg>`;
}

// The icon of a fixed destination (ADR 0092 item 5). The elements come from
// the Lucide icons of musicindex-assets (musicindex ADR 0022), in
// icons/lucide/<name>.svg. The icon is decoration, and the label of the row
// gives the accessible name.
const ICONS = {
  inbox: () => html`<polyline points="22 12 16 12 14 15 10 15 8 12 2 12" /><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z" />`,
  history: () => html`<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" /><path d="M3 3v5h5" /><path d="M12 7v5l4 2" />`,
  grip: () => html`<circle cx="9" cy="5" r="1" /><circle cx="9" cy="12" r="1" /><circle cx="9" cy="19" r="1" /><circle cx="15" cy="5" r="1" /><circle cx="15" cy="12" r="1" /><circle cx="15" cy="19" r="1" />`,
  'at-sign': () => html`<circle cx="12" cy="12" r="4" /><path d="M16 8v5a3 3 0 0 0 6 0v-1a10 10 0 1 0-4 8" />`,
  nostr: () => html`<path transform="scale(1.333333)" d="M10.8 2.5l-5 7.5h3.4l-1 5.5 5-7.5h-3.4z" />`,
  cloud: () => html`<path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z" />`,
  upload: () => html`<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" /><polyline points="17 8 12 3 7 8" /><line x1="12" x2="12" y1="3" y2="15" />`,
  library: () => html`<path d="m16 6 4 14" /><path d="M12 6v14" /><path d="M8 8v12" /><path d="M4 4v16" />`,
  music: () => html`<path d="M9 18V5l12-2v13" /><circle cx="6" cy="18" r="3" /><circle cx="18" cy="16" r="3" />`,
  tag: () => html`<path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z" /><circle cx="7.5" cy="7.5" r=".5" fill="currentColor" />`,
  search: () => html`<path d="m21 21-4.34-4.34" /><circle cx="11" cy="11" r="8" />`,
  disc: () => html`<circle cx="12" cy="12" r="10" /><circle cx="12" cy="12" r="2" />`,
  users: () => html`<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" /><circle cx="9" cy="7" r="4" /><path d="M22 21v-2a4 4 0 0 0-3-3.87" /><path d="M16 3.13a4 4 0 0 1 0 7.75" />`,
  wallet: () => html`<path d="M19 7V4a1 1 0 0 0-1-1H5a2 2 0 0 0 0 4h15a1 1 0 0 1 1 1v4h-3a2 2 0 0 0 0 4h3a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1" /><path d="M3 5v14a2 2 0 0 0 2 2h15a1 1 0 0 0 1-1v-4" />`,
  folder: () => html`<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z" />`,
  'hard-drive': () => html`<path d="M10 16h.01" /><path d="M2.212 11.577a2 2 0 0 0-.212.896V18a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-5.527a2 2 0 0 0-.212-.896L18.55 5.11A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z" /><path d="M21.946 12.013H2.054" /><path d="M6 16h.01" />`,
  settings: () => html`<path d="M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915" /><circle cx="12" cy="12" r="3" />`,
  user: () => html`<path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2" /><circle cx="12" cy="7" r="4" />`,
  'folder-open': () => html`<path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2" />`,
  lock: () => html`<rect width="18" height="11" x="3" y="11" rx="2" ry="2" /><path d="M7 11V7a5 5 0 0 1 10 0v4" />`,
  'lock-open': () => html`<rect width="18" height="11" x="3" y="11" rx="2" ry="2" /><path d="M7 11V7a5 5 0 0 1 9.9-1" />`,
  copy: () => html`<rect width="14" height="14" x="8" y="8" rx="2" ry="2" /><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" />`,
  check: () => html`<path d="M20 6 9 17l-5-5" />`,
  x: () => html`<path d="M18 6 6 18" /><path d="m6 6 12 12" />`,
  plus: () => html`<path d="M5 12h14" /><path d="M12 5v14" />`,
  'undo-2': () => html`<path d="M9 14 4 9l5-5" /><path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11" />`,
  zap: () => html`<path d="M15.914 4a1.5 1.5 0 00-2.474-1.561l-9 9A1.5 1.5 0 005.5 14h4.002a.5.5 0 01.471.666L8.086 20a1.5 1.5 0 002.475 1.56l9-9A1.5 1.5 0 0018.5 10h-3.997a.5.5 0 01-.472-.667z" />`,
  globe: () => html`<circle cx="12" cy="12" r="10" /><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20" /><path d="M2 12h20" />`,
  play: () => html`<path d="M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z" />`,
  pause: () => html`<rect x="14" y="3" width="5" height="18" rx="1" /><rect x="5" y="3" width="5" height="18" rx="1" />`,
  pencil: () => html`<path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z" /><path d="m15 5 4 4" />`,
  return: () => html`<path d="M9 14 4 9l5-5" /><path d="M4 9h10a6 6 0 0 1 0 12h-2" />`,
  'circle-dashed': () => html`<path d="M10.1 2.182a10 10 0 0 1 3.8 0" /><path d="M13.9 21.818a10 10 0 0 1-3.8 0" /><path d="M17.609 3.721a10 10 0 0 1 2.69 2.7" /><path d="M2.182 13.9a10 10 0 0 1 0-3.8" /><path d="M20.279 17.609a10 10 0 0 1-2.7 2.69" /><path d="M21.818 10.1a10 10 0 0 1 0 3.8" /><path d="M3.721 6.391a10 10 0 0 1 2.7-2.69" /><path d="M6.391 20.279a10 10 0 0 1-2.69-2.7" />`,
  'cloud-alert': () => html`<path d="M12 12v4" /><path d="M12 20h.01" /><path d="M17 18h.5a1 1 0 0 0 0-9h-1.79A7 7 0 1 0 7 17.708" />`,
  alert: () => html`<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3" /><path d="M12 9v4" /><path d="M12 17h.01" />`,
  ellipsis: () => html`<circle cx="5" cy="12" r="1" /><circle cx="12" cy="12" r="1" /><circle cx="19" cy="12" r="1" />`,
};

// The svg element has no width or height attribute. Its size comes from a CSS
// rule of its place, or from the default rule at the top of styles.css
// (musicindex ADR 0065 R-FIT-7 item 2).
// `mirrored` turns the icon left to right, for example Redo from undo-2.
export function Icon({ name, mirrored = false }) {
  return html`<svg class="icon" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor"
    style=${mirrored ? 'transform: scaleX(-1)' : null}
    stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${ICONS[name]?.()}</svg>`;
}

// The results of the check for a change from outside, with the feeds. The
// shell gives them to the left panel (ADR 0259 item 19).
// `running` is a Set of the feed IDs that a click-started check reads now.
// `check` reads a list of feeds (ADR 0261 items 17 and 18).
// The handler of the button before a tree row of the Catalog (ADR 0254 item 5).
const CatalogContext = createContext(() => {});
// The function that opens the sheet of a page action: `({ id, action, above })`.
const PageActionContext = createContext(() => {});
// The drag of a Catalog row (ADR 0254 item 38). Without a provider, no row
// can move.
const CatalogDragContext = createContext({ narrow: true, busy: false, page: null, key: null, over: null, targets: [] });
const OutsideContext = createContext({ feeds: [], results: {}, running: new Set(), check: () => {}, remember: () => {}, limited: (work) => work() });

// The state mark of a row of the left panel, for the feeds that `ids` covers
// (ADR 0259 items 14 to 17). `set` is a list of feeds. It gives nothing for a
// set that is up to date. The text is a tooltip and an accessible name.
function useStateMark(set) {
  const { results, running } = useContext(OutsideContext);
  return stateMark(set, results, running);
}

// The click handler of a row with a mark. A row with the mark "Not checked"
// also checks its feeds that are not checked. A row with a different mark, or
// no mark, starts no check (ADR 0261 items 17 and 19).
function useOpenAndCheck(set, mark, open) {
  const { results, check } = useContext(OutsideContext);
  return () => {
    open();
    if (mark && mark.kind === 'unchecked') check(feedsToCheck(set, results));
  };
}

function StateMark({ mark }) {
  if (!mark) return null;
  return html`<span class=${`state-mark ${mark.tone}`} role="img" title=${mark.text} aria-label=${mark.text}>
    ${mark.kind === 'checking' ? html`<span class="player-wait" aria-hidden="true"></span>` : html`<${Icon} name=${mark.icon} />`}</span>`;
}

function useCopyText(text) {
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return undefined;
    const timer = setTimeout(() => setCopied(false), 2000);
    return () => clearTimeout(timer);
  }, [copied]);
  const copy = () => {
    if (!navigator.clipboard) return;
    navigator.clipboard.writeText(text).then(() => setCopied(true), () => {});
  };
  return { copy, copied, status: html`<span class="visually-hidden" role="status">${copied ? t('app-copied') : ''}</span>` };
}

// An icon button that copies text to the clipboard (task 067d item 1).
export function CopyButton({ text, label, onCopy }) {
  const { copy, copied, status } = useCopyText(text);
  return html`<button class="button quiet icon-button copy-button" type="button" aria-label=${t('app-copy', { label })} onClick=${() => { onCopy?.(); copy(); }}>
      <${Icon} name=${copied ? 'check' : 'copy'} /></button>${status}`;
}

function FeedAddress({ url }) {
  // The tooltip shows only when the link does not show the full address.
  const showTitle = (e) => {
    const link = e.currentTarget;
    link.title = link.scrollWidth > link.clientWidth ? url : '';
  };
  return html`<p class="sub feed-address">
    <a class="mono" data-fit-allow-break href=${url} target="_blank" rel="noopener noreferrer" onMouseEnter=${showTitle} onFocus=${showTitle}>${url}</a>
    <${CopyButton} text=${url} label=${t('app-the-feed-address')} />
  </p>`;
}

// In a narrow window, each page other than the root page has two buttons that
// open the root page (musicindex ADR 0080 R-TITLE-1 and R-TITLE-2). Back is
// the first control of the bar (R-NAV-1 item 1). The home button is the
// musicindex mark, after Back and Forward (R-SHELL-2 item 6). The title button
// is the title area after the home button. The first child is the title. The other children, such as
// the draft toolbar, stay after the title button. They keep one place at each
// width, so a change of width does not mount the draft toolbar again and close
// its open sheet (ADR 0214). The home button and the title button change with
// the width, so they are in one wrapper. Then Preact does not move the other
// children, and an open sheet stays modal (task 331).
export function Bar({ back = true, children }) {
  const nav = useContext(NavContext);
  const items = Array.isArray(children) ? children : [children];
  const [title, ...rest] = items;
  const rootButtons = back && nav && nav.rootButtons;
  return html`<div class="bar">
    ${back && nav && (nav.coarse
      ? html`<button class="button icon-button back" type="button" aria-label=${t('app-back')}
          disabled=${!nav.canBack} onClick=${nav.back}><${Chevron} direction="back" /></button>`
      : html`<button class="button icon-button" type="button" aria-label=${t('app-back')} title=${t('app-back')}
          disabled=${!nav.canBack} onClick=${nav.back}><${Chevron} direction="back" /></button>
        <button class="button icon-button" type="button" aria-label=${t('app-forward')} title=${t('app-forward')}
          disabled=${!nav.canForward} onClick=${nav.forward}><${Chevron} direction="forward" /></button>`)}
    <div class="bar-lead">${rootButtons && html`<button class="bar-home" type="button" aria-label=${t('app-destinations')}
      onClick=${nav.toRoot}><span class="bar-mark" aria-hidden="true"></span></button>`}
    ${rootButtons
      ? html`<button class="bar-title-button" type="button" onClick=${nav.toRoot}>${title}<span class="visually-hidden">${t('app-destinations-2')}</span></button>`
      : title}</div>
    ${rest}
  </div>`;
}

// A page with pending changes sets its guard while it has them (ADR 0116
// item 10). `guard` gives a promise of true when the page may leave.
export function useLeaveGuard(active, guard) {
  const nav = useContext(NavContext);
  const setGuard = nav ? nav.setLeaveGuard : null;
  const latest = useRef(guard);
  latest.current = guard;
  useEffect(() => {
    if (!active || !setGuard) return undefined;
    setGuard((target) => latest.current(target));
    return () => setGuard(null);
  }, [active, setGuard]);
}

function dropMergeRequest(view, go) {
  const { mergeRequest, ...next } = view;
  go(next, { replace: true });
}

// A feed that the editor cannot open yet: the full hero and the facts, as
// before ADR 0029.
function ReadOnlyFeed({ feed, draft, go, connectors, onChanged, onRemoved, onListChanged, mergeRequest, onMergeOpened }) {
  const { feeds } = useContext(OutsideContext);
  const narrow = useNarrow();
  const { busy, error, run } = useAction();
  const [medium, setMedium] = useState('');
  const [merging, setMerging] = useState(false);
  // The view drops the request, so that a return to the page opens no sheet.
  useEffect(() => { if (mergeRequest) { setMerging(true); onMergeOpened(); } }, [mergeRequest]);
  const [revision, setRevision] = useState(feed.revision || null);
  const [mediumProblem, setMediumProblem] = useState(null);
  const deleteUndo = useDeleteUndo();
  const kind = feedKind(feed);
  const personFeed = isPersonFeed(feed);
  const versionsOnly = personFeed && feed.connector_id == null;
  const [versions, setVersions] = useState(false);
  useOpenVersions(versionsOnly ? feed.id : null, () => setVersions(true));
  const refresh = () => run(async () => onChanged(await api(`/feeds/${feed.id}/refresh`, { method: 'POST' })));
  const remove = async () => {
    run(() => removeFeedFromCollection(feed, deleteUndo, onRemoved));
  };
  const glow = kindGlow(kind);
  useEffect(() => {
    let active = true;
    api(`/feeds/${feed.id}/medium-problem`).then((result) => {
      if (!active) return;
      setMediumProblem(result.medium_problem);
      // The menu starts on the suggested type (ADR 0250 item 5).
      setMedium(result.medium_problem?.suggested || '');
    }, () => { if (active) setMediumProblem(null); });
    return () => { active = false; };
  }, [feed.id]);
  const mediumView = !personFeed && mediumProblem ? mediumProblemView(mediumProblem, Boolean(feed.connector_id)) : null;
  useEffect(() => {
    if (mediumView?.menu && !revision) api(`/feeds/${feed.id}/draft`).then((draft) => setRevision(draft.revision), () => {});
  }, [feed.id, mediumView?.menu, revision]);
  const correctMedium = () => run(async () => {
    await api(`/feeds/${feed.id}/medium`, { method: 'POST', body: { revision, medium } });
    await onListChanged?.();
    let attempts = 0;
    let opened = false;
    const openReview = () => {
      window.dispatchEvent(new CustomEvent(OPEN_REVIEW, { detail: { feedId: feed.id, opened: () => { opened = true; } } }));
      if (!opened && attempts++ < 60) setTimeout(openReview, 50);
    };
    openReview();
  });
  const readOnlyStatus = pageStateView(feed);
  const headStatus = readOnlyStatus.head || (feed.connector_id ? null : t('app-read-only'));
  const eyebrow = [kind.label, !feed.connector_id && t('app-read-only')].filter(Boolean).join(' · ');
  return html`<div>
    <${Bar}><span class="bar-title">${feed.title || t('app-untitled-feed')}</span>
      ${personFeed && feed.connector_id != null && html`<${DraftToolbar} key=${feed.id} feed=${feed} feedId=${feed.id}
        feedConnectorId=${feed.connector_id} draft=${draft} onWritten=${onChanged} connectors=${connectors} feeds=${feeds}
        onListChanged=${onListChanged} onOpenHosts=${() => go({ name: 'hosts' })} go=${go} />`}<//>
    ${narrow && html`<div class="feed-head"><${NarrowFeedHead} feed=${feed} kind=${kind}
      text=${narrowHeadText(feed, [], undefined, { head: headStatus })} menu=${narrowHeadMenuItems(feed, [], null)}
      art=${html`<${ImageThumb} url=${feedCover(feed)} glow=${glow} className="cover" always />`} /></div>`}
    <section class=${narrow ? 'section' : 'hero'} style=${{ '--glow': glow }}>
      ${!narrow && html`<${ImageThumb} url=${feedCover(feed)} glow=${glow} className="hero-cover" always />`}
      <div class="read-only-head">
        ${!narrow && html`${eyebrow && html`<span class="eyebrow"><span class=${`dot ${kind.dot}`}></span>${eyebrow}</span>`}
        <h1>${feed.title || t('app-untitled-feed')}</h1>
        <p class="summary" data-fit-allow-break=${feed.public_url ? true : undefined}>${feed.public_url || t('app-this-feed-has-no-public')}</p>`}
        ${mediumView
          ? html`<div class="notice" role="status"><strong>${mediumView.title}</strong><p>${mediumView.text}</p>
            ${mediumView.menu
              ? html`<${Field} id="medium-type" label=${t('app-type-of-this-feed')} select value=${medium} onChange=${(event) => setMedium(event.target.value)}>
                  <option value="">${t('app-select-a-type')}</option><option value="music">${t('app-release-music')}</option>
                  <option value="musicL">${t('app-playlist-musicl')}</option><option value="publisher">${t('app-artist-or-label-page-publisher')}</option><option value="podcast">${t('app-podcast-podcast')}</option>
                <//>
                <div class="actions"><button class="button primary" type="button" disabled=${busy || !medium || !revision} onClick=${correctMedium}>${t('app-review-the-change')}</button></div>`
              : html`<p>${mediumView.hostLine}</p>`}
          </div>`
          : html`<p class="hint">${otherFeedText(feed)}</p>`}
        <${OutsideNotices} key=${feed.id} feed=${feed} busy=${busy} onChanged=${onChanged} onMerge=${() => setMerging(true)} />
        <div class="actions">
          <button class="button destructive" type="button" disabled=${busy} onClick=${remove}>${removeLabel(feed)}</button>
          <button class=${readAgainClass(mediumView)} type="button" disabled=${busy || !(feed.connector_id || feed.public_url)} onClick=${refresh}>
            ${busy ? t('app-reading') : t('app-read-again')}</button>
          ${personFeed && feed.person_id != null && html`<button class="button" type="button"
            onClick=${() => go({ name: 'person', id: feed.person_id, tab: 'feeds' })}>${t('app-open-the-person')}</button>`}
        </div>
      </div>
    </section>
    <section class="section">
      <${ErrorNotice} error=${error}>
        ${error?.code === 'person_feed_in_changes' && html`<div class="actions"><button class="button action" type="button"
          onClick=${() => go(changeSetView({ id: error.details.change_set_id }))}>${t('app-open-the-changes')}</button></div>`}
      <//>
      <${AddressDifferences} feed=${feed} />
      <h2>${t('app-facts')}</h2>
      <dl class="facts">
        <dt>${t('app-address-source')}</dt><dd>${feed.public_url ? addressSource(feed.address_source) : '—'}</dd>
        <dt>${t('app-feed-guid')}</dt><dd class="mono" data-fit-allow-break>${feed.podcast_guid || '—'}</dd>
        <dt>${t('app-file')}</dt><dd class="mono" data-fit-allow-break=${feed.path ? true : undefined}>${feed.path || t('app-read-only-connect-the-folder')}</dd>
        <dt>${t('app-version')}</dt><dd class="mono" data-fit-allow-break>${feed.last_version || t('app-not-read-yet')}</dd>
      </dl>
      ${!personFeed && feed.connector_id && html`<p class="hint">${t('app-the-editor-for-this-feed')}</p>`}
    </section>
    ${versionsOnly && html`<${VersionsSheet} feedId=${feed.id} open=${versions} onClose=${() => setVersions(false)} />`}
    ${merging && html`<${OutsideReview} key=${feed.id} feedId=${feed.id} feeds=${feeds} merge
      onClose=${() => setMerging(false)} onChanged=${onChanged} />`}
  </div>`;
}

// The names of the pages that are not the album page or a track.
const PAGE_NAMES = { get lives() { return t('app-live-shows'); }, get credits() { return t('app-credits'); }, get check() { return t('app-issues'); }, get settings() { return t('app-settings'); }, get recipients() { return t('app-payments'); }, get files() { return t('app-files'); }, get tracks() { return t('app-tracks'); } };

// The keys of a segmented control (musicindex ADR 0051 R-SEG-1 item 7, ADR
// 0157). The selected segment is the one Tab stop of the row, and the arrow
// keys, Home and End move the focus between the segments.
export function onSegmentKey(event) {
  const segments = [...event.currentTarget.querySelectorAll('.segment')];
  const index = segments.indexOf(document.activeElement);
  if (index < 0) return;
  const next = segmentKey(index, segments.length, event.key);
  if (next === null) return;
  event.preventDefault();
  segments[next].focus();
}

// The hook loads local findings after each save (ADR 0174 item 16).
// After the first local answer, it reads one time for each feed ID (ADR 0316).
// The UI shows each API answer without a feed rule (ADR 0065).
export function useFeedCheck(feedId, draft) {
  const [check, setCheck] = useState(null);
  const [reading, setReading] = useState(false);
  const [readError, setReadError] = useState(null);
  const [localError, setLocalError] = useState(null);
  const localTurn = useRef(0);
  const [repairing, setRepairing] = useState(null);
  const [error, setError] = useState(null);
  // The message of a refused repair, with the key of its row.
  const [refused, setRefused] = useState(null);
  const turn = useRef(0);
  const running = useRef(false);
  const readFeeds = useRef(new Set());
  // The newest reads of each feed, and the error of its failed reads.
  const lastRead = useRef(new Map());
  const readErrors = useRef(new Map());
  const pendingReads = useRef(new Set());
  // The number of the local request that has no answer yet, or 0.
  const localPending = useRef(0);
  const visit = useRef(0);
  // A repair puts its own answer here. The draft that the repair gives then
  // needs no second request.
  const skip = useRef(false);
  const active = useRef(feedId);
  active.current = feedId;

  useEffect(() => {
    turn.current += 1;
    visit.current += 1;
    running.current = false;
    skip.current = false;
    setCheck(null);
    setReading(pendingReads.current.has(feedId));
    setReadError(readErrors.current.get(feedId) || null);
    setLocalError(null);
    setRepairing(null);
    setError(null);
    setRefused(null);
  }, [feedId]);

  const load = async () => {
    const mine = turn.current;
    const request = ++localTurn.current;
    localPending.current = request;
    const ended = () => { if (localPending.current === request) localPending.current = 0; };
    const current = () => mine === turn.current && request === localTurn.current
      && !running.current && active.current === feedId;
    try {
      const answer = await api(`/feeds/${feedId}/check`);
      ended();
      if (current()) {
        setLocalError(null);
        setCheck(answer);
        if (!readFeeds.current.has(feedId)) {
          readFeeds.current.add(feedId);
          readAgain();
        }
      }
    } catch (e) {
      ended();
      // The earlier findings can be of an older draft, so they do not stay.
      if (current()) { setLocalError(e); setCheck(null); }
    }
  };

  // The draft is saved when its status is "saved". The model then changes
  // at each save and at each answer of a route, not at each keystroke.
  const saved = draft.status === 'saved' ? draft.model : null;
  useEffect(() => {
    if (!saved) return;
    if (skip.current) { skip.current = false; return; }
    load();
  }, [feedId, saved]);

  const readAgain = async () => {
    const mine = ++turn.current;
    const asked = localTurn.current;
    // The reads replace a local request with no answer. After failed reads, it starts again.
    let cut = localPending.current !== 0;
    const newest = () => lastRead.current.get(feedId) === mine;
    lastRead.current.set(feedId, mine);
    readErrors.current.delete(feedId);
    pendingReads.current.add(feedId);
    running.current = true;
    setReading(true);
    setLocalError(null);
    setReadError(null);
    setError(null);
    setRefused(null);
    try {
      await draft.saveFirst();
      readFeeds.current.add(feedId);
      const answer = await api(`/feeds/${feedId}/check/reads`, { method: 'POST' });
      cut = false;
      // With a changed draft, the answer is old. The local check below replaces it.
      if (mine === turn.current && localTurn.current === asked) setCheck(answer);
    } catch (e) {
      if (newest()) {
        readErrors.current.set(feedId, e);
        if (active.current === feedId) setReadError(e);
      }
    } finally {
      const here = mine === turn.current;
      if (here) running.current = false;
      // The draft changed during the reads, or the user left the feed and came
      // back. A new local check then gives the findings with the read facts.
      if (newest() && active.current === feedId && (!here || cut || localTurn.current !== asked)) await load();
      if (newest()) {
        pendingReads.current.delete(feedId);
        if (active.current === feedId) setReading(false);
      }
    }
  };

  const repair = async (row) => {
    if (!check || !row.body) return;
    // An answer after the user left the feed changes nothing on the page. When
    // the user is back on the feed, its draft loads again.
    const mine = visit.current;
    setRepairing(row.key);
    setRefused(null);
    setError(null);
    try {
      await draft.saveFirst();
      const answer = await api(`/feeds/${feedId}/check/repair`, { method: 'POST', body: { ...row.body, revision: check.revision } });
      if (visit.current !== mine) {
        if (active.current === feedId) draft.reload();
        return;
      }
      localTurn.current += 1;
      skip.current = true;
      draft.show(answer.draft);
      setCheck(answer.check);
      setLocalError(null);
    } catch (e) {
      if (visit.current !== mine) return;
      if (e.code === 'repair_refused') {
        setRefused({ key: row.key, message: errorStep(e) });
      } else if (e.code === 'stale_revision' || e.code === 'no_such_finding' || e.code === 'read_only') {
        await load();
        if (visit.current !== mine) return;
        setRefused({ key: row.key, message: t('app-the-feed-changed-studio-checked') });
      } else {
        setError(e);
      }
    } finally {
      if (visit.current === mine) setRepairing(null);
    }
  };

  // A failure stays until the same request succeeds (ADR 0388 item 70).
  const failure = localError || readError;
  // A draft that did not open gives no check, so the check does not run.
  const closed = draft.status === 'load_failed' && !check;
  return { check, failed: Boolean(failure) || closed, reading, repairing, error: error || failure, refused, readAgain, repair };
}

// The width of the column that holds the tabs, and the width of each label on
// one line (ADR 0197 item 2). `host` is the element of the column. `probe` is
// a hidden element with one copy of each label. The hook measures again when
// the column, a label or the page font changes, and gives true when the
// segmented control fits (`tabsFit`).
function useTabsFit(labelKey) {
  const host = useRef(null);
  const probe = useRef(null);
  const [fit, setFit] = useState(false);
  useLayoutEffect(() => {
    const hostNode = host.current;
    const probeNode = probe.current;
    if (!hostNode || !probeNode) return undefined;
    const measure = () => {
      const labelWidths = [...probeNode.children].map((node) => node.getBoundingClientRect().width);
      // The tray has a margin of 32 px at each side and a maximum width of 816 px.
      const available = Math.min(hostNode.clientWidth - 64, 816);
      setFit(tabsFit({ available, labelWidths, gap: 2, padding: 2 }));
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(hostNode);
    for (const node of probeNode.children) observer.observe(node);
    // A font that loads late changes the width of each label.
    if (document.fonts && document.fonts.ready) document.fonts.ready.then(measure);
    return () => observer.disconnect();
  }, [labelKey]);
  return { host, probe, fit };
}

// The narrow row of tabs that moves sideways (ADR 0197 item 1). The selected
// tab moves into view, and an edge with a tab out of view gets a fade.
function ScrollPageTabs({ buttons, label, current }) {
  const row = useRef(null);
  const [fades, setFades] = useState({ start: false, end: false });
  const measure = () => {
    if (!row.current) return;
    const next = tabEdgeFades(row.current);
    setFades((before) => before.start === next.start && before.end === next.end ? before : next);
  };
  // Moves the segment that has the keyboard focus into view, else the selected
  // segment. A press of the pointer also gives the focus, and the row must not
  // move below the pointer before the click. Thus only `:focus-visible` counts.
  const reveal = (behavior) => {
    const nav = row.current;
    const active = nav?.querySelector('.segment:focus-visible') || nav?.querySelector('[aria-current="page"]');
    if (!active || nav.scrollWidth <= nav.clientWidth) return;
    const { left, right } = nav.getBoundingClientRect();
    const edge = active.getBoundingClientRect();
    const fade = parseFloat(getComputedStyle(nav).getPropertyValue('--tab-fade'));
    nav.scrollBy({ left: Math.min(edge.left - left - fade, 0) || Math.max(edge.right - right + fade, 0), behavior });
  };
  useLayoutEffect(() => {
    const nav = row.current;
    const observer = new ResizeObserver(() => {
      reveal('instant');
      measure();
    });
    observer.observe(nav);
    for (const button of nav.children) observer.observe(button);
    return () => observer.disconnect();
  }, [buttons.length]);
  // The row moves with no animation when the page opens and with Reduce Motion.
  const opened = useRef(false);
  useLayoutEffect(() => {
    const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    reveal(reduceMotion || !opened.current ? 'instant' : 'smooth');
    opened.current = true;
    measure();
  }, [current]);
  return html`<nav class="page-tabs segmented page-tabs-scroll" ref=${row} aria-label=${label} onKeyDown=${onSegmentKey}
    data-fade-start=${fades.start ? '' : undefined} data-fade-end=${fades.end ? '' : undefined} onScroll=${measure}
    onfocusin=${() => reveal('instant')}>${buttons}</nav>`;
}

// Feed tabs and track tabs scroll at narrow width (ADR 0197).
// The other tabs use a select when their column is too narrow.
export function PageTabs({ feed, view, go, changedPlaces = null, tabs: suppliedTabs, current: selected, onSelect, scrollNarrow = false, label = t('app-pages-of-this-feed') }) {
  const narrow = useNarrow();
  const settings = suppliedTabs !== undefined;
  const scroll = narrow && (!settings || scrollNarrow);
  const tabs = settings
    ? suppliedTabs.map((tab) => ({ page: tab.id, label: tab.label, current: tab.id === selected, count: tab.count || 0 }))
    : (() => {
      const feedTabs = pageTabs(feed, view);
      const counts = feedTabChangeCounts(changedPlaces, feedTabs.map((tab) => tab.page));
      return feedTabs.map((tab) => ({ ...tab, count: counts.get(tab.page) || 0 }));
    })();
  const { host, probe, fit } = useTabsFit(scroll ? null : tabs.map((tab) => `${tab.label}:${tab.count}`).join('|'));
  if (tabs.length === 0) return null;
  const open = settings
    ? (page) => onSelect(page)
    : (page) => go({ name: 'feed', id: feed.id, page, ...(view.from ? { from: view.from } : {}) });
  const current = tabs.find((tab) => tab.current)?.page;
  const buttons = tabs.map((tab) => html`<button key=${tab.page} class="segment" type="button" tabIndex=${tab.current ? 0 : -1}
    aria-label=${changeCountName(tab.label, tab.count)} aria-current=${tab.current ? 'page' : undefined} onClick=${() => open(tab.page)}>${changeCountLabel(tab.label, tab.count)}</button>`);
  if (scroll) return html`<div class="page-tabs-tray"><${ScrollPageTabs} label=${label} current=${current} buttons=${buttons} /></div>`;
  // The labels of the probe have the weight of a selected segment, which is
  // the widest.
  const probeLabels = html`<div class="page-tabs-probe" aria-hidden="true" ref=${probe}>
    ${tabs.map((tab) => html`<span key=${tab.page}>${changeCountLabel(tab.label, tab.count)}</span>`)}
  </div>`;
  if (narrow || !fit) {
    // The app draws the menu and its chevron. WebKitGTK draws the native
    // frame of a select in Light with gaps at the round ends (UI finding 107).
    const tabSelect = html`<span class="page-tab-menu-box"><select class="button page-tab-menu" aria-label=${settings ? label : t('app-page-of-this-feed')}
      value=${current} onChange=${(e) => open(e.target.value)}>
      ${tabs.map((tab) => html`<option key=${tab.page} value=${tab.page}>${changeCountLabel(tab.label, tab.count)}</option>`)}
    </select><${Chevron} direction="down" /></span>`;
    return html`<div class="page-tabs-host" ref=${host}>${probeLabels}${tabSelect}</div>`;
  }
  return html`<div class="page-tabs-host" ref=${host}>${probeLabels}<nav class="page-tabs segmented" aria-label=${label} onKeyDown=${onSegmentKey}>${buttons}</nav></div>`;
}

// The toolbar title: the feed title on the album page, or the feed title in
// the muted color, then the name of the open page (review of task 014c,
// defect 5).
function Crumb({ feed, view, draft }) {
  const page = view.page || 'album';
  const name = feed.title || t('app-untitled-feed');
  if (page === 'album') return html`<span class="bar-title">${name}</span>`;
  let label = PAGE_NAMES[page];
  if (page === 'track') {
    const item = draft.model && draft.model.items[trackIndexOf(draft.model.items, view.track)];
    const kind = isPodcast(feed) ? 'episode' : 'track';
    label = item ? item.title || t('app-untitled-track', { kind }) : t('app-track', { kind });
  }
  if (page === 'live') {
    const live = draft.model && (draft.model.live_items || []).find((l) => isLiveItem(l, view.track));
    label = live ? live.item.title || t('app-untitled-show') : t('app-live-show');
  }
  return html`<span class="bar-title"><span class="muted">${name}</span> › ${label}</span>`;
}

function NarrowFeedHead({ feed, text, kind, art, menu, onSelect, outside }) {
  const { feeds, running } = useContext(OutsideContext);
  const mark = checkingMark(isPublisher(feed) ? panelSet(feeds, feed.id) : [feed], running);
  const { copy, copied, status } = useCopyText(feed.public_url);
  const select = (entry) => {
    if (entry.id === 'copy-address') copy();
    else if (entry.id === 'music-index') window.open(entry.href, '_blank', 'noopener');
    else onSelect(entry);
  };
  const name = feed.title || t('app-untitled-feed');
  return html`<header class="head narrow-feed-head">
    ${art}
    <div class="text">
      ${text.small && html`<span class="eyebrow"><span class=${`dot ${kind.dot}`}></span><span>${text.small}</span></span>`}
      <div class="feed-head-title">
        <h1>${name}</h1>
        ${mark && html`<${StateMark} mark=${mark} />`}
        ${menu.length > 0 && html`<${MenuControl} buttonLabel=${t('app-more')} buttonContent=${html`<${Icon} name=${copied ? 'check' : 'ellipsis'} />`}
          buttonClassName="icon-button" accessibleName=${t('app-more-for', { name })} menuLabel=${t('app-more')} items=${menu} onSelect=${select} />`}
      </div>
    </div>
    ${text.state && html`<p class="sub page-state">${text.state}${outside && html` · <span class=${`outside-mark ${outside.tone}`}><${Icon} name="alert" />${outside.text}</span>`}</p>`}
    ${status}
  </header>`;
}

function NarrowCheckLine({ line, onPress, expanded, children }) {
  const content = html`<span class=${`checklist-mark ${line.mark}`} aria-hidden="true">${line.symbol}</span>
    <span class="check-line-text"><span>${line.text}</span>${line.detail && html`<span class="visually-hidden"> · </span><span class="check-line-detail">${line.detail}</span>`}</span>`;
  if (!onPress) {
    return html`<p class="check-line muted"><span class=${`checklist-mark ${line.mark}`} aria-hidden="true">${line.symbol}</span>
      <span class="check-line-text" aria-hidden="true">${line.text}</span><span class="visually-hidden">${line.name || line.text}</span></p>`;
  }
  return html`<button class="check-line" type="button" aria-expanded=${expanded} onClick=${onPress}>
    ${content}${expanded === undefined ? html`<span aria-hidden="true">›</span>`
      : html`<${Chevron} direction=${expanded ? 'down' : 'forward'} />`}
  </button>${children}`;
}

function NarrowReleaseChecklist({ line, children }) {
  const [open, setOpen] = useState(false);
  return html`<${NarrowCheckLine} line=${line} expanded=${open} onPress=${() => setOpen(!open)}>
    ${open && html`<section class="release-checklist" aria-label=${line.name}>${children}</section>`}
  <//>`;
}

// An editable album: the compact header, not the hero (ADR 0029 item 10).
// The toolbar stays in view at each scroll position (ADR 0029 item 1).
function EditableFeed({ feed, feeds, draft, view, go, adding, onAdding, importing, onImporting, onChanged, onListChanged, onRemoved, connectors, differences, onRescan }) {
  const narrow = useNarrow();
  const { takes = {} } = useContext(OutsideContext);
  const { busy, error, run } = useAction();
  // The answer of the outside check, with the ID of its feed.
  const [outsideCheck, setOutsideCheck] = useState(null);
  const onOutsideCheck = (answer) => setOutsideCheck({ id: feed.id, answer });
  const kind = feedKind(feed);
  // The core moves a draft with no edits to the file that it reads, so the
  // edits of the user go first, and the draft loads again (ADR 0007 item 6).
  const refresh = () => run(async () => {
    if (!await draft.flush()) return;
    onChanged(await api(`/feeds/${feed.id}/refresh`, { method: 'POST' }));
    await draft.reload();
  });
  const glow = kindGlow(kind);
  // A host operation can change the draft XML, and `draft.changed` from
  // the server counts each pending operation (ADR 0036 item 14). After
  // each change of the operations, the shell saves the edits of the user
  // and loads the draft again. A change that has its own undo step gives
  // `keepHistory` true (ADR 0375 item 9).
  const opsChanged = async (keepHistory = false) => {
    if (await draft.flush()) await draft.load(keepHistory === true);
  };
  // After a write, a discard of the draft and an "Undo" in the review
  // sheet, the Files page loads its list again (task 022b, review of
  // milestone 7a, visual check of task 022).
  const [filesReloadKey, setFilesReloadKey] = useState(0);
  const reloadFiles = () => setFilesReloadKey((n) => n + 1);
  // The Artwork sheet that is open: null, `{ kind: 'feed' }` or
  // `{ kind: 'track', key }` (ADR 0070).
  const [artwork, setArtwork] = useState(null);
  // The findings of the check of this feed (ADR 0174).
  const check = useFeedCheck(feed.id, draft);
  const [addRecipient, setAddRecipient] = useState(false);
  // The sheet "Feed Check" (ADR 0302 item 72). A route to the page `check`
  // opens the first tab with the sheet open.
  const [checkOpen, setCheckOpen] = useState(false);
  // The action of **Write {page}…** in the sheet. It is not the action of
  // the menu item "Refresh".
  const findingAction = useAction();
  const release = !isPublisher(feed) && !isPlaylist(feed) && !isPodcast(feed);
  const pageStatus = pageStateView(feed, draft);
  const eyebrow = [kind.label, pageStatus.head].filter(Boolean).join(' · ');
  const checklist = release ? releaseChecklist(check.check, { failed: check.failed, reading: check.reading, opened: Boolean(draft.model), deleted: pageStatus.checklist === 'deleted' }) : null;
  const feedRow = release ? checklist.feed : pageStatus.checklist === 'deleted'
    ? { mark: 'none', symbol: '–', text: t('app-not-checked'), show: false }
    : feedCheckRow(check.check, { failed: check.failed, reading: check.reading, opened: Boolean(draft.model) });
  const narrowCheck = narrowFeedCheckLine(feedRow);
  const markLabel = (mark) => (mark === 'check' ? t('app-done') : mark === 'cross' ? t('app-not-done') : t('app-not-checked-yet'));
  useEffect(() => {
    if (view.page === 'check') {
      go({ ...view, page: 'album' }, { replace: true });
      setCheckOpen(true);
    }
  }, [view.page, feed.id]);
  // The link, or the text in its place, comes only from a read of this feed on
  // this visit. An empty line keeps the space, so that no answer moves the page.
  const indexFeed = { ...feed, hidden: draft && draft.model ? draft.hidden : feed.hidden };
  const musicIndexLink = releaseMusicIndexLink(indexFeed, outsideCheck && outsideCheck.id === feed.id ? outsideCheck.answer : null);
  // The action of each finding button, for the release list and for the
  // sheet (ADR 0302 items 50 and 75). A repair keeps the sheet open. A button
  // that opens a field, a tab or a page closes the sheet first.
  const pressFinding = (row, showNested) => {
    if (row.action === 'repair') return check.repair(row);
    if (row.action === 'choose-file' || row.action === 'open-track') {
      const target = findingTarget(draft.model, row.finding, row.action);
      if (!target) return;
      setCheckOpen(false);
      const { artwork, clientField, ...page } = target;
      if (artwork) setArtwork(artwork);
      else go({ name: 'feed', id: feed.id, ...page });
      if (clientField) {
        const request = { feedId: feed.id, finding: row.finding, clientField, opened: false };
        setTimeout(() => requestFilePicker(request), 0);
      }
      return;
    }

    if (row.action === 'show-copy' || row.action === 'show-ways') { showNested(row); return; }
    if (row.action === 'open-language') {
      setCheckOpen(false);
      go({ name: 'feed', id: feed.id, page: 'settings' });
      let tries = 0;
      const focus = () => {
        const field = document.getElementById('ch-language');
        if (field) { field.scrollIntoView({ block: 'center' }); field.focus(); }
        else if (tries++ < 20) setTimeout(focus, 50);
      };
      setTimeout(focus, 0);
      return;
    }
    if (row.action === 'write-page') {
      setCheckOpen(false);
      findingAction.run(async () => {
        const result = await api(`/feeds/${row.pageId}/links/${feed.id}/list`, { method: 'POST' });
        go({ name: 'feed', id: result.page_id });
        let tries = 0;
        const openReview = () => {
          let opened = false;
          window.dispatchEvent(new CustomEvent(OPEN_REVIEW, { detail: { feedId: result.page_id, opened: () => { opened = true; } } }));
          if (!opened && tries++ < 60) setTimeout(openReview, 50);
        };
        setTimeout(openReview, 50);
      });
      return;
    }
    if (row.action === 'open-pages' || OPEN_ACTIONS.includes(row.action)) setCheckOpen(false);
    if (row.action === 'open-pages') {
      go({ name: 'feed', id: feed.id, page: 'album' });
      // A release has the field Artist on the first tab (ADR 0257 item 18).
      // Each other feed has the section of linked pages.
      if ((feed.medium || '').toLowerCase() === 'music') {
        setTimeout(() => document.getElementById('release-artist')?.focus(), 50);
      } else {
        setTimeout(() => document.getElementById('linked-artist-and-label-pages')?.scrollIntoView({ block: 'center' }), 50);
      }
    } else if (row.action === 'open-tracks') {
      // The import sheet "Add tracks", as in the outline (ADR 0219 item 3).
      go({ name: 'feed', id: feed.id, page: 'album' });
      onImporting(true);
    }
    else if (row.action === 'open-cover') setArtwork({ kind: 'feed' });
    else if (row.action === 'open-recipient') {
      setAddRecipient(true);
      go({ name: 'feed', id: feed.id, page: 'recipients' });
    }
  };
  useEffect(() => {
    if (!view.missingFile) return;
    const finding = view.missingFile;
    const { missingFile, ...next } = view;
    go(next, { replace: true });
    pressFinding({ action: 'choose-file', finding });
  }, [view.missingFile, feed.id]);
  // The header buttons wrap as one group (finding 11 of 2026-11-23).
  // The head of the page of a publisher feed (ADR 0254 items 11 to 12a): the
  // path above it, the place in music words and the state of this feed. The
  // Catalog row menus follow ADR 0349. The page head uses the page actions.
  const publisher = isPublisher(feed);
  const { results: outside } = useContext(OutsideContext);
  const place = publisher ? placeText(feed, feeds) : null;
  const stateMarkOfFeed = publisher ? outsideMark(outside[feed.id]) : null;
  // The menu of the head gives the actions of the page (ADR 0254 item 23),
  // then "Refresh" (ADR 0317 items 3 and 6). The page is open, so the menu
  // has no item "Open".
  const onPageAction = useContext(PageActionContext);
  const headMenu = headMenuItems(publisher ? pageActions(feed, feeds) : [], {
    canRefresh: canRefreshFeed(feed, outside[feed.id]), busy, versions: quietBarOn(),
  });
  const menuName = t('app-more-for', { name: feed.title || t('app-untitled-feed') });
  const onHeadMenuSelect = (entry) => (entry.id === 'refresh' ? refresh()
    : entry.id === 'versions' ? window.dispatchEvent(new CustomEvent(OPEN_VERSIONS, { detail: { feedId: feed.id } }))
    : onPageAction({ id: feed.id, action: entry.id, above: view.from ? view.from.group : null }));
  const onNarrowMenuSelect = (entry) => entry.id === 'outline'
    ? go({ name: 'outline', id: feed.id, ...(view.from ? { from: view.from } : {}) })
    : onHeadMenuSelect(entry);
  const cover = html`<${ImageThumb} url=${draft.model && coverOf(draft.model)} glow=${glow} className="cover" always
    onOpen=${() => setArtwork({ kind: 'feed' })} label=${t('app-artwork-of', { title: feed.title || t('app-untitled-feed') })} />`;
  // The row "Feed check": the last row of the release list, or the only row
  // above the tabs of each other page (ADR 0302 items 69 to 71).
  const feedCheckLi = html`<li key="feed-check">
    <span class=${`checklist-mark ${feedRow.mark}`} role="img" aria-label=${markLabel(feedRow.mark)}>${feedRow.symbol}</span>
    <span>${t('app-feed-check')} <span class="muted">· ${feedRow.text}</span></span>
    ${feedRow.show && html`<button class="button" type="button" onClick=${() => setCheckOpen(true)}>${t('app-show')}</button>`}
  </li>`;
  const releaseRows = release && html`<ul>${checklist.rows.map((row) => html`<li key=${row.label}>
    <span class=${`checklist-mark ${row.mark}`} role="img" aria-label=${markLabel(row.mark)}>${row.symbol}</span>
    <span>${row.label}</span>
    ${row.open && html`<button class="button" type="button" onClick=${() => pressFinding(row.open, () => {})}>${row.open.button}</button>`}
  </li>`)}${feedCheckLi}</ul>`;
  return html`<div>
    <${Bar}>
      <${Crumb} feed=${feed} view=${view} draft=${draft} />
      <${DraftToolbar} key=${feed.id} feed=${feed} feedId=${feed.id} feedConnectorId=${feed.connector_id} draft=${draft} onWritten=${onChanged} connectors=${connectors} feeds=${feeds} onListChanged=${onListChanged} needsMerge=${takes[feed.id] === 'choose'}
        mergeRequest=${view.mergeRequest} onMergeOpened=${() => dropMergeRequest(view, go)} headStatus=${publisher && (!narrow || hasRole(feed)) ? draftLabel(feed) : null}
        onOpenHosts=${() => go({ name: 'hosts' })}
        onOpsChanged=${() => { opsChanged(); reloadFiles(); }} onOpsCleared=${reloadFiles} go=${go} />
    <//>
    <div class="feed-head">
      ${narrow ? html`<${NarrowFeedHead} feed=${feed} text=${narrowHeadText(feed, feeds, view.from, pageStatus)} kind=${kind} art=${cover}
        menu=${narrowHeadMenuItems(feed, headMenu, musicIndexLink)} onSelect=${onNarrowMenuSelect} outside=${stateMarkOfFeed} />` : html`
      ${publisher && html`<${PublisherPath} feeds=${feeds} feed=${feed} from=${view.from} go=${go} />`}
      <header class="head">
        ${cover}
        <div class="text">
          ${eyebrow && html`<span class="eyebrow"><span class=${`dot ${kind.dot}`}></span>${eyebrow}</span>`}
          <h1>${feed.title || t('app-untitled-feed')}</h1>
          ${place && html`<p class="sub page-place">${place}</p>`}
          ${publisher && html`<p class="sub page-state">${draftLabel(feed)}${stateMarkOfFeed && html` · <span class=${`outside-mark ${stateMarkOfFeed.tone}`}><${Icon} name="alert" />${stateMarkOfFeed.text}</span>`}</p>`}
          ${feed.public_url
            ? html`<${FeedAddress} url=${feed.public_url} />`
            : html`<p class="sub mono">${t('app-this-feed-has-no-public')}</p>`}
          ${musicIndexLink && (musicIndexLink.href
            ? html`<a class="button link index-link" href=${musicIndexLink.href} target="_blank" rel="noopener">${musicIndexLink.text}</a>`
            : html`<span class="button link index-link index-link-none">${musicIndexLink.text}</span>`)}
          ${musicIndexLineEmpty(indexFeed, musicIndexLink) && html`<span class="button link index-link index-link-space" aria-hidden="true">${t('app-open-on-musicindex-org')}</span>`}
        </div>
        ${headMenu.length > 0 && html`<div class="head-actions">
          <${MenuControl} buttonLabel=${t('app-more')} buttonContent=${html`<${Icon} name="ellipsis" />`} buttonClassName="icon-button" accessibleName=${menuName}
            menuLabel=${t('app-more')} items=${headMenu}
            onSelect=${onHeadMenuSelect} />
        </div>`}
      </header>`}
      <${ErrorNotice} error=${error} />
      ${feed.temporary_expired
        ? html`<div class="notice" role="status">${HOST_STEP.expired}</div>`
        : feed.last_version === null && html`<div class="notice" role="status">
        <strong>${noFileNotice(feed)}</strong>
        ${t('app-open-review-and-write-the-draft')}
      </div>`}
      <${AddressDifferences} feed=${feed} />
      <${OutsideNotices} key=${feed.id} feed=${feed} draft=${draft} busy=${busy} onChanged=${onChanged} onCheck=${onOutsideCheck} onListChanged=${onListChanged} />
      ${narrow ? release ? html`<${NarrowReleaseChecklist} key=${JSON.stringify([feed.id, view.page, view.track, view.tab])}
        line=${narrowReleaseChecklistLine(checklist)}>
        ${releaseRows}<//>` : html`<${NarrowCheckLine} line=${narrowCheck} onPress=${narrowCheck.button ? () => setCheckOpen(true) : null} />`
      : release ? html`<section class="release-checklist" aria-labelledby="release-checklist-title">
        <h2 id="release-checklist-title">${checklist.title}</h2>
        ${releaseRows}
      </section>` : html`<section class="release-checklist" aria-label=${t('app-feed-check')}><ul>${feedCheckLi}</ul></section>`}
    </div>
    <${PageTabs} feed=${feed} view=${view} go=${go} changedPlaces=${draft.changedPlaces} />
    <${AlbumEditor} key=${feed.id} feed=${feed} feeds=${feeds} draft=${draft} view=${view} go=${go}
      adding=${adding} onAdding=${onAdding} importing=${importing} onImporting=${onImporting} onRemoved=${onRemoved}
      connectors=${connectors} onOpsChanged=${opsChanged} filesReloadKey=${filesReloadKey}
      differences=${differences} onRescan=${onRescan} onListChanged=${onListChanged}
      artwork=${artwork} onArtwork=${setArtwork} check=${check} addRecipient=${addRecipient}
      onAddRecipientOpened=${() => setAddRecipient(false)} checkOpen=${checkOpen} onCloseCheck=${() => setCheckOpen(false)}
      onPressFinding=${pressFinding} findingActionBusy=${findingAction.busy} findingActionError=${findingAction.error} release=${release} />
  </div>`;
}

// The feed open in the main pane: the editor for an editable album, or the
// read-only view for every other feed (ADR 0029 item 10).
function FeedDetail({ feed, feeds, draft, view, go, adding, onAdding, importing, onImporting, onChanged, onListChanged, onRemoved, connectors, differences, onRescan }) {
  if (isEditable(feed)) {
    return html`<${EditableFeed} feed=${feed} feeds=${feeds} draft=${draft} view=${view} go=${go}
      adding=${adding} onAdding=${onAdding} importing=${importing} onImporting=${onImporting}
      onChanged=${onChanged} onListChanged=${onListChanged} onRemoved=${onRemoved} connectors=${connectors}
      differences=${differences} onRescan=${onRescan} />`;
  }
  return html`<${ReadOnlyFeed} feed=${feed} draft=${draft} go=${go} connectors=${connectors} mergeRequest=${view.mergeRequest} onMergeOpened=${() => dropMergeRequest(view, go)} onChanged=${onChanged} onRemoved=${onRemoved} onListChanged=${onListChanged} />`;
}

// The report of the folders that Studio could not read (task 327).
function SkippedFolderNotice({ report }) {
  return report && html`<div class="notice deep-folder-report" role="status">
    <p>${report.heading}</p>
    ${report.paths.map((path) => html`<div class="mono" data-fit-allow-break>${path}</div>`)}
    ${report.more && html`<p>${report.more}</p>`}
  </div>`;
}

// Add the feed at a path of a file host and read it in one request. Studio
// does not keep a feed that it cannot read, so a second try adds it only once.
const addFeedOfHost = (connectorId, path) =>
  api('/feeds', { method: 'POST', body: { connector_id: connectorId, path, read: true } });

// The feed files in a folder that are not in the collection. Studio shows
// them after a folder match, so that a feed that no index lists, such as a
// blocked test feed, is not missed (ADR 0019). A host card also shows them
// after "Find Other Feeds" (`asked`), so that the list is not lost after
// Connect (UI finding 2 of 2026-11-23). Then the states "reading" and
// "no other feeds" also show.
function FolderFeeds({ connector, onAdded, asked = false }) {
  const [found, setFound] = useState(null);
  const [deepReport, setDeepReport] = useState(null);
  const [skippedReport, setSkippedReport] = useState(null);
  const [loadError, setLoadError] = useState(null);
  const [chosen, setChosen] = useState([]);
  const [result, setResult] = useState(null);
  const addedCount = useRef(0);
  const { busy, error, run } = useAction();
  const panelRef = useRef(null);
  useEffect(() => {
    if (found && found.length > 0 && panelRef.current) panelRef.current.scrollIntoView({ block: 'nearest' });
  }, [found]);
  const loadFeeds = () => api(`/connectors/${connector.id}/feeds`).then((list) => {
    setDeepReport(deepFolderReport(list));
    setSkippedReport(skippedFolderReport(list));
    const others = list.feeds.filter((f) => !f.in_collection);
    setFound(others); setChosen(startFeedSelection(others)); setLoadError(null);
  }, (e) => { setFound([]); setLoadError(e); });
  useEffect(() => { loadFeeds(); }, [connector.id]);
  const notice = deepReport && html`<div class="notice deep-folder-report" role="status">
    <p>${deepReport.heading}</p>
    ${deepReport.paths.map((path) => html`<div class="mono" data-fit-allow-break>${path}</div>`)}
    ${deepReport.more && html`<p>${deepReport.more}</p>`}
    <p class="hint">${deepReport.hint.split(deepReport.action)[0]}<strong>${deepReport.action}</strong>${deepReport.hint.split(deepReport.action)[1]}</p>
  </div>`;
  const withNotice = (content) => html`${notice}<${SkippedFolderNotice} report=${skippedReport} />${content}`;
  if (loadError) return withNotice(html`<${LoadErrorNotice} list="feeds" onRetry=${loadFeeds} />`);
  if (!found) return asked ? html`<div class="notice" role="status">${t('app-studio-reads-the-folder', { kind: connector.kind })}</div>` : null;
  if (found.length === 0) return withNotice(asked ? html`<div class="notice" role="status">${t('app-each-feed-in-this-folder', { kind: connector.kind })}</div>` : null);
  if (result) return withNotice(html`<div class="notice" role="status">${t('app-studio-added-feeds-from', { count: result, name: connector.name })}</div>`);
  const toggle = (path) => setChosen((current) => toggleSelection(found, current, path));
  const add = () => run(async () => {
    const added = [];
    try {
      for (const path of chosen) {
        await addFeedOfHost(connector.id, path);
        added.push(path);
      }
    } catch (e) {
      // A second try adds only the feeds that are not in Studio.
      addedCount.current += added.length;
      const left = feedsLeft(found, added);
      setFound(left);
      setChosen(chosen.filter((path) => left.some((f) => f.path === path)));
      if (added.length > 0) onAdded();
      throw e;
    }
    setResult(addedCount.current + added.length);
    onAdded();
  });
  return withNotice(html`<div class="form" ref=${panelRef}>
    <h2>${t('app-studio-also-found-these-feeds')}</h2>
    <fieldset class="choices"><legend class="visually-hidden">${t('app-feeds-to-add')}</legend>
      ${found.map((f) => {
        const kind = feedKind(f);
        const summary = [kind.label, f.medium_problem && mediumProblemCause(f.medium_problem), f.blocked && t('app-blocked-directories-do-not-show')].filter(Boolean).join(' · ');
        return html`<label class="choice">
          <input type="checkbox" checked=${chosen.includes(f.path)} disabled=${busy} onChange=${() => toggle(f.path)} />
          <span class=${`dot ${kind.dot}`}></span>
          <span class="text"><span class="title">${f.title || f.path}${f.same_guid_group != null && html` <span class="default-tag">${t('app-same-guid')}</span>`}</span>
            <span class="sub">${summary && `${summary} · `}<span class="mono" data-fit-allow-break>${f.path}</span></span>
            ${f.same_guid_group != null && html`<span class="sub">${t('app-an-app-uses-only-one')}</span>`}</span>
        </label>`;
      })}
    </fieldset>
    <${ErrorNotice} error=${error} />
    <div class="actions"><button class="button primary" type="button" disabled=${busy || chosen.length === 0} onClick=${add}>
      ${busy ? t('app-adding') : t('app-add-count-to-studio', { count: chosen.length })}</button></div>
  </div>`);
}

// The library folder and the download limits (ADR 0036 items 1 and 17).
// A move of the library to a new folder is not part of this version, so
// this panel shows the folder as a fact and lets the user change only the
// download limits.
// The Settings section of a server that holds no assets (ADR 0105 item 17).
function FilesOnServerPanel() {
  const [storage, setStorage] = useState(undefined);
  useEffect(() => {
    api('/status').then((status) => setStorage(status.storage || null), () => setStorage(null));
  }, []);
  if (storage === undefined) return null;
  return html`<section class="page-section settings-section">
    <h2>${t('app-files-on-this-server')}</h2><div class="group settings-group">
    <p class="hint">${serverFilesNote()}</p>
    <div class="group rows">
      ${serverFilesRows(storage, sizeText).map((row) => html`<div class="link-row static" key=${row.label}>
        <span class="text"><span class="label">${row.label}</span><span class="summary">${row.summary}</span></span>
      </div>`)}
    </div>
  </div></section>`;
}

function UnusedFoldersPanel() {
  const [folders, setFolders] = useState([]);
  const [open, setOpen] = useState(false);
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  const { busy, error, run } = useAction();
  const load = () => api('/library/unused-folders').then((result) => setFolders(result.folders));
  useEffect(() => { run(load); }, []);
  const dismiss = () => run(async () => {
    await api('/library/unused-folders/dismiss', { method: 'POST' });
    setFolders([]);
  });
  const remove = () => run(() => hold(async () => {
    await api('/library/unused-folders', { method: 'DELETE', body: { folders: folders.map((folder) => folder.path) } });
    setOpen(false);
    setFolders([]);
  }));
  if (!folders.length && !error) return null;
  return html`<section class="page-section settings-section">
    <h2>${t('app-unused-library-folders')}</h2><div class="group settings-group">
      ${folders.length > 0 && html`<p>${t('app-folders-belong-to-no-feed', { count: folders.length })}</p>
        <div class="actions">
          <button class="button" type="button" disabled=${busy} onClick=${() => setOpen(true)}>${t('app-delete-them')}</button>
          <button class="button" type="button" disabled=${busy} onClick=${dismiss}>${t('app-dismiss')}</button>
        </div>`}
      ${!open && html`<${ErrorNotice} error=${error} onRetry=${() => run(load)} />`}
    </div>
    <dialog ref=${ref} class="sheet" aria-labelledby="unused-folders-title" onClose=${() => setOpen(false)}
      onKeyDown=${(event) => {
        if (busy || !cancelOnEnter({ role: 'destructive' }, event.key, Boolean(event.target.closest('button')))) return;
        event.preventDefault();
        ref.current.close();
      }}>
      <header><h2 id="unused-folders-title">${t('app-delete-the-folders')}</h2>
        <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} disabled=${held || busy} onClick=${() => ref.current.close()}>✕</button></header>
      <div class="body form">
        <p>${t('app-studio-deletes-these-folders-from')}</p>
        <div class="group rows">${folders.map((folder) => html`<div class="link-row static" key=${folder.path}>
          <span class="text"><span class="label mono" data-fit-allow-break>${folder.path}</span>
            <span class="summary">${sizeText(folder.size)}</span></span>
        </div>`)}</div>
        <${ErrorNotice} error=${error} />
      </div>
      <footer>
        <button class="button destructive" type="button" disabled=${busy} onClick=${remove}>${t('app-delete-the-folders')}</button>
        <button class="button" type="button" disabled=${held || busy} autofocus onClick=${() => ref.current.close()}>${t('app-not-now')}</button>
      </footer>
    </dialog>
  </section>`;
}

function LibraryPanel({ draft, draftState, changed, causes }) {
  const [library, setLibrary] = useState(null);
  const [maxMb, setMaxMb] = useState('');
  const [minMb, setMinMb] = useState('');
  const load = () => api('/library').then((result) => {
    setLibrary(result);
    setMaxMb(draftState.values.libraryMax ?? String(Math.round(result.download_max_file_bytes / (1024 * 1024))));
    setMinMb(draftState.values.libraryMin ?? String(Math.round(result.download_min_free_bytes / (1024 * 1024))));
  });
  useEffect(() => { load(); }, []);
  // Both limits go in one request, so a change of one limit records both.
  const savedMb = (bytes) => String(Math.round(bytes / (1024 * 1024)));
  const updateLimits = (max, min) => {
    setMaxMb(max); setMinMb(min);
    draft('libraryMax', savedMb(library.download_max_file_bytes), max);
    draft('libraryMin', savedMb(library.download_min_free_bytes), min);
  };
  const updateMax = (value) => updateLimits(value, minMb);
  const updateMin = (value) => updateLimits(maxMb, value);
  if (!library) return null;
  return html`<section class="page-section settings-section">
    <h2>${t('app-library')}</h2><div class="group settings-group">
    ${!serverMode && html`<dl class="facts"><dt>${t('app-folder')}</dt><dd class="mono" data-fit-allow-break>${library.root}</dd></dl>`}
    <div class="form">
        <${Field} id="limit-max" label=${t('app-largest-download-in-mb')} inputmode="numeric" required
          error=${causes.libraryMax} value=${maxMb} onInput=${(e) => updateMax(e.target.value)}>
          <${SettingsUndo} pending=${changed('libraryMax')} label=${t('app-largest-download-in-mb')} target="limit-max" onUndo=${() => updateMax(draftState.saved.libraryMax)} /><//>
        <${Field} id="limit-min" label=${t('app-free-space-to-keep-in')} inputmode="numeric" required
          error=${causes.libraryMin} value=${minMb} onInput=${(e) => updateMin(e.target.value)}>
          <${SettingsUndo} pending=${changed('libraryMin')} label=${t('app-free-space-to-keep-in')} target="limit-min" onUndo=${() => updateMin(draftState.saved.libraryMin)} /><//>
    </div>
  </div></section>`;
}

// The Nostr search relay (ADR 0074 items 16 and 17). An empty field stops the
// relay search. The core checks the address.
function NostrPanel({ draft, draftState, changed, causes }) {
  const [saved, setSaved] = useState(null);
  const [relay, setRelay] = useState('');
  const load = () => api('/settings/nostr').then((result) => {
    setSaved(result.search_relay);
    setRelay(draftState.values.nostr ?? result.search_relay);
  });
  useEffect(() => { load(); }, []);
  if (saved === null) return null;
  return html`<section class="page-section settings-section">
    <h2>Nostr</h2><div class="group settings-group">
    <div class="form">
      <${Field} id="nostr-relay" label=${t('app-nostr-search-relay')} type="text" placeholder="wss://search.nos.today"
        hint=${t('app-studio-sends-the-text-of')}
        error=${causes.nostr} value=${relay} onInput=${(e) => { setRelay(e.target.value); draft('nostr', saved, e.target.value); }}>
        <${SettingsUndo} pending=${changed('nostr')} label=${t('app-nostr-search-relay')} target="nostr-relay" onUndo=${() => { setRelay(saved); draft('nostr', saved, saved); }} /><//>
    </div>
  </div></section>`;
}

// The connected apps (ADR 0303 items 42 to 45, ADR 0110 items 5 to 11). The
// user gives a name. Studio then shows the pairing text one time, and the
// app pairs with its own key. The pairing text stays in the state of this
// panel only. It goes out of the state when the app pairs, when the user
// selects Done and when the panel closes. The only write to the clipboard is
// in `copy`, which the Copy button calls.
function ConnectedAppsPanel() {
  const [apps, setApps] = useState(null);
  const [adding, setAdding] = useState(false);
  const [name, setName] = useState('');
  const [made, setMade] = useState(null);
  const [grants, setGrants] = useState({});
  const [phase, setPhase] = useState('waiting');
  const [copied, setCopied] = useState(false);
  const { busy, error, run } = useAction();
  const load = async () => {
    const list = await api('/apps');
    const entries = await Promise.all(list.map(async (app) => [app.id, await api(`/apps/${app.id}/grants`)]));
    setGrants(Object.fromEntries(entries));
    setApps(list);
  };
  useEffect(() => { run(load); }, []);
  const timeText = (seconds) => displayDateTime(seconds * 1000);
  const clockText = (seconds) => clockTime(seconds * 1000);
  // While the app waits, read its state every 2 seconds. The app pairs when
  // its state is not `waiting`. A missing app (404) means that the code ended.
  const waitingId = made && phase === 'waiting' ? made.id : null;
  useEffect(() => {
    if (waitingId === null) return undefined;
    const timer = setInterval(async () => {
      let next;
      try {
        next = pairingPhase(await api(`/apps/${waitingId}`));
      } catch (e) {
        if (e.status !== 404) return;
        next = pairingPhase(null);
      }
      if (next === 'waiting') return;
      setPhase(next);
      setMade((current) => (current && current.id === waitingId ? { ...current, pairingText: null } : current));
      setCopied(false);
      load().catch(() => {});
    }, 2000);
    return () => clearInterval(timer);
  }, [waitingId]);
  const start = (appName) => run(async () => {
    const result = await api('/apps', { method: 'POST', body: { name: appName } });
    setMade({ id: result.id, name: result.name, pairingText: result.pairing_text });
    setPhase('waiting');
    setCopied(false);
    setAdding(false);
    setName('');
    await load();
  });
  const make = (event) => {
    event.preventDefault();
    start(name.trim());
  };
  const remove = async (app) => {
    if (!await askConfirm(CONFIRMS.removeApp(app.name))) return;
    run(async () => {
      await api(`/apps/${app.id}`, { method: 'DELETE' });
      if (made && made.id === app.id) setMade(null);
      await load();
    });
  };
  const removeGrant = async (app, grant) => {
    if (!await askConfirm(CONFIRMS.removeFeedGrant(app.name))) return;
    run(async () => {
      await api(`/feeds/${grant.feed_id}/grants/${grant.id}`, { method: 'DELETE' });
      await load();
      window.dispatchEvent(new Event(ANNOUNCE_RELOAD));
    });
  };
  // An app from before the key pairs has a token, which Studio refuses. The
  // button removes it and makes a pairing text for the same name.
  const connectAgain = (app) => run(async () => {
    await api(`/apps/${app.id}`, { method: 'DELETE' });
    await start(app.name);
  });
  const copy = () => {
    if (navigator.clipboard && made && made.pairingText) {
      navigator.clipboard.writeText(made.pairingText).then(() => setCopied(true), () => {});
    }
  };
  const done = () => run(async () => {
    const id = made.id;
    const removes = doneRemovesApp(phase);
    setMade(null);
    if (removes) await api(`/apps/${id}`, { method: 'DELETE' }).catch((e) => { if (e.status !== 404) throw e; });
    await load();
  });
  if (!apps) return html`<section class="page-section"><h2>${t('app-connected-apps')}</h2><div class="group">
    <${ErrorNotice} error=${error} />
    ${error ? html`<button class="button action" type="button" disabled=${busy} onClick=${() => run(load)}>${t('app-try-again')}</button>`
      : html`<p class="hint">${t('app-loading-connected-apps')}</p>`}
  </div></section>`;
  const notice = made && pairingNotice(made, phase);
  return html`<section class="page-section settings-section">
    <h2>${t('app-connected-apps')}</h2><div class="group settings-group">
    ${apps.length === 0 && !adding && html`<p class="hint">${t('app-no-app-is-connected')}</p>`}
    ${apps.length > 0 && html`<ul class="app-list">
      ${apps.map((a) => {
        const lines = appRowLines(a, timeText, clockText);
        const appGrants = (grants[a.id] || []).filter((grant) => grant.ended_at == null);
        return html`<li key=${a.id}>
          <span class="app-name">${a.name}
            <span class="hint">${tNodes('app-app-key', {
              key: (words) => html`<span class="mono" data-fit-allow-break=${a.short_key === lines.key || undefined}>${words}</span>`,
            }, { key: lines.key })}</span>
            <span class="hint">${lines.status}</span>
            ${lines.address && html`<span class="hint">${tNodes('app-live-value-address', {
              address: (words) => html`<span class="mono" data-fit-allow-break>${words}</span>`,
            }, { address: lines.address })}</span>`}</span>
          <span class="app-buttons">
            <button class="button destructive" type="button" disabled=${busy}
              aria-label=${t('app-remove-the-app', { name: a.name })} onClick=${() => remove(a)}>${t('app-remove')}</button>
            ${lines.connectAgain && html`<button class="button action" type="button" disabled=${busy}
              aria-label=${t('app-connect-the-app-again', { name: a.name })} onClick=${() => connectAgain(a)}>${t('app-connect-again')}</button>`}
          </span>
          ${appGrants.length > 0 && html`<ul class="app-grants" aria-label=${t('app-feed-grants-of', { name: a.name })}>
            ${appGrants.map((grant) => html`<li key=${grant.id}>
              <span class="app-name">${grant.feed_title || t('app-untitled-feed')}<span class="hint">${t('app-feed-grant')}</span></span>
              <span class="app-buttons"><button class="button destructive" type="button" disabled=${busy}
                aria-label=${t('app-remove-the-grant-of', { name: a.name, title: grant.feed_title || t('app-untitled-feed') })}
                onClick=${() => removeGrant(a, grant)}>${t('app-remove')}</button></span>
            </li>`)}</ul>`}
        </li>`;
      })}
    </ul>`}
    ${notice && html`<div class="notice" role="status">
      <strong>${notice.title}</strong>
      ${notice.text && html`<${SecretInput} id="app-pairing-text" secret="pairing_text" class="mono token-field" readonly
        aria-label=${t('app-pairing-text')} value=${notice.text} />`}
      <p class="hint">${notice.hint}</p>
      <p class="hint">${pairingNext()}</p>
      <div class="actions">
        ${notice.copy && html`<button class="button" type="button" onClick=${copy}>${copied ? t('app-copied') : t('app-copy-2')}</button>`}
        <button class="button" type="button" disabled=${busy} onClick=${done}>${t('app-done')}</button>
      </div>
    </div>`}
    ${adding
      ? html`<form class="form" onSubmit=${make}>
          <${Field} id="app-name" label=${t('app-name-of-the-app')} required mark=${false} autocomplete="off"
            hint=${t('app-a-name-for-this-computer')}
            value=${name} onInput=${(e) => setName(e.target.value)} />
          <div class="actions">
            <${SubmitButton} busy=${busy} off=${name.trim() === ''}>
              ${busy ? t('app-making') : t('app-make-pairing-text')}<//>
            <button class="button" type="button" disabled=${busy} onClick=${() => setAdding(false)}>${t('app-cancel')}</button>
          </div>
        </form>`
      : html`<div class="actions"><button class="button action" type="button"
          onClick=${() => { setMade(null); setAdding(true); }}>${t('app-connect-an-app')}</button></div>`}
    <${ErrorNotice} error=${error} />
  </div></section>`;
}

// The ID of the newest manifest among the relays of a site state.
function newestManifest(state) {
  let newest = null;
  for (const r of state.relays) {
    if (r.id && (!newest || r.created_at > newest.created_at)) newest = r;
  }
  return newest ? newest.id : null;
}

// One host, a local folder or an S3 or R2 bucket. "Edit" opens the name field and the public
// address field, with "Save" and "Cancel" (task 022b, ADR 0037). "Save"
// calls `PUT /connectors/{id}`.
function HostFileActionSheet({ action, tree, folder, busyParent, onSubmit, onClose, onOpen, onOpenChanges }) {
  const ref = useSheet(true);
  const [name, setName] = useState(action.kind === 'rename' ? action.path.split('/').at(-1) : '');
  const [destination, setDestination] = useState(folder);
  const { busy, error, run } = useAction();
  const moving = action.kind === 'move';
  const path = moving ? hostMovePath(action.path, destination)
    : action.kind === 'new' ? hostNamedPath(folder, name) : hostRenamePath(action.path, name);
  const invalid = !moving && name !== '' && !path;
  const title = moving ? t('app-move-to-folder') : action.kind === 'new' ? t('app-new-folder') : t('app-rename');
  const submit = (event) => {
    event.preventDefault();
    if (!path || busy || busyParent) return;
    run(async () => { await onSubmit(path); ref.current.close(); });
  };
  return html`<dialog ref=${ref} class="sheet small" aria-label=${title} onClose=${onClose}
      onCancel=${(event) => { if (busy) event.preventDefault(); }}>
    <header><h2>${title}</h2><button class="button quiet icon-button" type="button" aria-label=${t('app-close')}
      disabled=${busy} onClick=${() => ref.current.close()}>✕</button></header>
    <form class="host-file-action-form" onSubmit=${submit}><div class="body form">
      <p class="mono" data-fit-allow-break>${action.path || folder || tree.name}</p>
      ${moving ? html`<${HostFolderTree} tree=${tree} selected=${destination} onSelect=${setDestination} />`
        : html`<${Field} id="host-file-name" label=${t('app-name')} value=${name} autofocus required
          error=${invalid ? t('app-type-a-name-without-a') : null} onInput=${(event) => setName(event.target.value)} />`}
      <${MoveRefusal} error=${error} onOpen=${onOpen} onOpenChanges=${onOpenChanges} />
      ${busy && html`<p role="status">${t('app-changing-the-file-list')}</p>`}
    </div><footer><button class="button" type="button" disabled=${busy} onClick=${() => ref.current.close()}>${t('app-cancel')}</button>
      <${SubmitButton} off=${!path || path === action.path} busy=${busy || busyParent}>
        ${busy ? t('app-changing') : moving ? t('app-move') : action.kind === 'new' ? t('app-add-folder') : t('app-rename')}<//></footer></form>
  </dialog>`;
}

function HostFilesSheet({ connector, open, onClose, onOpen, onOpenChanges }) {
  const ref = useSheet(open);
  const input = useRef(null);
  const replacementInput = useRef(null);
  const replacementPath = useRef(null);
  const nav = useContext(NavContext);
  const [listing, setListing] = useState(null);
  const [filter, setFilter] = useState('all');
  const [folder, setFolder] = useState('');
  const [folders, setFolders] = useState([]);
  const [action, setAction] = useState(null);
  const [notice, setNotice] = useState(null);
  const [progress, setProgress] = useState('');
  const [uploadErrors, setUploadErrors] = useState([]);
  const [drag, setDrag] = useState(null);
  const [over, setOver] = useState(null);
  const { busy, error, run, clear } = useAction();
  const reload = async () => setListing(await api(`/connectors/${connector.id}/files`));
  useEffect(() => {
    if (open) {
      setListing(null); setFilter('all'); setFolder(''); setFolders([]); setAction(null);
      setNotice(null); setUploadErrors([]); setProgress(''); setDrag(null); setOver(null);
      run(reload);
    }
  }, [open, connector.id]);
  const actions = listing?.actions || {};
  const groups = listing?.groups;
  const config = typeof connector.config === 'string' ? JSON.parse(connector.config) : connector.config;
  const tree = hostFilesTree(groups, folders, config?.base_url || '/');
  const line = hostFolderLine(tree, folder);
  const visible = hostFolderFiles(groups, folder, filter, actions.folders);
  const openFeed = (id) => { setAction(null); ref.current.close(); onOpen(id); };
  const openChanges = (id) => { setAction(null); ref.current.close(); onOpenChanges(id); };
  const move = async (from, to, isFolder = false) => {
    if (from === to) return;
    clear();
    await nav?.prepareFileMove?.();
    setProgress(t('app-moving-the-files'));
    let selected = folder;
    let nextFolders = folders;
    try {
      const answer = await api(`/connectors/${connector.id}/${isFolder ? 'folders' : 'files'}/move`,
        { method: 'POST', body: { from, to } })
        .catch(async (error) => {
          // A move can change drafts before a later file fails. Thus the app reads its state
          // again, and the sheet then gives the move error.
          await nav?.fileMovesChanged?.(null).catch(() => {});
          throw error;
        });
      setNotice(answer.feeds.length ? answer : null);
      await nav?.fileMovesChanged?.(answer);
      if (isFolder) {
        nextFolders = folders.map((path) => path === from || path.startsWith(`${from}/`) ? to + path.slice(from.length) : path);
        setFolders(nextFolders);
        if (folder === from || folder.startsWith(`${from}/`)) selected = to + folder.slice(from.length);
      }
    } finally {
      setProgress('');
      const result = await api(`/connectors/${connector.id}/files`);
      setListing(result);
      const refreshed = hostFilesTree(result.groups, nextFolders);
      const candidate = hostFolderLine(refreshed, selected).crumbs.at(-1).path;
      setFolder(candidate === selected ? selected : hostFolderLine(refreshed, folder).crumbs.at(-1).path);
    }
  };
  const remove = (path, isFolder) => run(async () => {
    const paths = isFolder ? hostFolderPaths(groups, path) : [path];
    if (!await askConfirm(CONFIRMS.deleteHostFiles(paths))) return;
    setProgress(t('app-deleting-the-files'));
    let nextFolders = folders;
    try {
      await api(`/connectors/${connector.id}/files/delete`, { method: 'POST', body: { paths } });
      if (isFolder) {
        nextFolders = folders.filter((entry) => entry !== path && !entry.startsWith(`${path}/`));
        setFolders(nextFolders);
      }
    } finally {
      setProgress('');
      const result = await api(`/connectors/${connector.id}/files`);
      setListing(result);
      // A folder with no file left is not in the tree. The selection goes to its nearest parent.
      setFolder(hostFolderLine(hostFilesTree(result.groups, nextFolders), folder).crumbs.at(-1).path);
    }
  });
  const choose = (entry, path, isFolder = false) => {
    if (busy) return;
    if (entry.id === 'delete') remove(path, isFolder);
    else if (entry.id === 'replace') {
      replacementPath.current = path;
      replacementInput.current.click();
    }
    else if (entry.id === 'download') run(async () => {
      setProgress(t('app-preparing-the-download'));
      try {
        const answer = await api(`/connectors/${connector.id}/files/download`, { method: 'POST', body: { path } });
        saveTicket(answer.ticket, path.split('/').at(-1));
      } finally { setProgress(''); }
    });
    else setAction({ kind: entry.id, path, folder: isFolder });
  };
  const menu = (path, isFolder = false) => {
    const items = hostFileMenu(actions, isFolder);
    if (!items.length || isFolder && !path) return null;
    return html`<span onClick=${(event) => event.stopPropagation()} onKeyDown=${(event) => event.stopPropagation()}>
      <${MenuControl} buttonLabel=${t('app-more')} buttonContent=${html`<${Icon} name="ellipsis" />`} buttonClassName="icon-button" accessibleName=${t('app-more-name', { name: path.split('/').at(-1) })} menuLabel=${t('app-file-actions')}
        items=${items} Icon=${Icon} chevron=${false} revealInScroll=${true} disabled=${busy} onSelect=${(entry) => choose(entry, path, isFolder)} />
    </span>`;
  };
  const upload = (files, target = null) => run(async () => {
    setUploadErrors([]);
    setNotice(null);
    try {
      for (const file of files) {
        let replace = target !== null;
        try {
          const path = target || hostNamedPath(folder, file.name);
          if (!path) throw pageError(t('app-type-a-name-without-a'));
          setProgress(t('app-uploading-name', { name: file.name }));
          const start = () => api(`/connectors/${connector.id}/uploads`, {
            method: 'POST', body: { path, name: file.name, size: file.size, replace },
          });
          const cancel = (id) => api(`/uploads/${id}`, { method: 'DELETE' });
          const id = await sendParts(file, {
            start: () => start().catch((error) => {
              if (error.code !== 'file_exists' || replace || !actions.replace) throw error;
              replace = true;
              return start();
            }),
            part: (id, n, body) => api(`/uploads/${id}/parts/${n}`, { method: 'PUT', body }),
            cancel,
          }, (bytes) => setProgress(t('app-uploading-name-bytes', { name: file.name, bytes, size: file.size })));
          try {
            if (!replace) {
              await finishPartUpload(id);
              continue;
            }
            await nav?.prepareFileMove?.();
            const plan = await api(`/uploads/${id}/replacement`);
            setProgress('');
            const name = path.split('/').at(-1);
            if (!await askConfirm(CONFIRMS.replaceHostFile(name, plan))) {
              await cancel(id);
              continue;
            }
            setProgress(t('app-replacing-file-name', { name }));
            const toSign = eventsToSign(plan);
            const choice = await currentSignerChoice(toSign);
            const signedEvents = await signPlanned(toSign, choice, () => {});
            const answer = await api(`/uploads/${id}/finish`, {
              method: 'POST', body: {
                stamp: plan.stamp, feeds: plan.feeds.map((feed) => feed.id),
                plan_time: plan.plan_time, signed_events: signedEvents,
              },
            });
            setNotice((prior) => ({
              replacement: true,
              feeds: [...new Map([...(prior?.feeds || []), ...answer.feeds].map((feed) => [feed.id, feed])).values()],
            }));
            await nav?.fileMovesChanged?.(answer);
          } catch (error) {
            await cancel(id).catch(() => {});
            throw error;
          }
        } catch (error) {
          const name = target?.split('/').at(-1) ?? file.name;
          setUploadErrors((now) => [...now, { name, replace, error }]);
        }
      }
    } finally { setProgress(''); await reload(); }
  });
  const dropAttrs = (node) => ({
    class: `link-row ${folder === node.path ? 'selected' : ''} ${over === node.path ? 'drop-over' : ''}`,
    onDragOver: (event) => {
      if (!drag || busy || !actions.rename_and_move) return;
      event.preventDefault(); event.stopPropagation(); event.dataTransfer.dropEffect = 'move'; setOver(node.path);
    },
    onDragLeave: (event) => { if (!event.currentTarget.contains(event.relatedTarget)) setOver(null); },
    onDrop: (event) => {
      event.preventDefault(); event.stopPropagation(); setOver(null);
      const path = drag; setDrag(null);
      if (path && !busy) run(() => move(path, hostMovePath(path, node.path)));
    },
  });
  const submit = async (path) => {
    if (action.kind === 'new') {
      if (hostFolderLine(tree, path).crumbs.at(-1).path === path) throw pageError(t('app-this-folder-exists'));
      setFolders((now) => [...now, path]);
      setFolder(path);
    } else await move(action.path, path, action.folder);
  };
  return html`<dialog ref=${ref} class="sheet host-files-sheet" aria-labelledby=${`host-files-${connector.id}`} onClose=${onClose}
      onCancel=${(event) => { if (busy) event.preventDefault(); }}>
    <header><h2 id=${`host-files-${connector.id}`}>${t('app-files')} · ${connector.name}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} disabled=${busy} onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body form">
      <${ChoiceSelect} id=${`host-files-filter-${connector.id}`} label=${t('app-show')} value=${filter}
        options=${[['all', t('app-all-files')], ['unused', t('app-not-in-a-feed')], ['different', t('app-different-on-the-site')]]} onChange=${setFilter} />
      <div class="actions">
        ${actions.add && html`<button class="button" type="button" disabled=${busy} onClick=${() => input.current.click()}>${t('app-add-files')}</button>
          <input ref=${input} type="file" multiple hidden onChange=${(event) => { const files = [...event.target.files]; event.target.value = ''; upload(files); }} />`}
        ${actions.replace && html`<input ref=${replacementInput} type="file" hidden onChange=${(event) => {
          const files = [...event.target.files]; event.target.value = ''; upload(files, replacementPath.current);
        }} />`}
        ${actions.folders && actions.add && html`<button class="button" type="button" disabled=${busy} onClick=${() => setAction({ kind: 'new' })}>${t('app-new-folder-2')}</button>`}
      </div>
      <${MoveRefusal} error=${error} onOpen=${openFeed} onOpenChanges=${openChanges} />
      ${uploadErrors.map(({ name, replace, error }) => html`<${ErrorNotice} error=${error} action=${hostFileUploadErrorTitle(name, replace)} />`)}
      ${busy && (progress || !listing) && html`<p role="status">${progress || t('app-reading-the-file-list')}</p>`}
      ${notice && html`<div class="notice" role="status"><p>${notice.replacement
        ? (notice.feeds.length ? t('app-host-file-replaced-write-feeds') : t('app-host-file-replaced'))
        : t('app-the-file-address-changes-in')}</p>
        ${notice.feeds.map((feed) => html`<div class="link-row"><span class="label">${feed.title}</span>
          ${!notice.change_set && html`<button class="button" type="button" onClick=${() => openFeed(feed.id)}>${t('app-open')}</button>`}</div>`)}
        ${notice.change_set && html`<button class="button" type="button" onClick=${() => openChanges(notice.change_set.id)}>${t('app-open-changes')}</button>`}</div>`}
      ${actions.folders && html`<nav class="host-folder-line" aria-label=${t('app-current-folder')}>
        <div class="host-folder-crumbs">${line.crumbs.map((crumb) => html`<button class="button" type="button"
          aria-current=${crumb.path === folder ? 'location' : undefined} onClick=${() => setFolder(crumb.path)}>${crumb.name}</button>`)}</div>
        <div class="actions">${line.folders.length > 0 && html`<${MenuControl} buttonLabel=${t('app-folders')} menuLabel=${t('app-subfolders')} Icon=${Icon}
          items=${line.folders.map((entry) => ({ id: entry.path, label: entry.name }))} onSelect=${(entry) => setFolder(entry.id)} />`}${menu(folder, true)}</div>
      </nav>`}
      <div class=${`host-files-layout ${actions.folders ? '' : 'flat'}`}>
        ${actions.folders && html`<aside class="host-files-folders"><${HostFolderTree} tree=${tree} selected=${folder} onSelect=${setFolder}
          menu=${(node) => menu(node.path, true)} attrs=${dropAttrs} /></aside>`}
        <section class="host-files-list" aria-label=${t('app-files')}>
          ${listing && visible.length === 0 && html`<p>${t('app-no-files-in-this-list')}</p>`}
          ${visible.length > 0 && html`<table class="host-file-table"><thead><tr><th>${t('app-file')}</th><th>${t('app-size')}</th><th>${t('app-used-by')}</th><th>${t('app-on-the-site')}</th><th><span class="visually-hidden">${t('app-actions')}</span></th></tr></thead>
            <tbody>${visible.map((file) => html`<tr key=${file.path} draggable=${!!actions.rename_and_move && !busy}
              onDragStart=${(event) => { setDrag(file.path); event.dataTransfer.effectAllowed = 'move'; event.dataTransfer.setData('text/plain', file.path); }}
              onDragEnd=${() => { setDrag(null); setOver(null); }}>
              <td class="mono" data-fit-allow-break>${file.path.split('/').at(-1)}</td>
              <td>${t('app-file-size-bytes', { size: file.size })}</td><td>${file.used_by.join(', ') || t('app-no-feed')}</td><td>${file.on_site}</td><td>${menu(file.path)}</td>
            </tr>`)}</tbody></table>`}
        </section>
      </div>
    </div>
    <footer><button class="button" type="button" disabled=${busy} onClick=${() => ref.current.close()}>${t('app-close')}</button></footer>
    ${open && action && html`<${HostFileActionSheet} key=${`${action.kind}:${action.path || ''}`} action=${action} tree=${tree} folder=${folder}
      busyParent=${busy} onSubmit=${submit} onClose=${() => setAction(null)} onOpen=${openFeed} onOpenChanges=${openChanges} />`}
  </dialog>`;
}

function HostTestSheet({ connector, initial, onResult, onClose, onEdit }) {
  const ref = useSheet(true);
  const action = useAction();
  const [result, setResult] = useState(initial);
  const [enterKey, setEnterKey] = useState(false);
  const test = hostTestModel(result);
  const read = async () => {
    const config = typeof connector.config === 'string' ? JSON.parse(connector.config) : connector.config;
    const options = { method: 'POST' };
    if (connector.kind === 'nsite' && config.signing === 'signer') {
      let signerKey = null;
      try {
        signerKey = window.nostr ? await window.nostr.getPublicKey() : (await api('/signer')).pubkey;
      } catch {
        // The core reports when the signer key is not available.
      }
      options.body = { signer_key: signerKey || null };
    }
    const answer = await api(`/connectors/${connector.id}/test`, options);
    setResult(answer);
    await onResult?.();
  };
  const run = () => action.run(read);
  useEffect(() => {
    if (!initial) run();
  }, []);
  const fix = (row) => {
    if (row.control === 'edit') onEdit();
    if (row.control === 'enter_key') setEnterKey(true);
    if (row.control === 'accept_host_key') action.run(async () => {
      // Technical choice: Use the host key confirmation from the file host card.
      await api(`/connectors/${connector.id}`, { method: 'PUT', body: { host_key: result.host_key } });
      await read();
    });
  };
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="host-test-title"
    onClose=${onClose} onCancel=${(event) => { if (action.busy) event.preventDefault(); }}>
    <header><h2 id="host-test-title" data-fit-allow-break>${t('app-test-of-name', { name: connector.name })}</h2></header>
    <div class="body">
      ${action.busy && html`<p role="status">${t('app-studio-is-testing-the-file')}</p>`}
      ${test && html`<ol class="group rows host-test-rows">${test.rows.map((row, index) => html`<li class="link-row static" key=${index}>
        <span class="text">
          <span class="label">${row.check} · ${row.status}</span>
          <span class="summary" data-fit-allow-break>${row.result}</span>
          ${row.fix && html`<span class="summary">${row.fix}</span>`}
        </span>
        ${row.button && html`<span class="actions"><button class="button" type="button" disabled=${action.busy}
          onClick=${() => fix(row)}>${row.button}</button></span>`}
      </li>`)}</ol>`}
      <${ErrorNotice} error=${action.error} />
    </div>
    <footer>
      <button class="button" type="button" disabled=${action.busy} onClick=${() => ref.current.close()}>${t('app-close')}</button>
      <button class="button primary" type="button" disabled=${action.busy} onClick=${run}>${t('app-test-again')}</button>
    </footer>
    ${enterKey && html`<${HostKeySheet} connector=${connector} onSaved=${run} onClose=${() => setEnterKey(false)} />`}
  </dialog>`;
}

function HostBackupSheet({ connector, onClose, onSaved }) {
  const ref = useSheet(true);
  const { busy, error, run, retry } = useAction();
  const [view, setView] = useState(null);
  const endpoint = `/connectors/${connector.id}/backup`;
  // The system dialog gives the folder in the desktop app. A shell with no dialog takes a typed path.
  const dialog = inDesktopApp();
  const [typed, setTyped] = useState('');
  useEffect(() => { run(async () => setView(await api(endpoint))); }, []);
  useEffect(() => { if (view?.folder) setTyped(view.folder); }, [view?.folder]);
  // The answer has the plan of the new folder. The sheet keeps the earlier folder when the plan fails.
  const choose = async (path) => {
    const answer = await api(`${endpoint}/folder`, { method: 'POST', body: path ? { path } : undefined });
    if (answer.folder) setView(answer);
  };
  const save = () => run(async () => {
    // Technical choice: Show the plan for the selected folder before the first copy.
    if (!view.server && (!view.folder || (!dialog && typed.trim() !== view.folder))) {
      await choose(dialog ? undefined : typed.trim());
      return;
    }
    const answer = await api(endpoint, { method: 'POST' });
    if (view.server) saveTicket(answer.ticket, answer.file_name);
    else onSaved(answer);
    ref.current.close();
  });
  const plan = view?.plan;
  // A refused folder is a field error below the folder (ADR 0018).
  const folderError = error?.code === 'invalid_backup_folder' ? errorStep(error) : null;
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="host-backup-title"
    onClose=${onClose} onCancel=${(event) => { if (busy) event.preventDefault(); }}>
    <header><h2 id="host-backup-title" data-fit-allow-break>${t('app-back-up-name', { name: connector.name })}</h2></header>
    <div class="body">
      ${plan && html`<p>${t('app-backup-file-count', { count: plan.file_count })} · ${sizeText(plan.total_bytes)}</p>`}
      ${plan?.warning && html`<div class="notice warning" role="status"><strong>${t('app-warning')}</strong><p>${plan.warning}</p></div>`}
      ${(view?.server ?? serverMode)
        ? html`<p>${tNodes('app-the-zip-lists-each-unread-file', { file: (words) => html`<span data-fit-allow-break>${words}</span>` }, { file: 'studio-backup-errors.txt' })}</p>`
        : html`<div class="group rows">
            ${dialog ? html`<div class="link-row static">
              <span class="text"><span class="label">${t('app-folder')}</span>
                <span class="summary" data-fit-allow-break>${view?.folder || t('app-no-folder-selected')}</span></span>
              <span class="actions"><button class="button" type="button" disabled=${busy}
                onClick=${() => run(() => choose())}>${t('app-change')}</button></span>
            </div>
            ${folderError && html`<p class="field-error" role="alert">${folderError}</p>`}` : html`<${Field} id="host-backup-folder" label=${t('app-folder')}
              value=${typed} placeholder=${t('app-type-the-full-path-of')} error=${folderError}
              onInput=${(event) => setTyped(event.target.value)} />`}
          </div>
          ${plan?.last_backup && html`<p>${t('app-last-backup', { date: displayDate(plan.last_backup.date) || plan.last_backup.date, count: plan.last_backup.copied })}</p>`}`}
      ${busy && html`<p role="status">${t('app-studio-is-working-on-the')}</p>`}
      <${ErrorNotice} error=${folderError ? null : error} onRetry=${retry} />
    </div>
    <footer>
      <button class="button" type="button" disabled=${busy} onClick=${() => ref.current.close()}>${t('app-close')}</button>
      ${plan && html`<button class="button primary" type="button" disabled=${busy} onClick=${save}>
        ${view.server ? t('app-download-as-zip')
          : !dialog && typed.trim() !== (view.folder || '') ? t('app-use-this-folder') : t('app-back-up-files', { count: plan.copy_count })}
      </button>`}
    </footer>
  </dialog>`;
}

function KeepHostSheet({ connector, baseUrl, onClose, onSaved }) {
  const ref = useSheet(true);
  const [name, setName] = useState(() => {
    try { return new URL(baseUrl).hostname; }
    catch { return ''; }
  });
  const { busy, error, run } = useAction();
  const save = (event) => {
    event.preventDefault();
    run(async () => {
      await api(`/connectors/${connector.id}/keep`, { method: 'POST', body: { name: name.trim() } });
      await onSaved();
      ref.current.close();
    });
  };
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="keep-host-title"
    onClose=${onClose} onCancel=${(event) => { if (busy) event.preventDefault(); }}>
    <header><h2 id="keep-host-title">${t('app-keep-this-file-host')}</h2></header>
    <div class="body">
      <p class="hint">${t('app-this-area-becomes-a-file')}</p>
      <p class="hint">${t('app-your-feeds-keep-their-addresses')}</p>
      <form id="keep-host-form" class="form" onSubmit=${save}>
        <${Field} id="keep-host-name" label=${t('app-name')} required mark=${false} value=${name}
          onInput=${(event) => setName(event.target.value)} />
        <${ErrorNotice} error=${error} />
      </form>
    </div>
    <footer>
      <button class="button" type="button" disabled=${busy} onClick=${() => ref.current.close()}>${t('app-cancel')}</button>
      <${SubmitButton} form="keep-host-form" busy=${busy} off=${!name.trim()}>${t('app-keep-this-file-host-2')}<//>
    </footer>
  </dialog>`;
}

function HostCard({ connector, connectors, feeds, removeBusy, onRemove, onOpen, onChanged, onMoved, onLinked, edit = false, foundList = false, addedTest, onTestShown }) {
  const nav = useContext(NavContext);
  const [test, setTest] = useState(null);
  useEffect(() => {
    if (addedTest) {
      setTest({ initial: addedTest });
      onTestShown();
    }
  }, [addedTest]);
  const [enterKey, setEnterKey] = useState(false);
  const [keeping, setKeeping] = useState(false);
  const [showFiles, setShowFiles] = useState(false);
  const [backingUp, setBackingUp] = useState(false);
  const [backupResult, setBackupResult] = useState(null);
  const [uploadFeed, setUploadFeed] = useState(null);
  const [areaUpload, setAreaUpload] = useState(null);
  const [uploadResult, setUploadResult] = useState(null);
  const [movingAll, setMovingAll] = useState(false);
  const config = JSON.parse(connector.config);
  const written = feeds.filter((f) => f.connector_id === connector.id);
  const disagreeing = addressDifferenceRows(connector.disagreeing_feeds);
  const [editing, setEditing] = useState(false);
  const [name, setName] = useState(connector.name);
  const [addressInput, setAddressInput] = useState(config.base_url);
  const isLocal = connector.kind === 'local';
  const [root, setRoot] = useState(config.root || '');
  const [folderPlan, setFolderPlan] = useState(null);
  const [folderPlanError, setFolderPlanError] = useState(null);
  const folderChanged = isLocal && root !== config.root;
  useEffect(() => {
    setFolderPlan(null);
    setFolderPlanError(null);
    if (!editing || !folderChanged || !root.trim()) return;
    let current = true;
    api(`/connectors/${connector.id}/folder-move-plan`, { method: 'POST', body: { root } })
      .then((plan) => { if (current) setFolderPlan({ ...plan, root }); })
      .catch((error) => { if (current) setFolderPlanError(error); });
    return () => { current = false; };
  }, [editing, root, config.root, connector.id]);
  const isNsite = connector.kind === 'nsite';
  const isBlossom = connector.kind === 'blossom';
  // A file host for an upload by hand has no folder and no file list (ADR 0293 item 2).
  const isManual = connector.kind === 'manual';
  const manualNames = isManual && config.keeps_names;
  const isNostr = isNsite || isBlossom;
  const isTemporary = connector.kind === 'temporary';
  const address = useHostAddressSuggestion(editing && isTemporary && !config.base_url, addressInput);
  const baseUrl = address.value;
  // The fields of an nsite or Blossom host that "Edit" changes (ADR 0050).
  const [relays, setRelays] = useState(linesText(config.relays));
  const [servers, setServers] = useState(linesText(config.servers));
  const [gateway, setGateway] = useState(config.gateway || 'nsite.lol');
  const { busy, error, run } = useAction();
  const startEdit = () => {
    setName(connector.name);
    setRoot(config.root || '');
    setAddressInput(config.base_url || undefined);
    setRelays(linesText(config.relays));
    setServers(linesText(config.servers));
    setGateway(config.gateway || 'nsite.lol');
    setEditing(true);
  };
  useEffect(() => { if (edit) startEdit(); }, [edit]);
  const save = (event) => {
    event.preventDefault();
    run(async () => {
      const body = isNostr
        ? { name: name.trim(), servers: addressLines(servers), ...(isNsite ? { relays: addressLines(relays), gateway: gateway.trim() } : {}) }
        : isManual && !manualNames ? { name: name.trim() } : { name: name.trim(), base_url: baseUrl };
      if (folderChanged) body.root = root;
      const made = await api(`/connectors/${connector.id}`, { method: 'PUT', body });
      if (made.linked) onLinked(connector.id, made.linked);
      setEditing(false);
      await onChanged();
      if (made.operation) await onMoved(made.id);
    });
  };
  const chooseFolder = () => run(async () => {
    const result = await api('/choose-folder', { method: 'POST', body: { start: root } });
    if (result.path) setRoot(result.path);
  });
  const addressError = splitError(error, ['invalid_address', 'host_has_written_feeds']);
  const nostrErrors = nostrFormErrors(error, ['relays', 'servers', 'gateway']);
  // The state of the relays of an nsite site: `GET /connectors/{id}/site`.
  const site = useAction();
  const [siteState, setSiteState] = useState(null);
  const checkRelays = () => {
    setSiteState(null);
    site.run(async () => { setSiteState(await api(`/connectors/${connector.id}/site`)); });
  };
  const signingText = config.signing === 'vault' ? t('app-key-in-the-vault') : t('app-my-signer');
  const isS3 = connector.kind === 's3';
  const isSftp = connector.kind === 'sftp';
  const card = hostCardModel(connector, { desktop: canShowFolder(), canMove: connectors.length > 1 });
  const layoutKind = connector.folder_layout?.kind || 'artist_release';
  const layoutPattern = layoutPatternOf(connector, layoutKind);
  const uploadIntro = card.kept ? uploadHostModel(true, true).intro : null;
  const changeLayout = (kind) => run(async () => {
    const folder_layout = kind === 'found' ? connector.found_layout : { kind };
    const made = await api(`/connectors/${connector.id}`, { method: 'PUT', body: { folder_layout } });
    await onChanged();
    if (made.id) await onMoved(made.id);
  });
  const cardAction = (id) => {
    if (id === 'enter-key') setEnterKey(true);
    if (id === 'edit') startEdit();
    if (id === 'keep') setKeeping(true);
    if (id === 'files') setShowFiles(true);
    if (id === 'remove') onRemove();
    if (id === 'move') setMovingAll(true);
    if (id === 'find') setFind(find + 1);
    if (id === 'connection') setTest({});
    if (id === 'relays') checkRelays();
    if (id === 'upload') setUploadFeed(connector.upload_feed_id);
    if (id === 'backup') setBackingUp(true);
    if (id === 'folder') run(async () => { await api(`/connectors/${connector.id}/show-folder`, { method: 'POST' }); });
    // A temporary area opens its upload sheet, which has the .zip and the
    // rows. The sheet makes the check at once.
    if (id === 'check-upload' && isTemporary && config.base_url) {
      run(async () => {
        const ids = [];
        for (const feed of written) {
          const view = await api(`/feeds/${feed.id}/upload-session`);
          if ((view.rows || []).length > 0) ids.push(feed.id);
        }
        if (ids.length > 0) setAreaUpload(ids);
        else setUploadResult({ matched: 0, count: 0, rows: [] });
      });
      return;
    }
    if (id === 'check-upload') run(async () => {
      if (!config.base_url) { startEdit(); return; }
      let matched = 0; let count = 0;
      const rows = [];
      for (const feed of written) {
        const result = await api(`/feeds/${feed.id}/upload-session/check`, { method: 'POST' });
        matched += result.matched; count += result.count;
        rows.push(...result.rows);
      }
      setUploadResult({ matched, count, rows });
      await onChanged();
    });
  };
  // Each click of "Find Other Feeds" mounts a new list, which reads the
  // folder again.
  const [find, setFind] = useState(0);
  const cardRef = useRef(null);
  useEffect(() => {
    if (foundList) cardRef.current?.scrollIntoView({ block: 'start' });
  }, [foundList]);
  return html`<article class="panel host" ref=${cardRef}>
    ${keeping && html`<${KeepHostSheet} connector=${connector} baseUrl=${config.base_url}
      onSaved=${onChanged} onClose=${() => setKeeping(false)} />`}
    ${test && html`<${HostTestSheet} connector=${connector} initial=${test.initial} onResult=${onChanged}
      onEdit=${() => { setTest(null); startEdit(); }} onClose=${() => setTest(null)} />`}
    ${backingUp && html`<${HostBackupSheet} connector=${connector}
      onClose=${() => setBackingUp(false)} onSaved=${setBackupResult} />`}
    ${enterKey && html`<${HostKeySheet} connector=${connector} onSaved=${onChanged} onClose=${() => setEnterKey(false)} />`}
    <${MoveAllSheet} open=${movingAll} connector=${connector} connectors=${connectors} onMoved=${onMoved} onClose=${() => setMovingAll(false)} />
    <${HostFilesSheet} connector=${connector} open=${showFiles} onOpen=${onOpen} onOpenChanges=${onMoved} onClose=${() => setShowFiles(false)} />
    ${uploadFeed && html`<${ManualUploadSheet} feedId=${uploadFeed} hostName=${connector.name} open afterWrite
      onWritten=${() => { setUploadFeed(null); onChanged(); }} onClose=${() => setUploadFeed(null)}
      onConflict=${(problem) => {
        const feed = feeds.find((item) => item.id === uploadFeed);
        setUploadFeed(null);
        mergeIsNecessary(uploadFeed, feed);
        nav.go(conflictFeedView(feed, { pageId: uploadFeed, details: problem.details }));
      }} />`}
    ${areaUpload && html`<${ManualUploadSheet} key=${areaUpload.join(',')} feedId=${areaUpload[0]} feedIds=${areaUpload} hostName=${connector.name}
      open afterWrite checkAtOpen onWritten=${() => { setAreaUpload(null); onChanged(); }} onClose=${() => setAreaUpload(null)} />`}
    <header class="host-head">
      <span class="eyebrow">${card.typeName}</span>
      ${!editing && html`<${MenuControl} Icon=${Icon} accessibleName=${t('app-file-host-name', { name: connector.name })} menuLabel=${t('app-file-host')}
        buttonContent="⋯" buttonClassName="button quiet icon-button" items=${card.items} disabled=${removeBusy || busy || site.busy}
        onSelect=${(entry) => cardAction(entry.id)} />`}

    </header>
    ${editing
      ? html`<form class="form" onSubmit=${save}>
          ${uploadIntro && html`<p class="hint">${uploadIntro}</p>`}
          <${Field} id=${`host-${connector.id}-name`} label=${t('app-name')} required mark=${!isManual}
            value=${name} onInput=${(e) => setName(e.target.value)} />
          ${isLocal && html`<${Field} id=${`host-${connector.id}-folder`} label=${t('app-folder')} required
            value=${root} onInput=${(e) => setRoot(e.target.value)}>
            ${inDesktopApp() && html`<button class="button" type="button" disabled=${busy} onClick=${chooseFolder}>${t('app-choose-folder')}</button>`}<//>
            ${folderChanged && folderPlan?.root === root && html`<p role="status">${folderPlan.message}</p>
              ${folderPlan.paths.length > 0 && html`<details class="disclosure" key=${root}>
                <summary>${t('app-show-the-files', { count: folderPlan.paths.length })}</summary>
                <ul class="address-list">${folderPlan.paths.map((path) => html`<li class="mono" data-fit-allow-break>${path}</li>`)}</ul>
              </details>`}`}
            <${ErrorNotice} error=${folderPlanError} />`}
          ${isNostr && html`${isNsite && html`<${AreaField} id=${`host-${connector.id}-relays`} label=${t('app-relays')}
              error=${nostrErrors.fields.relays} value=${relays} onInput=${(e) => setRelays(e.target.value)} />`}
            <${AreaField} id=${`host-${connector.id}-servers`} label=${t('app-blossom-servers')}
              error=${nostrErrors.fields.servers} value=${servers} onInput=${(e) => setServers(e.target.value)} />
            ${isNsite && html`<${Field} id=${`host-${connector.id}-gateway`} label=${t('app-gateway')} autocomplete="off"
              error=${nostrErrors.fields.gateway} value=${gateway} onInput=${(e) => setGateway(e.target.value)} />`}
            ${nostrErrors.notice}`}
          ${!isNostr && (!isManual || manualNames) && html`<${Field} id=${`host-${connector.id}-url`}
            label=${card.addressLabel || (manualNames ? t('app-public-address-of-the-folder') : t('app-public-address-of-the-kind', { kind: isS3 ? 'bucket' : 'folder' }))} type="url"
            required=${card.kept}
            hint=${address.line ? html`${card.finalAddressHint}<br />${address.line}`
              : card.finalAddressHint || (manualNames ? uploadHostModel(true, true).hint : null)}
            placeholder="https://music.example.com/feeds" error=${addressError.field}
            value=${baseUrl} onInput=${(e) => setAddressInput(e.target.value)} />`}
          ${config.base_url && baseUrl.trim() && baseUrl.trim().replace(/\/+$/, '') !== config.base_url.replace(/\/+$/, '') && connector.written_feed_count > 0
            && html`<p role="status">${t('app-feeds-get-a-new-address', { count: connector.written_feed_count })}</p>`}
          ${!isNostr && (!isManual || manualNames) && html`<${ErrorNotice} error=${addressError.other} />`}
          <div class="actions">
            <${SubmitButton} busy=${busy} off=${!name.trim() || (card.kept && !baseUrl.trim()) || (isLocal && !root.trim()) || (folderChanged && folderPlan?.root !== root)}>${busy ? t('app-saving') : t('app-save')}<//>
            <button class="button" type="button" disabled=${busy} onClick=${() => setEditing(false)}>${t('app-cancel')}</button>
          </div>
        </form>`
      : html`<h2>${connector.name}</h2>
          ${card.warning && html`<p class="notice error" role="status">${card.warning}</p>`}
          ${isTemporary && html`<p class="hint">${uploadIntro || HOST_STEP.temporary}</p>`}
          ${card.uploadAddressHint && html`<div class="actions"><p class="hint">${card.uploadAddressHint}</p>
            <button class="button" type="button" onClick=${startEdit}>${t('app-edit')}</button></div>`}
          ${isManual && html`<p class="hint">${HOST_STEP.manual}</p>`}
          <dl class="facts">
            ${isS3
              ? html`<dt>${t('app-endpoint')}</dt><dd class="mono" data-fit-allow-break>${config.endpoint}</dd>
                <dt>${t('app-bucket')}</dt><dd class="mono" data-fit-allow-break>${config.bucket}</dd>
                <dt>${t('app-folder-in-the-bucket')}</dt><dd class="mono" data-fit-allow-break>${config.prefix || '—'}</dd>`
              : isSftp
                ? html`<dt>${t('app-server')}</dt><dd class="mono" data-fit-allow-break>${`${config.user}@${config.host}:${config.port}`}</dd>
                  <dt>${t('app-folder')}</dt><dd class="mono" data-fit-allow-break>${config.root}</dd>
                  <dt>${t('app-login')}</dt><dd>${{ key: t('app-private-key'), password: t('app-password'), agent: 'ssh-agent' }[config.login] || config.login}</dd>
                  <dt>${t('app-host-key')}</dt><dd class="mono" data-fit-allow-break>${config.host_key}</dd>`
                : isNostr
                  ? html`<dt>${t('app-public-key')}</dt><dd class="mono" data-fit-allow-break>${npubOf(config.public_key) || config.public_key}</dd>
                    ${isNsite && html`<dt>${t('app-site-name')}</dt><dd class="mono" data-fit-allow-break>${config.d}</dd>
                      <dt>${t('app-address')}</dt><dd class="mono" data-fit-allow-break>${siteAddress(config) || '—'}</dd>
                      <dt>${t('app-relays')}</dt><dd><ul class="address-list">${(config.relays || []).map((r) => html`<li class="mono" data-fit-allow-break>${r}</li>`)}</ul></dd>`}
                    <dt>${t('app-blossom-servers')}</dt><dd><ul class="address-list">${(config.servers || []).map((r) => html`<li class="mono" data-fit-allow-break>${r}</li>`)}</ul></dd>
                    <dt>${t('app-signing')}</dt><dd>${signingText}</dd>`
                  : isManual
                    ? html`<dt>${t('app-a-replaced-file')}</dt><dd>${config.keeps_address_on_replace ? t('app-keeps-its-address') : t('app-gets-a-new-address')}</dd>`
                  : isTemporary ? (config.base_url ? html`<dt>${card.addressFact}</dt><dd class="mono" data-fit-allow-break>${config.base_url}</dd>` : null)
                  : html`<dt>${t('app-folder')}</dt><dd class="mono" data-fit-allow-break>${config.root}</dd>`}
            ${!isNostr && !isTemporary && !isManual && html`<dt>${t('app-public-address')}</dt><dd><span class="mono" data-fit-allow-break>${config.base_url || '—'}</span>
              ${config.base_url && config.base_url_inferred && html`<span class="sub"> ${t('app-studio-found-it-from-the')}</span>`}</dd>`}
            <dt>${t('app-feeds-2')}</dt><dd>${written.length === 0 ? t('app-none-yet') : html`<details class="disclosure host-feeds">
              <summary>${t('collectionlist-feeds', { count: written.length })}</summary>
              <ul class="feed-list">
              ${written.map((f) => html`<li><button class="button link" type="button" onClick=${() => onOpen(f.id)}>
                <span class=${`dot ${feedKind(f).dot}`}></span>${f.title || f.path}</button></li>`)}</ul></details>`}</dd>
            ${disagreeing.length > 0 && html`<dt>${t('app-different-addresses')}</dt><dd>
              ${t('app-these-feeds-have-an-address')}
              <ul class="address-list">
                ${disagreeing.map((f) => html`<li class="feed-line" key=${f.id}><button class="button link" type="button" onClick=${() => onOpen(f.id)}>${f.title}</button>
                  <span>${tNodes('app-feed-with-address', { address: (words) => html`<span class="mono" data-fit-allow-break>${words}</span>` }, { address: f.address ?? '' })}</span>
                  <span>${tNodes('app-folder-with-address', { address: (words) => html`<span class="mono" data-fit-allow-break>${words}</span>` }, { address: f.folderAddress ?? '' })}</span>
                  <span>${breakableText(f.text)}</span></li>`)}
              </ul></dd>`}
          </dl>

          ${isNsite && siteState && (siteState.consistent
            ? html`<p class="hint" role="status">${t('app-each-relay-has-the-newest')}</p>`
            : html`<div class="notice error" role="status">
                <strong>${t('app-the-relays-do-not-agree')}</strong>
                <ul class="address-list">${siteState.relays
                  .filter((r) => r.error || r.id !== newestManifest(siteState))
                  .map((r) => html`<li><span class="mono" data-fit-allow-break>${r.url}</span>: ${r.error ? t('app-studio-could-not-read-this-relay') : (r.id ? t('app-older-manifest', { id: r.id.slice(0, 8) }) : t('app-no-manifest'))}</li>`)}</ul>
                ${relayErrors(siteState) && html`<details class="disclosure"><summary class="link-row"><span class="summary">${t('app-details')}</span></summary><p>${relayErrors(siteState)}</p></details>`}
              </div>`)}
          ${isNsite && html`<${ErrorNotice} error=${site.error} />`}
          <${ChoiceSelect} id=${`host-layout-${connector.id}`} label=${t('app-folder-layout')} value=${layoutKind}
            hintAfter hint=${layoutPattern && html`<span class="mono" data-fit-allow-break>${layoutPattern}</span>`}
            disabled=${connector.layout_locked || busy} options=${layoutOptions(connector)} onChange=${changeLayout} />
          ${connector.layout_locked && html`<p class="hint">${t('app-files-on-this-host-are')}</p>`}
          ${connector.layout_differs
            && html`<p class="hint">${tNodes('app-studio-found-a-different-layout', { layout: (words) => html`<span class="mono" data-fit-allow-break>${words}</span>` },
              { layout: (connector.found_layout?.kind === 'mixed' ? t('app-mixed-each-release-stays-where') : connector.found_layout?.media) ?? '' })}</p>`}
          <p class="hint">${t('app-example-paths')}</p>
          <ul class="address-list mono">${(connector.layout_example || ['artist/release/release.xml', 'artist/release/Song.mp3']).map((path) => html`<li data-fit-allow-break>${path}</li>`)}</ul>
          ${card.test && html`<div class="actions"><span>${card.test.line}</span>
            <button class="button" type="button" onClick=${() => setTest({ initial: connector.last_test })}>${t('app-show')}</button></div>`}
          ${card.primary && html`<div class="actions"><button class="button primary" type="button" disabled=${busy}
            onClick=${() => cardAction(card.primary[0])}>${card.primary[1]}</button></div>`}
          ${backupResult && html`<${SaveNotice} saved=${{ path: backupResult.folder, copied: backupResult.copied }}
            onClose=${() => setBackupResult(null)} />
            ${backupResult.errors.length > 0 && html`<ul class="group rows">
              ${backupResult.errors.map(({ path, reason }) => html`<li class="link-row static" key=${path}>
                <span class="text"><span class="label" data-fit-allow-break>${path}</span>
                  <span class="summary" data-fit-allow-break>${reason}</span></span>
              </li>`)}
            </ul>`}`}
          ${uploadResult && html`<p role="status">${uploadResult.count === 0 ? t('app-studio-has-no-file-to') : t('app-count-of-count-match', { matched: uploadResult.matched, count: uploadResult.count })}</p>
            ${uploadResult.rows.filter((row) => !row.matches).map((row) => html`<p class="hint" data-fit-allow-break>${row.path} · ${t('app-not-at-its-address-yet')}</p>`)}`}
          <${ErrorNotice} error=${error} />
          ${(foundList || find > 0) && html`<${FolderFeeds} key=${find} connector=${connector} onAdded=${onChanged} asked=${find > 0} />`}
          `}
  </article>`;
}

function Hosts({ connectors, feeds, onChanged, onOpen, onMoved, view }) {
  const deleteUndo = useDeleteUndo();
  const { busy, error, run } = useAction();
  const [addedTest, setAddedTest] = useState(null);
  const [linked, setLinked] = useState(null);
  const [linkNotice, setLinkNotice] = useState(null);
  const [adding, setAdding] = useState(view.add === true);
  useEffect(() => { if (view.add === true) setAdding(true); }, [view.add]);
  const foundPlace = foundListPlace(linked);
  // The notice keeps the ID of its file host, so that it shows the name of this time.
  const showLinks = (id, feeds) => setLinkNotice({ id, feeds });
  const linkHost = linkNotice && connectors.find((c) => c.id === linkNotice.id);
  const linkText = linkHost ? hostLinkNotice(linkHost.name, linkNotice.feeds) : null;
  // A saved card replaces the report of the last add, which can name the same feeds.
  const showCardLinks = (id, feeds) => { setLinked(null); showLinks(id, feeds); };
  const remove = async (connector) => {
    if (!await askConfirm(CONFIRMS.removeFileHost(connector.name))) return;
    run(async () => {
      await api(`/connectors/${connector.id}`, { method: 'DELETE' });
      deleteUndo.clear();
      onChanged();
    });
  };
  // A new folder takes each read-only feed whose file it holds (ADR 0020).
  // The add form waits for this, so that its button stays busy until the
  // new host card shows. A second click then cannot add the host again.
  const added = (connector) => run(async () => {
    setLinked(null);
    setLinkNotice(null);
    if (connector.last_test) setAddedTest(connector);
    const linkedFeeds = new Map((connector.linked || []).map((feed) => [feed.id, feed]));
    try {
      const result = await api(`/connectors/${connector.id}/match`, { method: 'POST' });
      for (const feed of result.linked) linkedFeeds.set(feed.id, feed);
      setLinked({ connector, folder: result.folder_address, report: folderMatchReport(result) });
    } finally {
      showLinks(connector.id, [...linkedFeeds.values()]);
      await onChanged();
      setAdding(false);
    }
  });
  const showForm = adding || connectors.length === 0;
  // The button of the report opens the add form at the end of the page. The
  // form scrolls into view, so that the user sees it (ADR 0243 item 14).
  const addRef = useRef(null);
  useEffect(() => {
    if (adding && addRef.current) addRef.current.scrollIntoView({ block: 'nearest' });
  }, [adding]);
  // The sections of the page come from `pageSequence('hosts')` (ADR 0376 item 61).
  const sections = {
    cards: () => html`${connectors.map((c) => html`<${HostCard} key=${c.id} connector=${c} connectors=${connectors} onMoved=${onMoved} feeds=${feeds} removeBusy=${busy} edit=${Number(view.edit) === c.id} foundList=${foundPlace.cardId === c.id}
        addedTest=${addedTest?.id === c.id ? addedTest.last_test : null} onTestShown=${() => setAddedTest(null)}
        onRemove=${() => remove(c)} onOpen=${onOpen} onChanged=${onChanged} onLinked=${showCardLinks} />`)}`,
    add: () => (showForm
      ? html`<div class="panel" ref=${addRef}><h2>${connectors.length === 0 ? t('app-connect-your-first-file-host') : t('app-add-a-file-host')}</h2>
          <${AddHostForm} feeds=${feeds} connectors=${connectors} onAdded=${added} />
          ${connectors.length > 0 && html`<div class="actions"><button class="button" type="button" onClick=${() => setAdding(false)}>${t('app-cancel')}</button></div>`}</div>`
      : html`<div class="actions"><button class="button action" type="button" onClick=${() => setAdding(true)}>${t('app-add-a-file-host-2')}</button></div>`),
  };
  return html`<div>
    <${Bar}><span class="bar-title">${t('app-file-hosts')}</span><//>
    <section class="section">
      ${error && error.code === 'in_use'
        ? html`<div class="notice error" role="alert"><strong>${t('app-feeds-use-this-file-host')}</strong>${t('app-move-those-feeds-to-a-different-host')}</div>`
        : html`<${ErrorNotice} error=${error} />`}
      ${linked && html`<div class="notice" role="status">${t('app-studio-added-the-file-host', { name: linked.connector.name })}</div>`}
      ${linkText && html`<div class="notice" role="status">${linkText}</div>`}
      ${linked && linked.report && linked.report.notFound.length > 0 && html`<div class="panel form" role="status">
        <h2>${linked.report.heading}</h2>
        <ul class="address-list">${linked.report.notFound.map((feed) => html`<li class="feed-line">
          <span>${feed.title || t('app-untitled-feed')}</span>
          <a class="sub mono" data-fit-allow-break href=${feed.url} target="_blank" rel="noopener noreferrer">${feed.url}</a>
        </li>`)}</ul>
        <div class="actions"><button class="button action" type="button" onClick=${() => setAdding(true)}>${t('app-add-a-file-host-for')}</button></div>
      </div>`}
      ${linked && linked.report && linked.report.truncated && html`<div class="notice" role="status">${linked.report.truncatedText}</div>`}
      ${linked && linked.folder && linked.folder.state === 'inferred' && linked.folder.new && html`<div class="notice" role="status">
        <strong>${t('app-studio-found-the-public-address', { name: linked.connector.name })}</strong>
        <span class="mono" data-fit-allow-break>${linked.folder.url}</span>
      </div>`}
      ${linked && linked.folder && linked.folder.state === 'different' && html`<div class="notice" role="status">
        <strong>${t('app-the-feeds-give-different-addresses', { name: linked.connector.name })}</strong>
        ${t('app-studio-did-not-set-a-public-address')}
      </div>`}
      ${pageSequence('hosts').map((section) => sections[section.id]())}
    </section>
  </div>`;
}

// The Settings page (ADR 0376 items 61 to 70, ADR 0166 items 1 to 5). It
// shows the tabs of `settingsTabs`, and the panels of the open tab. The open
// tab is part of the view, so Back and Forward go between tabs. The page
// opens on General.
function SettingsPage({ view, go, version }) {
  const [draft, setDraft] = useState(() => makeSettingsDraft({}));
  // The draft of the last change. Two changes in one event use it, so that
  // the second change does not lose the first.
  const latest = useRef(null);
  latest.current = draft;
  const [revision, setRevision] = useState(0);
  const [saving, setSaving] = useState(false);
  const [saveErrors, setSaveErrors] = useState({});
  const draftView = settingsDraftView(draft);
  // Undo and Redo set the draft of the step (ADR 0227 item 5).
  const step = (state) => { if (state) { latest.current = state; setDraft(state); setSaveErrors({}); } };
  const undo = () => step(settingsHistory.undo(latest.current));
  const redo = () => step(settingsHistory.redo(latest.current));
  useUndoKeys(undo, redo);
  useEffect(() => {
    if (draft.values.scale === undefined) return;
    document.documentElement.dataset.uiScale = draft.values.scale;
    measureWindowUnits();
  }, [draft.values.scale]);
  const record = (key, saved, value) => {
    setSaveErrors((old) => { const next = { ...old }; delete next[key]; return next; });
    const old = latest.current;
    const seeded = Object.prototype.hasOwnProperty.call(old.saved, key) ? old : { ...old, saved: { ...old.saved, [key]: saved }, values: { ...old.values, [key]: saved } };
    settingsHistory.record(seeded, key, Date.now());
    latest.current = changeSetting(seeded, key, value);
    setDraft(latest.current);
  };
  const leave = async (target) => {
    const tabOnly = target && target.name === 'settings' && view.name === 'settings' && target.tab !== view.tab;
    if (!asksSettingsLeave(draft, tabOnly ? 'tab' : 'page')) return true;
    const allowed = await askConfirm(CONFIRMS.leavePerson(t('app-your-settings-changes-are-not')));
    if (allowed) settingsHistory.clear();
    if (allowed && Object.hasOwn(draft.saved, 'scale')) { document.documentElement.dataset.uiScale = draft.saved.scale; measureWindowUnits(); }
    return allowed;
  };
  useLeaveGuard(draftView.count > 0, leave);
  useEffect(() => {
    if (!draftView.count) return undefined;
    const warn = (event) => { event.preventDefault(); event.returnValue = ''; };
    addEventListener('beforeunload', warn);
    return () => removeEventListener('beforeunload', warn);
  }, [draftView.count]);
  const discard = () => {
    settingsHistory.clear();
    const next = discardSettings(draft);
    setDraft(next);
    setSaveErrors({});
    if (Object.hasOwn(next.saved, 'scale')) {
      document.documentElement.dataset.uiScale = next.saved.scale;
      measureWindowUnits();
    }
    setRevision((value) => value + 1);
  };
  const save = async () => {
    setSaving(true);
    try {
      const routes = {
        scale: async (value) => { localStorage.setItem(SCALE_KEY, value); },
        quietBar: async (value) => { storeQuietBar(value); },
        lock: (value) => api('/settings/lock', { method: 'PUT', body: { minutes: Number(value), start: draft.saved.start || 'ask' } }),
        start: (value) => api('/settings/lock', { method: 'PUT', body: { minutes: Number(draft.values.lock ?? draft.saved.lock), start: value } }),
        window: (value) => api('/window-close', { method: 'PUT', body: { on_close: value } }),
        outside: (value) => api('/settings/outside-check', { method: 'PUT', body: { enabled: value } }),
        nostr: (value) => api('/settings/nostr', { method: 'PUT', body: { search_relay: value.trim() } }),
        library: (max, min) => api('/library/limits', { method: 'PUT', body: { download_max_file_bytes: Math.round(Number(max) * 1024 * 1024), download_min_free_bytes: Math.round(Number(min) * 1024 * 1024) } }),
      };
      const result = await saveSettings(draft, routes);
      settingsHistory.clear();
      latest.current = draftAfterSave(latest.current, result.draft);
      setDraft(latest.current);
      setSaveErrors(errorsAfterSave(draft, latest.current, result.errors));
    } finally { setSaving(false); }
  };
  const panels = {
    scale: ScalePanel,
    lock: LockPanel,
    window: WindowPanel,
    account: AccountPanel,
    apps: ConnectedAppsPanel,
    nostr: NostrPanel,
    outside: OutsidePanel,
    version: VersionPanel,
    move: MovePanel,
    collections: CollectionsPanel,
    library: LibraryPanel,
    'unused-folders': UnusedFoldersPanel,
    files: FilesOnServerPanel,
  };
  const tabs = settingsTabs(assetMode());
  const current = tabs.some((tab) => tab.id === view.tab) ? view.tab : 'general';
  const openTab = (tab) => go({ ...view, tab });
  const sections = tabs.find((tab) => tab.id === current)?.sections || [];
  const changed = (key) => draftView.rows.includes(key);
  // The bar gives the first cause that turns Save off (ADR 0166 item 18).
  const barCause = draftView.pending.map((key) => draftView.causes[key]).find(Boolean);
  return html`<div>
    <${Bar}><span class="bar-title">${t('app-settings')}</span>
      <div class="draft-toolbar"><${UndoButtons} canUndo=${settingsHistory.canUndo} canRedo=${settingsHistory.canRedo} undo=${undo} redo=${redo} />
        <span class=${barCause ? 'draft-status error' : 'draft-status'} role="status">${barCause || draftView.status}</span>
        <button class="button discard" type="button" disabled=${draftView.discardDisabled || saving} onClick=${discard}>${t('app-discard')}</button>
        <button class="button primary" type="button" disabled=${draftView.saveDisabled || saving} onClick=${save}>${t('app-save')}</button></div>
<//>
    <div class="settings-tabs"><${PageTabs} tabs=${tabs.map((tab) => ({ ...tab, count: draftView.rows.filter((key) => SETTING_TABS[key] === tab.id).length }))} current=${current} onSelect=${openTab} label=${t('app-settings-tabs')} /></div>
    <section class="section settings-content">
      ${sections.map((section) => {
        const Panel = panels[section.id];
        return html`<${Panel} key=${`${section.id}-${revision}`} draft=${record} draftState=${draft} changed=${changed} causes=${{ ...draftView.causes, ...saveErrors }} version=${version} />`;
      })}
    </section>
  </div>`;
}

// The Undo button of one setting (ADR 0301 item 10).
function SettingsUndo({ pending, label, target, onUndo }) {
  if (!pending) return null;
  const button = changedFieldButton(label, target);
  return html`<button class="button quiet icon-button changed-label" type="button" aria-label=${button.name}
    aria-description=${button.description} title=${button.tooltip} onClick=${() => {
      onUndo();
      document.getElementById(button.target)?.focus();
    }}><${Icon} name="return" /></button>`;
}

// The sheet of an add form or an import flow. `open` gives its type or flow.
// The title of a make form follows its type and role (ADR 0164 item 7).
function AddFeedSheet({ open, title, connectors, feeds, found, setFound, start, onAdded, onConnect, onClose }) {
  const ref = useSheet(open !== null);
  const [held, hold] = useHold(ref);
  const connect = () => { ref.current?.close(); onConnect(); };
  const makeType = ['album', 'publisher', 'show', 'playlist', 'podcast'].includes(open) ? open : null;
  // The type and the role of the open form. A value of an earlier row is not used.
  const [kind, setKind] = useState(null);
  const startParent = makeType === 'album' ? parentCard(feeds, (start || {}).publisher_id) : null;
  const now = kind && kind.open === open ? kind : { type: makeType, role: (start || {}).role, parent: startParent && startParent.title };
  const [importMode, setImportMode] = useState(null);
  const shownTitle = makeType ? makeTitle(now.type, now.role, now.parent, importMode) : title;
  let body = null;
  if (makeType && connectors.length === 0) {
    body = html`<div class="form"><p class="hint">${t('app-connect-a-file-host-to')}</p>
      <div class="actions"><button class="button action" type="button" disabled=${held} onClick=${connect}>${t('app-connect-a-file-host')}</button></div></div>`;
  } else if (makeType) {
    body = html`<${MakeFeedForm} held=${held} hold=${hold} key=${open} connectors=${connectors} feeds=${feeds} startType=${makeType} start=${start}
      onAdded=${onAdded} onConnect=${connect} onKind=${(k) => setKind({ ...k, open })}
      importMode=${importMode} onImport=${setImportMode} />`;
  } else if (open === 'find') {
    body = found
      ? html`<${FoundFeeds} held=${held} hold=${hold} found=${found} onConnect=${connect} onAdded=${(result) => onAdded(result.added[0])} />
        <div class="actions"><button class="button link" type="button" onClick=${() => setFound(null)}>${t('app-search-again')}</button></div>`
      : html`<${FindFeeds} onFound=${setFound} />`;
  } else if (open === 'folder') {
    body = html`<${AddFeedForm} hold=${hold} connectors=${connectors} onAdded=${onAdded} />`;
  } else if (open === 'msp') {
    body = html`<${MspImport} held=${held} hold=${hold} onAdded=${(result) => onAdded(result.added[0])} />`;
  }
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="add-feed-title" onClose=${() => { setImportMode(null); onClose(); }}>
    <header>
      <h2 id="add-feed-title">${shownTitle}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body">${body}</div>
  </dialog>`;
}

// ---- Wallets and change sets (ADR 0207, ADR 0203) ----

// A checkbox row of a feed, with its title and its places (ADR 0207 item 10).
export function FeedCheckRow({ title, text, lines, checked, onChange }) {
  const shown = lines || (text ? [text] : []);
  return html`<label class="link-row use-row"><input type="checkbox" checked=${checked} onChange=${onChange} />
    <span class="text"><span class="label">${title}</span>${shown.map((line) => html`<span class="summary">${line}</span>`)}</span></label>`;
}

// Write the diff that Review examined for this feed (ADR 0369 item 22).
async function writeChangeSetFeed(feedId, diff, confirmGuidChange) {
  const toSign = eventsToSign(diff);
  const choice = await currentSignerChoice(toSign);
  const signedEvents = await signPlanned(toSign, choice, () => {});
  return api(`/feeds/${feedId}/write`, {
    method: 'POST', body: { diff_id: diff.id, signed_events: signedEvents, confirm_guid_change: confirmGuidChange },
  });
}

// The review of a change set and its write (ADR 0207 items 28 to 31).
// The event after an unlock. A page that keeps a state from a locked vault
// reads it again.
const UNLOCKED = 'studio-unlocked';

// A line with a payment address in it. The address can break inside a word
// (musicindex ADR 0065 R-FIT-3 item 3), and the other words cannot.
function addressInLine(line, address) {
  const at = address ? line.indexOf(address) : -1;
  if (at < 0) return line;
  return html`${line.slice(0, at)}<span class="mono" data-fit-allow-break>${address}</span>${line.slice(at + address.length)}`;
}

function ChangeSetPage({ id, go, onChanged, feeds, connectors, catalogUndo, returnView }) {
  const [set, setSet] = useState(null);
  const [known, setKnown] = useState([]);
  const [personName, setPersonName] = useState('');
  const [statuses, setStatuses] = useState({});
  const [openId, setOpenId] = useState(null);
  const [diffs, setDiffs] = useState({});
  const diffRequests = useRef(new Map());
  const [remote, setRemote] = useState(null);
  const [connecting, setConnecting] = useState(false);
  const hasNip07 = !!window.nostr;
  const loadRemote = () => api('/signer').then(setRemote, () => setRemote({ state: 'none', pubkey: null }));
  useEffect(() => { if (!hasNip07) loadRemote(); }, [id]);
  const connected = () => { setConnecting(false); if (!hasNip07) loadRemote(); };
  const [proposalAnswer, setProposalAnswer] = useState(null);
  const [guidTexts, setGuidTexts] = useState({});
  const [writing, setWriting] = useState(false);
  const [manualUpload, setManualUpload] = useState(null);
  const [folderUploads, setFolderUploads] = useState([]);
  const [addressMoves, setAddressMoves] = useState({});
  const { busy, error, run } = useAction();
  useEffect(() => {
    setAddressMoves({});
    run(async () => {
      const loaded = await api(`/change-sets/${id}`);
      setSet(loaded);
      setStatuses(initialStatuses(loaded));
      setOpenId(firstOpenId(loaded));
      setKnown(await api('/recipients'));
      await loadProposals(writableIds(loaded));
      setReviewTick((n) => n + 1);
      // Each diff is read at the start, so that a GUID change shows before the write (ADR 0249 item 3).
      writableIds(loaded).forEach((feedId) => loadDiff(feedId));
      if (loaded.person_id != null) {
        const person = await api(`/people/${loaded.person_id}`).catch(() => null);
        setPersonName(person ? person.name : '');
      }
    });
  }, [id]);
  // The server marks each feed `vault_locked` while the vault is locked.
  // After an unlock, the page reads the change set again, so that the cause
  // goes away and the feeds can be written.
  useEffect(() => {
    const again = async (event) => {
      if (event.detail?.closedChangeSet === id) {
        go({ name: 'overview' }, { replace: true });
        return;
      }
      return api(`/change-sets/${id}`).then(async (loaded) => {
        setSet(loaded);
        setStatuses((before) => refreshedStatuses(before, loaded));
        setDiffs({});
        await loadProposals(writableIds(loaded));
        setReviewTick((n) => n + 1);
        writableIds(loaded).forEach((feedId) => loadDiff(feedId));
      }, (error) => { if (error.status === 404) go({ name: 'overview' }, { replace: true }); });
    };
    window.addEventListener(UNLOCKED, again);
    window.addEventListener(UNDO_COMPLETE, again);
    return () => {
      window.removeEventListener(UNLOCKED, again);
      window.removeEventListener(UNDO_COMPLETE, again);
    };
  }, [id]);
  // A feed opens its diff in a closed entry. One entry is open at a time.
  const loadDiff = async (feedId) => {
    const request = {};
    diffRequests.current.set(feedId, request);
    setDiffs((all) => ({ ...all, [feedId]: { loading: true } }));
    const answer = await api(`/feeds/${feedId}/diff`).then((diff) => ({ diff }), (error) => ({ error }));
    if (diffRequests.current.get(feedId) === request) setDiffs((all) => ({ ...all, [feedId]: answer }));
  };
  const loadProposals = async (feedIds) => {
    const answer = await api('/people/proposals', { method: 'POST', body: { feed_ids: feedIds } }).catch(() => ({ people: [] }));
    setProposalAnswer(answer);
  };
  const toggle = (feedId, isOpen) => {
    setOpenId((current) => (isOpen ? feedId : current === feedId ? null : current));
    if (isOpen && !diffs[feedId]) loadDiff(feedId);
  };
  const catalog = catalogReview(set);
  const catalogRow = (row) => html`<div class="link-row static" key=${row.id}><span class="text">
    <span class="label">${row.title}</span>${row.placeChanges.map((change) => html`<span class="summary">${change}</span>`)}
  </span></div>`;
  const order = set ? writableIds(set) : [];
  const reviewRows = order.filter((feedId) => statuses[feedId]?.state !== 'written')
    .map((id) => ({ id, diff: diffs[id]?.diff }));
  const checkToken = reviewCheckToken(reviewRows);
  const toSign = changeSetEventsToSign(order, diffs, statuses);
  const choice = signerChoice({ hasNip07, remote, events: toSign });
  const { needed: needsSigner, label: signerLabel } = signerNeed({ hasNip07, remote, events: toSign });
  // The address panel and the People panel of the review (ADR 0245 items 5
  // to 7 and 11 to 13). A change of `reviewTick` reads the findings again.
  const [reviewTick, setReviewTick] = useState(0);
  const [correcting, setCorrecting] = useState(null);
  const titleOfFeed = (feedId) => ((set && set.feeds.find((f) => f.feed_id === feedId)) || {}).title || t('app-untitled-feed');
  const manualHostFor = (feedId) => {
    const owner = (feeds || []).find((feed) => feed.id === feedId);
    return (connectors || []).find((connector) => connector.id === owner?.connector_id && connector.kind === 'manual');
  };
  // Each upload has its own result. A late answer of an earlier upload does
  // not end the sheet of the next feed.
  const endUpload = (upload) => setManualUpload((shown) => (shown === upload ? null : shown));
  const openManualUpload = async (feedId) => {
    const host = manualHostFor(feedId);
    if (uploadBlocked(feedId)) return;
    setManualUpload({ feedId, diff: diffs[feedId].diff, hostName: host?.name || t('app-file-host-fallback'), batch: false });
  };
  const findings = useReviewFindings({
    rows: reviewRows, active: set !== null, onOldDiff: () => readAgain(),
    token: checkToken === null ? null : JSON.stringify([checkToken, reviewTick]), titleOf: titleOfFeed,
  });
  // After a repair or a correction, the drafts are not the same, so the
  // diffs are read again (ADR 0245 items 6 and 12).
  const readAgain = async () => {
    setReviewTick((n) => n + 1);
    await Promise.all([loadProposals(order), ...order.map(loadDiff)]);
  };
  // The planned announcements are a part of each diff ID (ADR 0327 item 26).
  const announce = useAnnounceChoice(readAgain);
  const repairShortAddresses = () => findings.act(async () => {
    try {
      await repairAddresses(findings.address, (feedId, body) => api(`/feeds/${feedId}/check/repair`, { method: 'POST', body }));
    } finally {
      await readAgain();
    }
  });
  const useAllPeople = (group) => findings.act(async () => {
    const used = await api(`/people/${group.personId}/proposals/use`, { method: 'POST', body: { feed_ids: order } });
    clearHistories(used.feeds || []);
    await readAgain();
  });
  const pending = Object.values(statuses).filter((s) => s.state === 'waiting' || s.state === 'failed').length;
  const writeAll = async () => {
    if (writeBlocked) return;
    setWriting(true);
    const older = reviewRows.filter(({ diff }) => diff.newer_writer === true).map(({ id }) => id);
    if (older.length > 0 && !await askConfirm(CONFIRMS.olderStudioChangeSet(older.map(titleOfFeed)))) {
      setWriting(false);
      return;
    }
    let current = retryStatuses(statuses);
    setStatuses(current);
    const next = () => nextToWrite(current, set.write_order.filter((id) => !requiredWritePending(set, current, id)));
    const writtenFolders = [];
    for (let feedId = next(); feedId !== null; feedId = next()) {
      current = startWrite(current, feedId);
      setStatuses(current);
      let failure = null;
      try {
        const host = manualHostFor(feedId);
        const diff = diffs[feedId].diff;
        if (host?.kind === 'manual') {
          const uploaded = await new Promise((resolve, reject) => {
            setManualUpload({ feedId, diff, hostName: host.name, batch: true, resolve, reject });
          });
          if (!uploaded) throw pageError(t('app-upload-by-hand-was-not'), 'upload_not_completed');
        } else {
          const written = await writeChangeSetFeed(feedId, diff, guidText(guidTexts, feedId, diff.guid_change));
          if (diff.folder_upload) writtenFolders.push(feedId);
          if (written.host_address_move) {
            setAddressMoves((before) => ({ ...before, [feedId]: written.host_address_move }));
          }
        }
        window.dispatchEvent(new CustomEvent(OUTSIDE_RECHECK, { detail: { id: feedId } }));
        window.dispatchEvent(new Event(ANNOUNCE_RELOAD));
      } catch (e) {
        if (e.code === 'conflict') mergeIsNecessary(feedId, (feeds || []).find((feed) => feed.id === feedId));
        failure = e.code === 'upload_not_completed' ? { text: e.text, details: null } : writeFailParts(e, signErrorText(e.code));
        if (['plan_expired', 'diff_not_approved', 'bad_address'].includes(e.code)) await loadDiff(feedId);
      }
      current = finishWrite(current, feedId, failure?.text || null, failure?.details || null, failure?.conflict || null);
      setStatuses(current);
    }
    setWriting(false);
    if (writtenFolders.length) setFolderUploads(writtenFolders);
    await onChanged();
    setSet(await setAfterWrite(set, () => api(`/change-sets/${id}`)));
  };
  const discard = async () => {
    if (hasWrittenFeed(set, statuses) && !await askConfirm(CONFIRMS.discardChanges())) return;
    run(async () => {
      await api(`/change-sets/${id}`, { method: 'DELETE' });
      const refreshed = await onChanged();
      go(afterDiscard(set, refreshed?.feeds || feeds, returnView), { replace: true });
    });
  };
  const notFound = error && error.status === 404;
  const pendingWrite = set !== null && Object.entries(statuses).some(([feedId, status]) =>
    ['waiting', 'failed'].includes(status.state) && !requiredWritePending(set, statuses, Number(feedId)));
  const addressBlocked = Boolean(findings.address);
  // The incorrect values of each feed that waits for its write (ADR 0369
  // item 41).
  const badValues = new Map(reviewRows.map((row) => [
    row.id, badValuesView((feeds || []).find((feed) => feed.id === row.id) || { id: row.id }, row.diff, findings.address),
  ]));
  const checksBlocked = writing || busy || announce.busy || [...badValues.values()].some(Boolean) || !findings.ready || findings.acting || addressBlocked;
  const writeBlocked = checksBlocked || reviewGuidBlocked(reviewRows, guidTexts) || needsSigner || !pendingWrite;
  // An upload by hand of one feed needs no signer and no confirmation of a
  // different feed.
  const uploadBlocked = (feedId) => checksBlocked || requiredWritePending(set, statuses, feedId) || !diffs[feedId]?.diff
    || reviewGuidBlocked(reviewRows.filter((row) => row.id === feedId), guidTexts);
  const folderReview = folderWriteReview((set?.write_order || []).filter((id) => ['waiting', 'failed', 'writing'].includes(statuses[id]?.state)).map((feedId) => ({ id: feedId, diff: diffs[feedId]?.diff })));
  const controls = set && set.open !== false && html`<div class="draft-toolbar"><button class="button destructive" type="button" disabled=${writing || busy} onClick=${discard}>${t('app-discard')}</button>
      ${(pendingWrite || catalog) && html`<button class="button primary" type="button" disabled=${writeBlocked} onClick=${writeAll}>
        ${writing ? t('app-writing') : catalog ? t('app-write') : folderReview.rows.length ? folderReview.button : writeLabel(pending)}</button>`}</div>`;
  return html`<div><${Bar}><span class="bar-title">${t('app-review-the-changes')}</span>
    ${catalog && catalogUndo?.canUndo && html`<${UndoButtons} hideRedo=${true} canUndo=${catalogUndo.canUndo} canRedo=${false} undo=${catalogUndo.undo} redo=${() => {}} />`}
    ${!catalog && controls}<//><section class="section">
    ${notFound
      ? html`<div class="notice" role="status"><strong>${t('app-studio-did-not-find-these')}</strong>${t('app-it-is-written-or-discarded')}
          <div class="actions"><button class="button" type="button" onClick=${() => go({ name: 'people' })}>${t('app-open-people')}</button></div></div>`
      : html`<${ErrorNotice} error=${error} />`}
    ${set === null && !error && html`<p class="empty" role="status">${t('app-loading-the-changes')}</p>`}
    ${set && html`<header class="recipient-head"><h1>${changeTitle(set.operation)}</h1>
      <p class="hint">${set.person_id != null ? changeLine(set, personName) : addressInLine(operationLine(set.operation, nameOf(known, set.recipient)), set.operation && set.operation.address)}</p></header>
      ${catalog && html`<section class="page-section"><h2>${catalog.title}</h2><div class="group rows">
        ${catalog.rows.map((row) => html`<div key=${row.id}>${catalogRow(row)}
          ${row.releases.length > 0 && html`<details class="disclosure">
            <summary class="link-row"><span class="text"><span class="label">${row.foldTitle}</span></span></summary>
            <div class="group rows">${row.releases.map(catalogRow)}</div>
          </details>`}
        </div>`)}
      </div></section>`}
      <${ReviewPanels} findings=${findings} feeds=${feeds} busy=${busy || writing} proposals=${proposalAnswer} onUseAll=${useAllPeople} onRepair=${repairShortAddresses}
        onUse=${(group) => setCorrecting({ personId: group.personId, feedIds: group.feedIds })} />
      <${AnnounceChoice} choice=${announce} writing=${writing} folder=${folderReview.rows.length > 0} />
      ${folderReview.rows.length > 0 && html`<section class="group rows"><p class="hint">${folderReview.text}</p>
        ${folderReview.rows.map((row) => html`<div class="change-row" key=${row.id}><span class="title">${row.label}</span>
          <span class="sub" data-fit-allow-break>${breakableText(row.path)}</span></div>`)}</section>`}
      <section class="page-section"><h2>${catalog ? catalog.feedsTitle : t('app-feeds-2')}</h2><div class="group">${set.feeds.map((feed) => {
        const outcome = outcomeText(feed.outcome, set.operation, feed.medium);
        const blocked = blockedText(feed.blocked);
        const status = statuses[feed.feed_id];
        const cause = [blocked, statusError(status)].filter(Boolean);
        const summary = html`<span class="text"><span class="label">${feed.title || t('app-untitled-feed')}</span>
            <span class="summary">${outcome.text}</span>
            ${cause.map((text) => html`<span class="summary field-error">${breakableText(text)}</span>`)}
            ${status?.conflict && conflictNotice(status.conflict).times.map((line) => html`<span class="summary" key=${line}>${line}</span>`)}</span>
          ${status && html`<span class=${`status ${status.state}`} role="status">${statusText(status)}</span>`}`;
        if (!outcome.changed) return html`<div key=${feed.feed_id} class="link-row static">${summary}</div>`;
        const shown = diffs[feed.feed_id];
        const guidChange = shown?.diff?.guid_change;
        return [html`<details key=${feed.feed_id} class="disclosure" open=${openId === feed.feed_id}
          onToggle=${(e) => toggle(feed.feed_id, e.currentTarget.open)}>
          <summary class="link-row">${summary}</summary>
          <div class="change-diff">
            ${(!shown || shown.loading) && html`<p class="hint" role="status">${t('app-loading-the-changes')}</p>`}
            ${shown && shown.error && html`<${ErrorNotice} error=${shown.error} onRetry=${() => loadDiff(feed.feed_id)} />`}
            ${shown?.diff?.link_check?.refusal?.condition === 'index_guid' && html`<${LinkRefusal} refusal=${shown.diff.link_check.refusal} />`}
            ${shown && shown.diff && shown.diff.index_unread && html`<p class="notice" role="status">${t('app-studio-could-not-ask-music')}</p>`}
            <${GuidChangePanel} change=${guidChange} id=${`guid-confirm-${feed.feed_id}`}
              text=${guidText(guidTexts, feed.feed_id, guidChange)} busy=${writing || busy}
              onText=${(text) => setGuidTexts((before) => ({ ...before, [guidTextKey(feed.feed_id, guidChange)]: text }))}
              onKeep=${() => run(async () => {
                await api(`/feeds/${feed.feed_id}/keep-known-guid`, { method: 'POST' });
                setGuidTexts((before) => ({ ...before, [guidTextKey(feed.feed_id, guidChange)]: '' }));
                await readAgain();
              })} />
            <${HostAddressReview} movement=${addressMoves[feed.feed_id] ? null : shown?.diff?.host_address_move} feedId=${feed.feed_id} busy=${writing || busy} />
            ${shown && shown.diff && (shown.diff.changed
              ? html`<${DiffView} diff=${shown.diff} fullFile=${feed.new_person_feed} />`
              : html`<p class="hint">${t('app-the-draft-is-the-same')}</p>`)}
            ${shown?.diff && html`<${HostOperations} diff=${shown.diff} connectors=${connectors || []}
              fromConnectorId=${(feeds || []).find((item) => item.id === feed.feed_id)?.connector_id} />`}
          </div>
        </details>`, addressMoves[feed.feed_id] && html`<${HostAddressReview} key=${`address-move-${feed.feed_id}`} movement=${addressMoves[feed.feed_id]}
          feedId=${feed.feed_id} completed busy=${writing || busy} />`,
        status?.details && html`<details class="disclosure write-details" key=${`details-${feed.feed_id}`}><summary class="link-row"><span class="summary">${t('app-details')}</span></summary><p data-fit-allow-break>${status.details}</p></details>`, status?.conflict && html`<div class="actions" key=${`merge-${feed.feed_id}`}>
          <button class="button" type="button" data-fit-allow-break disabled=${writing}
            onClick=${() => go(conflictFeedView((feeds || []).find((item) => item.id === feed.feed_id), { pageId: feed.feed_id, details: status.conflict }))}>${t('app-open-name', { name: feed.title || t('app-untitled-feed') })}</button></div>`, manualHostFor(feed.feed_id) && html`<div class="actions" key=${`manual-${feed.feed_id}`}>
          <button class="button primary" type="button" disabled=${uploadBlocked(feed.feed_id) || status?.state === 'written'
            || pendingWriteDependencies(feed.follows, statuses)}
            onClick=${() => run(async () => openManualUpload(feed.feed_id))}>${t('app-upload-it-yourself')}</button></div>`,
        html`<${IndexWarning} key=${`warning-${feed.feed_id}`} reason=${shown?.diff ? shown.diff.index_warning : feed.index_warning} title=${feed.title} />`,
        html`<${InvalidValues} key=${`invalid-${feed.feed_id}`} view=${badValues.get(feed.feed_id)} busy=${writing || busy} onOpen=${go} />`];
      })}</div></section>
      ${catalog && controls}
      ${needsSigner && choice.kind !== 'loading' && html`
        <p class="hint" role="status">${signSummary(toSign.length)}</p>
        ${choice.kind === 'differs' && html`<div class="notice error" role="alert"><strong>${signErrorText('signer_key_differs')}</strong></div>`}
        ${connecting
          ? html`<${SignerConnect} onConnected=${connected} onCancel=${() => setConnecting(false)} />`
          : html`<div class="actions"><button class="button action" type="button" disabled=${writing || busy}
              onClick=${() => setConnecting(true)}>${signerLabel}</button></div>`}
      `}
      ${addressBlocked && html`<p class="hint" role="status">${findings.address.write}</p>`}
      <${ReviewCorrectSheet} target=${correcting} feeds=${feeds} onApplied=${() => findings.act(readAgain)} onClose=${() => setCorrecting(null)} />
      ${manualUpload && html`<${ManualUploadSheet} feedId=${manualUpload.feedId} key=${manualUpload.feedId} hostName=${manualUpload.hostName} diff=${manualUpload.diff} guidTexts=${guidTexts}
        feeds=${feeds} onOpen=${go} open=${true} onClose=${() => { endUpload(manualUpload); manualUpload.resolve?.(false); }}
        onReview=${async () => { await loadDiff(manualUpload.feedId); }}
        onConflict=${(problem) => {
          endUpload(manualUpload);
          if (manualUpload.batch) { manualUpload.reject(problem); return; }
          mergeIsNecessary(manualUpload.feedId, (feeds || []).find((feed) => feed.id === manualUpload.feedId));
          const { text, details, conflict } = writeFailParts(problem, null);
          setStatuses((before) => finishWrite(before, manualUpload.feedId, text, details, conflict));
        }}
        onWritten=${async () => {
          window.dispatchEvent(new CustomEvent(OUTSIDE_RECHECK, { detail: { id: manualUpload.feedId } }));
          window.dispatchEvent(new Event(ANNOUNCE_RELOAD));
          if (!manualUpload.batch) {
            setStatuses((before) => finishWrite(before, manualUpload.feedId, null));
            await onChanged();
            setSet(await setAfterWrite(set, () => api(`/change-sets/${id}`)));
          }
          endUpload(manualUpload);
          manualUpload.resolve?.(true);
        }} />`}`}
  </section>
    ${folderUploads.length > 0 && html`<${ManualUploadSheet} feedId=${folderUploads[0]} feedIds=${folderUploads}
      hostName=${connectors.find((host) => host.id === feeds.find((feed) => feed.id === folderUploads[0])?.connector_id)?.name || t('app-file-host-fallback')}
      open afterWrite onClose=${() => setFolderUploads([])} onWritten=${() => setFolderUploads([])} />`}
  </div>`;
}

// The left panel (ADR 0318 items 1, 6 and 7). It shows the destinations, or
// the outline of the open feed, and file hosts, Settings and Lock Studio at the
// bottom. `panel` is the value of `leftPanel()`. Only the scroll area scrolls,
// so that the brand and the footer stay in view (visual check of task 022).
// At 760 px or less the left panel is not shown: its content is the root
// page and the outline page of the stack (ADR 0318 item 13, musicindex ADR
// 0080 R-SHELL-2).
function LeftPanel({ panel, draft, changedFeeds, go, showReleases, onAdding, onImporting, onAddFeedRow, onLock, collections }) {
  if (panel.kind === 'destinations') {
    return html`<header><${Brand} /><${ThemeToggle} /></header>
      <div class="sidebar-scroll">${destinationRows(panel.top, go)}</div>
      <${LeftPanelFooter} panel=${panel} go=${go} onLock=${onLock} collections=${collections} />`;
  }
  return html`<header><${Brand} /><${ThemeToggle} /></header>
    <div class="sidebar-scroll">
      <${Outline} panel=${panel} draft=${draft} changedFeeds=${changedFeeds} go=${go} showReleases=${showReleases}
        onAdding=${onAdding} onImporting=${onImporting} onAddFeedRow=${onAddFeedRow} />
    </div>
    <${LeftPanelFooter} panel=${panel} go=${go} onLock=${onLock} collections=${collections} />`;
}

// The current row of a list gets aria-current.
const currentAttr = (item) => (item.current ? 'page' : undefined);

// The page above a tree row: the second last ID of its key, or null for a top
// row (ADR 0254 item 28).
const aboveOf = (key) => {
  const path = String(key).split('/');
  return path.length > 1 ? Number(path[path.length - 2]) : null;
};

// Only a Catalog drag can use these drop handlers.
function catalogDropHandlers(drag, key, selected) {
  return {
    onDragOver: (event) => {
      event.preventDefault();
      event.stopPropagation();
      event.dataTransfer.dropEffect = 'move';
      drag.setOver(key);
    },
    onDragLeave: (event) => {
      if (!event.currentTarget.contains(event.relatedTarget)) drag.setOver(null);
    },
    onDrop: (event) => {
      event.preventDefault();
      event.stopPropagation();
      drag.drop(selected);
    },
  };
}

// The top area exists only during a desktop Catalog drag (ADR 0254 item 38).
function CatalogDropTop() {
  const drag = useContext(CatalogDragContext);
  const { feeds } = useContext(OutsideContext);
  if (!drag?.page || !topDropChanges(drag.page, feeds)) return null;
  return html`<div class=${`catalog-drop-top${drag.over === 'top' ? ' catalog-drop-over' : ''}`}
    ...${catalogDropHandlers(drag, 'top', null)}>${t('app-drop-here-no-label-and')}</div>`;
}

// One destination row. A row below Releases shows the state mark of the
// feeds that it covers, between the name and the count (ADR 0259 items 14 to 17).
// A tree row of a feed shows the open button before its title when rows are
// below it, the second line, and the button "More" at its end (ADR 0254 items
// 5 to 8). Each depth adds 16 px. A row with no open button keeps its space,
// so the titles of one depth line up. The buttons are not inside the row
// button.
function DestinationRow({ item, open, go }) {
  const { feeds } = useContext(OutsideContext);
  const onToggle = useContext(CatalogContext);
  const drag = useContext(CatalogDragContext);
  const set = item.group === undefined ? [] : panelSet(feeds, item.group);
  const mark = useStateMark(set);
  const click = useOpenAndCheck(set, mark, () => open(item));
  // The pencil mark of a page is a menu that names each page with changes
  // not written, and each entry opens that page (finding 113).
  const pendingMenu = item.group !== undefined && mark?.kind === 'pending';
  // A playlist row below a curator has no count (ADR 0263 item 10).
  const releases = item.group === undefined ? ''
    : item.typeLabel ? `${item.label}, ${item.typeLabel}`
      : `${item.label}, ${item.countLabel || item.countText || t('shell-count-releases', { count: item.count })}`;
  const subLines = [item.also, item.typeLabel, item.key !== undefined ? item.countLabel : null].filter(Boolean);
  const row = (handle = null) => html`<button class="row" type="button" aria-current=${currentAttr(item)}
    aria-label=${item.group === undefined ? undefined : (mark ? `${releases}, ${mark.text}` : releases)}
    onClick=${click}>
    ${item.icon && html`<${Icon} name=${item.icon} />`}
    ${handle}
    ${item.group !== undefined && (item.art
      ? html`<${FeedArt} art=${item.art} glow=${item.glow} dot=${item.dot} />`
      : html`<span class="art-space" aria-hidden="true"></span>`)}
    <span class="row-label">${item.label}${subLines.map((line) => html`<span class="sub" title=${line === item.countLabel ? item.countLabel : undefined}>${line}</span>`)}</span>
    ${!pendingMenu && html`<${StateMark} mark=${mark} />`}
    ${item.group !== undefined && item.count !== null && item.key === undefined && html`<span class="count" aria-hidden="true">${item.countText ?? item.count}</span>`}
  </button>`;
  if (item.group === undefined) return row();
  const feed = item.key !== undefined;
  const page = feed ? (feeds || []).find((f) => f.id === item.group) : null;
  const draggable = !!(page && !drag.narrow && !drag.busy && pageActions(page, feeds).length);
  const target = feed && drag.targets.find((target) => target.id === item.group);
  // The row menu starts with Open and ends with retirement (ADR 0349).
  const rowMenu = feed ? catalogRowMenu(page || {}, feeds) : [];
  // A row that can move has a drag handle on its left side, and the drag
  // starts only from the handle (operator choice of 2026-11-25). The menu
  // "More" gives the same changes to the keyboard (ADR 0254 item 39).
  const handle = feed && !drag.narrow && html`<span class=${`drag-handle${draggable ? '' : ' drag-handle-space'}`} aria-hidden="true"
    draggable=${draggable ? 'true' : undefined} title=${draggable ? t('app-drag-name', { name: item.label }) : undefined}
    onClick=${(event) => event.stopPropagation()}
    onDragStart=${(event) => {
      if (!draggable) { event.preventDefault(); return; }
      event.stopPropagation();
      event.dataTransfer.effectAllowed = 'move';
      event.dataTransfer.setData('application/x-studio-catalog-page', String(page.id));
      // WebKit stops the drag when the page changes during dragstart. The
      // drag state thus starts in the next task.
      const start = { page, key: item.key, above: aboveOf(item.key) };
      setTimeout(() => drag.start(start), 0);
    }}
    onDragEnd=${drag.end}>${draggable && html`<${Icon} name="grip" />`}</span>`;
  return html`<div class=${`tree-row${feed ? ' panel-row-with-menu' : ''}${drag.page && drag.key === item.key ? ' catalog-dragging' : ''}${target ? ' catalog-drop-target' : ''}${target && drag.over === item.key ? ' catalog-drop-over' : ''}`}
    style=${`--depth:${item.depth || 0}`}
    ...${target ? catalogDropHandlers(drag, item.key, target.id) : {}}>
    ${item.expandable
      ? html`<button class="tree-toggle" type="button" aria-expanded=${item.open ? 'true' : 'false'}
        aria-label=${item.open ? t('app-close-name', { name: item.label }) : t('app-open-name', { name: item.label })} onClick=${() => onToggle(item.key)}><span aria-hidden="true">${item.open ? '▾' : '▸'}</span></button>`
      : html`<span class="tree-toggle" aria-hidden="true"></span>`}
    ${row(handle)}
    ${pendingMenu && html`<${MenuControl} className="state-mark-menu" buttonClassName="quiet icon-button state-mark changed" Icon=${Icon}
      buttonLabel=${html`<${Icon} name="pencil" />`} chevron=${false}
      accessibleName=${t('app-mark-in-name', { mark: mark.text, name: item.label })} menuLabel=${mark.text} heading=${mark.text}
      items=${notWrittenPages(set)} onSelect=${(entry) => go({ name: 'feed', id: entry.id })} />`}
    ${feed && html`<${CatalogRowMenu} item=${item} rowMenu=${rowMenu} open=${open} go=${go} above=${aboveOf(item.key)} />`}
  </div>`;
}

export function CatalogRowMenu({ item, rowMenu, open, go, above }) {
  const onPageAction = useContext(PageActionContext);
  return html`<${MenuControl} row=${true} Icon=${Icon} buttonLabel=${t('app-more')}
    accessibleName=${t('app-more-for', { name: item.label })} menuLabel=${t('app-more-for', { name: item.label })} items=${rowMenu}
    onSelect=${(entry) => {
      if (entry.id === 'open') { open(item, true); return; }
      if (entry.id === 'retire') {
        go({ name: 'feed', id: item.group, page: 'settings' });
        // The page of the feed can replace the heading when its draft loads.
        // Thus each new heading in the first two seconds gets the focus one time.
        let tries = 0;
        let focused = null;
        const focus = () => {
          const heading = document.getElementById('section-retire');
          if (heading && heading.dataset.feed === String(item.group) && heading !== focused) {
            focused = heading;
            heading.scrollIntoView({ block: 'center' });
            heading.focus();
          }
          if (tries++ < 40) setTimeout(focus, 50);
        };
        setTimeout(focus, 0);
        return;
      }
      onPageAction({ id: item.group, action: entry.id, above });
    }} />`;
}

// The destination rows: Releases, then the tree of the feeds with roles, then
// "No artist yet" and "Other feeds" (ADR 0072 item 1, ADR 0254 item 2). A row
// opens its destination when `opens` is true. A tree row opens the page of its
// feed.
function destinationRows(top, go) {
  const open = (item, force = false) => {
    if (!item.opens && !force) return;
    go(item.view || (item.group === undefined ? { name: item.id } : { name: 'releases', group: item.group }));
  };
  const row = (item) => html`<${DestinationRow} key=${item.id} item=${item} open=${open} go=${go} />`;
  const groups = top.filter((item) => item.group !== undefined);
  // The heading of a role is a level below the heading "Catalog".
  return html`${top.filter((item) => item.group === undefined).map(row)}
    ${groups.length > 0 && html`<section class="destination-group catalog-tree" aria-labelledby="catalog-heading">
      <h2 class="panel-heading" id="catalog-heading">${t('app-catalog')}</h2><${CatalogDropTop} />${groups.map((item) => html`
      ${item.heading && html`<h3 class="panel-heading">${item.heading}</h3>`}${row(item)}`)}</section>`}`;
}

// An add row of the outline of an open feed. It is a button, or a button
// with a menu.
function AddTreeRow({ item, attrs, onAdd }) {
  // A menu row is not a tree item: the arrow keys skip it, and Tab reaches
  // it. Its button has `aria-expanded`, and a tree item with no child rows
  // has none (musicindex ADR 0061 R-LISTKEY-2 item 1, ADR 0243 item 7).
  if (item.menu) return html`<div class="tree-add-menu"><${MenuControl} buttonClassName="row node add"
    buttonLabel=${html`<span class="num">+</span><span class="row-label">${item.label}</span>`} accessibleName=${item.label} menuLabel=${item.label}
    items=${item.menu} onSelect=${(entry) => onAdd(entry.action === 'gather'
      ? { ...item, gatherRole: entry.pageRole }
      : item)} /></div>`;
  return html`<button class="row node add" type="button" ...${attrs} onClick=${() => onAdd(item)}>
    <span class="num">+</span><span class="row-label">${item.label}</span></button>`;
}

// The outline of an open feed (ADR 0318 item 7): the cover, the title and the
// type label, then one row for each item. The left panel shows it at a wide
// width, and the outline page shows it at a narrow width. `showReleases` is
// given at a wide width only, where the item "Releases" is in the panel.
function Outline({ panel, draft, changedFeeds, go, showReleases, onAdding, onImporting, onAddFeedRow = () => {} }) {
  const [current, setCurrent] = useState(null);
  const { feeds } = useContext(OutsideContext);
  const feed = panel.feed;
  const feedMark = useStateMark(feeds.filter((item) => item.id === feed.id));
  // A click on the head box also checks the feed when its mark is "Not
  // checked" (task 210 item 2).
  const openHead = useOpenAndCheck(feeds.filter((item) => item.id === feed.id), feedMark,
    () => { if (!feed.first) go({ name: 'feed', id: feed.id, page: feed.page }); });
  const releases = panel.items.find((item) => item.id === 'catalog');
  const rest = panel.items.filter((item) => item.id !== 'catalog');
  // An add item with a menu is not a tree item (see AddTreeRow).
  const childRows = rest.filter((item) => !item.heading && !item.menu);
  const feedIndex = releases ? 1 : 0;
  const activeChild = childRows.findIndex((item) => item.current);
  const defaultCurrent = activeChild >= 0 ? feedIndex + 1 + activeChild : feedIndex;
  // A different feed can have fewer rows, so the current row stays in range.
  const currentIndex = current === null || current > feedIndex + childRows.length ? defaultCurrent : current;
  // A row with no child rows has no `aria-expanded` (musicindex ADR 0061
  // R-LISTKEY-2 item 1).
  const rowAttrs = (index, parent, kind = 'page') => ({
    role: 'treeitem', tabindex: index === currentIndex ? 0 : -1,
    'data-list-kind': kind, 'data-list-parent': parent === null ? undefined : String(parent),
  });
  let childIndex = feedIndex + 1;
  const hasBadAddress = (number) => draft.bad.some((b) => b.field.startsWith(`items/${number - 1}/`));
  // A feed opened from a level goes back to that level (ADR 0215 item 6).
  const up = () => (releases.target ? go(releases.target) : showReleases(feed.id));
  return html`<div role="tree" aria-label=${feed.label} onKeyDown=${(event) => onTreeKey(event, currentIndex, setCurrent)}>
    ${releases && html`<button class="row" type="button" ...${rowAttrs(0, null)} onClick=${up}><${Chevron} direction="back" />${releases.label}</button>`}
    <button class="outline-feed" type="button" ...${rowAttrs(feedIndex, null, 'tree')} aria-expanded="true" aria-current=${currentAttr(feed)}
      aria-label=${`${feed.label}${changedFeeds.has(feed.id) ? `, ${t('app-row-changes-in-the-library-folder')}` : ''}${feedMark ? `, ${feedMark.text}` : ''}`}
      onClick=${openHead}>
      <${ArtWithDot} dot=${feed.dot}><${ImageThumb} url=${feed.image} glow=${feed.glow} className="outline-cover" always /><//>
      <div class="text">
        <span class="title">${feed.title}${changedFeeds.has(feed.id) && html`<span class="change-mark"></span>`}</span>
        ${feed.typeLabel && html`<span class="sub">${feed.typeLabel}</span>`}
      </div>
      <${StateMark} mark=${feedMark} />
    </button>
    <ul class="tree" role="group">
      ${rest.map((item) => {
        if (item.heading) {
          return html`<li key=${item.id} class="tree-heading"><span class="label">${item.label}</span></li>`;
        }
        if (item.menu) return html`<li key=${item.id}><${AddTreeRow} item=${item} attrs=${{}} onAdd=${onAddFeedRow} /></li>`;
        if (item.action) {
          const open = () => {
            if (item.action === 'add-feed') { onAddFeedRow(item); return; }
            go({ name: 'feed', id: feed.id, page: 'album' });
            if (item.action === 'add-tracks') onImporting(true);
            else onAdding(item.action === 'add-live' ? 'live' : true);
          };
          const index = childIndex++;
          return html`<li key=${item.id}><button class="node add" type="button" ...${rowAttrs(index, feedIndex)} onClick=${open}>
            <span class="num">+</span><span class="label">${item.label}</span></button></li>`;
        }
        const open = () => go(item.target || {
          name: 'feed', id: feed.id, page: item.page,
          ...(item.track === undefined ? {} : { track: item.track }),
        });
        const numbered = item.number !== undefined;
        const index = childIndex++;
        const row = html`<button class="node" type="button" ...${rowAttrs(index, feedIndex)} aria-current=${currentAttr(item)} onClick=${open}>
          ${numbered && html`<span class="num">${item.number}</span>`}
          <span class="label">${item.label}</span>
          ${item.status && html`<span class="sub">${item.status}</span>`}
          ${numbered && hasBadAddress(item.number) && html`<span class="field-error">${t('app-address-not-correct')}</span>`}
        </button>`;
        return html`<li key=${item.id}>${row}</li>`;
      })}
    </ul></div>`;
}

// The footer actions follow ADR 0241 items 1 and 4, as well as the vault state.
function LeftPanelFooter({ panel, go, onLock, collections }) {
  const [switchOpen, setSwitchOpen] = useState(false);
  const { reload } = useContext(SessionContext) || {};
  const { busy, error, run } = useAction();
  const onSignOut = () => run(() => signOutSession(reload || (() => Promise.resolve())));
  return html`<footer>
    ${panelRows(panel.bottom, go, onLock, onSignOut, () => setSwitchOpen(true), busy)}
    <${ErrorNotice} error=${error} />
    <${SwitchCollectionSheet} open=${switchOpen} collections=${collections || []} go=${go}
      onClose=${() => setSwitchOpen(false)}
      onDone=${() => setSwitchOpen(false)} />
  </footer>`;
}

// The rows of the bottom of the panel: Lock or Unlock Studio, the collection
// mark and the plain destinations.
function panelRows(items, go, onLock, onSignOut, onSwitch, busy) {
  return html`${items.map((item) => (item.id === 'lock'
      ? html`<button class="row" type="button" onClick=${onLock}><${Icon} name=${item.icon} />${t('app-lock-studio')}</button>`
      : item.id === 'unlock'
      ? html`<button class="row" type="button" onClick=${() => { askUnlock(); }}><${Icon} name=${item.icon} />${t('app-unlock-studio')}</button>`
      : item.id === 'collection'
      // ADR 0242 item 2: the collection row opens the sheet "Switch Collection".
      ? html`<button class=${item.mark ? 'row collection-mark' : 'row'} type="button" onClick=${onSwitch}><${Icon} name=${item.icon} /><span class="row-label">${item.label}</span></button>`
      : item.id === 'signout'
      ? html`<button class="row" type="button" disabled=${busy} onClick=${onSignOut}><${Icon} name=${item.icon} />${item.label}</button>`
      : html`<button class="row" type="button" aria-current=${currentAttr(item)}
          onClick=${() => { if (item.opens ?? !item.current) go({ name: item.id }); }}><${Icon} name=${item.icon} /><span class="row-label">${item.label}</span>${item.count && html`<span class="count badge">${item.count}</span>`}</button>`))}`;
}

// ADR 0241 item 5: show one row for each collection in Settings order.
function SwitchCollectionSheet({ open, collections, go, onClose, onDone }) {
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  const cancelRef = useRef(null);
  const { busy, error, run } = useAction();
  const [opening, setOpening] = useState(false);
  const rows = switchCollectionRows(collections);
  useEffect(() => { if (open) cancelRef.current?.focus(); }, [open]);
  // The sheet stays open with the text of the section Collections while
  // Studio restarts (ADR 0241 item 6, ADR 0149 item 14).
  const choose = (folder) => run(() => hold(async () => {
    await openCollection(folder);
    setOpening(true);
  }));
  useEffect(() => {
    if (!open) { setOpening(false); return; }
    if (!opening) return;
    const timer = setTimeout(() => { if (ref.current?.open) onDone(); }, 10000);
    return () => clearTimeout(timer);
  }, [open, opening]);
  // ADR 0242 item 4: "Manage Collections…" opens Settings, tab Data, which
  // holds the section Collections.
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="switch-collection-title" onClose=${onClose}>
    <header>
      <h2 id="switch-collection-title">${t('app-switch-collection')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body">
      <div class="group rows collection-rows">
          ${rows.map((row) => html`<div class="link-row static" key=${row.folder}>
          <span class="text"><span class="label">${row.name}</span></span>
          ${row.open
            ? html`<span class="summary">${row.status}</span>`
            : html`<button class="button action" type="button" disabled=${busy || opening} onClick=${() => choose(row.folder)}>${t('app-open')}</button>`}
        </div>`)}
      </div>
      ${opening && html`<p class="hint" role="status">${openingText()}</p>`}
      <${ErrorNotice} error=${error} />
    </div>
    <footer>
      <button class="button link switch-manage" type="button" disabled=${held} onClick=${() => { ref.current.close(); go({ name: 'settings', tab: 'data' }); }}>${t('app-manage-collections')}</button>
      <button class="button" type="button" ref=${cancelRef} disabled=${held} onClick=${() => ref.current.close()}>${t('app-cancel')}</button>
    </footer>
  </dialog>`;
}

// ADR 0241 item 3: the narrow root page uses the same footer order.
// The page has no Back control (ADR 0226 items 7 and 8).
function RootPage({ panel, go, onLock, collections }) {
  return html`<div class="panel-page">
    <${Bar} back=${false}><span class="bar-title">Studio</span><//>
    <div class="stack-page">
      <header><${Brand} /><${ThemeToggle} /></header>
      ${destinationRows(panel.top, go)}
      <${LeftPanelFooter} panel=${panel} go=${go} onLock=${onLock} collections=${collections} />
    </div>
  </div>`;
}

// The outline page of a narrow window (ADR 0318 item 14). Its bar has the
// back control, the title of the feed and the draft toolbar of the feed.
function OutlinePage({ feed, panel, draft, changedFeeds, feeds, go, onAdding, onImporting, onAddFeedRow, onChanged, onListChanged, connectors }) {
  // A file host operation can change the draft XML. After it, the shell saves the
  // edits of the user and loads the draft again (ADR 0036 item 14).
  const opsChanged = async () => {
    if (await draft.flush()) await draft.load();
  };
  return html`<div class="panel-page">
    <${Bar}><span class="bar-title">${feed.title || t('app-untitled-feed')}</span>
      ${isEditable(feed) && html`<${DraftToolbar} key=${feed.id} feed=${feed} feedId=${feed.id} feedConnectorId=${feed.connector_id} draft=${draft}
        onWritten=${onChanged} connectors=${connectors} feeds=${feeds} onListChanged=${onListChanged} onOpenHosts=${() => go({ name: 'hosts' })} onOpsChanged=${opsChanged} onOpsCleared=${() => {}} go=${go} />`}
    <//>
    <section class="section outline-page">
      <${Outline} panel=${panel} draft=${draft} changedFeeds=${changedFeeds} go=${go} showReleases=${null}
        onAdding=${onAdding} onImporting=${onImporting} onAddFeedRow=${onAddFeedRow} />
    </section>
  </div>`;
}

// The sort menu of a list (musicindex ADR 0080 R-LIST-1, ADR 0043 R-LIST-6).
// Each sort has two entries: its usual direction, then its reversed direction
// (musicindex ADR 0054 R-LIST-13, ADR 0155). `onSort` gets the sort and direction.
export function SortMenu({ sorts, sort, reversed, onSort }) {
  const items = sortEntries(sorts).map((entry) => ({
    ...entry,
    role: 'menuitemradio',
    checked: entry.sort === sort && entry.reversed === reversed,
    mark: entry.sort === sort && entry.reversed === reversed ? '✓' : '',
  }));
  return html`<${MenuControl} buttonLabel=${sortLabel(sort, reversed)} menuLabel=${t('app-sort')} items=${items}
    onSelect=${(entry) => onSort(entry.sort, entry.reversed)} />`;
}

// The letter bar of "A to Z" (musicindex ADR 0080 R-LIST-1 item 2). A letter
// scrolls its first row into view. `idOf` gives the element ID of a row.
export function LetterBar({ letters, idOf }) {
  const show = (firstId) => {
    const row = document.getElementById(idOf(firstId));
    if (row) row.scrollIntoView({ block: 'start' });
  };
  return html`<nav class="letters" aria-label=${t('app-letters')}>
    ${letters.map((g) => html`<button class="button letter" type="button" onClick=${() => show(g.firstId)}>${g.letter}</button>`)}
  </nav>`;
}

// The list page of "No artist yet", "No curator yet" or "Other feeds" (ADR
// 0263 item 9a, musicindex ADR 0080 R-LIST-1). `marked` is the feed that the
// last Back selection left marked. The page has the sequence of Overview, the
// search and no sort.
function GroupPage({ feeds, allFeeds, connectors, marked, group, changedFeeds, onOpen, catalogUndo, onCatalogChanged, onConnect, onListChanged }) {
  // The search text stays in the page and not in the address (ADR 0223
  // item 6). A different feed group starts with no text.
  const [query, setQuery] = useState('');
  useEffect(() => { setQuery(''); }, [group]);
  const [making, setMaking] = useState(null);
  const [pageStep, setPageStep] = useState(null);
  const [actionKey, setActionKey] = useState(null);
  const action = useAction();
  // After Make an Artist Page, the list reloads before this step. Thus a
  // failed step still shows the new page in the menu.
  const assign = (artistId, rows, key) => action.run(async () => {
    setActionKey(key);
    const answer = await addReleasesToArtist(artistId, rows.map((row) => row.id));
    await onCatalogChanged(answer);
  });
  const all = releasesList({ feeds, connectors, marked, group });
  const releases = releasesList({ feeds, connectors, marked, group, query });
  const { results: outside } = useContext(OutsideContext);
  const head = releases.head;
  const title = head ? head.title : t('app-releases');
  const notWritten = group === 'not-written';
  const searchKind = group === 'other' || notWritten ? 'feed' : 'release';
  const searchLabel = searchKind === 'feed' ? t('app-search-feeds') : t('app-search-releases');
  const pageRows = new Set(notWritten ? feeds.filter(isPublisher).map((feed) => feed.id) : []);
  const hasRows = releases.rows.length > 0;
  const groups = group === 'none' ? artistNameGroups(releases.rows, feeds) : [{ key: 'all', rows: releases.rows }];
  return html`<div>
    <${Bar}><span class="bar-title">${title}</span>
      ${catalogUndo?.canUndo && html`<${UndoButtons} hideRedo=${true} canUndo=${catalogUndo.canUndo} canRedo=${false} undo=${catalogUndo.undo} redo=${() => {}} />`}<//>
    <section class="releases">
      <div class="releases-head">
        <h1>${title}</h1>
      </div>
      ${all.rows.length > 0 && html`<${SearchField} label=${searchLabel} value=${query} onInput=${(e) => setQuery(e.target.value)} />`}
      ${head && html`<p class="hint releases-roles">${head.note}</p>`}
      ${hasRows
        ? groups.map((artistGroup) => html`<section class="overview-group" key=${artistGroup.key}>
          ${group === 'none' && html`<div class="releases-head artist-name-head">
            <h2 class="overview-heading">${artistGroup.countText}</h2>
            ${artistGroup.writable.length > 0 && html`<div class="actions">
              <${MenuControl} buttonLabel=${t('app-add-to-an-artist-page')} menuLabel=${t('app-artist-pages')} disabled=${action.busy}
                className="host-pick-wrap"
                items=${artistMenuItems(artistGroup).map((entry) => ({ ...entry,
                  content: entry.line ? html`<span class="text"><span class="label">${entry.label}</span><span class="address">${entry.line}</span></span>${entry.step && html`<span aria-hidden="true">›</span>`}` : undefined,
                }))}
                onSelect=${(entry) => entry.make ? setMaking(artistGroup) : entry.step ? setPageStep({ feed: feeds.find((feed) => feed.id === entry.id), group: artistGroup }) : assign(entry.id, artistGroup.writable, artistGroup.key)} />
            </div>`}
          </div>`}
          ${artistGroup.readOnlyLine && html`<p class="hint">${artistGroup.readOnlyLine}</p>`}
          ${group === 'none' && actionKey === artistGroup.key && html`<${ErrorNotice} error=${action.error} action=${t('app-studio-could-not-add-the-releases')} />`}
          <${RowList} as="ul" className="releases-list rows" mode="list" selector=":scope > li > button">
            ${artistGroup.rows.map((row) => {
              const pageRow = pageRows.has(row.id);
              const summary = [pageRow ? null : row.typeLabel, row.countText, row.date, row.hidden ? t('app-hidden-from-apps') : null, row.host].filter(Boolean).join(' · ');
              return html`<li id=${`release-${row.id}`} data-marked=${row.marked ? 'true' : 'false'}>
              <button class="releases-row" type="button" onClick=${() => onOpen(row.id)}>
                <${ArtWithDot} dot=${row.dot}><${ImageThumb} url=${row.image} glow=${row.glow} className="releases-cover" always /><//>
                <span class="releases-text">
                  <span class="title">${row.title}${pageRow && row.typeLabel ? ` · ${row.typeLabel}` : ''}${changedFeeds.has(row.id) && html`<span class="change-mark"><span class="visually-hidden"> ${t('app-changes-in-the-library-folder')}</span></span>`}</span>
                  ${!pageRow && row.artistLine && html`<span class="sub">${row.artistLine}</span>`}
                  ${summary && html`<span class="sub">${summary}</span>`}
                  ${outsideMark(outside[row.id]) && html`<span class=${`sub outside-mark ${outsideMark(outside[row.id]).tone}`}><${Icon} name="alert" />${outsideMark(outside[row.id]).text}</span>`}
                  <span class="sub">${row.draftLabel}</span>
                </span>
              </button>
            </li>`;
            })}
          <//></section>`)
        : query.trim()
        ? html`<p class="hint">${t('app-no-match-for-the-search', { kind: searchKind, query: query.trim() })}</p>`
        : html`<div class="empty-releases"><p class="empty">${t('app-no-releases-are-linked-yet')}</p></div>`}
    </section>
    ${pageStep && html`<${MakePageStepSheet} feed=${pageStep.feed} role="artist" connectors=${connectors}
      onClose=${() => setPageStep(null)} onConnect=${() => { setPageStep(null); onConnect(); }}
      onDone=${async (id) => {
        await onListChanged?.();
        await assign(id, pageStep.group.writable, pageStep.group.key);
        setPageStep(null);
      }} />`}
    ${making && html`<${AddFeedRowSheet} open="publisher" connectors=${connectors} feeds=${allFeeds}
      start=${{ title: making.key ? making.name : '', role: 'artist' }} onConnect=${onConnect} onClose=${() => setMaking(null)}
      onAdded=${async (page) => { const { writable, key } = making; setMaking(null); await onListChanged?.(); await assign(page.id, writable, key); }} />`}
  </div>`;
}

// Overview, the start page (ADR 0263 items 1 to 4, ADR 0264). The model gives
// the counts line, the notice rows, the filters and the headings with their
// tiles (`overviewModel`). The filter and the search are part of the view, and
// `onChange` replaces them. A collection with no feed starts at the Welcome
// page (ADR 0260 item 1, ADR 0263 item 1).
function OverviewPage({ feeds, allFeeds, connectors, marked, filter, query, changedFeeds, onChange, onOpen, onAddedFeed, onEditHost, onConnect, catalogSet, catalogUndo, onListChanged }) {
  const { results: outside, takes = {} } = useContext(OutsideContext);
  const [outsideList, setOutsideList] = useState(false);
  const [sameGuidList, setSameGuidList] = useState(false);
  const notice = startNotice(allFeeds, takes);
  const [adding, setAdding] = useState(null);
  if (showWelcome(allFeeds)) return html`<${WelcomePage} connectors=${connectors} feeds=${allFeeds} onAdded=${onAddedFeed} onEditHost=${onEditHost} onConnect=${onConnect} />`;
  const model = overviewModel({ feeds, filter, query, marked });
  const unwrittenCount = notWrittenFeeds(feeds).length;
  const more = releaseAdd(null, null);
  const addedRelease = async (f, makeInfo) => {
    // A page that is already in Studio opens with no request to wait for.
    if (makeInfo?.openId) setAdding(null);
    await onAddedFeed(f, makeInfo, adding && adding.from);
    setAdding((current) => (current === adding ? null : current));
  };
  const renderTiles = (tiles) => tiles.length > 0 && html`<${RowList} as="ul" className="releases-list tiles" mode="grid" selector=":scope > li > button">
    ${tiles.map((tile) => html`<li key=${tile.key} id=${`release-${tile.key}`} data-marked=${tile.marked ? 'true' : 'false'}>
      <button class="releases-tile" type="button" onClick=${() => onOpen(tile.view)}>
        <${ArtWithDot} dot=${tile.dot}><${ImageThumb} url=${tile.image} glow=${tile.glow} className="releases-cover" always /><//>
        <span class="releases-text">
          <span class="title">${tile.title}${changedFeeds.has(tile.id) && html`<span class="change-mark"><span class="visually-hidden"> ${t('app-changes-in-the-library-folder')}</span></span>`}</span>
          ${tile.date && html`<span class="sub">${tile.date}</span>`}
          ${outsideMark(outside[tile.id]) && html`<span class=${`sub outside-mark ${outsideMark(outside[tile.id]).tone}`}><${Icon} name="alert" />${outsideMark(outside[tile.id]).text}</span>`}
        </span>
      </button>
    </li>`)}
  <//>`;
  // A heading is a heading for assistive technology: level 2 for a label, an
  // artist-less group or a curator, and level 3 for an artist below a label
  // (ADR 0264 item 6). Only the name of a page opens that page.
  const renderHeading = (heading, kind) => {
    const Level = heading.level === 1 ? 'h2' : 'h3';
    return html`<section class=${`overview-group level-${heading.level}`} key=${heading.id}>
      <${Level} class="overview-heading">
        ${heading.view
          ? html`<button class="button link overview-name" type="button" onClick=${() => onOpen(heading.view)}>${heading.title}</button>`
          : html`<span class="overview-name">${heading.title}</span>`}
        <span class="overview-count">${heading.count}<span class="visually-hidden"> ${t('app-overview-count-word', { kind, count: heading.count })}</span></span>
      <//>
      ${renderTiles(heading.tiles)}
      ${heading.children.map((child) => renderHeading(child, kind))}
    </section>`;
  };
  return html`<div>
    <${Bar}><span class="bar-title">${t('app-overview')}</span><${DeleteUndoBar} />
      ${catalogUndo?.canUndo && html`<${UndoButtons} hideRedo=${true} canUndo=${catalogUndo.canUndo} canRedo=${false} undo=${catalogUndo.undo} redo=${() => {}} />`}
      ${catalogSet?.open
        ? html`<div class="draft-toolbar"><span class="draft-status" role="status">${toolbarStatus({}, catalogSet).text}</span>
            <button class="button primary" type="button" onClick=${() => onOpen(changeSetView(catalogSet))}>${t('app-review')}</button></div>`
        : unwrittenCount > 0 && html`<div class="draft-toolbar"><span class="draft-status" role="status">${toolbarStatus({}, null, unwrittenCount).text}</span>
            <button class="button primary" type="button" onClick=${() => onOpen({ name: 'releases', group: 'not-written' })}>${t('app-review')}</button></div>`}
    <//>
    <section class="releases overview">
      <${DeleteUndoLine} />
      <div class="releases-head">
        <h1>${t('app-overview')}</h1>
        <div class="releases-tools"><${AddMenu} release=${more} head=${null} from=${undefined} onOpenForm=${setAdding} /></div>
      </div>
      ${model.countsText && html`<p class="overview-counts">${model.countsText}</p>`}
      ${notice?.chooseText && html`<div class="notice warning outside-banner" role="status"><strong><${Icon} name="alert" />${notice.chooseText}</strong>
        <div class="actions"><button class="button" type="button" onClick=${() => setOutsideList(true)}>${t('app-show-the-list')}</button></div>
      </div>`}
      ${model.notices.length > 0 && html`<div class="group overview-notices">
        ${model.notices.map((notice) => html`<button key=${notice.id} class="link-row overview-notice" type="button" onClick=${() => notice.action === 'same-guid' ? setSameGuidList(true) : onOpen(notice.view)}>
          <span class="text"><span class="label">${notice.text}</span></span>
          <span class="go" aria-hidden="true">›</span>
        </button>`)}
      </div>`}
      <${SearchField} label=${t('app-search-the-collection')} value=${query} onInput=${(e) => onChange({ query: e.target.value })} />
      <div class="segmented overview-filters" role="group" aria-label=${t('app-show')} onKeyDown=${onSegmentKey}>
        ${model.filters.map((item) => html`<button key=${item.id} class="segment" type="button" tabIndex=${item.current ? 0 : -1}
          aria-pressed=${item.current ? 'true' : 'false'} onClick=${() => onChange({ filter: item.id })}>${item.label}</button>`)}
      </div>
      ${model.parts.map((part) => html`<div class="overview-part" key=${part.id}>
        ${part.headings.map((heading) => renderHeading(heading, part.id === 'podcasts' ? 'podcast' : part.id === 'playlists' ? 'playlist' : 'release'))}
      </div>`)}
      ${model.empty && (query.trim()
        ? html`<p class="hint">${model.emptyText}</p>`
        : html`<div class="empty-releases"><p class="empty">${model.emptyText}</p></div>`)}
    </section>
    ${adding && html`<${AddFeedRowSheet} open=${adding.open} connectors=${connectors} feeds=${allFeeds}
      start=${adding.start} onAdded=${addedRelease} onConnect=${onConnect} onClose=${() => setAdding(null)} />`}
    ${sameGuidList && html`<${SameGuidSheet} feeds=${allFeeds} connectors=${connectors} onListChanged=${onListChanged} onClose=${() => setSameGuidList(false)} />`}
    ${outsideList && html`<${ChangedFeedsSheet} feeds=${notice?.choose || []} onOpen=${(feed) => { setOutsideList(false); onOpen(mergeFeedView(feed.id)); }} onClose=${() => setOutsideList(false)} />`}
  </div>`;
}

function SameGuidSheet({ feeds, connectors, onListChanged, onClose }) {
  const ref = useSheet(true);
  const deleteUndo = useDeleteUndo();
  const { busy, error, run } = useAction();
  const groups = sameGuidGroups(feeds, connectors);
  useEffect(() => { if (groups.length === 0) ref.current?.close(); }, [feeds]);
  const removeRequest = useRef(0);
  const remove = (feed) => run(() => {
    const request = ++removeRequest.current;
    return removeFeedFromCollection(feed, deleteUndo, onListChanged,
      () => ref.current?.open && request === removeRequest.current);
  });
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="same-guid-title" onClose=${() => { removeRequest.current += 1; onClose(); }}>
    <header><h2 id="same-guid-title">${t('app-files-with-the-same-guid')}</h2><button class="button quiet icon-button" type="button" aria-label=${t('app-close')} onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body">
      <p>${t('app-an-app-uses-only-one-file')}</p>
      ${groups.map((group) => html`<div class="group rows" key=${group.id}>
        ${group.feeds.map((feed) => html`<div class="link-row static" key=${feed.id}>
          <span class="text"><span class="label">${feed.title}</span><span class="summary mono" data-fit-allow-break>${feed.address}</span><span class="summary">${feed.host}</span>
            <span class="actions"><button class="button destructive" type="button" disabled=${busy} onClick=${() => remove(feed)}>${t('app-remove-from-collection')}</button></span>
          </span>
        </div>`)}
      </div>`)}
      <${ErrorNotice} error=${error} />
    </div>
    <footer><button class="button" type="button" onClick=${() => ref.current.close()}>${t('app-close')}</button></footer>
  </dialog>`;
}

// The feeds that wait for a choice of the user (ADR 0288 item 10). A row
// opens the page of the feed, which opens the merge in Review.
function ChangedFeedsSheet({ feeds, onOpen, onClose }) {
  const ref = useSheet(true);
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="changed-feeds-title" onClose=${onClose}>
    <header><h2 id="changed-feeds-title">${t('app-changed-feeds')}</h2><button class="button quiet icon-button" type="button" aria-label=${t('app-close')} onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body"><div class="group rows">${feeds.map((feed) => html`<button class="link-row" type="button" key=${feed.id} onClick=${() => { ref.current.close(); onOpen(feed); }}><span class="text"><span class="label">${feed.title || t('app-untitled-feed')}</span></span><span class="go" aria-hidden="true">›</span></button>`)}</div></div>
    <footer><button class="button" type="button" onClick=${() => ref.current.close()}>${t('app-close')}</button></footer>
  </dialog>`;
}

// The add menu of Overview and a publisher page (ADR 0297 item 1). `head` is
// the feed of the page head, or null on Overview (ADR 0240 item 4).
function AddMenu({ release, head, from, onOpenForm }) {
  const items = addMenuEntries(release, head);
  return html`<${MenuControl} className="add-menu" buttonLabel=${t('app-add')} accessibleName=${t('app-add-menu')} menuLabel=${t('app-add-menu')} items=${items}
    onSelect=${(entry) => onOpenForm({ open: entry.open, start: entry.start, from })} />`;
}

// The Welcome page of a collection with no feed (ADR 0260 items 1 to 3). Each
// row opens a sheet. The page writes nothing.
function WelcomePage({ connectors, feeds, onAdded, onEditHost, onConnect }) {
  const [sheet, setSheet] = useState(null);
  const [importing, setImporting] = useState(false);
  // The import is offered where the shell permits it (ADR 0260 item 3).
  const canImport = !assetMode().server;
  return html`<div>
    <${Bar}><span class="bar-title">${t('app-welcome')}</span><${DeleteUndoBar} /><//>
    <section class="section welcome">
      <${DeleteUndoLine} />
      <h1>${WELCOME.title}</h1>
      <p class="welcome-intro">${WELCOME.intro}</p>
      <div class="group welcome-group">
        <${WelcomeRow} row=${WELCOME.rows.music} primary=${true} onClick=${() => setSheet('music')} />
        <${WelcomeRow} row=${WELCOME.rows.label} onClick=${() => setSheet('label')} />
        <${WelcomeRow} row=${WELCOME.rows.hosting} onClick=${() => setSheet('hosting')} />
        <${WelcomeRow} row=${WELCOME.rows.podcast} onClick=${() => setSheet('podcast')} />
      </div>
      <div class="group">
        <${WelcomeRow} row=${WELCOME.rows.online} onClick=${() => setSheet('find')} />
      </div>
      <p class="welcome-import">${WELCOME.mspBefore}
        <button class="button link" type="button" onClick=${() => setSheet('msp')}>${WELCOME.mspButton}</button></p>
      ${canImport && html`<p class="welcome-import">${WELCOME.importBefore}
        <button class="button link" type="button" onClick=${() => setImporting(true)}>${WELCOME.importButton}</button></p>
        <p class="hint">${desktopImportHint()}</p>`}
    </section>
    ${(sheet === 'music' || sheet === 'label' || sheet === 'hosting') && html`<${StartSheet} key=${sheet} path=${sheet}
      connectors=${connectors} feeds=${feeds} onAdded=${onAdded} onEditHost=${onEditHost} onClose=${() => setSheet(null)} />`}
    ${(sheet === 'find' || sheet === 'msp' || sheet === 'podcast') && html`<${AddFeedRowSheet} open=${sheet} connectors=${connectors} feeds=${feeds}
      onAdded=${onAdded} onConnect=${onConnect} onClose=${() => setSheet(null)} />`}
    ${importing && html`<${ImportFlow} onBack=${() => setImporting(false)} />`}
  </div>`;
}

// One large row of the Welcome page: an icon, a title, one line and the arrow.
// `selected` is set on a row of step 2, and it marks the selected row (ADR 0122 item 2).
function WelcomeRow({ row, primary = false, selected = null, onClick }) {
  return html`<button class="link-row welcome-row" type="button" aria-pressed=${selected === null ? null : String(selected)} onClick=${onClick}>
    <span class=${primary ? 'welcome-icon primary' : 'welcome-icon'} aria-hidden="true"><${Icon} name=${row.icon} /></span>
    <span class="text"><span class="label">${row.title}</span><span class="summary">${row.line}</span></span>
    <span class="go" aria-hidden="true">›</span>
  </button>`;
}

// The sheet of a musician, a label, or a publisher (ADR 0240 item 3, ADR 0260 items 4 to 7, ADR 0122 item 2).
// Step 1 asks the name. Step 2 uses the file host dropdown of ADR 0337.
// Then the draft of the publisher feed is made. Studio writes nothing (ADR 0007).
// The sheet mounts for each open, so each open starts at step 1.
function StartSheet({ path, connectors, feeds, onAdded, onClose, onEditHost }) {
  const ref = useSheet(true);
  const [held, hold] = useHold(ref);
  const text = pathTexts(path);
  const names = welcomeSteps(path);
  const [newHosts, setNewHosts] = useState([]);
  const [hostReport, setHostReport] = useState(null);
  const [testedHost, setTestedHost] = useState(null);
  const step2 = hostStepModel([...connectors, ...newHosts], serverMode, path);
  const [step, setStep] = useState(0);
  const [connecting, setConnecting] = useState(false);
  const [name, setName] = useState('');
  const [picture, setPicture] = useState(null);
  const [pictureDone, setPictureDone] = useState(false);
  const [pictureError, setPictureError] = useState(null);
  const pictureInput = useRef(null);
  // The page rule of ADR 0109 permits `data:` images and no `blob:` images,
  // so the preview is a data address.
  const choosePicture = (files) => {
    const result = dropResult('cover', files);
    if (result.action === 'none') return;
    setPictureError(result.action === 'error' ? result.text : null);
    if (result.action !== 'upload') { setPicture(null); return; }
    const reader = new FileReader();
    reader.onload = () => setPicture({ file: result.file, url: String(reader.result) });
    reader.onerror = () => setPictureError(t('app-studio-could-not-read-this'));
    reader.readAsDataURL(result.file);
  };
  const [choice, setChoice] = useState(step2.value);
  const [parent, setParent] = useState(null);
  const [childName, setChildName] = useState('');
  const [role, setRole] = useState('artist');
  const [defaultRoot, setDefaultRoot] = useState('');
  const { busy, error, run } = useAction();
  useEffect(() => {
    if (!serverMode) api('/library').then((library) => setDefaultRoot(library.default_host_root || ''), () => {});
  }, []);
  const pictureDrop = useFileDrop({ busy: busy || parent !== null, onFiles: choosePicture, stop: true });
  const chosen = step2.groups.flatMap((group) => group.rows).find((entry) => entry.id === choice);
  const hostId = chosen?.connectorId;
  const makePages = (id, skip = false) => run(() => hold(async () => {
    const first = await makeWelcomePages({
      request: (body) => api('/feeds/new', { method: 'POST', body }),
      path, name: name.trim(), connectorId: id, childName: skip || path === 'music' ? null : childName.trim(),
      role, parent, onParent: setParent, feeds,
      picture: picture?.file, pictureDone, onPicture: () => setPictureDone(true), upload: sendInParts,
      removeFile: (id, file) => api(`/feeds/${id}/files?file=${file}`, { method: 'DELETE' }),
      readDraft: (id) => api(`/feeds/${id}/draft`),
      putDraft: (id, body) => api(`/feeds/${id}/draft`, { method: 'PUT', body }),
    });
    await onAdded(first);
  }));
  const continueHost = (id) => path === 'music' ? makePages(id) : setStep(2);
  const back = html`<button class="button" type="button" disabled=${busy || connecting || parent !== null} onClick=${() => setStep(0)}>${t('app-back')}</button>`;
  const child = firstPageModel(path, name, role, childName);
  return html`<dialog ref=${ref} class="sheet small start-sheet" aria-labelledby="start-title" onClose=${onClose}>
    <header><h2 id="start-title">${text.sheet}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body">
      <ol class="steps-line">${names.map((label, i) => html`<li key=${label} class=${i < step ? 'done' : i === step ? 'now' : 'later'}>
        <span class="step-mark" aria-hidden="true">${i < step ? '✓' : i + 1}</span>${label}</li>`)}</ol>
      ${step === 0 ? html`<form class="form" onSubmit=${(event) => { event.preventDefault(); setStep(1); }}>
        <${Field} id="start-name" label=${text.nameLabel} required mark=${false} value=${name} onInput=${(event) => setName(event.target.value)} />
        ${text.hint && html`<p class="hint">${text.hint}</p>`}
        <div class="field">
          <span id="start-picture-label">${t('app-picture-optional')}</span>
          <input ref=${pictureInput} id="start-picture" type="file" hidden accept=${sources('cover', [])[2].accept}
            onChange=${(event) => { choosePicture(event.target.files); event.target.value = ''; }} />
          <div class=${dropAreaClass(pictureDrop.over, busy)} role="group" aria-labelledby="start-picture-label" ...${pictureDrop.handlers}>
            ${picture ? html`<${ImageThumb} url=${picture.url} className="picker-thumb" />
              <span data-fit-allow-break>${picture.file.name}</span>
              <button class="button" type="button" onClick=${() => { setPicture(null); setPictureError(null); }}>${t('app-remove')}</button>`
            : html`<button class="button" type="button" onClick=${() => pictureInput.current.click()}>${t('app-choose-a-picture')}</button>
              <span class="hint drop-text">${t('app-or-drop-a-picture-here')}</span>`}
          </div>
          ${pictureError && html`<p class="field-error" role="alert">${pictureError}</p>`}
        </div>
        <div class="actions"><button class="button" type="button" disabled=${held} onClick=${() => ref.current.close()}>${t('app-cancel')}</button>
          <${SubmitButton} busy=${busy} off=${!name.trim()}>${t('app-continue')}<//></div></form>`
      : step === 1 && hostReport ? html`<div class="form">
        <p role="status">${t('app-studio-added-the-file-host', { name: hostReport.connector.name })}</p>
        <${SkippedFolderNotice} report=${hostReport.report} />
        <div class="actions"><button class="button primary" type="button" onClick=${() => { setHostReport(null); continueHost(hostReport.connector.id); }}>${t('app-continue')}</button></div>
      </div>`
      : step === 1 ? html`<div class="form"><p>${text.where}</p>
        <${HostPicker} groups=${step2.groups} value=${choice} Icon=${Icon} disabled=${busy || connecting || parent !== null}
          onChange=${(entry) => { setChoice(entry.id); }} />
        ${chosen?.type ? html`<${AddHostForm} key=${choice} feeds=${feeds} connectors=${connectors} start=${chosen.type} showType=${false}
          startRoot=${defaultRoot} submitLabel=${step2.primary} busyLabel=${t('app-connecting')} beforeSubmit=${back} onBusy=${setConnecting}
          onAdded=${async (connector) => {
            setNewHosts((hosts) => [...hosts, connector]);
            setChoice(String(connector.id));
            if (connector.kind === 'local') {
              const list = await api(`/connectors/${connector.id}/feeds`).catch(() => null);
              const report = list && skippedFolderReport(list);
              if (report) {
                setHostReport({ connector, report });
                if (connector.last_test) setTestedHost(connector);
                return;
              }
            }
            if (connector.last_test) {
              setTestedHost(connector);
              return;
            }
            return continueHost(connector.id);
          }} />`
        : html`<div class="actions">${back}<button class="button primary" type="button" disabled=${busy || hostId == null}
          onClick=${() => continueHost(hostId)}>${busy ? t('app-making-the-page') : parent ? t('app-try-again') : step2.primary}</button></div>`}
      </div>`
      : html`<form class="form" onSubmit=${(event) => { event.preventDefault(); makePages(hostId); }}>
        <p>${child.question}</p>
        <fieldset disabled=${busy || connecting} class="start-child-fields">
          ${child.chooseRole && html`<${ChoiceSelect} id="start-child-role" label=${t('app-this-is')} value=${role}
            options=${[['artist', t('app-an-artist')], ['label', t('app-a-label')]]} onChange=${setRole} />`}
          <${Field} id="start-child-name" label=${child.nameLabel} required value=${childName} onInput=${(event) => setChildName(event.target.value)} />
        </fieldset>
        <p class="hint">${child.hint}</p>
        <div class="actions"><button class="button" type="button" disabled=${busy || connecting || parent !== null} onClick=${() => setStep(1)}>${t('app-back')}</button>
          <button class="button" type="button" disabled=${busy || connecting} onClick=${() => makePages(hostId, true)}>${t('app-skip-for-now')}</button>
          <${SubmitButton} busy=${busy} off=${child.disabled}>${parent ? t('app-try-again') : t('app-make-the-pages')}<//></div></form>`}
      <${ErrorNotice} error=${error} action=${t('app-studio-could-not-make-the')} />
    </div>
    ${testedHost && html`<${HostTestSheet} connector=${testedHost} initial=${testedHost.last_test}
      onEdit=${() => onEditHost(testedHost.id)} onClose=${() => {
        setTestedHost(null);
        if (!hostReport) continueHost(testedHost.id);
      }} />`}
  </dialog>`;
}

// A sheet for one add form or import flow.
export function AddFeedRowSheet({ open, connectors, feeds, start, onAdded, onConnect, onClose }) {
  const [found, setFound] = useState(null);
  const titles = { album: t('app-new-release'), publisher: t('app-make-a-new-artist-or'), show: t('app-make-a-new-show'), playlist: t('app-make-a-new-playlist'),
    find: t('app-add-from-music-index'), ...IMPORT_TITLES };
  const title = titles[open] || '';
  return html`<${AddFeedSheet} open=${open} title=${title} connectors=${connectors} feeds=${feeds}
    found=${found} setFound=${setFound} start=${start} onAdded=${onAdded} onConnect=${onConnect}
    onClose=${() => { setFound(null); onClose(); }} />`;
}

// The navigation state of the session (ADR 0318 item 9). A reload keeps it
// in session storage. If the read fails, or the state is not valid, Studio
// starts again at Overview. An old record of the page Releases opens Overview
// (ADR 0263 item 8).
const NAV_KEY = 'studio-nav';

// The shortest time between two loads of the feed list on a focus of the
// window (ADR 0259 item 22).
const FOCUS_RELOAD_MS = 30000;

function readNav() {
  try {
    const saved = JSON.parse(sessionStorage.getItem(NAV_KEY));
    if (saved && Array.isArray(saved.entries) && saved.entries.length > 0
      && Number.isInteger(saved.index) && saved.index >= 0 && saved.index < saved.entries.length) {
      return legacyNav(saved);
    }
  } catch (_) {}
  return startNav({ name: 'overview' });
}

// If the write fails, the state stays in memory only.
function writeNav(nav) {
  try { sessionStorage.setItem(NAV_KEY, JSON.stringify(nav)); } catch (_) {}
}

// The shell. It owns the list of views, the left panel at a wide width, the
// one stack at a narrow width and the Releases page. Each new view is a history entry, so
// that the browser Back button works (musicindex ADR 0080 R-NAV-2).
function Shell({ vault, onLock, version }) {
  const [feeds, setFeeds] = useState(null);
  const feedsRef = useRef(null);
  feedsRef.current = feeds;
  // The keys of the open rows of the Catalog tree (ADR 0254 item 7).
  const [openRows, setOpenRows] = useState(() => new Set());
  const toggleOpenRow = (key) => setOpenRows((open) => toggleRow(open, key));
  const [catalogSet, setCatalogSet] = useState(null);
  const [personFeedSets, setPersonFeedSets] = useState([]);
  const [, setCatalogRevision] = useState(0);
  const catalogHistory = useRef(makeHistory());
  const catalogRecords = useRef(new Set());
  const catalogDraft = useRef(null);
  const [catalogBusy, setCatalogBusy] = useState(false);
  const [catalogDrag, setCatalogDrag] = useState(null);
  const [catalogOver, setCatalogOver] = useState(null);
  const catalogWorking = useRef(false);
  const [catalogError, setCatalogError] = useState(null);
  const [connectors, setConnectors] = useState([]);
  // At 760 px or less the window is one stack (musicindex ADR 0080 R-SHELL-2).
  const narrow = useNarrow();
  useEffect(() => { if (narrow) { setCatalogDrag(null); setCatalogOver(null); } }, [narrow]);
  const [nav, setNavState] = useState(() => navAtWidth(readNav(), narrow));
  // The newest state. A scroll change saves here, without a new render.
  const navRef = useRef(nav);
  const [error, setError] = useState(null);
  const loadOrder = useRef(null);
  if (!loadOrder.current) loadOrder.current = makeRequestOrder();
  // The Add a track sheet, by the left panel and by the album page (ADR 0029 item 7).
  const [adding, setAdding] = useState(false);
  const [addingFeed, setAddingFeed] = useState(null);
  const [releaseLinkError, setReleaseLinkError] = useState(null);
  const [gather, setGather] = useState(null);
  // The sheet of a page action that is open, or null: `{ id, action, above }`.
  const [pageSheet, setPageSheet] = useState(null);
  const [copyNotice, setCopyNotice] = useState(null);
  // The import sheet, by the left panel and by the album page (task 018d).
  const [importing, setImporting] = useState(false);
  const [pendingAddTracks, setPendingAddTracks] = useState(null);
  const coarse = useMedia('(pointer: coarse)');
  // The scroll area of the page. Each new view starts at its own scroll.
  const mainRef = useRef(null);
  const view = nav.entries[nav.index];

  // Saves the scroll of the page into the current entry.
  const withScroll = () => {
    if (mainRef.current) navRef.current = setScroll(navRef.current, mainRef.current.scrollTop);
    return navRef.current;
  };
  // Shows a navigation state, and saves it.
  const commit = (next) => {
    navRef.current = next;
    writeNav(next);
    setNavState(next);
  };
  // The guard of a page with pending changes (ADR 0116 item 10). It gives a
  // promise of true when the page may leave. `useLeaveGuard` sets it.
  const leaveGuard = useRef(null);
  const setLeaveGuard = useCallback((guard) => { leaveGuard.current = guard; }, []);
  // Set for the one leave that the guard allowed, so that its popstate does
  // not ask again.
  const leaving = useRef(false);
  // Runs `action` when the page may leave. Without a guard it runs at once.
  const guarded = (action, target) => {
    if (!leaveGuard.current) action();
    else leaveGuard.current(target).then((leave) => { if (leave) action(); });
  };
  // A new view, or with `replace`, the current view changes. The guard asks first.
  const go = (target, options) => guarded(() => goNow(target, options), target);
  const goNow = (target, { replace = false } = {}) => {
    const base = withScroll();
    // A page of the same feed keeps the level that the feed came from
    // (ADR 0215 item 6).
    const current = base.entries[base.index];
    const next = isFeedView(target) && current && isFeedView(current) && current.id === target.id
      && current.from && !target.from ? { ...target, from: current.from } : target;
    if (replace) {
      const entries = base.entries.slice();
      entries[base.index] = next;
      commit({ entries, index: base.index });
      history.replaceState({ scope: 'shell', index: base.index, mirrored: mirrored.current }, '');
      return;
    }
    const pushed = pushView(base, next, narrow, feeds?.find((feed) => feed.id === next.id));
    commit(pushed);
    for (let index = base.index + 1; index <= pushed.index; index += 1) {
      history.pushState({ scope: 'shell', index, mirrored: mirrored.current }, '');
    }
  };
  // True while the browser history has one entry for each entry of the
  // state, up to the current one. Then the browser Back button and the back
  // control do the same (musicindex ADR 0080 R-SHELL-2).
  const mirrored = useRef(false);
  // Back. When the history agrees with the state, the browser goes back,
  // and `popstate` moves the state. Otherwise the state moves in place, for
  // example at index 0, where a feed gets a Releases entry before it.
  const back = () => {
    const current = withScroll();
    if (mirrored.current && current.index > 0 && history.state
      && history.state.scope === 'shell' && history.state.index === current.index) {
      // The browser goes back, and `popstate` asks the guard.
      history.back();
      return;
    }
    guarded(() => {
      const next = backNav(withScroll());
      commit(next);
      history.replaceState({ scope: 'shell', index: next.index, mirrored: mirrored.current }, '');
    });
  };
  // The home button and the title button of a narrow window (musicindex ADR
  // 0080 R-TITLE-1 items 4 and 5). The root page is a new history entry at
  // the index of the current entry + 1, so Back opens the page that the person
  // left, and Forward has no page.
  const toRoot = () => {
    if (rootNav(navRef.current) === navRef.current) return;
    guarded(() => {
      const next = rootNav(withScroll());
      commit(next);
      history.pushState({ scope: 'shell', index: next.index, mirrored: mirrored.current }, '');
    }, { name: 'root' });
  };
  const forward = () => guarded(() => {
    if (!canForward(nav)) return;
    const next = forwardNav(withScroll());
    commit(next);
    history.pushState({ scope: 'shell', index: next.index, mirrored: mirrored.current }, '');
  });
  // The link to Overview of an open feed. It opens Overview as a new view,
  // and it does not go back in the history (ADR 0069). The view keeps the
  // scroll, the filter and the search of the nearest Overview entry.
  const showReleases = (feedId) => {
    go(overviewView(withScroll(), feedId));
  };
  // The browser Back and Forward buttons. The state moves until its index
  // agrees with the index of the history entry.
  useEffect(() => {
    const index = navRef.current.index;
    const kept = history.state;
    if (kept && kept.scope === 'shell' && kept.index === index && kept.mirrored === true) {
      // A reload keeps the history entries of the state.
      mirrored.current = true;
    } else {
      // A new start makes one history entry for each entry of the state, so
      // that the browser Back button goes down the stack.
      history.replaceState({ scope: 'shell', index: 0, mirrored: true }, '');
      for (let i = 1; i <= index; i += 1) history.pushState({ scope: 'shell', index: i, mirrored: true }, '');
      mirrored.current = true;
    }
    // Applies the index of a popstate event to the state.
    const applyPop = (event) => {
      const target = event.state && event.state.scope === 'shell' ? event.state.index : 0;
      mirrored.current = Boolean(event.state && event.state.mirrored === true);
      let next = withScroll();
      while (next.index > target) {
        const stepped = backNav(next);
        if (stepped.index === next.index) break;
        next = stepped;
      }
      while (next.index < target && canForward(next)) next = forwardNav(next);
      commit(next);
    };
    // A page with pending changes asks first. The entry of the page goes back
    // in the history, so that "Keep Editing" keeps the page (ADR 0116 item 10).
    const onPop = (event) => {
      // A sheet that sends a change keeps its page (useHold). Forward goes one
      // entry back, and that step comes here again with the current index.
      if (heldSheets > 0) {
        const wanted = event.state && event.state.scope === 'shell' ? event.state.index : 0;
        if (wanted === navRef.current.index) return;
        if (wanted > navRef.current.index) { history.go(navRef.current.index - wanted); return; }
        history.pushState({ scope: 'shell', index: navRef.current.index, mirrored: mirrored.current }, '');
        return;
      }
      const targetIndex = event.state && event.state.scope === 'shell' ? event.state.index : 0;
      const currentView = navRef.current.entries[navRef.current.index];
      const targetView = navRef.current.entries[targetIndex];
      if (isTabChange(currentView, targetView)) {
        applyPop(event);
        return;
      }
      if (!leaveGuard.current || leaving.current) {
        leaving.current = false;
        applyPop(event);
        return;
      }
      history.pushState({ scope: 'shell', index: navRef.current.index, mirrored: mirrored.current }, '');
      leaveGuard.current().then((leave) => {
        if (!leave) return;
        leaving.current = true;
        history.back();
      });
    };
    addEventListener('popstate', onPop);
    return () => removeEventListener('popstate', onPop);
  }, []);
  // A change of width makes the state of the new width (ADR 0318 item 14).
  // The current view stays. A state that already fits the width is kept.
  useEffect(() => {
    const current = navRef.current;
    const next = navAtWidth(current, narrow);
    if (next === current) return;
    commit(next);
    // The history entries before this one belong to the state of the other
    // width, so Back moves the state in place until the next load.
    mirrored.current = false;
    history.replaceState({ scope: 'shell', index: next.index, mirrored: false }, '');
  }, [narrow]);
  // After a change of view, the page scrolls to the saved position. With no
  // saved position, it scrolls to the marked row of Releases, or to the top.
  // A marked row that the saved position does not show moves into view by
  // the smallest scroll (musicindex ADR 0080 R-NAV-2 item 2).
  useEffect(() => {
    const main = mainRef.current;
    if (!main) return;
    const marked = view.name === 'releases' || view.name === 'overview' ? main.querySelector('[data-marked="true"]') : null;
    if (typeof view.scroll === 'number') {
      main.scrollTop = view.scroll;
      if (marked) marked.scrollIntoView({ block: 'nearest' });
      return;
    }
    if (marked) marked.scrollIntoView({ block: 'center' });
    else main.scrollTop = 0;
  }, [nav.index, view, feeds === null]);
  // Overview has no query in its address. An old address with `sort`,
  // `reversed` or `view` loses these keys (ADR 0263 item 8).
  useEffect(() => {
    const search = addressSearch(location.search);
    if (search !== location.search) history.replaceState(history.state, '', `${location.pathname}${search}${location.hash}`);
  }, []);
  // The filter and the search of Overview are part of its view in the
  // navigation record (ADR 0263 item 8). The change replaces the entry and
  // keeps its scroll.
  const changeOverview = (patch) => {
    const base = withScroll();
    go({ ...base.entries[base.index], ...patch }, { replace: true });
  };

  const [inbox, setInbox] = useState(null);
  const [inboxError, setInboxError] = useState(null);
  // Each new Inbox answer makes an earlier read old.
  const inboxOrder = useRef(null);
  if (!inboxOrder.current) inboxOrder.current = makeRequestOrder();
  const inboxRead = useRef(false);
  const takeInbox = useCallback((answer) => {
    inboxOrder.current.next();
    inboxRead.current = true;
    setInbox(answer);
  }, []);
  // A write can change the links, so each load of the list reads the Inbox
  // again. The first answer comes from the refresh at the start.
  const readInbox = useCallback(async () => {
    if (!inboxRead.current) return;
    const request = inboxOrder.current.next();
    try {
      const answer = await api('/inbox');
      if (inboxOrder.current.isCurrent(request)) setInbox(answer);
    } catch {
      // The rows keep the last answer. The Inbox shows its own errors.
    }
  }, []);

  const load = useCallback(async () => {
    const request = loadOrder.current.next();
    try {
      const [f, c, sets] = await Promise.all([api('/feeds'), api('/connectors'), api('/change-sets')]);
      if (!loadOrder.current.isCurrent(request)) return;
      const catalog = sets.find((set) => set.operation.kind === 'catalog') || null;
      setCatalogSet(catalog);
      setPersonFeedSets(sets.filter((set) => set.open && set.operation.kind === 'link_person_feed'));
      pruneCatalogRecords(catalogRecords.current, catalog);
      setFeeds(f);
      setConnectors(c);
      setError(null);
      readInbox();
      return { feeds: f, connectors: c, catalog };
    } catch (e) {
      if (!loadOrder.current.isCurrent(request)) return;
      setError(e);
    }
  }, []);
  useEffect(() => { load(); }, [load]);
  // An undo or a redo of Remove from Collection changes the feed list, so
  // the list loads again (ADR 0228 item 4).
  useEffect(() => {
    window.addEventListener(UNDO_COMPLETE, load);
    return () => window.removeEventListener(UNDO_COMPLETE, load);
  }, [load]);
  // The list loads again when the window gets the focus again, so that a
  // change from a different window shows. At most one load runs in each
  // FOCUS_RELOAD_MS (ADR 0259 item 22).
  const loadedAt = useRef(0);
  useEffect(() => {
    const again = () => {
      if (document.visibilityState !== 'visible' || Date.now() - loadedAt.current < FOCUS_RELOAD_MS) return;
      loadedAt.current = Date.now();
      load();
    };
    window.addEventListener('focus', again);
    document.addEventListener('visibilitychange', again);
    return () => {
      window.removeEventListener('focus', again);
      document.removeEventListener('visibilitychange', again);
    };
  }, [load]);

  // The differences between the library folder and the records (ADR 0204
  // items 13 to 15). One scan runs after the feeds load. The Files page
  // runs it again on request and after each action.
  const [differences, setDifferences] = useState([]);
  const [noticeClosed, setNoticeClosed] = useState(false);
  const rescan = useCallback(async () => {
    // A server that holds no assets has no folder scan (ADR 0105 item 14).
    if (!assetMode().holdAssets) return [];
    const result = await api('/library/scan', { method: 'POST' });
    setDifferences(result.differences);
    return result.differences;
  }, []);
  const scanned = useRef(false);
  useEffect(() => {
    if (feeds === null || scanned.current) return;
    scanned.current = true;
    // A failed first scan shows nothing. The Files page shows the error
    // of a scan that the user starts.
    rescan().catch(() => {});
  }, [feeds, rescan]);
  const changedFeeds = new Set(differences.map((d) => d.feed_id));

  const lock = async () => { lockedByUser = true; if (draftFeedId !== null) await draft.flush(); await api('/vault/lock', { method: 'POST' }).catch(() => {}); onLock(); };
  const selected = isFeedView(view) && feeds ? feeds.find((f) => f.id === view.id) : null;
  const sheetFeed = pageSheet === null || !feeds ? null : feeds.find((feed) => feed.id === pageSheet.id);
  // The shell holds the one draft of the selected feed (ADR 0029 item 4).
  const draftFeedId = selected && (isEditable(selected) || (isPersonFeed(selected) && selected.connector_id != null))
    ? selected.id : null;
  const catalogFeeds = (feeds || []).filter((feed) => feed.in_catalog !== false);
  const personFeedSet = personFeedSets.find((set) => set.feeds.some((feed) =>
    feed.feed_id === selected?.id && feed.outcome?.outcome === 'changed' && feed.written_at == null));
  const toolbarSet = personFeedSet || (!isPersonFeed(selected) && catalogSet?.open ? catalogSet : null);
  const draft = useDraft(draftFeedId);
  catalogDraft.current = { id: draftFeedId, draft };
  const undoCatalog = async () => {
    if (catalogWorking.current) return;
    const history = catalogHistory.current;
    const step = history.undo(null);
    if (!step) return;
    setCatalogRevision((value) => value + 1);
    catalogWorking.current = true;
    setCatalogBusy(true);
    setCatalogError(null);
    try { await history.perform(step, 'undo'); }
    catch (error) { setCatalogError(error); }
    finally { catalogWorking.current = false; setCatalogBusy(false); }
  };
  useUndoKeys(undoCatalog, () => {}, draftFeedId === null && ['root', 'overview', 'releases', 'change-set'].includes(view.name) && catalogHistory.current.canUndo);

  // Each draft answer gives the state of its feed. The row of that feed in
  // the list takes it, with no new read of the list (ADR 0259 item 21).
  useEffect(() => {
    const given = draft.draftState;
    if (!given) return;
    setFeeds((list) => (list && list.some((f) => f.id === given.id && f.draft_state !== given.state)
      ? list.map((f) => (f.id === given.id ? { ...f, draft_state: given.state } : f))
      : list));
  }, [draft.draftState]);
  // A different feed closes the Add a track sheet and the import sheet of
  // the feed before it.
  useEffect(() => {
    setAdding(false);
    setImporting(false);
    // A new release with no track opens the import sheet "Add tracks"
    // (ADR 0224 item 7).
    if (pendingAddTracks === draftFeedId) {
      setImporting(true);
      setPendingAddTracks(null);
    }
  }, [draftFeedId]);
  const collectionState = useCollectionMark();
  const collection = collectionState.mark;
  // Overview checks again each time it opens (ADR 0259 item 18, ADR 0263
  // item 2).
  const releasesOpened = useRef({ shown: false, count: 0 });
  if (view.name === 'overview' && !releasesOpened.current.shown) releasesOpened.current.count += 1;
  releasesOpened.current.shown = view.name === 'overview';
  const refreshInbox = async () => {
    try {
      const answer = await api('/inbox/refresh', { method: 'POST' });
      takeInbox(answer);
      setInboxError(null);
    } catch (error) {
      // The stored rows are available after a failed refresh.
      inboxRead.current = true;
      setInboxError(error);
      readInbox();
    }
  };
  const { results, takes, running, check, remember, limited } = useOutsideChecks(feeds, releasesOpened.current.count, load, refreshInbox);
  const outsideValue = { feeds: feeds || [], results, takes, running, check, remember, limited, version };
  const catalogUndo = catalogUndoButtons(catalogHistory.current.canUndo, view.name, catalogSet?.operation?.kind === 'catalog');
  const panel = leftPanel({
    view, feeds: feeds || [], model: draft.model, vaultOpen: vault === 'open',
    vaultLocked: serverMode && vault === 'locked', narrow, collection, serverMode,
    collectionCount: collectionState.count, open: openRows, inboxCount: inbox?.to_confirm.length || 0,
  });

  const showReleaseLinkError = async (makeInfo) => {
    const { linkError, artistId } = makeInfo;
    setCopyNotice(copyNoticeText(makeInfo));
    if (view.name !== 'feed' || view.id !== artistId) go(newFeedView(artistId));
    // The error compares with the list, so the list must have the release.
    try { await load(); } finally { setReleaseLinkError({ artistId, error: linkError }); }
  };
  useEffect(() => { if (feeds) setReleaseLinkError((shown) => openReleaseLinkError(shown, feeds)); }, [feeds]);

  // A new feed opens its page. The list is loaded before the page opens.
  const addedFeed = async (f, makeInfo, from = view.from) => {
    if (makeInfo?.linkError) return showReleaseLinkError(makeInfo);
    // A page of the collection opens at once, so that no late answer changes
    // the page.
    if (makeInfo?.openId && feeds.some((feed) => feed.id === makeInfo.openId)) {
      if (from) setOpenRows((open) => revealRows(open, from));
      go(newFeedView(f.id, from));
      await load();
      return;
    }
    if (!makeInfo?.collectionLoaded) await load();
    if (makeInfo?.copyFailed) setCopyNotice(copyNoticeText({ ...makeInfo, title: f?.title }));
    if (f && shouldAddTracksAfterNewRelease(makeInfo)) setPendingAddTracks(f.id);
    if (f && from) setOpenRows((open) => revealRows(open, from));
    go(f ? newFeedView(f.id, from) : { name: 'overview' });
  };
  const openAddFeedRow = (item) => item.gatherRole
    ? setGather({ id: item.from.group, role: item.gatherRole })
    : setAddingFeed(item);
  const makeCatalogPage = (title, pick) => {
    setAddingFeed({ open: 'publisher', start: { role: gather.role, below_id: gather.id, title, pick }, from: view });
    setGather(null);
  };
  const openChangeSet = (id) => go(changeSetView({ id, operation: { kind: 'catalog' } }));
  // Record each Catalog change with no Redo (ADR 0254 item 37).
  const catalogChanged = async (answer) => {
    if (answer.nothing_changes || answer.change_set_id == null) return;
    const loaded = await load();
    if (draftFeedId !== null) await draft.load(true);
    let pageStep = null;
    let catalogStep = null;
    const pageOwner = draftFeedId !== null ? draft : null;
    const record = {
      setId: answer.change_set_id,
      step: answer.change_set.catalog_step_ids.at(-1),
      forget() {
        if (pageStep) pageOwner.forgetOperation(pageStep);
        if (catalogStep) catalogHistory.current.forgetOperation(catalogStep);
        catalogRecords.current.delete(record);
      },
    };
    if (!catalogRecordExists(record, loaded ? loaded.catalog : answer.change_set)) return;
    const operation = { undo: async () => {
      try {
        const active = catalogDraft.current;
        if (active.id !== null && !(await active.draft.flush())) throw pageError(t('app-studio-could-not-save-the-edits'));
        const sets = await api('/change-sets');
        const current = sets.find((set) => set.id === record.setId);
        if (!catalogRecordExists(record, current)) await load();
        // The core gives the cause when the step is not the last one.
        if (!current) return;
        const { change_set: remaining } = await api('/catalog/undo', {
          method: 'POST', body: { change_set_id: record.setId, step: record.step },
        });
        record.forget();
        window.dispatchEvent(new CustomEvent(UNDO_COMPLETE, {
          detail: { closedChangeSet: remaining ? null : record.setId },
        }));
        await load();
        const shown = catalogDraft.current;
        if (shown.id !== null) await shown.draft.load(true);
      } finally { record.forget(); }
    } };
    catalogStep = catalogHistory.current.recordOperation(operation);
    if (pageOwner) pageStep = pageOwner.recordOperation(operation);
    catalogRecords.current.add(record);
    setCatalogRevision((value) => value + 1);
  };
  const gathered = async (answer, ids) => {
    await catalogChanged(answer);
    // The user can have opened a different sheet.
    setGather((current) => (current === gather ? null : current));
  };
  const gatherFoundPage = async (id) => {
    if (draftFeedId !== null) await draft.saveFirst();
    const answer = await api(`/feeds/${gather.id}/gather`, { method: 'POST', body: { role: gather.role, page_ids: [id] } });
    await gathered(answer, [id]);
  };
  // The change closes the sheet and keeps the current page open.
  const pageChanged = async (answer, changed = sheetFeed) => {
    await catalogChanged(answer);
    setPageSheet((current) => (current === pageSheet ? null : current));
  };
  const endCatalogDrag = () => { setCatalogDrag(null); setCatalogOver(null); };
  const dropTargets = !narrow && catalogDrag ? pageDropRows(feeds, catalogDrag.page, catalogDrag.above) : [];
  const dropCatalogPage = async (selected) => {
    const dragged = catalogDrag;
    endCatalogDrag();
    if (narrow || !dragged || catalogWorking.current) return;
    const target = selected === null ? null : dropTargets.find((row) => row.id === selected);
    if (selected !== null && !target) return;
    catalogWorking.current = true;
    setCatalogBusy(true);
    setCatalogError(null);
    try {
      if (draftFeedId !== null && !(await draft.flush())) return;
      const { page, above } = dragged;
      let body;
      if (selected === null) body = leaveAllBody(page);
      else {
        const action = target.action;
        const preview = await api(previewPath(page, action, { selected, above }));
        if (pageDropDecision(page, preview) === 'sheet') {
          setPageSheet({ id: page.id, action, above, selected });
          return;
        }
        body = pageChangeBody(action, selected, startSelection(preview));
      }
      const answer = await api(`/feeds/${page.id}/page-change`, { method: 'POST', body });
      await pageChanged(answer, page);
    } catch (error) { setCatalogError(error); }
    finally { catalogWorking.current = false; setCatalogBusy(false); }
  };
  let main;
  // A screen with no bar of its own gets one.
  const withBar = (content) => html`<div><${Bar}><span class="bar-title">Studio</span><//>${content}</div>`;
  if (error) {
    main = withBar(html`<section class="section"><${ErrorNotice} error=${error} /></section>`);
  } else if (feeds === null) {
    main = withBar(html`<section class="section"><p class="empty" role="status">${t('app-loading-your-collection')}</p></section>`);
  } else if (view.name === 'root') {
    main = html`<${RootPage} panel=${panel} go=${go} onLock=${lock} collections=${collectionState.collections} />`;
  } else if (view.name === 'hosts') {
    main = html`<${Hosts} connectors=${connectors} feeds=${feeds} view=${view} onChanged=${() => load()}
      onOpen=${(id) => go({ name: 'feed', id })} onMoved=${async (id) => { await load(); go({ name: 'change-set', id, area: 'hosts' }); }} />`;
  } else if (view.name === 'settings') {
    main = html`<${SettingsPage} view=${view} go=${go} version=${version} />`;
  } else if (view.name === 'inbox') {
    main = html`<${InboxPage} data=${inbox} error=${inboxError} onData=${takeInbox} onRefresh=${refreshInbox}
      feeds=${feeds} connectors=${connectors} onChanged=${load} go=${go} />`;
  } else if (view.name === 'people') {
    // The People list keeps its sort in the navigation record, as a feed
    // group does (ADR 0085 item 8, ADR 0153).
    main = html`<${PeoplePage} feeds=${feeds} go=${go} sort=${view.sort} reversed=${view.reversed === true}
      onOrder=${(order) => go({ ...view, ...order }, { replace: true })} />`;
  } else if (view.name === 'person') {
    main = html`<${PersonPage} key=${view.id} id=${view.id} feeds=${feeds} connectors=${connectors} onListChanged=${load} go=${go} view=${view} pick=${view.pick} tab=${view.tab} />`;
  } else if (view.name === 'check') {
    main = html`<${CheckPage} key=${view.id} id=${view.id} feeds=${feeds} go=${go} />`;
  } else if (view.name === 'wallet') {
    main = html`<${WalletPage} key=${JSON.stringify(recipientKey(view.recipient))} recipient=${view.recipient} feeds=${feeds} go=${go} />`;
  } else if (view.name === 'change-set') {
    main = html`<${ChangeSetPage} key=${view.id} id=${view.id} go=${go} feeds=${feeds} connectors=${connectors} returnView=${nav.entries[nav.index - 1]} onChanged=${() => load()} catalogUndo=${{ ...catalogUndo, undo: undoCatalog }} />`;
  } else if (selected && view.name === 'outline' && panel.kind === 'outline') {
    main = html`<${OutlinePage} feed=${selected} panel=${panel} draft=${draft} changedFeeds=${changedFeeds} feeds=${feeds} go=${go}
      onAdding=${setAdding} onImporting=${setImporting} onAddFeedRow=${openAddFeedRow}
      onChanged=${() => load()} onListChanged=${() => load()} connectors=${connectors} />`;
  } else if (selected) {
    main = html`<${FeedDetail} feed=${selected} feeds=${feeds} draft=${draft} view=${view} go=${go}
      adding=${adding} onAdding=${setAdding} importing=${importing} onImporting=${setImporting} onChanged=${() => load()}
      onListChanged=${() => load()}
      onRemoved=${async () => { await load(); go({ name: 'overview' }, { replace: true }); }} connectors=${connectors}
      differences=${differences.filter((d) => d.feed_id === selected.id)} onRescan=${rescan} />`;
  } else if (view.name === 'releases' && view.group !== undefined) {
    main = html`<${GroupPage} feeds=${catalogFeeds} allFeeds=${feeds} connectors=${connectors} marked=${view.marked}
      group=${view.group} changedFeeds=${changedFeeds} onCatalogChanged=${catalogChanged} onListChanged=${() => load()} onConnect=${() => go({ name: 'hosts' })}
      onOpen=${(id) => go(openFeedView(id, narrow, undefined))} catalogUndo=${{ ...catalogUndo, undo: undoCatalog }} />`;
  } else {
    main = html`<${OverviewPage} feeds=${catalogFeeds} allFeeds=${feeds} connectors=${connectors} marked=${view.marked} catalogSet=${catalogSet} catalogUndo=${{ ...catalogUndo, undo: undoCatalog }}
      filter=${overviewFilter(view)} query=${typeof view.query === 'string' ? view.query : ''}
      changedFeeds=${changedFeeds} onChange=${changeOverview}
      onOpen=${(target) => go(target)}
      onAddedFeed=${addedFeed} onEditHost=${(id) => { load(); go({ name: 'hosts', edit: id }); }} onListChanged=${() => load()} onConnect=${() => go({ name: 'hosts' })} />`;
  }

  const navValue = { destination: view.name, coarse, canBack: canBack(nav), canForward: canForward(nav), back, forward, setLeaveGuard,
    rootButtons: showsRootButtons(nav, narrow), toRoot, go, reloadCollection: load, addCatalogPage: setGather, catalogChanged,
    inbox, setInbox: takeInbox,
    prepareFileMove: async () => { if (draftFeedId !== null) await draft.saveFirst(); },
    fileMovesChanged: (answer) => refreshHostFileChanges(answer, draftFeedId, {
      clearHistories, reloadCollection: load, reloadDraft: () => draft.load(true),
    }),
    // A new release opens with the import sheet "Add tracks" (ADR 0224 item 7).
    addTracksNext: setPendingAddTracks, showReleaseLinkError, releaseLinkError,
    clearReleaseLinkError: () => setReleaseLinkError(null) };
  const panelProps = { panel, draft, changedFeeds, go, showReleases, onAdding: setAdding, onImporting: setImporting, onAddFeedRow: openAddFeedRow,
    collections: collectionState.collections,
    onLock: lock };
  const dragValue = { narrow, busy: catalogBusy, page: narrow ? null : catalogDrag?.page, key: catalogDrag?.key,
    over: catalogOver, targets: dropTargets, start: setCatalogDrag, end: endCatalogDrag, setOver: setCatalogOver, drop: dropCatalogPage };
  return html`<${NavContext.Provider} value=${navValue}><${OutsideContext.Provider} value=${outsideValue}><${CatalogContext.Provider} value=${toggleOpenRow}><${PageActionContext.Provider} value=${setPageSheet}><${CatalogDragContext.Provider} value=${dragValue}><${OpenChangeSetContext.Provider} value=${toolbarSet}><div class="shell">
    ${!narrow && html`<nav class="sidebar" aria-label=${t('app-collection')}>
      <${LeftPanel} ...${panelProps} />
    </nav>`}
    <main class="main" ref=${mainRef}>
      <${MoveRefusal} error=${catalogError} feeds=${feeds}
        onAddHost=${() => { setCatalogError(null); go({ name: 'hosts', add: true }); }}
        onOpenChanges=${(id) => { setCatalogError(null); openChangeSet(id); }} />
      ${copyNotice && html`<div class="notice" role="status"><span>${copyNotice}</span>
        <button class="button quiet icon-button" type="button" aria-label=${t('app-dismiss')} onClick=${() => setCopyNotice(null)}>✕</button></div>`}
      ${differences.length > 0 && !noticeClosed && html`<div class="notice scan-notice" role="status">
        <span>${t('app-studio-found-changes-in-the-library', { count: differences.length })}</span>
        <div class="actions">
          <button class="button" type="button"
            onClick=${() => go({ name: 'feed', id: differences[0].feed_id, page: 'files' })}>${t('app-show')}</button>
          <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} onClick=${() => setNoticeClosed(true)}>✕</button>
        </div>
      </div>`}
      ${main}
    </main>
    ${addingFeed && html`<${AddFeedRowSheet} open=${addingFeed.open} connectors=${connectors} feeds=${feeds}
      start=${addingFeed.start} onAdded=${async (f, info) => {
        if (info?.openId) setAddingFeed(null);
        await addedFeed(f, info, addingFeed.from);
        setAddingFeed((current) => (current === addingFeed ? null : current));
      }}
      onConnect=${() => go({ name: 'hosts' })}
      onClose=${() => setAddingFeed(null)} />`}
    ${pageSheet && sheetFeed && html`<${PageChangeSheet} key=${`${pageSheet.id}-${pageSheet.action}`}
      page=${{ ...sheetFeed, parent_ids: sheetFeed.parent_ids || [], release_ids: sheetFeed.release_ids || [] }}
      action=${pageSheet.action} above=${pageSheet.above} startSelected=${pageSheet.selected} feeds=${feeds} connectors=${connectors} onListChanged=${load}
      prepare=${draftFeedId !== null ? draft.saveFirst : undefined}
      onChanged=${pageChanged}
      onAddHost=${() => { setPageSheet(null); go({ name: 'hosts', add: true }); }}
      onOpenChanges=${(id) => { setPageSheet(null); openChangeSet(id); }}
      onClose=${() => setPageSheet(null)} />`}
    ${gather && feeds.find((feed) => feed.id === gather.id) && html`<${GatherPagesSheet} page=${feeds.find((feed) => feed.id === gather.id)} role=${gather.role}
      feeds=${feeds} prepare=${draftFeedId !== null ? draft.saveFirst : undefined} onMoved=${gathered}
      onMake=${(title) => makeCatalogPage(title)}
      renderSearch=${(fields, parentOpen) => html`<${AddFindSheet} open=${true} embedded=${true} parentOpen=${parentOpen} fields=${fields}
        type=${'publisher'} role=${gather.role} feeds=${feeds} connectors=${connectors}
        onConnect=${() => { setGather(null); go({ name: 'hosts' }); }}
        onPick=${(pick) => makeCatalogPage('', pick)}
        onAdded=${(feed) => gatherFoundPage(feed.id)} onImported=${load}
        onOpen=${(id) => { setGather(null); go(openFeedView(id, false, view)); }} />`}
      onAddHost=${() => { setGather(null); go({ name: 'hosts', add: true }); }}
      onOpenChanges=${(id) => { setGather(null); openChangeSet(id); }}
      onClose=${() => setGather(null)} />`}
  </div><//><//><//><//><//><//>`;
}

// ---- Sign-in and sign-up on a server (ADR 0204, ADR 0056) ----

// The text of a failed auth request. Studio shows its own text for each
// code of the auth routes.
function AuthNotice({ error, importing = false }) {
  if (!error) return null;
  const text = error.code === 'offline' || error.code === 'signer'
    ? error.text
    : (importing && importErrorText(error.code, error.details?.cause)) || nip46ErrorText(error.code);
  return html`<div class="notice error" role="alert">${text}</div>`;
}

// Sign in or sign up with a NIP-07 signer (ADR 0347 items 2 to 8).
// For a new account, the signer encrypts the vault key to its own public key,
// and the server keeps the result as the Nostr wrapper.
async function signerAuth({ invite, recoveryKey }) {
  const signer = window.nostr;
  if (!signer) throw new ApiError(0, 'no_signer', authErrorText('no_signer'));
  if (!signer.nip44) {
    throw new ApiError(0, 'signer', t('app-this-signer-does-not-support'));
  }
  const { challenge } = await authCall('/challenge');
  let event;
  try {
    event = await signer.signEvent(signInEvent(location.origin, challenge, Math.floor(Date.now() / 1000)));
  } catch (error) {
    throw new ApiError(0, 'signer', signerFailText(t('app-the-signer-did-not-sign'), error));
  }
  let result;
  try {
    result = await authCall('/nostr', { body: { event, invite: invite || null, recovery_key: recoveryKey } });
    if (result.sign_in_token) {
      try {
        result = await finishNostrSignIn(result, signer, (body) => authCall('/nostr/open', { body }));
      } catch (error) {
        if (error instanceof ApiError) throw error;
        throw new ApiError(401, 'sign_in_vault_failed', authErrorText('sign_in_vault_failed'));
      }
    }
  } catch (error) {
    if (error.code === 'sign_in_vault_failed') error.recoveryAccount = npubOf(event.pubkey);
    throw error;
  }
  if (result.new_account) {
    csrfToken = result.csrf;
    try {
      const pubkey = event.pubkey;
      const { key } = await api('/vault/signer-key', { method: 'POST' });
      const ciphertext = await checkedNostrWrapper(signer, pubkey, key);
      await api('/vault/nostr-wrapper', { method: 'POST', body: { pubkey, ciphertext } });
    } catch (error) {
      if (error instanceof ApiError) throw error;
      throw new ApiError(0, 'signer', signerFailText(t('app-the-signer-did-not-encrypt'), error));
    }
  }
  csrfToken = result.csrf;
  return result;
}

// ---- A remote signer through NIP-46 (ADR 0056 items 12 to 16) ----

// The wait for a signer. The server answers a request for the state after a
// change or after 25 seconds. The UI asks again until the state changes.
async function nip46Wait(connection, alive) {
  while (alive()) {
    const answer = await exchange(`/auth/v1/nip46/${connection}`, {}, { method: 'GET' });
    const view = nip46State(answer);
    if (view.phase !== 'waiting') return view;
  }
  return null;
}

// End a connection that the user does not use. A failure does not matter.
function nip46Stop(connection) {
  exchange(`/auth/v1/nip46/${connection}`, csrfToken ? { 'X-Studio-CSRF': csrfToken } : {}, { method: 'DELETE' }).catch(() => {});
}

// The page that connects a remote signer and then signs in with it. The page
// starts a `nostrconnect://` connection at once, and the user can paste a
// bunker address instead. `onDone` follows a sign-in, and `onBack` follows
// the Stop button.
function Nip46Page({ title, invite, recoveryKey, onDone, onBack, onConnected = null, alternatives = null, onRecovery = null }) {
  const [link, setLink] = useState(null);
  const [bunker, setBunker] = useState('');
  const [phase, setPhase] = useState('starting');
  const qr = useAction();
  const paste = useAction();
  const current = useRef(null);
  const signerPubkey = useRef(null);
  const alive = useRef(true);

  // Sign in through a connected signer. The connection ID then stops working.
  const signIn = async (connection) => {
    setPhase('signing');
    try {
      // The caller can use the connection for an account import or a new method.
      if (onConnected) {
        await onConnected(connection);
        current.current = null;
        return;
      }
      const result = await authCall(`/nip46/${connection}/signin`, { body: { invite: invite || null, recovery_key: !!recoveryKey } });
      current.current = null;
      csrfToken = result.csrf;
      onDone(result.recovery_key || null, !!result.recovery_replaced);
    } catch (e) {
      if (e.code === 'sign_in_vault_failed') e.recoveryAccount = npubOf(signerPubkey.current);
      setPhase('failed');
      throw e;
    }
  };

  const start = () => qr.run(async () => {
    setPhase('starting');
    const made = await authCall('/nip46/connect', { body: {} });
    current.current = made.connection;
    setLink(made);
    setPhase('waiting');
    const mine = () => alive.current && current.current === made.connection;
    let view;
    try {
      view = await nip46Wait(made.connection, mine);
    } catch (e) {
      // The user ended this connection, for example with a bunker address.
      if (!mine()) return;
      throw e;
    }
    if (!view) return;
    if (view.phase === 'failed') {
      setPhase('failed');
      throw new ApiError(0, view.error, nip46ErrorText(view.error));
    }
    signerPubkey.current = view.pubkey;
    await signIn(made.connection);
  });

  useEffect(() => {
    alive.current = true;
    start();
    return () => {
      alive.current = false;
      if (current.current) nip46Stop(current.current);
    };
  }, []);

  const connectBunker = (event) => {
    event.preventDefault();
    paste.run(async () => {
      const old = current.current;
      current.current = null;
      if (old) nip46Stop(old);
      setPhase('connecting');
      let made;
      try {
        made = await authCall('/nip46/connect', { body: { bunker: bunker.trim() } });
      } catch (e) {
        setPhase('failed');
        throw e;
      }
      current.current = made.connection;
      signerPubkey.current = made.pubkey;
      await signIn(made.connection);
    });
  };

  const waitText = nip46WaitText(phase);
  const waiting = waitText !== null || phase === 'starting';
  return html`<main class="center"><div class="card">
    <${Brand} />
    <div><h1>${title}</h1>
      <p>${t('app-scan-the-qr-code-with')}</p></div>
    ${link && html`<img class="qr" alt=${t('app-qr-code-of-the-signer')} src=${qrSource(link.qr_svg)} width="240" height="240" />`}
    ${link && html`<div class="actions"><a class="button action" href=${link.uri}>${t('app-open-in-the-signer-app')}</a></div>`}
    <form class="form" onSubmit=${connectBunker}>
      <${Field} id="nip46-bunker" label=${t('app-bunker-address')} autocomplete="off" spellcheck="false"
        placeholder="bunker://…" value=${bunker} onInput=${(e) => setBunker(e.target.value)} />
      <div class="actions"><${SubmitButton} busy=${paste.busy || phase === 'signing'} off=${!isBunkerAddress(bunker)}>${t('app-connect')}<//></div>
    </form>
    ${waitText && html`<p role="status">${waitText}</p>`}
    ${phase === 'connecting' && html`<p role="status">${t('app-connecting-to-the-signer')}</p>`}
    ${phase === 'signing' && html`<p role="status">${onConnected ? t('app-allow-the-request-in-your') : t('app-signing-in-allow-the-request')}</p>`}
    <${AuthNotice} error=${paste.error || qr.error} importing=${!!onConnected} />
    ${onRecovery && html`<${SignInRecovery} error=${paste.error || qr.error} onRecovery=${onRecovery} />`}
    ${(paste.error || qr.error) && alternatives}
    <div class="actions">
      ${(waiting || phase === 'failed') && html`<button class="button" type="button" onClick=${onBack}>${waiting ? t('app-stop') : t('app-back')}</button>`}
      ${phase === 'failed' && html`<button class="button action" type="button" onClick=${start}>${t('app-try-again')}</button>`}
    </div>
  </div></main>`;
}

// True when the browser can make and use passkeys (ADR 0056 item 20).
const hasPasskeys = typeof window.PublicKeyCredential === 'function';

// Run a call of `navigator.credentials`. The user can cancel it, and the
// error becomes an `ApiError` with a code that the UI has text for.
async function credentialCall(work) {
  try {
    return await work();
  } catch (e) {
    if (e instanceof ApiError) throw e;
    const code = passkeyBrowserCode(e);
    throw new ApiError(0, code, authErrorText(code));
  }
}

function missingPrf() {
  return new ApiError(422, 'passkey_no_prf', authErrorText('passkey_no_prf'));
}

// Add a passkey to the open vault (ADR 0056 items 21 to 23). The browser
// makes the credential, and then it does one assertion with the PRF
// extension. The server checks both before it trusts the PRF output.
async function registerPasskey(name) {
  const options = await withUnlock(() => authCall('/passkeys/options', { body: {} }));
  const { created, asserted } = await credentialCall(async () => {
    const made = await navigator.credentials.create({ publicKey: creationOptions(options) });
    const again = await navigator.credentials.get({
      publicKey: requestOptions({
        ...options,
        challenge: options.assertion_challenge,
        allow: [toBase64Url(made.rawId)],
      }),
    });
    return { created: made, asserted: again };
  });
  const registration = registrationPayload(created);
  if (!registration) throw new ApiError(0, 'passkey_unsupported', authErrorText('passkey_unsupported'));
  const prf = prfOutputOf(asserted);
  if (!prf) throw missingPrf();
  return authCall('/passkeys', {
    body: { name, registration, assertion: assertionPayload(asserted), prf_output: prf },
  });
}

// Sign in with a passkey, or open the vault with it when a session exists
// (ADR 0056 items 22 and 24). One assertion gives the proof and the PRF output.
async function passkeyAuth() {
  const options = await authCall('/passkey/options', { body: {} });
  const credential = await credentialCall(() => navigator.credentials.get({ publicKey: requestOptions(options) }));
  const prf = prfOutputOf(credential);
  if (!prf) throw missingPrf();
  return authCall('/passkey', { body: { assertion: assertionPayload(credential), prf_output: prf } });
}

function OtherSignInMethods({ methods, attempted, busy, onSelect }) {
  const view = otherSignInMethods(methods, attempted);
  return html`<div class="form"><p>${view.text}</p><div class="auth-methods">
    ${view.buttons.map((button) => html`<button key=${button.id} class="button action" type="button"
      disabled=${busy} onClick=${() => onSelect(button.id)}>${button.label}</button>`)}
  </div></div>`;
}

function SignInRecovery({ error, account = '', onRecovery }) {
  const step = signInRecovery(error, account);
  return step && html`<button class="button action" type="button" onClick=${() => onRecovery(step.account)}>${step.label}</button>`;
}

function SignInPage({ methods, initialMethod = 'email', onDone, onSignUp, onRecovery }) {
  const [email, setEmail] = useState('');
  const [passphrase, setPassphrase] = useState('');
  const [remote, setRemote] = useState(initialMethod === 'remote');
  const [attempted, setAttempted] = useState(initialMethod);
  const { busy, error, run } = useAction();
  const submit = (event) => {
    event.preventDefault();
    setAttempted('email');
    run(async () => {
      const result = await authCall('/signin/email', { body: { email: normalEmail(email), passphrase } });
      csrfToken = result.csrf;
      onDone(null);
    });
  };
  const signer = () => {
    setAttempted('signer');
    return run(async () => {
      const result = await signerAuth({ invite: null, recoveryKey: false });
      onDone(result.recovery_key || null, !!result.recovery_replaced);
    });
  };
  const byPasskey = () => {
    setAttempted('passkey');
    return run(async () => {
      const result = await passkeyAuth();
      csrfToken = result.csrf;
      onDone(null);
    });
  };
  useEffect(() => {
    if (initialMethod === 'signer') signer();
    if (initialMethod === 'passkey') byPasskey();
  }, []);
  const available = methods.filter((id) => id !== 'signer' || !!window.nostr).filter((id) => id !== 'passkey' || hasPasskeys);
  const select = (id) => {
    setRemote(id === 'remote');
    if (id === 'signer') signer();
    else if (id === 'passkey') byPasskey();
    else if (id === 'remote') { setAttempted(id); setRemote(true); }
    else { setAttempted('email'); requestAnimationFrame(() => document.getElementById('sign-in-email')?.focus()); }
  };
  const alternatives = html`<${OtherSignInMethods} methods=${available} attempted=${attempted} busy=${busy} onSelect=${select} />`;
  if (remote) {
    return html`<${Nip46Page} title=${t('app-sign-in-with-amber-or')} invite=${null} recoveryKey=${false}
      onDone=${onDone} onBack=${() => setRemote(false)} alternatives=${alternatives} onRecovery=${onRecovery} />`;
  }
  const rows = signInRows({ signer: available.includes('signer'), remote: available.includes('remote'), passkey: available.includes('passkey') });
  return html`<main class="center"><form class="card auth-screen" onSubmit=${submit}>
    <${Brand} />
    <div><h1>${t('app-sign-in')}</h1></div>
    <${Field} id="sign-in-email" label=${t('app-email-address')} type="email" autocomplete="username" required autofocus
      value=${email} onInput=${(e) => setEmail(e.target.value)} />
    <${SecretField} id="sign-in-passphrase" secret="passphrase" label=${t('app-passphrase')} autocomplete="current-password" required
      value=${passphrase} onInput=${(e) => setPassphrase(e.target.value)} />
    <${AuthNotice} error=${error} />
    <${SignInRecovery} error=${error} account=${normalEmail(email)} onRecovery=${onRecovery} />
    ${error && alternatives}
    <div class="auth-methods">
      <${SubmitButton} busy=${busy} off=${!email.trim() || !passphrase}>${busy ? t('app-signing-in') : t('app-sign-in-2')}<//>
      ${rows.includes('or') && (!error || attempted !== 'email') && html`<div class="auth-divider">${t('app-or')}</div>`}
      ${rows.includes('signer') && (!error || attempted === 'signer') && html`<button class="button action" type="button" disabled=${busy} onClick=${signer}><${Icon} name="nostr" />${t('app-signer-extension-alby-nos2x')}</button>`}
      ${rows.includes('remote') && (!error || attempted === 'remote') && html`<button class="button action" type="button" disabled=${busy} onClick=${() => select('remote')}><${Icon} name="nostr" />${t('app-amber-or-a-bunker')}</button>`}
      ${rows.includes('passkey') && (!error || attempted === 'passkey') && html`<button class="button action" type="button" disabled=${busy} onClick=${byPasskey}><${Icon} name="lock" />${t('app-passkey')}</button>`}
    </div>
    <div class="auth-links"><span>${t('app-no-account')} <button class="button link" type="button" onClick=${onSignUp}>${t('app-make-an-account')}</button></span>
    <span>${t('app-lost-your-sign-in')} <button class="button link" type="button" onClick=${() => onRecovery(normalEmail(email))}>${t('app-use-the-recovery-key')}</button></span></div>
  </form></main>`;
}

// Sign in with the recovery key (ADR 0056 item 3). The session then has a
// limit, and the page "Add a sign-in method" follows.
function RecoveryPage({ onDone, onBack, initialAccount = '' }) {
  const [account, setAccount] = useState(initialAccount);
  const [key, setKey] = useState('');
  const { busy, error, run } = useAction();
  const submit = (event) => {
    event.preventDefault();
    run(async () => {
      const parsed = recoveryAccount(account);
      const result = await authCall('/recovery', {
        body: { account: parsed ? parsed.value : account.trim(), recovery_key: key.trim() },
      });
      csrfToken = result.csrf;
      onDone();
    });
  };
  return html`<main class="center"><form class="card" onSubmit=${submit}>
    <${Brand} />
    <div><h1>${t('app-sign-in-with-the-recovery')}</h1>
      <p>${t('app-give-the-email-address-or')}</p></div>
    <${Field} id="recovery-account" label=${t('app-email-address-or-npub')} autocomplete="username" required autofocus
      value=${account} onInput=${(e) => setAccount(e.target.value)} />
    <${SecretField} id="recovery-key" secret="recovery_key" label=${t('app-recovery-key')} autocomplete="off" required
      value=${key} onInput=${(e) => setKey(e.target.value)} />
    ${error && html`<div class="notice error" role="alert">${error.code === 'offline' ? error.text : recoveryErrorText(error.code)}</div>`}
    <div class="actions">
      <${SubmitButton} busy=${busy} off=${!account.trim() || !key.trim()}>${busy ? t('app-signing-in') : t('app-sign-in-2')}<//>
    </div>
    <button class="button link" type="button" onClick=${onBack}>${t('app-back-to-sign-in')}</button>
  </form></main>`;
}

// The page after a recovery sign-in (ADR 0056 item 3). The session can do
// nothing else until the user adds a sign-in method.
function AddMethodPage() {
  const { session, reload } = useContext(SessionContext);
  const [passphrase, setPassphrase] = useState('');
  const [remote, setRemote] = useState(false);
  const { busy, error, run } = useAction();
  const strength = useStrength(passphrase, true);
  const choices = addMethodChoices(session, !!window.nostr, hasPasskeys);
  const vaultError = splitError(error, ['passphrase_too_short', 'passphrase_too_weak']);
  const passError = passphraseError(passphrase, strength) || vaultError.field;
  const ready = strength && strength.acceptable;
  const byPassphrase = (event) => {
    event.preventDefault();
    if (!ready) return;
    run(async () => {
      await api('/vault/passphrase', { method: 'POST', body: { passphrase } });
      await reload();
    });
  };
  const bySigner = () => run(async () => {
    const signer = window.nostr;
    if (!signer.nip44) {
      throw new ApiError(0, 'signer', t('app-this-signer-does-not-support'));
    }
    try {
      const pubkey = await signer.getPublicKey();
      if (pubkey !== session.pubkey) {
        throw new ApiError(0, 'signer', t('app-this-signer-has-another-key'));
      }
      const { key } = await api('/vault/signer-key', { method: 'POST' });
      const ciphertext = await signer.nip44.encrypt(pubkey, key);
      await api('/vault/nostr-wrapper', { method: 'POST', body: { pubkey, ciphertext } });
    } catch (e) {
      if (e instanceof ApiError) throw e;
      throw new ApiError(0, 'signer', signerFailText(t('app-the-signer-did-not-encrypt'), e));
    }
    await reload();
  });
  const byPasskey = () => run(async () => {
    await registerPasskey(defaultPasskeyName([]));
    await reload();
  });
  const signOut = () => run(() => signOutSession(reload));
  const signerError = error && (error.code === 'signer' || error.code === 'no_signer') ? error : null;
  if (remote) return html`<${Nip46Page} title=${t('app-add-amber-or-a-bunker')} invite=${null} recoveryKey=${false}
    onConnected=${async (connection) => {
      await withUnlock(() => authCall('/nip46/method', { body: { connection } }));
      await reload();
    }} onDone=${reload} onBack=${() => setRemote(false)} />`;
  return html`<main class="center"><div class="card auth-screen">
    <${Brand} />
    <div><h1>${t('app-add-a-sign-in-method')}</h1>
      <p>${t('app-the-recovery-key-opened-the')}</p></div>
    ${choices.includes('passphrase') && html`<form class="form" onSubmit=${byPassphrase} noValidate>
      <${SecretField} id="add-method-passphrase" secret="new_passphrase" label=${t('app-new-passphrase')} autocomplete="new-password" required mark=${false} autofocus
        value=${passphrase} onInput=${(e) => setPassphrase(e.target.value)} error=${passError}>
        <${Meter} strength=${strength} />
      <//>
      <div class="actions">
        <${SubmitButton} busy=${busy} off=${!ready}>${busy ? t('app-saving') : t('app-save-the-passphrase')}<//>
      </div>
    </form>`}
    <div class="auth-methods">
    ${choices.includes('nip07') && html`
      <button class="button action" type="button" disabled=${busy} onClick=${bySigner}>${t('app-use-the-signer-extension')}</button>`}
    ${choices.includes('nip46') && html`
      <button class="button action" type="button" disabled=${busy} onClick=${() => setRemote(true)}><${Icon} name="nostr" />${t('app-amber-or-a-bunker')}</button>`}
    ${choices.includes('passkey') && html`
      <button class="button action" type="button" disabled=${busy} onClick=${byPasskey}>${t('app-use-a-passkey')}</button>`}
    </div>
    ${choices.length === 0 && html`<p class="hint">${t('app-this-account-signs-in-with')}</p>`}
    <${AuthNotice} error=${signerError || vaultError.other} />
    <div class="actions"><button class="button" type="button" disabled=${busy} onClick=${signOut}>${t('app-sign-out')}</button></div>
  </div></main>`;
}

function SignUpPage({ signup, methods, onDone, onSignIn, onImport }) {
  const [email, setEmail] = useState('');
  const [passphrase, setPassphrase] = useState('');
  const [invite, setInvite] = useState('');
  const [recovery, setRecovery] = useState(true);
  const [remote, setRemote] = useState(false);
  const { busy, error, run } = useAction();
  const strength = useStrength(passphrase, true);
  const needInvite = signup === 'invite';
  const serverError = splitError(error, ['passphrase_too_short', 'passphrase_too_weak']);
  const passError = passphraseError(passphrase, strength) || serverError.field;
  const emailError = error && error.code === 'invalid_email' ? t('app-give-an-email-address') : null;
  const ready = strength && strength.acceptable && email.trim() !== '' && (!needInvite || invite.trim() !== '');
  const submit = (event) => {
    event.preventDefault();
    if (!ready) return;
    run(async () => {
      const result = await authCall('/signup/email', {
        body: { email: normalEmail(email), passphrase, invite: needInvite ? invite.trim() : null, recovery_key: recovery },
      });
      csrfToken = result.csrf;
      onDone(result.recovery_key || null, !!result.recovery_replaced);
    });
  };
  const signer = () => run(async () => {
    const result = await signerAuth({ invite: needInvite ? invite.trim() : null, recoveryKey: recovery });
    onDone(result.recovery_key || null, !!result.recovery_replaced);
  });
  if (remote) {
    return html`<${Nip46Page} title=${t('app-sign-up-with-amber-or')} invite=${needInvite ? invite.trim() : null} recoveryKey=${recovery}
      onDone=${onDone} onBack=${() => setRemote(false)} />`;
  }
  const rows = signInRows({ signer: !!window.nostr, remote: true });
  return html`<main class="center"><form class="card auth-screen" onSubmit=${submit} noValidate>
    <${Brand} />
    <div><h1>${t('app-make-an-account-2')}</h1>
      <p>${t('app-your-passphrase-opens-the-vault')}</p></div>
    <${OtherSignInMethods} methods=${methods.filter((id) => id !== 'signer' || !!window.nostr).filter((id) => id !== 'passkey' || hasPasskeys)}
      attempted="email" busy=${busy} onSelect=${onSignIn} />
    <${Field} id="sign-up-email" label=${t('app-email-address')} type="email" autocomplete="username" required autofocus
      error=${emailError} value=${email} onInput=${(e) => setEmail(e.target.value)} />
    ${needInvite && html`<${Field} id="sign-up-invite" label=${t('app-invite-code')} autocomplete="off" required
      value=${invite} onInput=${(e) => setInvite(e.target.value)} />`}
    <${SecretField} id="sign-up-passphrase" secret="passphrase" label=${t('app-passphrase')} autocomplete="new-password" required
      value=${passphrase} onInput=${(e) => setPassphrase(e.target.value)} error=${passError}>
      <${Meter} strength=${strength} />
    <//>
    <label class="check"><input type="checkbox" checked=${recovery} onChange=${(e) => setRecovery(e.target.checked)} />
      ${t('app-make-a-recovery-key-in')}</label>
    <${AuthNotice} error=${serverError.other && error.code !== 'invalid_email' ? error : null} />
    <div class="auth-methods">
      <${SubmitButton} busy=${busy} off=${!ready}>${busy ? t('app-making-the-account') : t('app-make-the-account')}<//>
      ${rows.includes('or') && html`<div class="auth-divider">${t('app-or')}</div>`}
      ${rows.includes('signer') && html`<button class="button action" type="button" disabled=${busy || (needInvite && invite.trim() === '')}
        onClick=${signer}><${Icon} name="nostr" />${t('app-signer-extension-alby-nos2x')}</button>`}
      ${rows.includes('remote') && html`<button class="button action" type="button" disabled=${busy || (needInvite && invite.trim() === '')}
        onClick=${() => setRemote(true)}><${Icon} name="nostr" />${t('app-amber-or-a-bunker')}</button>`}
    </div>
    <div class="actions"><button class="button action" type="button" disabled=${busy} onClick=${onImport}>${t('app-import-an-account')}</button></div>
    <button class="button link" type="button" onClick=${onSignIn}>${t('app-i-have-an-account')}</button>
  </form></main>`;
}

// The pages of a user with no session. After a sign-up, the recovery key
// shows before the shell opens.
function SignedOut({ session, onSignedIn }) {
  const [page, setPage] = useState('sign_in');
  const [method, setMethod] = useState('email');
  const signIn = (method = 'email') => { setMethod(typeof method === 'string' ? method : 'email'); setPage('sign_in'); };
  const [recoveryKey, setRecoveryKey] = useState(null);
  const [recoveryReplaced, setRecoveryReplaced] = useState(false);
  const [recoveryAccountValue, setRecoveryAccountValue] = useState('');
  const done = (key, replaced = false) => {
    if (key) { setRecoveryReplaced(replaced); setRecoveryKey(key); } else onSignedIn();
  };
  if (recoveryKey) {
    return html`<main class="center"><div class="card"><${Brand} />
      ${recoveryReplaced && html`<p role="status">${replacedRecoveryText()}</p>`}
      <${ShowRecoveryKey} recoveryKey=${recoveryKey} onDone=${onSignedIn} /></div></main>`;
  }
  return page === 'sign_in'
    ? html`<${SignInPage} methods=${session.methods || []} initialMethod=${method} onDone=${done} onSignUp=${() => { setMethod('email'); setPage('sign_up'); }} onRecovery=${(account) => { setRecoveryAccountValue(account || ''); setPage('recovery'); }} />`
    : page === 'recovery'
      ? html`<${RecoveryPage} initialAccount=${recoveryAccountValue} onDone=${onSignedIn} onBack=${() => signIn()} />`
      : page === 'import'
        ? html`<${ImportFlow} signup=${session.signup} onDone=${onSignedIn} onBack=${() => setPage('sign_up')} />`
        : html`<${SignUpPage} signup=${session.signup} methods=${session.methods || []} onDone=${done} onSignIn=${signIn}
          onImport=${() => setPage('import')} />`;
}

// The unlock sheet (ADR 0056 items 7 and 10). `onDone(true)` follows an
// unlock. `onDone(false)` follows a close of the sheet.
function UnlockSheet({ session, reason, vaultStep, onDone }) {
  const ref = useSheet(true);
  const [sheetTitle, setSheetTitle] = useState(t('app-unlock-studio'));
  const [passphrase, setPassphrase] = useState('');
  const [recoveryKey, setRecoveryKey] = useState('');
  const { busy, error, run } = useAction();
  const settled = useRef(false);
  const finish = (ok) => {
    if (settled.current) return;
    settled.current = true;
    onDone(ok);
  };
  if (!serverMode) return html`<dialog ref=${ref} class="sheet small" aria-labelledby="unlock-title" onClose=${() => finish(false)}>
    <header><h2 id="unlock-title">${sheetTitle}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body">${reason && html`<p class="hint" role="status">${reason}</p>`}
      <${DesktopUnlockForm} initialMode=${vaultStep || 'passphrase'} fieldId="unlock-sheet" onTitle=${setSheetTitle} onUnlocked=${() => finish(true)} /></div>
    <footer><button class="button" type="button" onClick=${() => ref.current.close()}>${t('app-cancel')}</button></footer>
  </dialog>`;
  const methods = unlockMethods(session, !!window.nostr, hasPasskeys);
  const byPassphrase = (event) => {
    event.preventDefault();
    run(async () => {
      await api('/vault/unlock', { method: 'POST', body: { passphrase } });
      finish(true);
    });
  };
  const byRecovery = (event) => {
    event.preventDefault();
    run(async () => {
      await api('/vault/unlock-recovery', { method: 'POST', body: { recovery_key: recoveryKey.trim() } });
      finish(true);
    });
  };
  const bySigner = () => run(async () => {
    const wrapper = await api('/vault/nostr-wrapper');
    let key;
    try {
      key = await window.nostr.nip44.decrypt(wrapper.pubkey, wrapper.ciphertext);
    } catch (error) {
      throw new ApiError(0, 'signer', signerFailText(t('app-the-signer-did-not-decrypt'), error));
    }
    await api('/vault/unlock-key', { method: 'POST', body: { key } });
    finish(true);
  });
  const byPasskey = () => run(async () => {
    await passkeyAuth();
    finish(true);
  });
  const byRemoteSigner = () => run(async () => {
    await authCall('/nip46/unlock', { body: {} });
    finish(true);
  });
  const passError = splitError(error, ['wrong_key']);
  // A password manager finds its entry by the username. The form thus holds
  // the email of the account in a hidden field, as the sign-in form does.
  const signerError = error && error.code === 'wrong_key' && methods.includes('nip07') && !methods.includes('passphrase') ? error : null;
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="unlock-title" onClose=${() => finish(false)}>
    <header>
      <h2 id="unlock-title">${t('app-unlock-studio')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body">
      <p>${session?.recovery ? t('app-your-recovery-key-opens-the') : t('app-your-passphrase-your-signer-or')}</p>
      ${reason && html`<p class="hint" role="status">${reason}</p>`}
      ${methods.includes('recovery') && html`<form class="form" onSubmit=${byRecovery}>
        <${SecretField} id="unlock-sheet-recovery" secret="recovery_key" label=${t('app-recovery-key')} autocomplete="off" required mark=${false} autofocus
          error=${passError.field} value=${recoveryKey} onInput=${(e) => setRecoveryKey(e.target.value)} />
        <div class="actions"><${SubmitButton} busy=${busy} off=${!recoveryKey.trim()}>${busy ? t('app-unlocking') : t('app-unlock')}<//></div>
      </form>`}
      ${methods.includes('passphrase') && html`<form class="form" onSubmit=${byPassphrase}>
        ${session && session.email && html`<input class="visually-hidden" type="email" autocomplete="username" value=${session.email}
          readonly tabindex="-1" aria-hidden="true" />`}
        <${SecretField} id="unlock-sheet-passphrase" secret="passphrase" label=${t('app-passphrase')} autocomplete="current-password" required mark=${false} autofocus
          error=${passError.field} value=${passphrase} onInput=${(e) => setPassphrase(e.target.value)} />
        <div class="actions"><${SubmitButton} busy=${busy} off=${!passphrase}>${busy ? t('app-unlocking') : t('app-unlock')}<//></div>
      </form>`}
      ${methods.includes('nip07') && html`<div class="actions">
        <button class="button action" type="button" disabled=${busy} onClick=${bySigner}>${t('app-unlock-with-a-signer-extension')}</button></div>`}
      ${methods.includes('nip46') && html`<div class="actions">
        <button class="button action" type="button" disabled=${busy} onClick=${byRemoteSigner}>${t('app-use-the-remote-signer')}</button></div>
        ${busy && html`<p class="hint" role="status">${t('app-allow-the-request-in-your')}</p>`}`}
      ${methods.includes('passkey') && html`<div class="actions">
        <button class="button action" type="button" disabled=${busy} onClick=${byPasskey}>${t('app-use-a-passkey')}</button></div>`}
      ${methods.length === 0 && html`<p class="hint">${t('app-this-account-opens-with-a')}</p>`}
      <${AuthNotice} error=${signerError || passError.other} />
    </div>
    <footer><button class="button" type="button" onClick=${() => ref.current.close()}>${t('app-cancel')}</button></footer>
  </dialog>`;
}

// The session of the signed-in user, and the function that reloads it.
export const SessionContext = createContext(null);

// The passkeys of the account, with "Add a passkey" and "Remove" (ADR 0056
// items 3 and 20 to 23). The browser must support passkeys.
function PasskeyList() {
  const { reload } = useContext(SessionContext);
  const [list, setList] = useState(null);
  const [name, setName] = useState('');
  const { busy, error, run } = useAction();
  const load = useCallback(async () => {
    try {
      const next = await authCall('/passkeys', { method: 'GET' });
      setList(next);
      setName((current) => current || defaultPasskeyName(next));
    } catch (_) {
      setList([]);
    }
  }, []);
  useEffect(() => { load(); }, [load]);
  const add = (event) => {
    event.preventDefault();
    run(async () => {
      await registerPasskey(name.trim() || defaultPasskeyName(list));
      setName('');
      await load();
      await reload();
    });
  };
  const remove = (item) => run(async () => {
    await withUnlock(() => authCall(`/passkeys/${item.credential_id}`, { method: 'DELETE' }));
    setName('');
    await load();
    await reload();
  });
  return html`<form class="form" onSubmit=${add}>
    <h3>${t('app-passkeys')}</h3>
    ${list && list.length > 0 && html`<ul class="passkey-list">
      ${list.map((item) => html`<li key=${item.credential_id}>
        <span>${item.name}<span class="hint"> · ${t('app-added-on-date', { date: displayDate(item.created_at * 1000) })}</span></span>
        <button class="button destructive" type="button" disabled=${busy} onClick=${() => remove(item)}>${t('app-remove')}</button>
      </li>`)}
    </ul>`}
    ${list && list.length === 0 && html`<p class="hint">${t('app-this-account-has-no-passkey')}</p>`}
    <${Field} id="passkey-name" label=${t('app-name-of-the-new-passkey')} autocomplete="off" value=${name}
      onInput=${(e) => setName(e.target.value)} />
    <div class="actions"><${SubmitButton} busy=${busy} className="button action">${busy ? t('app-waiting-for-the-passkey') : t('app-add-a-passkey')}<//></div>
    <${AuthNotice} error=${error} />
  </form>`;
}

// The Account panel of the Settings page, on a server only (ADR 0204 item 31).
function AccountPanel() {
  const { session, reload } = useContext(SessionContext);
  const [deleting, setDeleting] = useState(false);
  const [changingPassphrase, setChangingPassphrase] = useState(false);
  const [lockSettings, setLockSettings] = useState(null);
  useEffect(() => { api('/settings/lock').then(setLockSettings).catch(() => {}); }, []);
  const passphraseRow = accountPassphraseRow(lockSettings);
  const [exporting, setExporting] = useState(false);
  const [typed, setTyped] = useState('');
  const { busy, error, run } = useAction();
  const confirmation = deleteConfirmation(session, typed);
  const closeNotice = () => run(async () => {
    await authCall('/import-notice/close');
    await reload();
  });
  const byEmail = !!session.email;
  const signOut = () => run(() => signOutSession(reload));
  const remove = (event) => {
    event.preventDefault();
    if (!confirmation) return;
    run(async () => {
      await withUnlock(() => authCall('/account/delete', { body: { confirm: confirmation } }));
      await reload();
    });
  };
  return html`<section class="page-section settings-section">
    <h2>${t('app-account')}</h2><div class="group settings-group">
    <dl class="facts"><dt>${byEmail ? t('app-email-address') : t('app-nostr-key')}</dt><dd class="mono" data-fit-allow-break>${accountName(session)}</dd></dl>
    ${passphraseRow && html`<div class="link-row static"><span class="text"><span class="label">${passphraseRow.label}</span></span>
      <button class="button" type="button" onClick=${() => setChangingPassphrase(true)}>${passphraseRow.button}</button></div>`}
    ${changingPassphrase && html`<${ChangePassphraseSheet} onClose=${() => setChangingPassphrase(false)} />`}
    ${showsImportNotice(session) && html`<div class="notice" role="status">
      <strong>${importedNotice({ origin: location.origin, passkeys: hasPasskeys }).strong}</strong>
      ${importedNotice({ origin: location.origin, passkeys: hasPasskeys }).text}
      <div class="actions"><button class="button" type="button" disabled=${busy} onClick=${closeNotice}>${t('app-close')}</button></div>
    </div>`}
    <div class="form"><h3>${t('app-move-this-account')}</h3>
      <p class="hint">${t('app-make-one-file-with-your')}</p>
      <div class="actions"><button class="button action" type="button" disabled=${busy} onClick=${() => setExporting(true)}>${t('app-export-account')}</button></div></div>
    ${exporting && html`<${ExportSheet} onClose=${() => setExporting(false)} />`}
    ${hasPasskeys && html`<${PasskeyList} />`}
    ${deleting
      ? html`<form class="form" onSubmit=${(e) => e.preventDefault()}>
          <p class="hint">${t('app-studio-removes-your-feeds-your')}</p>
          <${Field} id="delete-confirm" label=${t('app-type-to-confirm', { kind: byEmail ? 'email' : 'npub' })}
            autocomplete="off" value=${typed} onInput=${(e) => setTyped(e.target.value)} />
          <div class="actions">
            <button class="button destructive" type="button" disabled=${busy || !confirmation} onClick=${remove}>${busy ? t('app-deleting') : t('app-yes-delete-the-account')}</button>
            <button class="button" type="button" disabled=${busy} onClick=${() => { setDeleting(false); setTyped(''); }}>${t('app-cancel')}</button>
          </div>
        </form>`
      : html`<div class="actions">
          <button class="button destructive" type="button" disabled=${busy} onClick=${() => setDeleting(true)}>${t('app-delete-the-account')}</button>
          <button class="button" type="button" disabled=${busy} onClick=${signOut}>${t('app-sign-out')}</button>
        </div>`}
    <${AuthNotice} error=${error} />
  </div></section>`;
}

// ---- Export and import of an account (ADR 0262) ----

// The sheet that exports the account (screens 1 to 3). It reads the facts,
// asks for a recovery key when no method opens the vault on a different
// server, and then starts the download of the archive. `folder` is the folder
// of a collection that is not open (ADR 0176 item 7), or null for the account
// that is open.
function ExportSheet({ onClose, folder = null }) {
  const ref = useSheet(true);
  const [facts, setFacts] = useState(null);
  const [include, setInclude] = useState(true);
  const [recoveryKey, setRecoveryKey] = useState(null);
  const [kept, setKept] = useState(false);
  const [done, setDone] = useState(false);
  const { busy, error, run } = useAction();
  const factsPath = folder ? `/collections/${folder}/export-facts` : '/account/export-facts';
  const load = () => run(async () => { setFacts(await api(factsPath)); });
  useEffect(() => { load(); }, []);
  const view = facts && exportView(facts, { server: serverMode, includeAssets: include, collection: hasCollections, closed: Boolean(folder) });
  const [making, setMaking] = useState(false);
  const makeKey = () => {
    setMaking(true);
    return run(async () => {
      const key = await makeRecoveryKey();
      setKept(false);
      setRecoveryKey(key);
    }).finally(() => setMaking(false));
  };
  // Studio shows a new recovery key one time only, so the sheet stays open
  // until the user has it.
  const held = making || Boolean(recoveryKey && !kept);
  const exporting = useRef(false);
  // The user can change the check box while Studio makes the vault.
  const choice = useRef(include);
  choice.current = include;
  const send = () => {
    if (exporting.current) return;
    exporting.current = true;
    return run(async () => {
      const made = await api(folder ? `/collections/${folder}/export` : '/account/export', {
        method: 'POST', body: { include_assets: facts?.holds_assets ? choice.current : true },
      });
      if (!ref.current?.open) return;
      saveTicket(made.ticket, made.file_name);
      setRecoveryKey(null);
      setDone(true);
    }).finally(() => { exporting.current = false; });
  };
  // The new vault is in the facts before the export starts. After a failed
  // export the sheet then offers the export, and not a second vault.
  const vaultMade = (key) => {
    setFacts((old) => factsWithVault(old, Boolean(key)));
    if (key) setRecoveryKey(key); else send();
  };
  const assetField = facts?.holds_assets && html`<label class="check"><input type="checkbox" checked=${include}
    onChange=${(e) => setInclude(e.target.checked)} /> ${assetChoice()}</label>`;
  const title = view ? view.title : exportTitle(serverMode, hasCollections);
  let body = null;
  let footer = html`<button class="button" type="button" disabled=${held} onClick=${() => ref.current.close()}>${t('app-cancel')}</button>`;
  if (done) {
    body = html`<div class="notice" role="status"><strong>${EXPORT_DONE.strong}</strong> ${EXPORT_DONE.text}</div>`;
    footer = html`<button class="button primary" type="button" onClick=${() => ref.current.close()}>${t('app-close')}</button>`;
  } else if (recoveryKey) {
    body = html`<div class="form">
      <p>${recoveryKeyText()}</p>
      <${SecretText} id="export-recovery-key" className="recovery" label=${t('app-recovery-key')} secret="recovery_key" value=${recoveryKey} />
      <label class="check"><input type="checkbox" checked=${kept} onChange=${(e) => setKept(e.target.checked)} />
        ${t('app-i-wrote-down-the-recovery')}</label>
      ${assetField}</div>`;
    footer = html`<button class="button primary" type="button" disabled=${busy || !kept} onClick=${send}>${t('app-continue')}</button>`;
  } else if (view?.screen === 'no-vault') {
    body = html`<${CreateVault} heading=${t('app-make-a-vault')} text=${view.intro} buttonLabel=${view.primary} extra=${assetField} onWork=${setMaking} onDone=${vaultMade} />`;
  } else if (view?.screen === 'closed-no-vault') {
    body = html`<p>${view.intro}</p>`;
    footer = html`<button class="button" type="button" onClick=${() => ref.current.close()}>${t('app-close')}</button>`;
  } else if (view) {
    body = html`${view.intro && html`<p>${view.intro}</p>`}
      <div class=${`notice${view.error ? ' error' : ''}`} role="status"><strong>${view.notice.strong}</strong> ${view.notice.text}</div>
      ${view.rows.length > 0 && html`<div class="group rows">${view.rows.map((row) => html`<div key=${row.label} class="link-row static">
        <span class="text"><span class="label">${row.label}</span><span class="summary">${row.summary}</span></span></div>`)}</div>`}
      ${view.checkbox && assetField}
      ${view.size && html`<p class="hint">${view.size}</p>`}
      <p class="hint">${folder && view.screen === 'warn' ? closedExportHint() : view.hint}</p>`;
    footer = html`<button class="button" type="button" disabled=${held} onClick=${() => ref.current.close()}>${t('app-cancel')}</button>
      ${!(folder && view.screen === 'warn') && html`<button class="button primary" type="button" disabled=${busy}
        onClick=${view.screen === 'warn' ? makeKey : send}>${view.primary}</button>`}`;
  } else if (!error) {
    body = html`<p class="empty" role="status">${t('app-reading-the-account')}</p>`;
  }
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="export-title" onClose=${onClose}
    onCancel=${(event) => { if (held) event.preventDefault(); }}>
    <header>
      <h2 id="export-title">${title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body">${body}<${ErrorNotice} error=${error} /></div>
    ${footer && html`<footer>${footer}</footer>`}
  </dialog>`;
}

// The section "Appearance" of the Settings page: the UI scale (ADR 0134) and
// the switch of the editor bar (ADR 0305 item 37). With touch, the system
// gives the size, so the UI scale does not show.
function ScalePanel({ draft, draftState, changed }) {
  const [level, setLevel] = useState(() => normalizeScale(document.documentElement.dataset.uiScale));
  useEffect(() => { if (draftState.values.scale !== undefined) setLevel(draftState.values.scale); }, [draftState.values.scale]);
  const touch = matchMedia('(pointer: coarse)').matches;
  const quiet = draftState.values.quietBar ?? quietBarOn();
  const changeQuiet = (next) => draft('quietBar', quietBarOn(), next);
  const change = (next) => {
    document.documentElement.dataset.uiScale = next;
    measureWindowUnits();
    draft('scale', normalizeScale(localStorage.getItem(SCALE_KEY)), next);
    setLevel(next);
  };
  return html`<section class="page-section settings-section">
    <h2>${t('app-appearance')}</h2><div class="group settings-group">
    ${!touch && html`<div class="field setting-row"><label for="ui-scale">${t('app-ui-scale')}</label>
      <div class="field-body">
        <span class="hint">${t('app-the-size-of-studio-on')}</span>
        <select id="ui-scale" class="button" value=${level} onChange=${(e) => change(e.target.value)}>
          ${uiScales().map(([id, name]) => html`<option value=${id}>${name}</option>`)}
        </select>
        <${SettingsUndo} pending=${changed('scale')} label=${t('app-ui-scale')} target="ui-scale" onUndo=${() => change(draftState.saved.scale)} />
      </div>
    </div>`}
    <label class="check"><input id="quiet-bar" type="checkbox" checked=${quiet} onChange=${(e) => changeQuiet(e.target.checked)} />
      ${quietBarLabel()}</label>
    <${SettingsUndo} pending=${changed('quietBar')} label=${quietBarLabel()} target="quiet-bar" onUndo=${() => changeQuiet(draftState.saved.quietBar)} />
    <p class="hint">${quietBarHint()}</p>
  </div></section>`;
}

// The time before the vault locks (ADR 0142). The core gives the times.
function LockPanel({ draft, draftState, changed, causes }) {
  const [sheet, setSheet] = useState(null);
  const [setting, setSetting] = useState(null);
  const { busy, error, run } = useAction();
  useEffect(() => { run(async () => {
    const setting = await api('/settings/lock');
    draft('lock', String(setting.minutes), String(draftState.values.lock ?? setting.minutes));
    if (setting.start_choices.length) draft('start', setting.start, draftState.values.start ?? setting.start);
    setSetting({ ...setting, minutes: Number(draftState.values.lock ?? setting.minutes), start: draftState.values.start ?? setting.start });
  }); }, []);
  const change = (value) => { draft('lock', String(setting.minutes), String(value)); setSetting({ ...setting, minutes: Number(value) }); };
  const startMenu = lockStartMenu(setting?.start_choices || []);
  return html`<section class="page-section settings-section">
    <h2>${t('app-lock')}</h2><div class="group settings-group">
    <${ErrorNotice} error=${error} />
    ${setting && html`<div class="field setting-row"><label for="lock-minutes">${t('app-lock-studio-after')}</label>
      <div class="field-body">
        <span class="hint">${lockHint()}</span>
        <select id="lock-minutes" class="button" disabled=${busy} value=${String(setting.minutes)} onChange=${(e) => change(e.target.value)}>
          ${setting.choices.map((minutes) => html`<option value=${String(minutes)}>${lockChoiceText(minutes)}</option>`)}
        </select>
        <${SettingsUndo} pending=${changed('lock')} label=${t('app-lock-studio-after')} target="lock-minutes" onUndo=${() => { const value = Number(draftState.saved.lock); setSetting({ ...setting, minutes: value }); draft('lock', String(value), String(value)); }} />
        ${causes.lock && html`<span class="field-error">${causes.lock}</span>`}
      </div>
    </div>`}
    ${setting && startMenu && html`<div class="field setting-row"><label for="lock-start">${t('app-at-start')}</label><div class="field-body">
      <span class="hint">${startHint()}</span>
      <select id="lock-start" class="button" disabled=${busy} value=${setting.start} onChange=${(e) => { draft('start', setting.start, e.target.value); setSetting({ ...setting, start: e.target.value }); }}>
        ${startMenu.map((choice) => html`<option value=${choice.value}>${choice.label}</option>`)}
      </select><${SettingsUndo} pending=${changed('start')} label=${t('app-at-start')} target="lock-start" onUndo=${() => { const value = draftState.saved.start; setSetting({ ...setting, start: value }); draft('start', value, value); }} />${causes.start && html`<span class="field-error">${causes.start}</span>`}
    </div></div>`}
    ${setting && lockCredentialRows(setting.has_recovery_key, !serverMode).map((row) => html`
      <div class="field setting-row"><label for=${`lock-${row.id}`}>${row.label}</label><div class="field-body">
        ${row.text && html`<span class="hint">${[row.text, row.hint].filter(Boolean).join(" ")}</span>`}
        <button id=${`lock-${row.id}`} class="button" type="button" aria-label=${row.button} onClick=${() => setSheet(row)}>${row.button}</button>
      </div></div>`)}
  </div>
  ${sheet?.id === 'passphrase' && html`<${ChangePassphraseSheet} onClose=${() => setSheet(null)} />`}
  ${sheet?.id === 'recovery' && html`<${RecoveryKeySheet} row=${sheet}
    onMade=${() => setSetting((current) => ({ ...current, has_recovery_key: true }))} onClose=${() => setSheet(null)} />`}
  </section>`;
}

// What a close of the window does (ADR 0124 item 29). The route says if this
// shell has a window, so a browser shows no section.
function WindowPanel({ draft, draftState, changed, causes }) {
  const [state, setState] = useState(null);
  useEffect(() => { api('/window-close').then((state) => setState(draftState.values.window === undefined ? state : { ...state, on_close: draftState.values.window }), () => {}); }, []);
  if (!state || !state.available) return null;
  const change = (onClose) => { draft('window', state.on_close || 'tray', onClose); setState({ ...state, on_close: onClose }); };
  return html`<section class="page-section settings-section">
    <h2>${t('app-window')}</h2><div class="group settings-group">
    <div class="field setting-row"><label for="window-close">${t('app-when-i-close-the-window')}</label>
      <div class="field-body">
        <span class="hint">${t('app-a-connected-app-can-only')}</span>
        <select id="window-close" class="button" value=${state.on_close || 'tray'} onChange=${(e) => change(e.target.value)}>
          <option value="tray">${t('app-keep-studio-in-the-tray')}</option>
          <option value="quit">${t('app-quit-studio')}</option>
        </select>
        <${SettingsUndo} pending=${changed('window')} label=${t('app-when-i-close-the-window')} target="window-close" onUndo=${() => change(draftState.saved.window)} />
        ${causes.window && html`<span class="field-error">${causes.window}</span>`}
      </div>
    </div>
  </div></section>`;
}

// The one store of the results of the check for a change from outside (ADR
// 0165 items 5 and 6). It checks each feed after the list loads, and again
// each time the Releases page opens (`key` changes). At most 4 reads run at
// one time (ADR 0259 item 11). No worker runs. A failed request keeps the
// result before it.
function useOutsideChecks(feeds, key, onListChanged, onStartDone) {
  const readLimiter = useRef(null);
  if (!readLimiter.current) readLimiter.current = limiter(OUTSIDE_LIMIT);
  const startDone = useRef(false);
  const startRead = useRef(null);
  const [results, setResults] = useState({});
  const [takes, setTakes] = useState({});
  const [running, setRunning] = useState(() => new Set());
  const runningRef = useRef(new Set());
  // The feeds that had a start step in this page load, and the feeds that
  // wait for an unlock of the vault (ADR 0288 items 1 and 8).
  const attemptedRef = useRef(new Set());
  const waitingRef = useRef(new Set());
  // A feed with a done delete has no file, so the load check does not read it
  // (task 210 item 1).
  const signature = feeds === null ? null : feeds.filter((feed) => feed.host_deleted !== true).map((feed) => feed.id).join(',');
  const read = async (ids, initial = false) => Promise.all(ids.map((id) => readLimiter.current.run(async () => {
    const check = await api(`/feeds/${id}/outside`);
    setResults((old) => ({ ...old, [id]: check }));
    if (startsNow(check, { initial, attempted: attemptedRef.current.has(id), waiting: waitingRef.current.has(id) })) {
      attemptedRef.current.add(id);
      try {
        const answer = await api(`/feeds/${id}/outside/take`, { method: 'POST' });
        waitingRef.current.delete(id);
        setTakes((old) => ({ ...old, [id]: answer.result }));
        if (answer.result === 'taken' || answer.result === 'merged') {
          const fresh = await api(`/feeds/${id}/outside`);
          setResults((old) => ({ ...old, [id]: fresh }));
          // The list gives the new title and art of the taken file (ADR 0315
          // item 1: no notice, so the tile must not keep the old values).
          await onListChanged?.();
        }
      } catch (error) {
        if (error.code === 'vault_locked') waitingRef.current.add(id);
      }
    }
  }).catch(() => {})));
  useEffect(() => {
    if (signature === null) return undefined;
    const previous = startRead.current;
    const pending = (previous || Promise.resolve()).then(() => read(signature ? signature.split(',').map(Number) : [], true));
    const pendingResult = pending.catch(() => {});
    startRead.current = pendingResult;
    pendingResult.then(() => {
      if (!startDone.current && startRead.current === pendingResult) {
        startDone.current = true;
        onStartDone?.();
      }
    });
    return undefined;
  }, [signature, key]);
  // The check that a click on a row with the mark "Not checked" starts (ADR
  // 0230 item 17). A feed that a check reads now is not read again.
  const check = (list) => {
    const ids = list.map((feed) => feed.id).filter((id) => !runningRef.current.has(id));
    if (!ids.length) return;
    ids.forEach((id) => runningRef.current.add(id));
    setRunning(new Set(runningRef.current));
    read(ids).finally(() => { ids.forEach((id) => runningRef.current.delete(id)); setRunning(new Set(runningRef.current)); });
  };
  useEffect(() => {
    const unlocked = () => {
      const ids = [...waitingRef.current];
      read(ids).then(() => { if (ids.length) onStartDone?.(); }).catch(() => {});
    };
    // A write sends the ID of the written feed. The feed is checked again, so
    // the result from before the write does not stay (task 210 item 3).
    const recheck = (event) => check([{ id: event.detail.id }]);
    const take = (event) => setTakes((old) => ({ ...old, [event.detail.id]: event.detail.result }));
    window.addEventListener(UNLOCKED, unlocked);
    window.addEventListener(OUTSIDE_RECHECK, recheck);
    window.addEventListener(OUTSIDE_TAKE, take);
    return () => {
      window.removeEventListener(UNLOCKED, unlocked);
      window.removeEventListener(OUTSIDE_RECHECK, recheck);
      window.removeEventListener(OUTSIDE_TAKE, take);
    };
  }, []);
  // A feed page gives the answer of its own read, so that the panel does not
  // keep an earlier result. `null` removes the result.
  const remember = (id, answer) => setResults((old) => ({ ...old, [id]: answer }));
  // The read of a feed page uses the same limiter, before the reads that
  // wait (ADR 0343 item 12).
  const limited = (work) => readLimiter.current.run(work, true);
  return { results, takes, running, check, remember, limited };
}

// The notices of the check on a feed page (ADR 0343 items 2 to 5 and 14 to 18). Each new
// read of the feed checks again.

function OutsideNotices({ feed, draft, busy, onChanged, onCheck, onListChanged, onMerge }) {
  const [check, setCheck] = useState(null);
  // The feed whose public changes the comparison shows (ADR 0370 item 22).
  const [comparing, setComparing] = useState(null);
  const [localWrite, setLocalWrite] = useState(null);
  const loadNumber = useRef(0);
  // False until the first read of this feed gives its answer.
  const [loaded, setLoaded] = useState(false);
  const { feeds, results, remember, limited, version } = useContext(OutsideContext);
  const [reads, setReads] = useState(0);
  const confirmedHere = useRef(false);
  // The `written_at` of the write that the user dismissed. A new write shows
  // its notice again (ADR 0228 item 8).
  const [dismissedWrite, setDismissedWrite] = useState(null);
  // The notice of the write and its last measured height before the
  // confirmation (ADR 0228 item 10).
  const writeBox = useRef(null);
  const writeHeight = useRef(0);
  const readsRef = useRef(0);
  // The time of the last Check Again, in seconds. The age limit of the write
  // starts again at that time (ADR 0175 item 1).
  const since = useRef(0);
  const { busy: sending, error, run } = useAction();
  const nav = useContext(NavContext);
  // The feed that the page shows now. The answer of a read for a feed that
  // the user left goes only to the panel.
  const shownFeed = useRef(feed.id);
  shownFeed.current = feed.id;
  const mounted = useRef(false);
  useLayoutEffect(() => {
    mounted.current = true;
    return () => { mounted.current = false; };
  }, []);
  const stillHere = () => mounted.current && shownFeed.current === feed.id;
  const load = (local = false) => {
    const number = ++loadNumber.current;
    readsRef.current += 1;
    setReads(readsRef.current);
    const id = feed.id;
    const start = local === true ? api(`/feeds/${id}/outside?local=true`).then((answer) => {
      if (shownFeed.current === id && loadNumber.current === number) setLocalWrite(answer.hidden ? null : answer.last_write);
    }, () => {}) : Promise.resolve();
    return start.then(() => limited(() => api(`/feeds/${id}/outside?index=true`))).then((answer) => {
      remember(id, answer);
      if (shownFeed.current !== id || loadNumber.current !== number) return;
      setCheck(answer);
      setLoaded(true);
      if (onCheck) onCheck(answer);
    }, () => {
      if (shownFeed.current !== id || loadNumber.current !== number) return;
      setCheck(null);
      setLoaded(true);
      if (onCheck) onCheck(null);
    });
  };
  useEffect(() => {
    setCheck(null); setLocalWrite(null); setLoaded(false); if (onCheck) onCheck(null);
    setReads(0); readsRef.current = 0; since.current = 0; confirmedHere.current = false; writeHeight.current = 0;
    load(true);
    return () => { loadNumber.current += 1; };
  }, [feed.id, feed.last_version]);
  useEffect(() => { setDismissedWrite(null); }, [feed.id]);
  useEffect(() => {
    const reload = (event) => {
      if (reloadChecksIndex(event, feed.id)) load();
    };
    window.addEventListener(ANNOUNCE_RELOAD, reload);
    return () => window.removeEventListener(ANNOUNCE_RELOAD, reload);
  }, [feed.id]);
  useEffect(() => {
    const delay = nextNoticeLoad(check, Date.now() / 1000, reads, since.current);
    if (delay === null) return undefined;
    const timer = setTimeout(load, delay);
    return () => clearTimeout(timer);
  }, [check, feed.id, reads]);
  // A Read Again of the page ends when `busy` changes to false. Then the
  // notice loads again, because a podping can be sent (ADR 0189 item 6).
  const wasBusy = useRef(busy);
  useEffect(() => {
    if (wasBusy.current && !busy) load();
    wasBusy.current = busy;
  }, [busy]);
  // The move notice gives a sent line its action after a wait. No new data
  // comes then, so a timer renders the notice again (ADR 0229 item 6).
  const [, setClock] = useState(0);
  useEffect(() => {
    const delay = moveAgainDelay(check, Date.now() / 1000);
    if (delay === null) return undefined;
    const timer = setTimeout(() => setClock((n) => n + 1), delay);
    return () => clearTimeout(timer);
  }, [check, feed.id]);
  const notice = outsideNotice(noticeCheck(check, loaded, results[feed.id]));
  const newer = newerStudioNotice(noticeCheck(check, loaded, results[feed.id])?.writer, version);
  const move = moveNotice(check, Date.now() / 1000);
  const writeWait = writeWaitView(localWrite, { loaded, dismissedAt: dismissedWrite });
  const writtenNow = writeNotice(check, { reads, nowSeconds: Date.now() / 1000, confirmedHere: confirmedHere.current, since: since.current });
  // The confirmation shows only after the page showed that Music Index had
  // not read the write.
  if (writtenNow && writtenNow.kind !== 'confirmed') confirmedHere.current = true;
  const written = writtenNow && check.last_write.written_at !== dismissedWrite ? writtenNow : null;
  // The hidden notice reserves its height while the full check waits.
  const writeLayout = written || (writeWait && writeNotice({ last_write: localWrite }, {
    reads, nowSeconds: Date.now() / 1000, confirmedHere: false, since: since.current,
  }));
  // Measure each notice that is not the confirmation. Each later state of the
  // same write then has at least the greatest height, so the notice does not
  // change its height (ADR 0228 item 10, ADR 0229 item 7). A change of the
  // window size starts the measure again.
  useLayoutEffect(() => {
    if ((writeWait || (written && written.kind !== 'confirmed')) && writeBox.current) writeHeight.current = Math.max(writeHeight.current, writeBox.current.offsetHeight);
  });
  useEffect(() => {
    const reset = () => { writeHeight.current = 0; };
    window.addEventListener('resize', reset);
    return () => window.removeEventListener('resize', reset);
  }, []);
  const writeStyle = (written || writeWait) && writeHeight.current > 0 ? `min-height: ${writeHeight.current}px` : undefined;
  const index = move ? null : indexNotice(check);
  const keep = () => run(async () => {
    await api(`/feeds/${feed.id}/outside/keep`, { method: 'POST' });
    await load();
  });
  const takeNewFile = async () => {
    // With edits, the user confirms the discard first (ADR 0343 item 16).
    // Read the public file again (ADR 0370 items 22 and 23).
    const discard = notice?.keep === true;
    if (discard && !await askConfirm(CONFIRMS.takeNewFile())) return;
    run(async () => {
      if (draft && !(await draft.flush())) return;
      if (discard) await api(`/feeds/${feed.id}/draft`, { method: 'DELETE' });
      const answer = await api(`/feeds/${feed.id}/refresh?public=true`, { method: 'POST' });
      if (draft) await draft.reload();
      await onChanged(answer);
      await load();
    });
  };
  const sendPodping = () => run(async () => {
    await api(`/feeds/${feed.id}/announcements`, { method: 'POST' });
    await load();
  });
  const checkWriteAgain = () => {
    since.current = Date.now() / 1000;
    readsRef.current = 0;
    setReads(0);
    load();
  };
  const openMerge = () => {
    if (onMerge) onMerge();
    else window.dispatchEvent(new CustomEvent(OPEN_MERGE, { detail: { feedId: feed.id } }));
  };
  const follow = () => run(async () => {
    if (draft && !(await draft.flush())) return;
    if (!stillHere()) return;
    const result = await api(`/feeds/${feed.id}/outside/follow`, { method: 'POST' });
    if (!stillHere()) return;
    remember(feed.id, null);
    await onChanged();
    if (!stillHere()) return;
    const review = followMoveReview(feed.id, result);
    if (review) {
      nav.go(mergeFeedView(review.feedId), { replace: true });
    } else {
      await draft?.reload();
      if (stillHere()) await load();
    }
  });
  // "Move It Back…" follows the move, then opens the usual move sheet with
  // the old file host as the target. The write is a return, with the usual
  // review (ADR 0211 item 17).
  const moveBack = () => run(async () => {
    const oldHost = feed.connector_id;
    if (draft && !(await draft.flush())) return;
    if (!stillHere()) return;
    await api(`/feeds/${feed.id}/outside/follow`, { method: 'POST' });
    if (!stillHere()) return;
    remember(feed.id, null);
    await onChanged();
    if (!stillHere()) return;
    await draft?.reload();
    if (!stillHere()) return;
    await load();
    if (!stillHere()) return;
    window.dispatchEvent(new CustomEvent(OPEN_FEED_MOVE, { detail: { id: feed.id, start: oldHost } }));
  });
  const readOnly = readOnlyHostNotice(feed);
  const deleted = deletedNotice(feed);
  const useHost = () => run(async () => { await api(`/feeds/${feed.id}/outside/use-host`, { method: 'POST' }); await onChanged(); });
  return html`${notice && html`<div class=${notice.tone === 'warning' ? 'notice warning' : notice.tone === 'error' ? 'notice error' : 'notice'} role=${notice.tone === 'error' ? 'alert' : 'status'}>
      ${notice.tone === 'warning' ? html`<strong><${Icon} name="alert" />${notice.strong}</strong>` : html`<strong>${notice.strong}</strong>`}
      ${notice.address
        ? html`<p class="notice-fact"><span class="notice-label">${notice.text}</span>
            <span class="mono" data-fit-allow-break>${notice.address}</span>
            ${notice.host && html`<span>${notice.host}</span>`}</p>
          <p class="notice-fact">${notice.after}</p>`
        : html` ${notice.text}`}
      ${notice.dates && html`<p class="notice-fact">${notice.dates}</p>`}
      ${notice.writer && html`<p class="notice-fact">${notice.writer}</p>`}
      <div class="actions">
        ${notice.follow && html`<button class="button action" type="button" disabled=${busy || sending} onClick=${follow}>${t('app-follow-the-move')}</button>`}
        ${notice.back && html`<button class="button action" type="button" disabled=${busy || sending} onClick=${moveBack}>${t('app-move-it-back')}</button>`}
        ${notice.difference && html`<button class="button action" type="button" onClick=${openMerge}>${t('app-show-the-difference')}</button>`}
        ${notice.buttons?.includes('take') && html`<button class="button action" type="button" disabled=${busy || sending} onClick=${takeNewFile}>${t('app-take-the-new-file')}</button>`}
        ${notice.buttons?.includes('compare') && html`<button class="button" type="button" disabled=${busy || sending} onClick=${() => setComparing(feed.id)}>${t('app-show-what-changed')}</button>`}
        ${notice.buttons?.includes('merge') && html`<button class="button action" type="button" disabled=${busy || sending} onClick=${openMerge}>${t('app-merge-my-edits')}</button>`}
        ${notice.buttons?.includes('take_discard') && html`<button class="button" type="button" disabled=${busy || sending} onClick=${takeNewFile}>${t('app-take-the-new-file-discard')}</button>`}
        ${notice.keep && html`<button class="button" type="button" disabled=${busy || sending} onClick=${keep}>${notice.buttons ? t('app-keep-my-draft') : t('app-keep-this-file-host-2')}</button>`}
      </div>
      <${ErrorNotice} error=${error} />
    </div>`}
    ${comparing === feed.id && html`<${OutsideReview} key=${feed.id} feedId=${feed.id} onClose=${() => setComparing(null)} feeds=${feeds} />`}
    ${newer && html`<div class="notice warning" role="status"><strong><${Icon} name="alert" />${newer.strong}</strong></div>`}
    ${readOnly && html`<div class="notice" role="status">${readOnly.text}<div class="actions"><button class="button action" type="button" disabled=${busy || sending} onClick=${readOnly.use ? useHost : () => nav.go({ name: 'hosts' })}>${readOnly.button}</button></div><${ErrorNotice} error=${error} /></div>`}
    ${deleted && html`<div class="notice" role="status">${deleted.text}<div class="actions">
      ${deleted.actions.map((key) => html`<button class="button action" type="button" key=${key} disabled=${busy || sending} onClick=${() => run(() => restoreDeletedFile(feed.id, onListChanged))}>${t('app-put-the-file-back')}</button>`)}
      </div><${ErrorNotice} error=${error} /></div>`}
    ${index && html`<div class="notice" role="status"><strong>${index.strong}</strong> ${tNodes('app-address-and-your-feed-address', {
        index: (words) => html`<span class="mono" data-fit-allow-break>${words}</span>`,
        own: (words) => html`<span class="mono" data-fit-allow-break>${words}</span>`,
      }, { index: index.index ?? '', own: index.own ?? '' })} ${index.after}</div>`}
    ${move && html`<div class="notice" role="status"><strong>${move.strong}</strong>
      <${PodpingLines} lines=${move.lines} disabled=${busy || sending} send=${sendPodping} />
      <${ErrorNotice} error=${error} />
    </div>`}
    ${writeLayout && !move && html`<div class="notice write-notice" role="status" ref=${writeBox} style=${writeStyle}>
      ${writeWait && html`<div class="write-wait"><span class="player-wait" aria-hidden="true"></span><span>${writeWait.text}</span></div>`}
      <div class=${writeWait ? 'write-body held' : 'write-body'} aria-hidden=${writeWait ? 'true' : undefined}>
        <strong class=${writeLayout.kind === 'confirmed' ? 'write-confirmed' : undefined}>${writeLayout.kind === 'confirmed' && html`<${Icon} name="check" />`}${writeLayout.strong}</strong>
        <${PodpingLines} buttons=${false} lines=${writeLayout.lines} disabled=${busy || sending} send=${sendPodping} />
        <div class="actions">
          <button class="button" type="button" onClick=${() => setDismissedWrite(check.last_write.written_at)}>${writeLayout.dismiss}</button>
          ${writeNoticeMenu(writeLayout).length > 0 && html`<${MenuControl} buttonLabel="⋯" chevron=${false} buttonClassName="icon-button"
            accessibleName=${t('app-more-for-the-podping')} menuLabel=${t('app-more')}
            items=${writeNoticeMenu(writeLayout).map((entry) => ({ ...entry, disabled: busy || sending }))}
            onSelect=${(entry) => entry.id === 'check' ? checkWriteAgain() : sendPodping()} />`}
        </div>
        <${ErrorNotice} error=${error} />
      </div>
    </div>`}`;
}

// The podping lines of the notice after a move (ADR 0184) and of the notice
// after a write (ADR 0175 item 1).
function PodpingLines({ lines, disabled, send, buttons = true }) {
  return lines.map((line) => html`<p class=${'podping-line' + (line.state === 'failed' ? ' wrap' : '') + (buttons && line.action ? ' has-action' : '')}><span class=${'status-tag ' + line.state}>${line.state === 'waiting' && html`<span class="player-wait" aria-hidden="true"></span>`}${line.state === 'sent' && html`<${Icon} name="check" />`}<span>${line.tag}${line.time && html`<span class="podping-time"> · ${line.time}</span>`}</span></span> <span class="mono podping-url" title=${line.url}>${line.url}</span>${line.text && html`<span class="podping-url">${line.text}</span>`}
        ${buttons && line.action && html`<button class="button action" type="button" disabled=${disabled} onClick=${send}>${line.action}</button>`}</p>`);
}

// The check box of the check for a change from outside (ADR 0259 item 10).
function OutsidePanel({ draft, draftState, changed, causes }) {
  const [enabled, setEnabled] = useState(null);
  useEffect(() => { api('/settings/outside-check').then((r) => setEnabled(draftState.values.outside ?? r.enabled), () => {}); }, []);
  if (enabled === null) return null;
  const change = (next) => { draft('outside', enabled, next); setEnabled(next); };
  return html`<section class="page-section settings-section">
    <h2>${t('app-outside-changes')}</h2><div class="group settings-group">
    <label class="check"><input id="outside-check" type="checkbox" checked=${enabled} onChange=${(e) => change(e.target.checked)} />
      ${outsideSettingLabel()}</label>
    <${SettingsUndo} pending=${changed('outside')} label=${outsideSettingLabel()} target="outside-check" onUndo=${() => change(draftState.saved.outside)} />
    <p class="hint">${outsideSettingHint()}</p>
    ${causes.outside && html`<span class="field-error">${causes.outside}</span>`}
  </div></section>`;
}

// The version line of Studio from `GET /status`, as the last section of
// General (musicindex ADR 0083 R-VERSION-4). The text can be selected, and
// the button copies the line for a bug report. It has no draft value.
function VersionPanel({ version }) {
  if (version == null) return null;
  const parts = /^(Music Index Studio(?: server)? )([^ ]+)(.*)$/.exec(version);
  return html`<section class="page-section settings-section">
    <h2>${t('app-version')}</h2><div class="group settings-group">
      <p class="version-line"><span class="mono">${parts ? html`${parts[1]}<span data-fit-allow-break>${parts[2]}</span>${parts[3]}` : version}</span><${CopyButton} text=${version} label=${t('app-version-2')} /></p>
    </div>
  </section>`;
}

const COLLECTIONS_CHANGED = 'studio-collections-changed';

// The text of the mark of a collection in the left panel (ADR 0176 item 12).
// A shell with no collections sends no request.
function useCollectionMark() {
  const [collections, setCollections] = useState(null);
  useEffect(() => {
    if (!hasCollections) return undefined;
    const read = () => api('/collections').then((r) => setCollections(r.collections), () => {});
    read();
    // The section "Collections" tells the panel after a change of the list.
    addEventListener(COLLECTIONS_CHANGED, read);
    return () => removeEventListener(COLLECTIONS_CHANGED, read);
  }, []);
  return { mark: collectionMark(collections), count: collections?.length || 0, collections };
}

// The sheet that makes a collection, and then opens it (ADR 0149 items 7 to
// 11 and 14). `kind` is `new`, `copy` or `import`, or null.
function CollectionSheet({ kind, openName, onDone, onClose }) {
  const ref = useSheet(kind !== null);
  const [held, hold] = useHold(ref);
  const [size, setSize] = useState(null);
  const [name, setName] = useState('');
  const { busy, error, run } = useAction();
  useEffect(() => {
    if (kind === null) return;
    setName(collectionSheet(kind, openName, '').start);
    setSize(null);
    if (kind === 'copy') api('/collections/copy-size').then((r) => setSize(sizeText(r.size)), () => {});
  }, [kind]);
  if (kind === null) return html`<dialog ref=${ref} class="sheet small" onClose=${onClose}></dialog>`;
  const words = collectionSheet(kind, openName, size || '…');
  const make = (e) => {
    e.preventDefault();
    run(() => hold(async () => {
      const made = await api(kind === 'copy' ? '/collections/copy' : '/collections', { method: 'POST', body: { name } });
      await onDone(made);
    }));
  };
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="collection-title" onClose=${onClose}>
    <header>
      <h2 id="collection-title">${words.title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <form class="body" id="collection-form" onSubmit=${make}>
      <div class="group rows"><${Field} id="collection-name" label=${t('app-name')} value=${name} onInput=${(e) => setName(e.target.value)} /></div>
      ${words.lines.map((line) => html`<p class="hint" key=${line}>${line}</p>`)}
      ${words.warning && html`<div class="notice error" role="alert"><strong>${words.warning.strong}</strong> ${words.warning.text}</div>`}
      <${ErrorNotice} error=${error} />
    </form>
    <footer><${SubmitButton} busy=${busy} off=${name.trim() === ''} form="collection-form">
      ${busy ? words.busy : words.primary}<//></footer>
  </dialog>`;
}

// The sheet of a row: rename, replace or delete (ADR 0176 items 5 to 9). The
// core refuses a replace and a delete of the open collection, and the row has
// no such button.
function CollectionActionSheet({ kind, collection, onDone, onClose }) {
  const ref = useSheet(true);
  const [held, hold] = useHold(ref);
  const cancelRef = useRef(null);
  const words = collectionAction(kind, collection);
  const [name, setName] = useState(words.start || '');
  const [file, setFile] = useState(null);
  const [exporting, setExporting] = useState(false);
  const picker = useRef(null);
  const { busy, error, run } = useAction();
  const act = () => {
    run(() => hold(async () => {
      if (kind === 'rename') await api(`/collections/${collection.folder}`, { method: 'PATCH', body: { name } });
      else if (kind === 'replace') await sendReplace(collection.folder, file);
      else await api(`/collections/${collection.folder}`, { method: 'DELETE' });
      await onDone();
    }));
  };
  // Enter in the form does not start a destructive action (ADR 0193 item 9).
  const submit = (e) => {
    e.preventDefault();
    if (!words.destructive) act();
  };
  const ready = kind === 'rename' ? name.trim() !== '' : kind !== 'replace' || file !== null;
  useEffect(() => { if (words.destructive) cancelRef.current?.focus(); }, [kind]);
  const onKeyDown = (event) => {
    if (!words.destructive || busy || exporting || !cancelOnEnter({ role: 'destructive' }, event.key, Boolean(event.target.closest('button')))) return;
    event.preventDefault();
    ref.current.close();
  };
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="collection-action-title" onClose=${onClose} onKeyDown=${onKeyDown}>
    <header>
      <h2 id="collection-action-title">${words.title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <form class="body" id="collection-action-form" onSubmit=${submit}>
      ${kind === 'rename' && html`<div class="group rows"><${Field} id="collection-name" label=${t('app-name')} value=${name} onInput=${(e) => setName(e.target.value)} /></div>`}
      ${words.lines.map((line) => html`<p class="hint" key=${line}>${line}</p>`)}
      ${words.file && html`<input ref=${picker} type="file" accept=".tar,application/x-tar" hidden
        onChange=${(e) => setFile(e.target.files[0] || null)} />
        <div class="group rows"><div class="link-row static">
          <span class="text"><span class="label">${file ? file.name : t('app-no-file-selected')}</span>${file && html`<span class="summary">${sizeText(file.size)}</span>`}</span>
          <div class="actions"><button class="button action" type="button" disabled=${busy} onClick=${() => picker.current.click()}>${t('app-select-the-file')}</button></div>
        </div></div>`}
      <${ErrorNotice} error=${error} />
    </form>
    <footer>
      ${words.destructive && html`<button class="button destructive" type="button" disabled=${busy || !ready} onClick=${act}>${busy ? words.busy : words.primary}</button>`}
      ${words.exportFirst && html`<button class="button action" type="button" disabled=${busy} onClick=${() => setExporting(true)}>${t('app-export-first')}</button>`}
      ${words.destructive && html`<button class="button" type="button" ref=${cancelRef} disabled=${held} onClick=${() => ref.current.close()}>${t('app-cancel')}</button>`}
      ${!words.destructive && html`<${SubmitButton} busy=${busy} off=${!ready} form="collection-action-form">${busy ? words.busy : words.primary}<//>`}
    </footer>
    ${exporting && html`<${ExportSheet} folder=${collection.folder} onClose=${() => setExporting(false)} />`}
  </dialog>`;
}

// The section "Collections" of the Settings page, in the desktop app only
// (ADR 0149 items 5 and 6, ADR 0176 items 2, 3 and 10). The core keeps the
// list and applies each rule.
function CollectionsPanel() {
  const [list, setList] = useState(null);
  const [sheet, setSheet] = useState(null);
  const [action, setAction] = useState(null);
  const [exporting, setExporting] = useState(false);
  const [opening, setOpening] = useState(false);
  const { error, run } = useAction();
  const load = () => api('/collections').then((r) => {
    setList(r.collections);
    dispatchEvent(new Event(COLLECTIONS_CHANGED));
  });
  useEffect(() => { if (hasCollections) load().catch(() => {}); }, []);
  if (!list) return null;
  const openName = (list.find((c) => c.open) || {}).name || '';
  // The quit rules can stop a restart, so the text goes after a short time.
  const open = (folder) => run(async () => {
    await openCollection(folder);
    setOpening(true);
    setTimeout(() => setOpening(false), 10000);
  });
  return html`<section class="page-section settings-section">
    <h2>${t('app-collections')}</h2><div class="group settings-group collections-group">
    <p class="hint">${collectionsHint()}</p>
    <div class="group collection-rows">
      ${list.map((collection) => {
        const row = collectionRow(collection);
        const choose = (kind) => setAction({ kind, collection });
        return html`<div class="link-row static collection-row" key=${collection.folder}>
          <span class="text"><span class="label">${row.name}${row.badge && html` <span class="default-tag"><${Icon} name="check" />${row.badge}</span>`}</span>${row.line && html`<span class="summary">${row.line}</span>`}</span>
          <${MenuControl} row=${true} Icon=${Icon} buttonLabel=${t('app-actions')} accessibleName=${t('app-actions-for-name', { name: collection.name })}
            menuLabel=${t('app-actions-for-name', { name: collection.name })} items=${row.actions.map((entry) => ({
              ...entry,
              role: 'menuitem',
            }))} onSelect=${(entry) => {
              if (entry.action === 'open') open(collection.folder);
              else if (entry.action === 'export') setExporting(collection);
              else if (entry.action === 'copy') setSheet('copy');
              else choose(entry.action);
            }} />
        </div>`;
      })}
    </div>
    ${opening && html`<p class="hint" role="status">${openingText()}</p>`}
    <${ErrorNotice} error=${error} />
    <div class="actions">
      ${collectionSectionActions().map((entry) => html`<button class="button action" type="button"
        onClick=${() => setSheet(entry.action)}>${entry.label}</button>`)}
    </div>
    <${CollectionSheet} kind=${sheet} openName=${openName} onClose=${() => setSheet(null)}
      onDone=${async (made) => { await load(); await open(made.folder); setSheet(null); }} />
    ${action && html`<${CollectionActionSheet} kind=${action.kind} collection=${action.collection}
      onClose=${() => setAction(null)} onDone=${async () => { await load(); setAction(null); }} />`}
    ${exporting !== false && html`<${ExportSheet} folder=${exporting && !exporting.open ? exporting.folder : null}
      onClose=${() => setExporting(false)} />`}
  </div></section>`;
}

// The section "Move Studio" of the Settings page on the desktop (ADR 0262
// item 3). A server has "Export Account" in the Account panel.
function MovePanel() {
  const [open, setOpen] = useState(false);
  return html`<section class="page-section settings-section">
    <h2>${t('app-move-studio')}</h2><div class="group settings-group">
    <p class="hint">${t('app-make-one-file-with-your-feeds')}</p>
    <div class="actions"><button class="button action" type="button" onClick=${() => setOpen(true)}>${t('app-export-studio')}</button></div>
    ${open && html`<${ExportSheet} onClose=${() => setOpen(false)} />`}
  </div></section>`;
}

// A call of an import route: the auth routes of a server need no session,
// and the desktop uses its API with the access token.
function importCall(path, options = {}) {
  return serverMode
    ? exchange(`/auth/v1/import${path}`, {}, { method: 'POST', ...options })
    : api(`/import${path}`, { method: 'POST', ...options });
}

// Send a file in parts (ADR 0059). `routes` gives the calls of the upload:
// `start`, `part(upload, n)` and `cancel(upload)`. The result is the ID of the
// upload. A failed part is sent again like the part of a feed upload.
async function sendParts(file, routes, onProgress) {
  const made = await routes.start();
  try {
    for (let n = 0; n < partCount(file.size, made.part_size); n += 1) {
      const range = partRange(n, file.size, made.part_size);
      for (let tries = 0; ; tries += 1) {
        try {
          await routes.part(made.upload, n, file.slice(range.start, range.end));
          break;
        } catch (e) {
          if (!canTryAgain(e) || tries >= RETRY_DELAYS.length) throw e;
          await wait(RETRY_DELAYS[tries]);
        }
      }
      onProgress(range.end);
    }
  } catch (e) {
    routes.cancel(made.upload).catch(() => {});
    throw e;
  }
  return made.upload;
}

// Send the archive of an import. The result is the ID of the upload.
function sendImport(file, invite, onProgress) {
  return sendParts(file, {
    start: () => importCall('', { body: { size: file.size, invite: invite || null } }),
    part: (upload, n, body) => importCall(`/${upload}/parts/${n}`, { method: 'PUT', body }),
    cancel: (upload) => importCall(`/${upload}`, { method: 'DELETE' }),
  }, onProgress);
}

// Send the account file for the replace of a collection, and read it into
// a new folder (ADR 0176 item 8). A file that is not good changes nothing.
async function sendReplace(folder, file) {
  const upload = await sendParts(file, {
    start: () => api(`/collections/${folder}/replace`, { method: 'POST', body: { size: file.size } }),
    part: (id, n, body) => api(`/collection-uploads/${id}/parts/${n}`, { method: 'PUT', body }),
    cancel: (id) => api(`/collection-uploads/${id}`, { method: 'DELETE' }),
  }, () => {});
  return api(`/collection-uploads/${upload}/replace`, { method: 'POST', body: { folder } });
}

// The frame of an import page: a page with a card on a server, a sheet on the
// desktop.
function ImportShell({ title, intro, onClose, children, render }) {
  const ref = useSheet(true);
  const [held, hold] = useHold(ref);
  if (serverMode) {
    return html`<main class="center"><div class="card">
      <${Brand} />
      <div><h1>${title}</h1><p>${intro}</p></div>
      ${render ? render(false, withoutHold) : children}
    </div></main>`;
  }
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="import-title" onClose=${onClose}>
    <header>
      <h2 id="import-title">${title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body"><p>${intro}</p>${render ? render(held, hold) : children}</div>
  </dialog>`;
}

// "Import an Account" (ADR 0262 items 9 to 14, screens 5 to 7). The first
// step selects the file and sends it. The second step opens the vault of the
// file. On a server, `onDone` follows the new session. The desktop reads its
// state again.
function ImportFlow({ signup, onDone, onBack }) {
  const server = serverMode;
  const needInvite = server && signup === 'invite';
  const [invite, setInvite] = useState('');
  const [sending, setSending] = useState(null);
  const [check, setCheck] = useState(null);
  const [mode, setMode] = useState(null);
  const [passphrase, setPassphrase] = useState('');
  const [recoveryKey, setRecoveryKey] = useState('');
  const [email, setEmail] = useState('');
  const [remote, setRemote] = useState(false);
  const [pendingCredential, setPendingCredential] = useState(null);
  const picker = useRef(null);
  const pick = useAction();
  const open = useAction();

  const [dropError, setDropError] = useState(null);
  const choose = (event) => {
    const file = event.target.files && event.target.files[0];
    event.target.value = '';
    if (file) sendFile(file);
  };
  const dropFile = (files) => {
    const result = accountDropResult(files);
    setDropError(result.error || null);
    if (result.file) sendFile(result.file);
  };
  const accountBusy = pick.busy || (needInvite && invite.trim() === '');
  const accountDrop = useFileDrop({ busy: accountBusy, onFiles: dropFile, stop: true });
  const sendFile = (file) => {
    setDropError(null);
    pick.run(async () => {
      setSending({ name: file.name, size: file.size, sent: 0, checking: false });
      try {
        const upload = await sendImport(file, needInvite ? invite.trim() : null,
          (sent) => setSending((current) => ({ ...current, sent })));
        setSending((current) => ({ ...current, checking: true }));
        setCheck(await importCall(`/${upload}/check`));
      } catch (e) {
        setSending(null);
        throw e;
      }
    });
  };

  // End the import that waits, so that the server removes the file.
  const leave = () => {
    if (check) importCall(`/${check.upload}`, { method: 'DELETE' }).catch(() => {});
    onBack();
  };

  const view = check && importOpenView(check, { server, hasNip07: !!window.nostr, mode });
  const requiredFieldCount = Number(!!view?.needsEmail) + Number(view?.secret === 'passphrase' || view?.secret === 'recovery');
  const finish = async (credential, newPassphrase = null) => {
    if (!server && !check.methods.includes('passphrase') && !newPassphrase) {
      setPendingCredential(credential);
      return;
    }
    const body = { ...credential };
    if (view.needsEmail && (credential.passphrase !== undefined || credential.recovery_key !== undefined)) {
      body.email = normalEmail(email);
    }
    if (newPassphrase) body.new_passphrase = newPassphrase;
    const result = await importCall(`/${check.upload}/open`, { body });
    if (server) {
      csrfToken = result.csrf;
      onDone();
    } else {
      location.reload();
    }
  };
  const submit = (event, hold) => {
    event.preventDefault();
    open.run(() => hold(() => finish(view.secret === 'recovery' ? { recovery_key: recoveryKey.trim() } : { passphrase })));
  };
  const bySigner = (hold) => open.run(() => hold(async () => {
    const signer = window.nostr;
    if (!signer.nip44) {
      throw new ApiError(0, 'signer', t('app-this-signer-does-not-support'));
    }
    let pubkey;
    let key;
    try {
      pubkey = await signer.getPublicKey();
      const wrapper = check.nostr_wrappers.find((w) => w.pubkey === pubkey);
      if (!wrapper) throw new ApiError(0, 'pubkey_not_in_archive', importErrorText('pubkey_not_in_archive'));
      key = await signer.nip44.decrypt(pubkey, wrapper.ciphertext);
    } catch (e) {
      if (e instanceof ApiError) throw e;
      throw new ApiError(0, 'signer', signerFailText(t('app-the-signer-did-not-decrypt'), e));
    }
    await finish(server ? { key, pubkey } : { key });
  }));

  if (pendingCredential) return html`<${ImportShell} title=${t('app-set-a-new-passphrase')} intro=${t('app-the-imported-vault-needs-a-passphrase')} onClose=${() => setPendingCredential(null)}
    render=${(held, hold) => html`<${CreateVault} heading=${null} text=${t('app-the-new-passphrase-opens-the')} recoveryChoice=${false}
      buttonLabel=${t('app-save-the-passphrase')} onSave=${(newPassphrase) => hold(() => finish(pendingCredential, newPassphrase))} />`} />`;

  if (remote) {
    return html`<${Nip46Page} title=${t('app-open-the-vault-with-amber')} invite=${null} recoveryKey=${false}
      onConnected=${(connection) => finish({ connection })} onDone=${() => {}} onBack=${() => setRemote(false)} />`;
  }

  if (!check) {
    const row = sending && { label: sending.name, summary: sending.checking ? checkingText() : sendingText(sending.sent, sending.size) };
    return html`<${ImportShell} title=${t('app-import-an-account-2')} intro=${importSelectText(server)} onClose=${onBack}>
      <div class="form">
        ${needInvite && html`<${Field} id="import-invite" label=${t('app-invite-code')} autocomplete="off" required mark=${false}
          value=${invite} onInput=${(e) => setInvite(e.target.value)} />`}
        <input ref=${picker} type="file" accept=".tar,application/x-tar" hidden onChange=${choose} />
        <div class=${dropAreaClass(accountDrop.over, accountBusy)} ...${accountDrop.handlers}>
          <p class="hint drop-text">${t('app-drop-the-account-file-here')}</p>
          <button class="button action" type="button" disabled=${accountBusy}
            onClick=${() => picker.current.click()}>${t('app-select-the-file')}</button>
          ${dropError && html`<p class="field-error" role="alert">${dropError}</p>`}
        </div>
        ${row && html`<div class="group rows"><div class="link-row static">
          <span class="text"><span class="label">${row.label}</span><span class="summary">${row.summary}</span></span></div></div>`}
        <${AuthNotice} error=${pick.error} importing=${true} />
        <p class="hint">${importHint()}</p>
        <button class="button link" type="button" onClick=${onBack}>${server ? t('app-back-to-sign-up') : t('app-cancel')}</button>
      </div>
    <//>`;
  }

  return html`<${ImportShell} title=${t('app-open-the-vault-of-the')} intro=${view.intro} onClose=${leave}
    render=${(held, hold) => html`<form class="form" onSubmit=${(event) => submit(event, hold)}>
      <div class="group rows">${importFacts(check).map((fact) => html`<div key=${fact.label} class="link-row static">
        <span class="text"><span class="label">${fact.label}</span><span class="summary" data-fit-allow-break=${fact.identifier || undefined}>${fact.summary}</span></span></div>`)}</div>
      ${view.needsEmail && html`<${Field} id="import-email" label=${t('app-email-address')} type="email" autocomplete="username" required mark=${requiredFieldCount > 1}
        value=${email} onInput=${(e) => setEmail(e.target.value)} />`}
      ${view.secret === 'passphrase' && html`<${SecretField} id="import-passphrase" secret="passphrase" label=${t('app-passphrase')} autocomplete="current-password" required mark=${requiredFieldCount > 1} autofocus
        value=${passphrase} onInput=${(e) => setPassphrase(e.target.value)} />`}
      ${view.secret === 'recovery' && html`<${SecretField} id="import-recovery-key" secret="recovery_key" label=${t('app-recovery-key')} autocomplete="off" required mark=${requiredFieldCount > 1} autofocus
        value=${recoveryKey} onInput=${(e) => setRecoveryKey(e.target.value)} />`}
      ${view.primary && html`<div class="actions"><${SubmitButton} busy=${open.busy} off=${(view.secret === 'passphrase' ? !passphrase : !recoveryKey.trim()) || (view.needsEmail && !email.trim())}>${open.busy ? t('app-opening-the-vault') : view.primary}<//></div>`}
      ${view.others.map((other) => html`<div key=${other.id} class="actions"><button class="button action" type="button" disabled=${open.busy}
        onClick=${other.id === 'nip07' ? () => bySigner(hold) : other.id === 'nip46' ? () => setRemote(true) : () => setMode(other.id)}>${other.label}</button></div>`)}
      ${view.noMethod && html`<p class="hint">${t('app-this-browser-has-no-way')}</p>`}
      <${AuthNotice} error=${open.error} importing=${true} />
      <button class="button link" type="button" disabled=${held} onClick=${leave}>${t('app-cancel')}</button>
    </form>`} />`;
}

// ---- App ----

// The studio of a user: the desktop, or a signed-in user of a server.
// `epoch` changes after an unlock, so that the studio reads its state again.
function Studio({ epoch }) {
  const [status, setStatus] = useState(null);
  const [library, setLibrary] = useState(null);
  const [error, setError] = useState(null);
  const load = useCallback(async () => {
    try {
      const [nextStatus, nextLibrary] = await Promise.all([api('/status'), api('/library')]);
      if (nextStatus.vault !== 'locked') lockedByUser = false;
      if (!serverMode && nextStatus.vault === 'locked' && !nextStatus.start_unlock_failed && !lockedByUser) {
        try {
          await api('/vault/unlock-device', { method: 'POST' });
          nextStatus.vault = 'open';
        } catch (error) { nextStatus.start_unlock_failed = error?.code !== 'device_unlock_off'; }
      }
      holdAssets = nextStatus.hold_assets !== false;
      setStatus(nextStatus);
      setLibrary(nextLibrary);
      setError(null);
    } catch (e) {
      setError(e);
    }
  }, []);
  useEffect(() => { if (serverMode || token) load(); }, [load, epoch]);

  if (!serverMode && !token) return html`<${NoToken} />`;
  if (error && error.status === 401) {
    return serverMode ? html`<p class="boot" role="status">${t('app-loading-studio')}</p>` : html`<${NoToken} />`;
  }
  if (error) return html`<main class="center"><div class="card"><${Brand} /><${ErrorNotice} error=${error} />
    <div class="actions"><button class="button" type="button" onClick=${load}>${t('app-try-again')}</button></div></div></main>`;
  if (!status || !library) return html`<p class="boot" role="status">${t('app-loading-studio')}</p>`;
  // On a server, a locked vault does not stop the start. A route that needs
  // the vault opens the unlock sheet (ADR 0056 item 9).
  if (status.vault === 'locked' && !serverMode) return html`<${Unlock} onUnlocked=${load} startUnlockFailed=${status.start_unlock_failed} />`;
  // Studio needs its library folder before the editor, so that a write has
  // a release folder to keep the hosted file in (ADR 0036 items 1 and 2).
  if (library.root === null) {
    return html`<${LibrarySheet} defaultRoot=${library.default_root} onDone=${load} />`;
  }
  // A new user with no feed sees the Welcome page in the Shell (ADR 0260
  // item 11). The vault comes when the user first adds a secret (ADR 0020).
  return html`<${Shell} vault=${status.vault} onLock=${load} version=${status.version_line} />`;
}

// Ask the user to confirm an action with a sheet of Studio (musicindex ADR
// 0085 R-CONFIRM-1). `entry` is the result of an entry of `CONFIRMS`. The
// promise gives true for the action button, and false for each other close.
let showConfirm = null;
export function askConfirm(entry) {
  return new Promise((resolve) => {
    if (showConfirm) showConfirm({ entry, resolve });
    else resolve(false);
  });
}

// The sheet of `askConfirm`. It is a modal `dialog`, so it shows above an
// open sheet. The focus starts on "Cancel".
function ConfirmHost() {
  const [ask, setAsk] = useState(null);
  const ref = useRef(null);
  const cancelRef = useRef(null);
  const result = useRef(false);
  const current = useRef(null);
  useEffect(() => {
    showConfirm = (next) => {
      // A new question ends a pending question with "no".
      if (current.current) current.current.resolve(false);
      current.current = next;
      result.current = false;
      setAsk(next);
    };
    return () => { showConfirm = null; };
  }, []);
  useEffect(() => {
    if (!ask || !ref.current) return;
    if (!ref.current.open) ref.current.showModal();
    if (cancelRef.current) cancelRef.current.focus();
  }, [ask]);
  const onClose = () => {
    const done = current.current;
    if (!done) return;
    current.current = null;
    done.resolve(result.current);
    setAsk(null);
  };
  if (!ask) return null;
  const { title, text } = ask.entry;
  const buttons = confirmButtons(ask.entry);
  const onKeyDown = (event) => {
    if (!cancelOnEnter(ask.entry, event.key, Boolean(event.target.closest('button')))) return;
    event.preventDefault();
    cancelRef.current.click();
  };
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="confirm-title" onClose=${onClose} onKeyDown=${onKeyDown}>
    <header>
      <h2 id="confirm-title" data-fit-allow-break>${title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('app-close')} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body">
      ${ask.entry.usersLabel && html`<p>${ask.entry.usersLabel}</p>`}
      ${ask.entry.feeds?.length > 0 && html`<ul class="feed-list" role="list">${ask.entry.feeds.map((feed) => html`<li data-fit-allow-break>${feed}</li>`)}</ul>`}
      ${ask.entry.facts?.map(({ heading, values }) => html`<section class="confirm-facts">
        <h3>${heading}</h3>
        <dl class="facts">${values.map(([label, value]) => html`<dt>${label}</dt><dd data-fit-allow-break>${value}</dd>`)}</dl>
      </section>`)}
      ${ask.entry.notes?.map((note) => html`<p>${note}</p>`)}
      <p>${text}</p>
      ${ask.entry.files && html`<ul>${ask.entry.files.map((path) => html`<li class="mono" data-fit-allow-break>${path}</li>`)}</ul>`}
    </div>
    <footer>
      ${buttons.map((button) => html`<button class=${`button ${button.kind === 'action' ? button.role : ''}`} type="button"
        ref=${button.focus ? cancelRef : null} onClick=${() => { if (button.kind === 'action') result.current = true; ref.current.close(); }}>${button.label}</button>`)}
    </footer>
  </dialog>`;
}

function App() {
  const [session, setSession] = useState(null);
  const [bootError, setBootError] = useState(null);
  const [unlockAsk, setUnlockAsk] = useState(null);
  const [epoch, setEpoch] = useState(0);
  const [, setNameDraws] = useState(0);
  const account = useRef(null);
  useEffect(() => { drawPage = () => setNameDraws((n) => n + 1); }, []);
  const reload = useCallback(async () => {
    try {
      const next = await authCall('/session', { method: 'GET' });
      // The page keeps the undo steps and the edits of an account in memory.
      // A different account gets a new page.
      if (next.signed_in && account.current && !sameAccount(account.current, next)) { location.reload(); return; }
      if (next.signed_in) account.current = next;
      applySession(next);
      setSession(next);
      setBootError(null);
    } catch (e) {
      setBootError(e);
    }
  }, []);
  useEffect(() => { reload(); }, [reload]);
  // A pending unlock ends when the user is no longer signed in.
  // A recovery session can also ask for an unlock.
  useEffect(() => {
    const canUnlock = session && (session.mode === 'local' || session.signed_in);
    if (unlockAsk && !canUnlock) { unlockAsk.resolve(false); setUnlockAsk(null); }
  }, [session, unlockAsk]);
  useEffect(() => {
    onUnlockNeeded = (reason, vaultStep) => new Promise((resolve) => setUnlockAsk({ resolve, reason: reason || null, vaultStep }));
    onSessionLost = () => {
      csrfToken = null;
      setSession((current) => (current && current.mode === 'server'
        ? { mode: 'server', signup: current.signup, signed_in: false } : current));
    };
    return () => { onUnlockNeeded = null; onSessionLost = null; };
  }, []);

  if (bootError) {
    return html`<main class="center"><div class="card"><${Brand} /><${ErrorNotice} error=${bootError} />
      <div class="actions"><button class="button" type="button" onClick=${reload}>${t('app-try-again')}</button></div></div></main>`;
  }
  if (!session) return html`<p class="boot" role="status">${t('app-loading-studio')}</p>`;
  const view = bootView(session, null);
  let body;
  if (view === 'local') {
    body = html`<${Studio} epoch=${epoch} />`;
  } else if (view === 'sign_in') {
    body = html`<${SignedOut} session=${session} onSignedIn=${reload} />`;
  } else if (view === 'add_method') {
    body = html`<${SessionContext.Provider} value=${{ session, reload }}><${AddMethodPage} /><//>`;
  } else {
    body = html`<${SessionContext.Provider} value=${{ session, reload }}><${Studio} epoch=${epoch} /><//>`;
  }
  const closeUnlock = (ok) => {
    unlockAsk.resolve(ok);
    setUnlockAsk(null);
    if (ok) {
      setEpoch((n) => n + 1);
      window.dispatchEvent(new Event(UNLOCKED));
    }
  };
  return html`<${DeleteUndoProvider} api=${api}>${body}<${DownloadNotice} showFolder=${session?.show_folder} /><${ConfirmHost} />${unlockAsk && (view === 'shell' || view === 'add_method' || view === 'local') && html`<${UnlockSheet} session=${session} reason=${unlockAsk.reason} vaultStep=${unlockAsk.vaultStep} onDone=${closeUnlock} />`}</${DeleteUndoProvider}>`;
}

watchFileDrags(window, document.documentElement);
// The stored UI scale is on the page before the first render (ADR 0134).
measureWindowUnits();
window.addEventListener('keydown', askSheetOnEscape);

// The page has no texts after a failed load, so this message is English and is
// not in a text file.
async function start() {
  const root = document.getElementById('app');
  try {
    await loadTexts();
  } catch (error) {
    console.error(error);
    // This Preact tree does not take the place of the line in `index.html`.
    document.querySelector('p.boot')?.remove();
    render(html`<main class="boot"><div role="alert"><p>Studio could not load its texts.</p>
      <div class="actions"><button class="button" type="button" onClick=${start}>Try Again</button></div></div></main>`, root);
    return;
  }
  render(html`<${App} />`, root);
}
start();
