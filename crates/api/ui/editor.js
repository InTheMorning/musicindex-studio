import { outsideReviewPath } from './outsidecheck.js';
import { clockTime, displayDate, displayDateTime, trackPublicationNote, withItemDate } from './datetime.js';
import { missingFileFinding, filePickerMatch, filePickerPath, addressLine, keptOperations } from './fileaddress.js';
import { SaveNotice } from './savenoticeview.js';
import { uploadSheetModel, folderUploadView, uploadProgress } from './manualupload.js';
// The album editor (task 011, ADR 0022), its pages (task 014c, ADR 0029
// items 5 to 10) and its toolbar and sheets (task 014b, ADR 0029). The UI
// edits the typed model of the draft. Each list entry carries its key, and
// the draft saves automatically.
import { html, useState, useEffect, useLayoutEffect, useRef, createContext, useContext } from './vendor/htm-preact-standalone.module.js';
import { useDeleteUndo, undoNoticeText } from './undonotice.js';
import { CONFIRMS, cancelOnEnter, fileHasSource } from './confirms.js';
import { VIEWS, VIEW_LABELS, VIEW_HINTS, fullFileHint, normalizeView, shownLines, codePieces, codeRuns, localTimeNote, runs, commonIndent, stripIndent, moreLabel, fieldRows, guardRow, changeKeys, mergeTitle, mergeIntro, MERGE_HEADINGS, mergeRows, mergeReady, showsExamine, streamProblemRows, replacedGeneratorNotice, audioReplacementRows, missingFileRows, fileMoveRows, badValuesView, guidText, guidTextKey, reviewDiffs, reviewCheckToken, reviewGuidBlocked, showHiddenReviewNotice, diffHasWork, sameDraftText } from './review.js';
import { addReleasesToArtist, LoadErrorNotice, FeedCheckRow, ArtWithDot, onSegmentKey, dropAreaClass, useFileDrop, api, repairOnBlur, saveTicket, useMedia, assetMode, askConfirm, CopyButton, RoleMenu, useRoleList, useFoundRoles, sendInParts, finishPartUpload, DateTimeField, DurationField, Field, AreaField, ChoiceSelect, SearchField, SearchInput, ErrorNotice, useAction, useHold, addressSource, ImageThumb, useImage, useHeldFiles, heldFilesNow, SessionContext, Icon, AddFeedRowSheet, inDesktopApp, NavContext, PageTabs, SubmitButton, useNarrow, CatalogRowMenu } from './app.js';
import { cannotOpen, draftOpenFailureTitle, errorLine, errorStep, pageError } from './errors.js';
import { AlbumPayments, TrackPayments } from './values.js';
import { PickerLayout, RowList, PickFillRow, FindOneSheet, PickFold, TakenTag, SearchResults, useFieldList } from './pickers.js';
import { PersonArt, useLookup, useProfiles, useReviewFindings, ReviewPanels, ReviewCorrectSheet } from './peoplepages.js';
import { onListKey, onTreeKey } from './listkeys.js';
import { creditPickRows, supportPickRows, creditChoices, creditFillRows, creditFillText, creditFillValue, creditFillNote, creditFillNoteText, fundingChoices, nostrChoices, withPersonValues, filterRows, nostrPickRows, feedWord, memberRowLine, memberSectionNote, applyProposals, currentPeopleProposals, proposalAt, proposalUnder, flatProposals, fromPeopleSummary, isChangedField, isChangedEntry, isChangedList, changeSetView, nostrPictureProposal } from './people.js';
import { withCids, STATUS, clearHistories } from './draft.js';
import { roleSummary } from './roles.js';
import { useAskConfirm } from './inboxpage.js';
import { releaseLinkState } from './inbox.js';
import { feedKind, toolbarStatus, statusInHead, showsChangeSet, ROLES, FIRST_CLASS_ROLES, roleWord, roleHint, keptRoleFolds, linkRoleChoices, roleChoice, toggleRole, trackKeys, trackIndexOf, moveOpenTrack, itemFieldTarget, isMusic, isRelease, isPublisher, isPlaylist, isPodcast, isPersonFeed, podcastSections, podcastEpisodes, episodeInsertPosition, episodeNeighbors, itemGuidText, isReadOnly, reviewHost, moveNote, byName, newFeedView, pageLevel, pagePath, publisherGroups, entryFeed, isReleaseEntry, moveRelease, moveTarget, pageStateView, addReleasesSheet, toggleMusicIndexPick } from './shell.js';
import { editorBarParts, quietBarOn } from './quietbar.js';
import { HostPicker, hostPickerGroups } from './hostpicker.js';
import { MenuControl } from './menu.js';
import { isLiveItem, liveKey, liveDot, nextAction, showToRepeat, showSummary, statusLabel, grantHistory, grantBoxState, hostUsesSigner, OTHER_TYPE, typeIsSelected, typeMenuState, filledType, checkLine, checkTypeWarning, hasBadAddress, problemGroup, setLiveStreamType, viewAfterLiveGone, withoutLive, liveValueView } from './live.js';
import { feedGrantRows, feedGrantChoices, feedGrantPermissions, draftBlockedNotice } from './apps.js';
import { subscribeFilePicker, checkRows, unreadableRows, hasFeedGrant, checkTexts, pageRefusalView, indexWarningView, refusalPageCandidates, linkedRefusalView, NEW_PAGE_CHOICE, guidChangeView, repairAddresses, wrongAddressSet, COPY_SHEET_TEXT, WAYS_SHEET_TEXT, proposalsPanelView, durationRow, durationItems, durationReadText, pubDateRow, withDurations } from './feedcheck.js';
import { plainAddress } from './media.js';
import { addressBreaks, addressParts } from './breaks.js';
import { buildDateNotices } from './builddate.js';
import { versionLabel, lockLine, hasSpace, spaceNotice, newFeedAddress, newFeedAddressLine, libraryFolderRow } from './feedfacts.js';
import { refusalView, refusalOfError, noticeViews, blocksWrite, repairRoute, returnWarning, replacesPointerNote } from './movelink.js';
import { pickFromIndex, remoteItemFromPick, addTrack, hasTrack, removeTrack, trackRow, tracksSummary, remoteFeedFromPick, pickFromCollectionFeed, addRecommended, removeRecommended, recommendedRow, recommendedMark } from './playlist.js';
import { moveTo, trackMenu, trackArt } from './order.js';
import { announceSkipLine, announceStatus, announceHint, isWaiting, announceFooterLabel } from './announce.js';
import { npubOf, eventsToSign, signAll, signErrorText, signSummary, signProgressLabel, SignError, remoteSigner, signerChoice, signerNeed } from './signing.js';
import { SignerConnect } from './signer.js';
import { progressPercent, sharedTitles, sharedTitleText, orderedAudioRows, importPlace, defaultImageUse, importNameParts, guessKind, fieldImportPlace, importRows, requestImportNames } from './upload.js';
import { conflictFeedView } from './outsidecheck.js';
import { conflictNotice } from './conflict.js';
import { coverOf, coverConflict } from './cover.js';
import { platformBlocks } from './listing.js';
import { pageSequence, trackTabs, trackTabChangeCounts } from './pages.js';
import { deleteWrite } from './feeddelete.js';
import { releaseKindOptions, shouldAddTracksAfterNewRelease, addMenuEntries } from './addfeeds.js';
import { releaseCreditFields, NEW_PAGE_PREFIX, pageSheet, pageNow, pageChoiceRows, pageReleaseRows, previewPath,
  pageChangeBody, startSelection, pageSheetResult, gatherPagesModel } from './movepages.js';
import { nextStep, firstStart, releaseAdd, releaseArtistChoices, FIRST_STEPS, HOST_STEP } from './welcome.js';
import {
  fileState, fileStatus, canDownloadToDevice, canCopyFile, missingCount, missingNotice, reviewNotice,
  SERVER_NOTICE, addTracksNotice, ENTRY_TEXT, sizeText,
} from './assets.js';
import { isExplicit } from './explicit.js';
import { op3Hint, op3Page } from './op3.js';
import { shortKey, keyRowView, feedKey, withFeedKey, sourceText, withPersonKey } from './nostrkey.js';
import { usesAlbumCredits, withTrackCredits, withAlbumCredits, usesAlbumFundings, withTrackFundings, withAlbumFundings, creditNameChange, creditSummary } from './credits.js';
import { readDuration, durationText } from './duration.js';
import { mediaSource, metadataRead, playerNotice, canPlay, playerError, isPlaceholderAddress, playerStartingText, PLAYER_STARTING_DELAY_MS, playerMark, playWasReplaced, playerProgress } from './media.js';
import { shortType as formatLabel, propertiesSummary, propertiesOpen, propertyRows, propertiesNotice, trackAudioNotice, needsMetadataRead, clockText } from './audio.js';
import { MOVE_SCOPES, fileHostRows, planRows, stayRows, deleteLabel, deleteAllLabel, deleteNote, waitLabel, waitingView, readyNotice, partMoveNotice, existsRefusalView, addDisabled, replacesCopyNote, replaceWarning, indexNeedsRead, INDEX_READ_AGAIN_MS } from './releasemove.js';
import { PURPOSES, purposeTokens, withPurpose, imageFacts, artworkSummary, artworkPreview } from './artwork.js';
import { fieldKind, sources, hostTree, canSelect, reasonText, acceptsFile, dropResult, addsAsTrackFile, refusedText, wrongKindText, replacedAddresses, selectedFacts, selectedFactsRequest, pickerListNotices, uploadOptions, TRACK_FILES_ACCEPT } from './picker.js';
import { deleteChoices, leftoverLine, deleteButtonEnabled, retireSteps, retireHeadLine, retireBlockShown, domainLine, deletePoints, operationNote, refusedDelete, manualDeleteView, retireCheckWindow, deleteFileList } from './feeddelete.js';
import { folderWriteReview, writeResult, alsoRows, rowsToWrite, pageWriteFailed, writeInOrder, neverWritten, removeLabel, typeCode, reviewRemoveLabel, discardFailureTitle, alsoWriteHint } from './writeresult.js';
import { undoKey } from './undohistory.js';
import { changedFieldButton, changeCount, changeCountForPaths, changeCountName, changeCountLabel } from './changemark.js';
import { roleMovesModel } from './rolemoves.js';
import { manualUploadRows, shownUploadFeed, manualNewAddressWarning, MANUAL_UPLOAD_TEXT } from './manualupload.js';
import { t, tNodes } from './text.js';
import { podcastChoiceLabel } from './review.js';

// A text where only each web address can break inside a word (musicindex ADR
// 0065 R-FIT-3 item 3).
export const breakableText = (text, atSeparators = false) => addressParts(text).map((part) => {
  if (!part.address) return part.text;
  const content = atSeparators
    ? addressBreaks(part.text).map((word, index) => html`${index > 0 && html`<wbr />`}${word}`)
    : part.text;
  return html`<span class="breakable-value" data-fit-allow-break>${content}</span>`;
});

function breakableValues(text, ...values) {
  let parts = [text];
  for (const value of new Set(values.filter(Boolean))) {
    parts = parts.flatMap((part) => typeof part === 'string'
      ? part.split(value).flatMap((word, index) => index ? [html`<span class="breakable-value" data-fit-allow-break>${value}</span>`, word] : [word])
      : [part]);
  }
  return parts;
}

// `values.js` imports `withCids` from this file, so that it does not need
// to know that the draft moved to `draft.js`.
export { withCids } from './draft.js';

// ---- Fields ----

// The text of an optional field. An empty field is `null`, and the writer then
// removes the element (ADR 0022 item 6).
const optional = (text) => (text === '' ? null : text);

const badAddress = () => t('editor-this-is-not-a-full');

// A text field. An address field gives its model path in `address`. The
// field then shows red text when the core finds the address not correct
// (ADR 0023 item 4). `address` can be a list of model paths.
export function TextField({ id, label, value, onChange, required = false, mark = true, address, path = null, bad = [], error: fieldError = null, proposal = null, onUseProposal = null, rootProps: suppliedRootProps = {}, children = null, filePick = null, ...rest }) {
  const changeState = useContext(ChangeContext);
  const marked = isChangedField(path, changeState.changedPlaces);
  const paths = [].concat(address || []);
  const error = fieldError || (paths.some((path) => hasBadAddress(bad, path)) ? badAddress() : null);
  const blur = rest.type === 'url' ? async (event) => {
    let next = event.currentTarget.value;
    const ticket = filePick?.addressTicket();
    const old = filePick?.addressOld();
    await repairOnBlur(event, (repair) => { next = repair; onChange(repair, null); });
    if (filePick?.addressCurrent(ticket)) filePick.addressBlur(next, ticket, old);
  } : rest.onBlur;
  // A People proposal shows as grey text in the empty field, with **Use**
  // below it (ADR 0280 item 2). The value is not in the draft. The children
  // of the caller, such as Choose… of a file field, come after it.
  return html`<${Field} id=${id} label=${label} required=${required} mark=${mark} rootProps=${{ ...suppliedRootProps, class: ['field', suppliedRootProps.class, marked ? 'changed-field' : ''].filter(Boolean).join(' ') }} ...${rest} placeholder=${proposal ? proposal.value : rest.placeholder} value=${value ?? ''} error=${error}
    onFocus=${(e) => { rest.onFocus?.(e); filePick?.addressFocus(e.target.value); }}
    onInput=${(e) => { filePick?.addressChanged(); onChange(required ? e.target.value : optional(e.target.value)); }} onBlur=${blur}>
    ${proposal && html`<div class="file-choose"><button class="button action" type="button" aria-label=${t('editor-use-value', { value: proposal.value })} onClick=${onUseProposal}>${t('editor-use')}</button>
      <span class="hint">${t('editor-from-people')}</span></div>`}
    ${children}
    ${filePick && html`<${FileAddressLine} pick=${filePick} fields=${paths} value=${value} onChange=${onChange} />`}
    ${marked && html`<${ChangedMark} path=${path} label=${label} target=${id} />`}
  <//>`;
}

function TextArea({ id, label, value, onChange, path = null }) {
  const { changedPlaces } = useContext(ChangeContext);
  const marked = isChangedField(path, changedPlaces);
  return html`<div class=${`field${marked ? ' changed-field' : ''}`}>
    <label for=${id}>${label}</label>
    <div class="field-body"><textarea id=${id} value=${value ?? ''} onInput=${(e) => onChange(optional(e.target.value))}></textarea>
      ${marked && html`<${ChangedMark} path=${path} label=${label} target=${id} />`}</div>
  </div>`;
}

// Change one field of an object.
export const set = (object, name, value) => ({ ...object, [name]: value });

// Change one entry of a list.
export const setAt = (list, index, entry) => list.map((e, i) => (i === index ? entry : e));

function move(list, index, by) {
  const target = index + by;
  if (target < 0 || target >= list.length) return list;
  const copy = [...list];
  [copy[index], copy[target]] = [copy[target], copy[index]];
  return copy;
}

// The position menu of one entry of a list (ADR 0081). A selection moves the
// entry to that position. `name` completes "Position of …".
export function PositionSelect({ id, index, count, name, disabled, onMove }) {
  return html`<select id=${id} class="position" aria-label=${t('editor-position-of-name', { name })} value=${String(index)}
    disabled=${disabled || count < 2} onChange=${(e) => onMove(Number(e.target.value))}>
    ${Array.from({ length: count }, (_, i) => html`<option value=${String(i)}>${i + 1}</option>`)}
  </select>`;
}

// The buttons that move or remove one entry of a list (ADR 0037 item 1).
// "Move up" and "Move down" change no value, so each is a normal button.
// "Remove" takes an entry out of the list, so it is destructive.
export function EntryActions({ list, index, name, onChange }) {
  return html`<div class="actions">
    <button class="button destructive" type="button"
      aria-label=${t('editor-remove-name', { name })} onClick=${() => onChange(list.filter((_, i) => i !== index))}>${t('editor-remove')}</button>
    <button class="button" type="button" disabled=${index === 0}
      aria-label=${t('editor-move-up-name', { name })} onClick=${() => onChange(move(list, index, -1))}>${t('editor-move-up')}</button>
    <button class="button" type="button" disabled=${index === list.length - 1}
      aria-label=${t('editor-move-down-name', { name })} onClick=${() => onChange(move(list, index, 1))}>${t('editor-move-down')}</button>
  </div>`;
}

// ---- Summary lines (ADR 0028) ----
// Each entry of a list is one summary line that opens. Entries with the same
// group name open one at a time. An entry that the user added starts open.

export const startOpen = new Set();

// A ref that opens a new entry one time, after the browser inserted it. An
// entry that is open at insertion closes when its group has an open entry,
// so the open must come after the insertion. The browser then closes the
// other entry of the group.
export const openOnce = (cid) => (element) => {
  if (element && startOpen.has(cid)) {
    startOpen.delete(cid);
    element.open = true;
  }
};

export function EntryRow({ group, cid, summary, children, listIndex, current, setCurrent, changedPath = null, changedLabel = t('editor-entry') }) {
  const [expanded, setExpanded] = useState(false);
  const changeState = useContext(ChangeContext);
  const open = openOnce(cid);
  const openEntry = (element) => {
    open(element);
    if (element && element.open) setExpanded(true);
  };
  const inList = listIndex !== undefined;
  return html`<details class="entry-row" name=${group} key=${cid} ref=${openEntry}
      onToggle=${(event) => setExpanded(event.currentTarget.open)}
      onfocusin=${inList ? () => setCurrent(listIndex) : undefined}
      onKeyDown=${inList ? (event) => onListKey(event, current, setCurrent) : undefined}>
    <summary data-list-row=${inList ? 'true' : undefined} tabindex=${inList ? (current === listIndex ? 0 : -1) : undefined}
      aria-expanded=${inList ? String(expanded) : undefined}>${summary}${isChangedEntry(changedPath, changeState.changedPlaces) && html` <${ChangedCount} path=${changedPath} label=${changedLabel} />`}</summary>
    <div class="form">${children}</div>
  </details>`;
}

// Add an entry that starts open.
export function addOpen(list, blank) {
  const added = withCids([blank])[0];
  startOpen.add(added._cid);
  return [...list, added];
}

// People, support links and the license are each a section of the credits
// page (ADR 0029 item 5). The page gives the heading, so each function here
// returns its group content only, with no heading of its own.

// Persons and Fundings return their rows with no wrapper div, so that each
// entry and the add row sit as direct rows of the group, each with the
// group's own inset separator (review of task 014c, defect 3).
// `path` is the model path of the list, for the address fields. A track gives
// `items/${index}/persons`.
const BLANK_PERSON = { name: '', role: null, group: null, img: null, href: null, npub: null };

function NostrPictureProposal({ proposal, onUse }) {
  return html`<div class="link-row static"><${PersonArt} person=${{ img: proposal.picture }} small />
    <span class="text"><span class="label">${proposal.line}</span><span class="summary" data-fit-allow-break>${proposal.address}</span></span>
    <button class="button action" type="button" onClick=${onUse}>${t('editor-use')}</button></div>`;
}

// The sheet "Add a Credit" (ADR 0145). A row of a person or a feed of musicindex
// fills the form, and the user adds the values of the form.
function CreditSheet({ open, persons, feedId, onAdd, onClose }) {
  const ref = useSheet(open);
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="credit-title" onClose=${onClose}>
    ${open && html`<${CreditForm} persons=${persons} feedId=${feedId} onCancel=${() => ref.current.close()}
      onAdd=${(values) => { onAdd(values); ref.current.close(); }} />`}
  </dialog>`;
}

function CreditForm({ persons, feedId, onAdd, onCancel }) {
  const [values, setValues] = useState(BLANK_PERSON);
  const [people, setPeople] = useState(null);
  const [finding, setFinding] = useState(false);
  const [keyOpen, setKeyOpen] = useState(false);
  const [nostrProfile, setNostrProfile] = useState(null);
  const loading = useAction();
  useEffect(() => { loading.run(async () => setPeople(await api('/people'))); }, []);
  const change = (name) => (value) => setValues((current) => set(current, name, value));
  const ready = String(values.name ?? '').trim() !== '';
  const rows = creditPickRows(people || [], persons).map((r) => html`<${PickFillRow} key=${r.id} title=${r.name}
    line=${r.line} taken=${r.taken} lead=${html`<${PersonArt} person=${r.person} />`}
    selected=${values.name === r.credit.name} onSelect=${() => setValues((current) => ({ ...current, ...r.credit }))} />`);
  return html`<header>
      <h2 id="credit-title">${t('editor-add-a-credit')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} onClick=${onCancel}>✕</button>
    </header>
    <${PickerLayout} id="credit-form" onSubmit=${(e) => { e.preventDefault(); if (ready) onAdd(values); }}
      fields=${html`<div class="group rows">
        <${TextField} id="credit-name" label=${t('editor-name')} required value=${values.name} onChange=${change('name')} />
        <${RoleMenu} id="credit-role" role=${values.role} group=${values.group}
          onChange=${(role, group) => setValues((current) => ({ ...current, role: role || null, group: group || null }))} />
        <${TextField} id="credit-img" label=${t('editor-picture-address')} type="url" value=${values.img} onChange=${change('img')} />
        ${(() => { const proposal = nostrPictureProposal(values.img, values.npub === nostrProfile?.npub ? nostrProfile : null); return proposal && html`<${NostrPictureProposal} proposal=${proposal} onUse=${() => change('img')(proposal.address)} />`; })()}
        <${TextField} id="credit-href" label=${t('editor-website')} type="url" value=${values.href} onChange=${change('href')} />
        <${NostrKeyRow} label="Nostr" name=${values.name} value=${values.npub} onProfile=${setNostrProfile} onOpen=${() => setKeyOpen(true)} />
      </div>`}
      notice=${html`<${ErrorNotice} error=${loading.error} />`}
      musicindex=${{ title: t('editor-fill-from-a-feed'), summary: t('editor-fill-the-form-from-a'), onOpen: () => setFinding(true) }}
      lists=${[{ title: t('editor-your-people'), rows }]} />
    <footer><${SubmitButton} off=${!ready} form="credit-form">${t('editor-add-the-credit')}<//></footer>
    <${NostrSheet} open=${keyOpen} value=${values.npub} feedId=${feedId} person=${{ name: values.name, img: values.img }}
      onSet=${(npub, picked) => setValues((current) => withPersonKey(current, npub, picked))} onClose=${() => setKeyOpen(false)} />
    <${FindOneSheet} open=${finding} title=${t('editor-fill-this-credit-from-a')} start=${values.name} choices=${creditChoices} credits=${true} empty=${t('editor-music-index-has-no-values')}
      onPick=${(found) => setValues((current) => ({ ...current, ...found }))} onClose=${() => setFinding(false)} />`;
}

// An open credit takes missing values from a selected Music Index page.
// Different values stay visible until the user selects Replace (ADR 0169).
function CreditIndexFill({ person, onChange, children }) {
  const [finding, setFinding] = useState(false);
  const [offer, setOffer] = useState(null);
  const replacements = offer && offer.name === person.name && offer.npub === person.npub ? offer.rows : [];
  const [note, setNote] = useState(null);
  const renderReplacement = (field) => {
    const row = replacements.find((item) => item.id === field);
    if (!row || creditFillRows(person, { [field]: row.value })[0]?.action !== 'replace') return null;
    return html`<div class="link-row static"><span class="text"><span class="summary" data-fit-allow-break>${creditFillText(person, field, row.value, replacements.find((item) => item.id === 'group')?.value ?? person.group)}</span></span>
      <button class="button action" type="button" onClick=${() => {
        const next = { ...person, [field]: creditFillValue(person, row) };
        onChange(next);
        setOffer({ name: next.name, npub: next.npub, rows: replacements.filter((item) => item.id !== field) });
      }}>${t('editor-replace')}</button></div>`;
  };
  const select = (page) => {
    const rows = creditFillRows(person, page);
    const fill = rows.filter((row) => row.action === 'fill');
    const after = fill.reduce((next, row) => ({ ...next, [row.id]: creditFillValue(next, row) }), person);
    if (fill.length) onChange(after);
    setNote(creditFillNote(fill, after));
    setOffer({ name: after.name, npub: after.npub, rows: rows.filter((row) => row.action === 'replace') });
  };
  return html`${children(renderReplacement)}<${PickerLayout} id=${`credit-find-${person._cid}`} onSubmit=${(event) => event.preventDefault()}
    fields=${null} musicindex=${{ title: t('editor-fill-from-a-feed'), summary: t('editor-fill-empty-fields-and-review'), note: creditFillNoteText(note, person), onOpen: () => setFinding(true) }}
    lists=${[]} />
    <${FindOneSheet} open=${finding} title=${t('editor-fill-this-credit-from-a')} start=${person.name} choices=${creditChoices} credits=${true} empty=${t('editor-music-index-has-no-values')}
      onPick=${select} onClose=${() => setFinding(false)} />`;
}

// The sheet "Add a Support Link" (ADR 0145). The API of musicindex has no support
// link, so its row gives only the website of a feed.
function FundingSheet({ open, fundings, onAdd, onClose }) {
  const ref = useSheet(open);
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="funding-title" onClose=${onClose}>
    ${open && html`<${FundingForm} fundings=${fundings} onCancel=${() => ref.current.close()}
      onAdd=${(values) => { onAdd(values); ref.current.close(); }} />`}
  </dialog>`;
}

function FundingForm({ fundings, onAdd, onCancel }) {
  const [values, setValues] = useState({ label: '', url: null });
  const [people, setPeople] = useState(null);
  const [finding, setFinding] = useState(false);
  const loading = useAction();
  useEffect(() => { loading.run(async () => setPeople(await api('/people'))); }, []);
  const change = (name) => (value) => setValues((current) => set(current, name, value));
  const ready = String(values.label ?? '').trim() !== '' && String(values.url ?? '').trim() !== '';
  const rows = supportPickRows(people || [], fundings).map((r) => html`<${PickFillRow} key=${r.id} title=${r.name}
    line=${r.line} taken=${r.taken}
    selected=${values.url === r.funding.url} onSelect=${() => setValues(r.funding)} />`);
  return html`<header>
      <h2 id="funding-title">${t('editor-add-a-support-link')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} onClick=${onCancel}>✕</button>
    </header>
    <${PickerLayout} id="funding-form" onSubmit=${(e) => { e.preventDefault(); if (ready) onAdd(values); }}
      fields=${html`<div class="group rows">
        <${TextField} id="funding-label" label=${t('editor-text')} required value=${values.label} onChange=${change('label')} />
        <${TextField} id="funding-url" label=${t('editor-address')} type="url" required value=${values.url} onChange=${change('url')} />
      </div>`}
      notice=${html`<${ErrorNotice} error=${loading.error} />`}
      musicindex=${{ title: t('editor-fill-from-a-feed'), summary: t('editor-fill-the-address-from-the'), onOpen: () => setFinding(true) }}
      lists=${[{ title: t('editor-your-people'), rows }]} />
    <footer><${SubmitButton} off=${!ready} form="funding-form">${t('editor-add-the-support-link')}<//></footer>
    <${FindOneSheet} open=${finding} title=${t('editor-fill-this-support-link-from')} choices=${fundingChoices} empty=${t('editor-this-feed-has-no-website')}
      onPick=${(found) => setValues((current) => ({ ...current, ...found }))} onClose=${() => setFinding(false)} />`;
}

// `proposalPath` is the `_cid` path of the list, for the People proposals.
function Persons({ prefix, persons, onChange, bad, path = 'persons', proposalPath = path }) {
  const { feedId } = useContext(PickerContext) || {};
  const changeState = useContext(ChangeContext);
  const { proposals, useProposal: onUseProposal } = useContext(ProposalContext);
  const [adding, setAdding] = useState(false);
  const [current, setCurrent] = useState(0);
  const [nostrProfiles, setNostrProfiles] = useState({});
  // The refused text of a name field, by credit (ADR 0185 item 1). The
  // field shows it with the error, and the credit keeps its name.
  const [refusedNames, setRefusedNames] = useState({});
  const roles = useRoleList();
  const findRole = useFoundRoles(persons, roles);
  return html`${persons.length === 0 && html`<p class="hint">${t('editor-no-people-yet')}</p>`}
    ${persons.map((p, i) => {
      const change = (name) => (value, undoField) => onChange(setAt(persons, i, set(p, name, value)), undoField);
      const changeName = (value) => {
        const result = creditNameChange(p, value);
        setRefusedNames((refused) => ({ ...refused, [p._cid]: result.error ? { text: value, error: result.error } : null }));
        if (!result.error) onChange(setAt(persons, i, result.person));
      };
      const id = `${prefix}-person-${p._cid}`;
      const hrefProposal = proposalAt(`${proposalPath}/${p._cid}/href`, proposals);
      const npubProposal = proposalAt(`${proposalPath}/${p._cid}/npub`, proposals);
      const profile = nostrProfiles[p._cid];
      const head = creditSummary(p, roleSummary(p.role, p.group, roles || [], findRole(p.role, p.group)) || t('editor-host-cast'), !!(hrefProposal || npubProposal));
      const summary = html`<${PersonArt} person=${{ name: head.title, img: head.img }} small />
        <span class="title">${head.title}</span><span class="sub">${head.line}</span>`;
      const currentIndex = Math.min(current, Math.max(0, persons.length - 1));
      return html`<${EntryRow} key=${p._cid} group=${`${prefix}-persons`} cid=${p._cid} summary=${summary} changedPath=${`${proposalPath}/${p._cid}`} changedLabel=${t('editor-credit')}
        listIndex=${i} current=${currentIndex} setCurrent=${setCurrent}>
        <${CreditIndexFill} person=${p} onChange=${(next) => onChange(setAt(persons, i, next))}>
        ${(renderReplacement) => html`
        <${TextField} id=${`${id}-name`} label=${t('editor-name')} path=${`${proposalPath}/${p._cid}/name`} required value=${refusedNames[p._cid]?.text ?? p.name} error=${refusedNames[p._cid]?.error} onChange=${changeName} />
        ${renderReplacement('name')}
        <${RoleMenu} id=${`${id}-role`} role=${p.role} group=${p.group}
          changed=${isChangedField(`${proposalPath}/${p._cid}/role`, changeState.changedPlaces) || isChangedField(`${proposalPath}/${p._cid}/group`, changeState.changedPlaces)}
          mark=${html`<${ChangedMark} label=${t('editor-role')} target=${`${id}-role`}
            path=${isChangedField(`${proposalPath}/${p._cid}/role`, changeState.changedPlaces) ? `${proposalPath}/${p._cid}/role` : `${proposalPath}/${p._cid}/group`} />`}
          onChange=${(role, group) => onChange(setAt(persons, i, { ...p, role: role || null, group: group || null }))} />
        ${renderReplacement('role')}${renderReplacement('group')}
        <${TextField} id=${`${id}-img`} label=${t('editor-picture-address')} type="url" address=${`${path}/${i}/img`} path=${`${proposalPath}/${p._cid}/img`} bad=${bad} value=${p.img} onChange=${change('img')} />
        ${renderReplacement('img')}
        ${(() => { const proposal = nostrPictureProposal(p.img, p.npub === profile?.npub ? profile : null); return proposal && html`<${NostrPictureProposal} proposal=${proposal} onUse=${() => change('img')(proposal.address)} />`; })()}
        <${TextField} id=${`${id}-href`} label=${t('editor-website')} type="url" address=${`${path}/${i}/href`} path=${`${proposalPath}/${p._cid}/href`} bad=${bad} value=${p.href} onChange=${change('href')}
          proposal=${hrefProposal} onUseProposal=${() => onUseProposal(hrefProposal)} />
        ${renderReplacement('href')}
        <div class=${isChangedField(`${proposalPath}/${p._cid}/npub`, changeState.changedPlaces) ? 'credit-nostr changed-field' : 'credit-nostr'}>
        <${NostrRow} id=${`${id}-npub`} label="Nostr" name=${p.name} value=${p.npub} feedId=${feedId}
          onProfile=${(profile) => setNostrProfiles((currentProfiles) => ({ ...currentProfiles, [p._cid]: profile }))}
          bad=${(bad || []).some((b) => b.field === `${path}/${i}/npub`)}
          person=${{ name: p.name, img: p.img }}
          onSet=${(npub, picked) => onChange(setAt(persons, i, withPersonKey(p, npub, picked)))} />
        ${isChangedField(`${proposalPath}/${p._cid}/npub`, changeState.changedPlaces) && html`<${ChangedMark} path=${`${proposalPath}/${p._cid}/npub`} label="Nostr" target=${`${id}-npub`} />`}
        </div>
        ${renderReplacement('npub')}
        ${npubProposal && html`<div class="link-row static"><span class="text"><span class="label">${t('editor-from-people')}</span>
          <span class="summary mono">${shortKey(npubProposal.value)}</span></span>
          <button class="button action" type="button" aria-label=${t('editor-use-the-nostr-key-value', { key: shortKey(npubProposal.value) })} onClick=${() => onUseProposal(npubProposal)}>${t('editor-use')}</button></div>`}
        `}<//>
        <${EntryActions} list=${persons} index=${i} name=${p.name || t('editor-this-person')} onChange=${onChange} />
      <//>`;
    })}
    <button class="link-row add" type="button" onClick=${() => setAdding(true)}>
      <span class="num">+</span><span class="title">${t('editor-add-a-credit-2')}</span>
    </button>
    <${CreditSheet} open=${adding} persons=${persons} feedId=${feedId} onAdd=${(values) => onChange(addOpen(persons, values))}
      onClose=${() => setAdding(false)} />`;
}

function Fundings({ fundings, onChange, bad, path = 'fundings', changedPath = path }) {
  const [adding, setAdding] = useState(false);
  const [current, setCurrent] = useState(0);
  return html`${fundings.length === 0 && html`<p class="hint">${t('editor-no-support-links-yet')}</p>`}
    ${fundings.map((f, i) => {
      const change = (name) => (value, undoField) => onChange(setAt(fundings, i, set(f, name, value)), undoField);
      const id = `funding-${f._cid}`;
      const summary = html`<span class="title">${f.label || t('editor-new-support-link')}</span>
        <span class="sub mono" data-fit-allow-break=${f.url ? true : undefined}>${f.url || t('editor-no-address')}</span>`;
      const currentIndex = Math.min(current, Math.max(0, fundings.length - 1));
      return html`<${EntryRow} key=${f._cid} group="fundings" cid=${f._cid} summary=${summary} changedPath=${`${changedPath}/${f._cid}`} changedLabel=${t('editor-support-link')}
        listIndex=${i} current=${currentIndex} setCurrent=${setCurrent}>
        <${TextField} id=${`${id}-label`} label=${t('editor-text')} path=${`${changedPath}/${f._cid}/label`} required value=${f.label} onChange=${change('label')} />
        <${TextField} id=${`${id}-url`} label=${t('editor-address')} type="url" required address=${`${path}/${i}/url`} path=${`${changedPath}/${f._cid}/url`} bad=${bad} value=${f.url} onChange=${change('url')} />
        <${EntryActions} list=${fundings} index=${i} name=${f.label || t('editor-this-support-link')} onChange=${onChange} />
      <//>`;
    })}
    <button class="link-row add" type="button" onClick=${() => setAdding(true)}>
      <span class="num">+</span><span class="title">${t('editor-add-a-support-link-2')}</span>
    </button>
    <${FundingSheet} open=${adding} fundings=${fundings} onAdd=${(values) => onChange(addOpen(fundings, values))}
      onClose=${() => setAdding(false)} />`;
}

// The license fields, returned with no wrapper, so that they sit as two
// rows of the License group directly (task 014c step 8).
function LicenseFields({ license, onChange, bad }) {
  const value = license || { identifier: '', url: null };
  // A license with no identifier and no address is no license.
  const change = (name) => (text, undoField) => {
    const next = set(value, name, text);
    onChange(next.identifier === '' && next.url === null ? null : next, undoField);
  };
  return html`<${TextField} id="license-id" label=${t('editor-license')} path="license/identifier" hint=${t('editor-for-example-cc-by-4')} required value=${value.identifier} onChange=${change('identifier')} />
    <${TextField} id="license-url" label=${t('editor-license-text-address')} type="url" address="license/url" path="license/url" bad=${bad} value=${value.url} onChange=${change('url')} />`;
}

// ---- The audio file ----

// "Properties" of an audio file (ADR 0130). The values show as text. The boxes
// are the children, and they show after "Advanced" and its warning. They stay
// until the user selects "Lock Values" or leaves the page. A lock changes no
// value.
function AudioProperties({ enclosure, duration, errors = [], mustOpen, children }) {
  const [opened, setOpened] = useState(mustOpen);
  const [unlocked, setUnlocked] = useState(false);
  useEffect(() => { if (mustOpen) setOpened(true); }, [mustOpen]);
  const unlock = async () => {
    if (await askConfirm(CONFIRMS.editAudioValues())) setUnlocked(true);
  };
  const notice = propertiesNotice(enclosure, duration, errors);
  return html`<details class="disclosure" open=${opened} onToggle=${(e) => setOpened(e.currentTarget.open)}>
    <summary class="link-row"><span class="label">${t('editor-properties')}</span>
      <span class="summary">${propertiesSummary(enclosure, duration)}</span></summary>
    <div class="form">
      ${unlocked ? html`${children}
        <div class="audio-values"><div class="actions"><button class="button" type="button" onClick=${() => setUnlocked(false)}>${t('editor-lock-values')}</button></div></div>` : html`<div class="audio-values">
        <dl class="facts">${propertyRows(enclosure, duration).map((row) => html`<dt>${row.label}</dt><dd>${row.value}</dd>`)}</dl>
        ${notice && html`<p class="hint" role="status">${notice}</p>`}
        <div class="actions"><button class="button" type="button" onClick=${unlock}>${t('editor-advanced')}</button></div>
      </div>`}
    </div>
  </details>`;
}

function Enclosure({ id, path, changedPath = path, enclosure, onChange, bad, pick, duration }) {
  const value = enclosure || { url: null, length: null, media_type: null };
  // An enclosure with no field is no enclosure.
  const change = (name) => (text, undoField) => {
    const next = set(value, name, text);
    onChange(next.url === null && next.length === null && next.media_type === null ? null : next, undoField);
  };
  // "Properties" opens by itself when a value is empty or has an error, or
  // after a read of the duration that failed (ADR 0130 item 4).
  const errors = ['length', 'media_type'].filter((name) => (bad || []).some((b) => b.field === `${path}enclosure/${name}`));
  const facts = duration && {
    seconds: duration.value,
    text: duration.sourceText,
    failed: Boolean(pick.metadataFailed),
  };
  const mustOpen = propertiesOpen(enclosure, errors) || Boolean(facts && facts.failed && facts.seconds == null);
  // A placeholder address has the text of ADR 0122 item 14 (task 086d).
  const placeholder = isPlaceholderAddress(value.url) ? HOST_STEP.placeholderAddress : null;
  return html`<${TextField} id=${`${id}-url`} label=${t('editor-audio-file-address')} type="url" address=${`${path}enclosure/url`} path=${`${changedPath}enclosure/url`} bad=${bad} value=${value.url} onChange=${change('url')}
      hint=${placeholder} filePick=${pick} rootProps=${pick.rootProps}><${ChooseFile} pick=${pick} /><//>
    <${AudioPlayer} id=${id} url=${value.url} pick=${pick} />
    <${AudioProperties} enclosure=${enclosure} duration=${facts} errors=${errors} mustOpen=${mustOpen}>
      <${TextField} id=${`${id}-length`} label=${t('editor-audio-file-size-in-bytes')} path=${`${changedPath}enclosure/length`} inputmode="numeric" value=${value.length} onChange=${change('length')} />
      <${TextField} id=${`${id}-type`} label=${t('editor-audio-file-type')} path=${`${changedPath}enclosure/media_type`} hint=${t('editor-for-example-audio-mpeg')} value=${value.media_type} onChange=${change('media_type')} />
      ${duration && html`<${DurationField} id=${`${id}-duration`} label=${t('editor-duration')} changed=${duration.changed} value=${duration.value} sourceText=${duration.sourceText} onChange=${duration.onChange} />
        ${duration.changed && html`<${ChangedMark} path=${`${changedPath}duration`} label=${t('editor-duration')} target=${`${id}-duration`} />`}`}
    <//>`;
}

// The player of an audio file (ADR 0062 items 26 to 29, ADR 0109). It plays
// from the `https` address of the file on its host, and reads no audio before
// the user presses play. A file that only Studio holds plays through Studio
// with a media ticket. An `http` address does not play. The one exception is the read of the metadata after a selection that
// `needsMetadataRead` marks. The element then reads the duration, and
// `pick.metadataDone` puts it in the track.
const TICKET_RENEW_MS = 50 * 60 * 1000;

// Wait until the browser has painted the current state.
const nextPaint = () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));

function AudioPlayer({ id, url, pick }) {
  const audio = useRef(null);
  // The address that the element holds, with the time of its ticket.
  const held = useRef(null);
  // The position to restore after a new ticket.
  const resume = useRef(0);
  const [playing, setPlaying] = useState(false);
  const [position, setPosition] = useState(0);
  const [length, setLength] = useState(NaN);
  const [error, setError] = useState(null);
  const [starting, setStarting] = useState(false);
  const [slowStart, setSlowStart] = useState(false);
  const heldFiles = useHeldFiles(url);
  const source = mediaSource(url, heldFiles);
  const usable = canPlay(source);
  const notice = playerNotice(source);
  const reading = Boolean(pick.metadataFor) && pick.metadataFor === url;
  // A file from its host needs no ticket. A held file needs a ticket for its
  // library file ID.
  const load = async () => {
    let src;
    if (source.kind === 'held') {
      const { ticket } = await api('/media/tickets', { method: 'POST', body: { file: source.file } });
      src = `/media/audio?ticket=${ticket}`;
    } else {
      src = source.src;
    }
    audio.current.preload = reading ? 'metadata' : 'none';
    audio.current.src = src;
    held.current = { url, at: Date.now() };
  };
  useEffect(() => {
    const element = audio.current;
    element.pause();
    element.removeAttribute('src');
    element.load();
    held.current = null;
    resume.current = 0;
    setPlaying(false);
    setPosition(0);
    setLength(NaN);
    setError(null);
    setStarting(false);
  }, [url]);
  const metadata = metadataRead(reading, source);
  useEffect(() => {
    if (metadata === 'unavailable') pick.metadataDone(null);
    if (metadata === 'load') load().catch(() => pick.metadataDone(null));
  }, [url, metadata]);
  useEffect(() => {
    if (!starting) { setSlowStart(false); return undefined; }
    const timer = setTimeout(() => setSlowStart(true), PLAYER_STARTING_DELAY_MS);
    return () => clearTimeout(timer);
  }, [starting]);
  const toggle = async () => {
    const element = audio.current;
    if (!element.paused) { element.pause(); setStarting(false); return; }
    setError(null);
    setStarting(true);
    // The start of playback can hold the page, so the state paints first. A
    // touch browser needs the call of play() directly in the gesture.
    if (!matchMedia('(pointer: coarse)').matches) await nextPaint();
    const fresh = held.current && held.current.url === url
      && (source.kind === 'direct' || Date.now() - held.current.at < TICKET_RENEW_MS);
    try {
      if (!fresh) {
        resume.current = held.current && held.current.url === url ? element.currentTime : 0;
        await load();
      }
      await element.play();
    } catch (e) {
      if (playWasReplaced(e)) return;
      setStarting(false);
      setError(playerError(source));
    }
  };
  const onLoadedMetadata = (e) => {
    const element = e.currentTarget;
    setLength(element.duration);
    if (resume.current > 0) { element.currentTime = resume.current; resume.current = 0; }
    if (reading) pick.metadataDone(Number.isFinite(element.duration) ? Math.floor(element.duration) : null);
  };
  const onError = (e) => {
    // An element with no address gives no error of its own.
    if (!e.currentTarget.getAttribute('src')) return;
    setPlaying(false);
    setStarting(false);
    setError(playerError(source));
    if (reading) pick.metadataDone(null);
  };
  const known = Number.isFinite(length) && length > 0;
  const mark = playerMark({ starting, slowStart, playing });
  return html`<div class="field">
    <label for=${`${id}-play`}>${t('editor-player')}</label>
    <div class="field-body">
      <div class="player">
        <button id=${`${id}-play`} class="button icon-button" type="button" disabled=${!usable}
          aria-busy=${starting ? 'true' : undefined}
          aria-label=${starting ? playerStartingText() : playing ? t('editor-pause') : t('editor-play')} onClick=${toggle}>${mark === 'wait'
            ? html`<span class="player-wait" aria-hidden="true"></span>`
            : html`<${Icon} name=${mark} />`}</button>
        <input class="player-bar" type="range" min="0" max=${known ? length : 0} step="any" value=${position}
          style=${{ '--progress': playerProgress(position, length) }}
          aria-label=${t('editor-position')} disabled=${!known}
          onInput=${(e) => { audio.current.currentTime = Number(e.currentTarget.value); setPosition(Number(e.currentTarget.value)); }} />
        ${slowStart
          ? html`<span class="player-time" role="status">${playerStartingText()}</span>`
          : html`<span class="player-time">${clockText(position)} / ${clockText(length)}</span>`}
      </div>
      ${error && html`<span class="field-error" role="alert">${error}</span>`}
      ${notice && html`<span class="hint" id=${`${id}-notice`} role="status">${notice}</span>`}
      <audio ref=${audio} preload="none" onLoadedMetadata=${onLoadedMetadata} onDurationChange=${(e) => setLength(e.currentTarget.duration)}
        onTimeUpdate=${(e) => setPosition(e.currentTarget.currentTime)} onPlay=${() => setPlaying(true)} onPlaying=${() => { setStarting(false); setError(null); }} onPause=${() => setPlaying(false)}
        onEnded=${() => setPlaying(false)} onError=${onError}></audio>
    </div>
  </div>`;
}

// The alternate enclosures of a track, each as one summary line with a
// Remove button: its title or its type, and its size. There is no form to
// edit an alternate enclosure (ADR 0033 item 8).
function AlternateEnclosures({ list, onChange, changedPath }) {
  const { changedPlaces } = useContext(ChangeContext);
  return list.map((enc, i) => {
    const label = enc.title || enc.media_type || t('editor-alternate-file');
    return html`<div class="alt-enclosure" key=${enc._cid}>
      <span class="title">${label}${isChangedEntry(`${changedPath}/${enc._cid}`, changedPlaces) && html` <${ChangedCount} path=${`${changedPath}/${enc._cid}`} label=${label} />`}</span>
      <span class="sub">${enc.length ? sizeText(Number(enc.length)) : '—'}</span>
      <button class="button destructive" type="button"
        aria-label=${t('editor-remove-name', { name: label })} onClick=${() => onChange(list.filter((_, j) => j !== i))}>${t('editor-remove')}</button>
    </div>`;
  });
}

// A new track needs the address, the size and the type of its audio file
// (ADR 0023 items 6 and 7). Studio asks the host of the file for the size
// and the type. Studio does not host files (ADR 0009).
function AddTrackSheet({ open, onClose, onAdd, onFiles, kind = 'track' }) {
  const ref = useSheet(open);
  const [title, setTitle] = useState('');
  const [url, setUrl] = useState('');
  const [length, setLength] = useState('');
  const [type, setType] = useState('');
  const factsRequest = useRef(0);
  const [facts, setFacts] = useState({ state: 'none', for: '' });
  // Each opening of the sheet starts locked (ADR 0130 item 2).
  const [session, setSession] = useState(0);
  // "Properties" opens by itself when the lookup finds fewer than two facts.
  // It stays closed while the lookup is not done. The user can open it at
  // each time (ADR 0212 item 18).
  const mustOpen = (facts.state === 'partial' || facts.state === 'failed')
    && propertiesOpen({ length, media_type: type }, []);
  // Clear the sheet each time that it opens.
  useEffect(() => {
    factsRequest.current += 1;
    if (!open) return;
    setTitle('');
    setUrl('');
    setLength('');
    setType('');
    setFacts({ state: 'none', for: '' });
    setSession((n) => n + 1);
  }, [open]);
  const readFacts = async () => {
    const address = url.trim();
    if (!ref.current?.open || !address || facts.for === address) return;
    const request = ++factsRequest.current;
    const current = () => ref.current?.open && request === factsRequest.current;
    // A new address clears the facts of the address before it, so that a
    // failed lookup does not keep the size and the type of a different file.
    setLength('');
    setType('');
    setFacts({ state: 'reading', for: address });
    try {
      const found = await api('/media/facts', { method: 'POST', body: { url: address } });
      if (!current()) return;
      if (found.length !== null) setLength(String(found.length));
      if (found.media_type) setType(found.media_type);
      setFacts({ state: found.length !== null && found.media_type ? 'found' : 'partial', for: address });
    } catch (e) {
      if (current()) setFacts({ state: e.code === 'invalid_address' ? 'invalid' : 'failed', for: address });
    }
  };
  const ready = url.trim() && /^[0-9]+$/.test(length.trim()) && type.trim() && facts.state !== 'invalid';
  const submit = (event) => {
    event.preventDefault();
    if (!ready) return;
    onAdd({
      title: optional(title.trim()),
      description: null,
      guid: null,
      enclosure: { url: url.trim(), length: length.trim(), media_type: type.trim() },
      alternate_enclosures: [],
      pub_date: null,
      pub_date_time: null,
      duration: null,
      duration_seconds: null,
      episode: null,
      itunes_episode: null,
      image: null,
      images: [],
      persons: [],
      fundings: [],
      transcripts: [],
      txts: [],
      license: null,
      values: [],
    });
  };
  const FACTS = {
    reading: t('editor-studio-asks-the-file-host'),
    found: t('editor-studio-found-the-size-and'),
    partial: t('editor-the-file-host-did-not'),
    failed: t('editor-studio-could-not-read-the'),
  };
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="add-track-title" onClose=${onClose}>
    <header>
      <h2 id="add-track-title">${t('editor-add-a-track-from-an', { kind })}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <form class="body" id="add-track-form" onSubmit=${submit}>
      <div class="group rows">
        <${Field} id="new-track-title" label=${t('editor-title')} value=${title} onInput=${(e) => setTitle(e.target.value)} />
        <${Field} id="new-track-url" label=${t('editor-audio-file-address')} type="url" required
          hint=${t('editor-studio-does-not-keep-audio')}
          error=${facts.state === 'invalid' && facts.for === url.trim() ? badAddress() : null}
          value=${url} onInput=${(e) => {
            factsRequest.current += 1;
            setFacts({ state: 'none', for: '' });
            setUrl(e.target.value);
          }} onBlur=${readFacts} />
        ${FACTS[facts.state] && html`<p class="hint" role="status">${FACTS[facts.state]}</p>`}
        <${AudioProperties} key=${session} enclosure=${{ length, media_type: type }} mustOpen=${mustOpen}>
          <${Field} id="new-track-length" label=${t('editor-audio-file-size-in-bytes')} inputmode="numeric" required
            value=${length} onInput=${(e) => setLength(e.target.value)} />
          <${Field} id="new-track-type" label=${t('editor-audio-file-type')} hint=${t('editor-for-example-audio-mpeg')} required
            value=${type} onInput=${(e) => setType(e.target.value)} />
        <//>
      </div>
      <button class="button link" type="button" onClick=${onFiles}>${t('editor-choose-files-from-this-computer')}</button>
    </form>
    <footer>
      <button class="button" type="button" onClick=${() => ref.current.close()}>${t('editor-cancel')}</button>
      <${SubmitButton} off=${!ready} form="add-track-form">${t('editor-add-the-track', { kind })}<//>
    </footer>
  </dialog>`;
}

// ---- The Nostr key rows and the sheet "Find a Nostr profile" (ADR 0074 items 18 to 25) ----

// The row of a Nostr key. It opens the sheet. `person` gives the name and the
// picture of a person entry, or it is missing for the key of a feed. `bad` is
// true when the core found the key not correct.
export function NostrRow({ id, label, name, value, feedId, bad, person, onSet, onProfile }) {
  const [open, setOpen] = useState(false);
  return html`<${NostrKeyRow} id=${id} label=${label} name=${name} value=${value} bad=${bad} onProfile=${onProfile} onOpen=${() => setOpen(true)} />
    <${NostrSheet} open=${open} value=${value} feedId=${feedId} person=${person} onSet=${onSet} onClose=${() => setOpen(false)} />`;
}

// The row of a Nostr key, with no sheet. A form puts the row in its group
// and `NostrSheet` after its end, because the sheet has its own form
// (ADR 0123). The row asks for the profile of its key (ADR 0147 items 3 and 4).
export function NostrKeyRow({ id, label, name, value, bad, onOpen, onProfile }) {
  const profiles = useProfiles(value && !bad ? [value] : []);
  useEffect(() => { onProfile?.(!bad && profiles && value ? profiles.get(value) || null : null); }, [profiles, value, bad]);
  const { summary, art } = keyRowView(name, value, profiles);
  // A key keeps the place of its picture while the profile loads, so the
  // row does not grow when the picture comes.
  const row = html`<button id=${id} class="link-row" type="button" onClick=${onOpen}>
      ${art && !bad ? html`<${PersonArt} person=${art} small />` : value && !bad && html`<span class="person-art small" aria-hidden="true"></span>`}
      <span class="label">${label}</span>
      <span class=${bad ? 'summary field-error' : 'summary'}>${bad ? t('editor-not-a-nostr-key') : summary}</span>
      <span class="go" aria-hidden="true">›</span>
    </button>`;
  return value ? html`<div class="key-row">${row}<${CopyButton} text=${value} label=${t('editor-the-nostr-key')} /></div>` : row;
}

const FAILED_TEXT = {
  get collection() { return t('editor-studio-could-not-read-your'); },
  get musicindex() { return t('editor-music-index-did-not-answer'); },
  get relay() { return t('editor-the-search-relay-did-not'); },
};

// One profile of the answer of `GET /nostr/profiles`. The picture comes
// through the image route (ADR 0016).
function ProfileBody({ profile }) {
  const { src } = useImage(profile.picture);
  const inFeeds = profile.sources.some((s) => s.kind === 'collection');
  const sources = profile.sources.filter((s) => s.kind !== 'collection');
  const domain = profile.nip05 && profile.nip05.includes('@') ? profile.nip05.split('@').pop() : '';
  return html`<span style="flex:none;width:40px;height:40px;border-radius:8px;overflow:hidden;display:block">
      ${src && html`<img src=${src} alt="" width="40" height="40" />`}</span>
    <span class="text">
      <span class="pick-name"><span class="title">${profile.name || shortKey(profile.npub)}</span>${inFeeds && html`<${TakenTag} text=${t('editor-in-your-feeds')} />`}</span>
      ${profile.nip05 && html`<span class="summary"><span data-fit-allow-break>${profile.nip05}</span>${profile.nip05_ok ? ' ✓' : ''}</span>`}
      <span class="summary mono">${shortKey(profile.npub)}</span>
      ${sources.length > 0 && html`<span class="summary">${sources.map(sourceText).join(' · ')}</span>`}
      ${profile.domain_match && html`<span class="summary">${tNodes('editor-confirmed-at', { domain: (words) => html`<span data-fit-allow-break>${words}</span>` }, { domain })}</span>`}
    </span>`;
}

// `value` is the key of the row, or `null`. A person entry gives `person`
// with its name and picture. A selection calls `onSet(npub, picked)`. The key
// `null` removes the key. `picked` has the profile name and picture that the
// user chose to use. The page of a person sets `offerPeople` to false, because
// a key of a different person is a merge (ADR 0137 item 3).
export function NostrSheet({ open, value, feedId, person, startQuery, offerPeople = true, onSet, onClose }) {
  const ref = useSheet(open);
  const session = useContext(SessionContext);
  const mine = session && session.session && session.session.pubkey ? npubOf(session.session.pubkey) : null;
  const [changing, setChanging] = useState(false);
  const [query, setQuery] = useState('');
  const [found, setFound] = useState(null);
  const [people, setPeople] = useState(null);
  const [card, setCard] = useState(null);
  const [useName, setUseName] = useState(false);
  const [usePicture, setUsePicture] = useState(false);
  const [finding, setFinding] = useState(false);
  const search = useAction();
  const suffix = feedId ? `&feed=${feedId}` : '';
  useEffect(() => {
    if (!open) return undefined;
    let current = true;
    setChanging(false);
    setQuery(startQuery || '');
    setFound(null);
    setCard(null);
    setUseName(!!person && !person.name);
    setUsePicture(!!person && !person.img);
    setPeople(null);
    if (offerPeople) api('/people').then(setPeople, () => setPeople(null));
    if (startQuery && startQuery.trim()) {
      const text = startQuery.trim();
      search.run(async () => {
        const result = await api(`/nostr/profiles?q=${encodeURIComponent(text)}${suffix}`);
        if (current) setFound(result);
      });
    }
    if (!value) return () => { current = false; };
    api(`/nostr/profiles?q=${encodeURIComponent(value)}${suffix}`).then(
      (answer) => { if (current) setCard({ profile: answer.profiles.find((p) => p.npub === value) || null }); },
      () => { if (current) setCard({ profile: null }); },
    );
    return () => { current = false; };
  }, [open]);
  const choose = (npub, profile) => {
    onSet(npub, profile ? { name: useName ? profile.name : null, picture: usePicture ? profile.picture : null } : {});
    ref.current.close();
  };
  const runSearch = (event) => {
    event.preventDefault();
    const text = query.trim();
    if (!text) return;
    search.run(async () => setFound(await api(`/nostr/profiles?q=${encodeURIComponent(text)}${suffix}`)));
  };
  const showCard = !!value && !changing;
  const peopleRows = filterRows(nostrPickRows(people, value), query);
  return html`<dialog ref=${ref} class="sheet small search-sheet" aria-labelledby="nostr-sheet-title" onClose=${onClose}>
    <header>
      <h2 id="nostr-sheet-title">${t('editor-find-a-nostr-profile')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body">
      ${showCard && html`<div class="group rows">
        ${card && card.profile
          ? html`<div class="link-row"><${ProfileBody} profile=${card.profile} /></div>`
          : html`<div class="link-row"><span class="text"><span class="summary mono" data-fit-allow-break>${value}</span>
              ${card && html`<span class="summary">${t('editor-studio-found-no-profile-for')}</span>`}</span></div>`}
        <div class="actions">
          <button class="button destructive" type="button" onClick=${() => choose(null, null)}>${t('editor-remove')}</button>
          <button class="button" type="button" onClick=${() => setChanging(true)}>${t('editor-change')}</button>
        </div>
      </div>`}
      ${!showCard && html`<form class="form" role="search" onSubmit=${runSearch}>
        <div class="field pinned-form">
          <label for="nostr-query">${t('editor-name-npub-or-nip-05')}</label>
          <div class="inline"><${SearchInput} id="nostr-query" value=${query} onInput=${(e) => setQuery(e.target.value)} />
            <${SubmitButton} busy=${search.busy} off=${!query.trim()} className="button">${search.busy ? t('editor-searching') : t('editor-search')}<//></div>
        </div>
        ${mine && html`<div class="actions"><button class="button" type="button" onClick=${() => choose(mine, null)}>${t('editor-use-my-key')}</button></div>`}
        <${ErrorNotice} error=${search.error} />
        ${person && html`<div class="group">
          <label class="check"><input type="checkbox" checked=${useName} onChange=${(e) => setUseName(e.target.checked)} />
            <span>${t('editor-use-the-profile-name')}</span></label>
          <label class="check"><input type="checkbox" checked=${usePicture} onChange=${(e) => setUsePicture(e.target.checked)} />
            <span>${t('editor-use-the-profile-picture')}</span></label>
        </div>`}
        <section class="page-section"><h2>${t('editor-from-music-index')}</h2>
          <div class="group rows"><button class="link-row" type="button" onClick=${() => setFinding(true)}>
            <${Icon} name="search" />
            <span class="text"><span class="label">${t('editor-fill-from-a-feed')}</span>
              <span class="summary">${t('editor-use-the-nostr-key-of')}</span></span>
            <span class="go" aria-hidden="true">›</span></button></div></section>
        ${peopleRows.length > 0 && html`<${PickFold} title=${t('editor-your-people')} rows=${peopleRows.map((r) => html`<button class="link-row" type="button" key=${r.id} onClick=${() => choose(r.npub, { name: r.name, picture: r.person.img })}>
            <${PersonArt} person=${r.person} /><span class="text"><span class="title">${r.name}</span>
              <span class="summary mono">${shortKey(r.npub)}</span></span></button>`)} />`}
        ${found && found.failed.length > 0 && html`<p class="hint" role="status">${found.failed.map((f) => FAILED_TEXT[f] || t('editor-a-source-did-not-answer')).join(' ')}</p>`}
        ${found && found.profiles.length === 0 && html`<p class="empty">${t('editor-studio-found-no-profile')}</p>`}
        ${found && found.profiles.length > 0 && html`<section class="page-section"><h2>${t('editor-search-results')}</h2><div class="group rows">
          ${found.profiles.map((found1) => withPersonValues(found1, people)).map((p) => html`<button class=${p.sources.some((s) => s.kind === 'collection') ? 'link-row pick-taken' : 'link-row'} type="button" key=${p.npub} onClick=${() => choose(p.npub, p)}>
            <${ProfileBody} profile=${p} /></button>`)}
        </div></section>`}
      </form>`}
    </div>
    <footer>
      <button class="button" type="button" onClick=${() => ref.current.close()}>${t('editor-cancel')}</button>
    </footer>
    <${FindOneSheet} open=${finding} title=${t('editor-fill-this-nostr-key-from')} start=${query} choices=${nostrChoices} empty=${t('editor-this-feed-has-no-nostr')}
      onPick=${(found) => choose(found.npub, found)} onClose=${() => setFinding(false)} />
  </dialog>`;
}

// ---- The replacement of the audio of a track (ADR 0040) ----

// The track with the facts of its new audio file. Only the enclosure, the
// alternative enclosures with an audio type, and the duration change. The
// GUID, the title and the track number stay (ADR 0040 items 4 and 5).
// `readsMetadata` is true after a selection that `needsMetadataRead` marks.
function withNewAudio(item, facts, readsMetadata) {
  const isAudio = (enc) => (enc.media_type || '').startsWith('audio/');
  return {
    ...item,
    enclosure: { url: facts.url, length: facts.size == null ? '' : String(facts.size), media_type: facts.media_type },
    alternate_enclosures: [
      ...item.alternate_enclosures.filter((enc) => !isAudio(enc)),
      ...withCids(facts.alternate_enclosures || []),
    ],
    // A file that only the host holds has no duration yet. The player reads
    // it from the metadata (ADR 0062 item 16), so the old duration goes.
    // The core ignores `duration` (ADR 0094 item 2).
    duration_seconds: readsMetadata ? null : readDuration(facts.duration) ?? item.duration_seconds,
  };
}

// ---- The file picker (ADR 0062) ----
// Each image field and each audio field has "Choose…", a sheet with three
// sources, and a drop. `picker.js` has the rules. The code here shows the
// sheet and does the requests. `AlbumEditor` gives the context.

const PickerContext = createContext(null);
const ProposalContext = createContext({ proposals: [], useProposal: () => {} });
const ChangeContext = createContext({ changedPlaces: { fields: [], new_entries: [], removed_from: [] } });
export function ChangedMark({ path, label = t('editor-field'), target }) {
  const { draft } = useContext(ChangeContext);
  const button = changedFieldButton(label, target);
  return html`<button class="button quiet icon-button changed-label" type="button" aria-label=${button.name}
    aria-description=${button.description} title=${button.tooltip} onClick=${async () => {
      const restored = await draft?.putBack(path);
      if (!restored) return;
      const field = document.getElementById(button.target);
      field?.focus();
    }}><${Icon} name="return" /></button>`;
}
function ChangedCount({ path, paths, label, count: givenCount }) {
  const { changedPlaces } = useContext(ChangeContext);
  const count = givenCount ?? (paths ? changeCountForPaths(paths, changedPlaces) : changeCount(path, changedPlaces));
  return count > 0 && html`<span class="change-count" role="img" aria-label=${changeCountName(label, count)}>(${count})</span>`;
}
function ChangedHeading({ path, label }) {
  const { changedPlaces } = useContext(ChangeContext);
  const count = changeCount(path, changedPlaces);
  return html`<h2>${label}${count > 0 && html` <${ChangedCount} path=${path} label=${label} />`}</h2>`;
}

// The title of the sheet for each kind of file.
const PICKER_TITLE = {
  get image() { return t('editor-choose-an-image'); },
  get audio() { return t('editor-choose-an-audio-file'); },
};

// Does the drag carry a file?
// The state and the actions of one file field. `subject` is the channel
// model of a cover field, else the item. It gives the addresses from before.
// `apply(address, facts, source)` puts the new file in the model. A selection
// or an upload calls it, and then the UI sends `delete_unused` for the files
// from before (ADR 0062 items 7, 10, 11 and 17). `source` is `release`,
// `hosts` or `computer`. After a selection that `needsMetadataRead` marks, the
// player reads the duration, and `onDuration(duration)` puts it in the model
// (ADR 0062 item 16).
function useFilePick(originalField, originalSubject, originalApply, onDuration, track = originalSubject) {
  const { feedId, draft, onOpsChanged, model, check, onPressFinding, findingActionBusy, podcast } = useContext(PickerContext);
  const itemKind = originalField === 'live-image' ? 'show' : podcast ? 'episode' : 'track';
  const [addressState, setAddressState] = useState(null);
  const [addressError, setAddressError] = useState(null);
  const [addressBusy, setAddressBusy] = useState(false);
  const addressTurn = useRef(0);
  const focusAddress = useRef('');
  const addressValue = useRef(null);
  const moveStep = useRef(null);
  const alive = useRef(true);
  // The upload that started in the sheet. The close of the sheet stops it. When
  // Studio has each part, the sheet stays open until the file is in the field.
  const sheetUpload = useRef(null);
  const sheet = useRef(null);
  const [held, hold] = useHold(sheet);
  const stopSheetUpload = () => { sheetUpload.current?.abort(); sheetUpload.current = null; };
  useEffect(() => () => { alive.current = false; addressTurn.current += 1; stopSheetUpload(); }, []);
  const current = (ticket) => alive.current && ticket === addressTurn.current;
  const addressChanged = () => {
    addressTurn.current += 1;
    setAddressState(null);
    setAddressError(null);
  };
  const addressBlur = async (next, ticket, old) => {
    if (!current(ticket)) return;
    if (old === next) return;
    setAddressError(null);
    // The draft can change while the file host answers. Then the route
    // gives `stale_revision`, and the field asks one more time.
    const ask = async () => {
      if (!(await draft.flush()) || !current(ticket)) return null;
      return api(`/feeds/${feedId}/file-address`, { method: 'POST', body: { old, new: next } });
    };
    try {
      let facts;
      try { facts = await ask(); } catch (error) {
        if (error.code !== 'stale_revision') throw error;
        facts = await ask();
      }
      if (facts && current(ticket) && addressValue.current === next) setAddressState({ old, new: next, facts });
    } catch (error) {
      if (current(ticket) && addressValue.current === next && error.code !== 'stale_revision') setAddressError(error);
    }
  };
  const addressAction = async (button, onChange) => {
    if (addressBusy || !addressState) return;
    const state = addressState;
    const ticket = addressTurn.current;
    // The move can replace the plan of an earlier move. Its undo gives that
    // plan back (ADR 0375 item 9).
    const move = moveStep.current?.move || { replaced: undefined };
    const send = async (method, replaced) => {
      await draft.saveFirst();
      // After a change in a different window, the undo steps are not valid.
      let keepHistory = true;
      try {
        const answer = await api(`/feeds/${feedId}/file-moves`, { method, body: { old: state.old, new: state.new, replaced } });
        if (current(ticket)) setAddressState({ ...state, moved: method === 'POST' });
        return answer;
      } catch (error) {
        keepHistory = error.code !== 'stale_revision';
        throw error;
      } finally { onOpsChanged(keepHistory); }
    };
    setAddressBusy(true);
    setAddressError(null);
    try {
      if (button === 'move') {
        const plan = { replaced: undefined };
        const redo = async () => { plan.replaced = (await send('POST')).replaced; };
        await redo();
        const step = draft.recordOperation({ undo: () => send('DELETE', plan.replaced), redo });
        moveStep.current = { step, move: plan };
      } else {
        if (state.moved) {
          await send('DELETE', keptOperations(move.replaced));
          if (moveStep.current) draft.forgetOperation(moveStep.current.step);
          moveStep.current = null;
        }
        if (current(ticket)) {
          if (button === 'undo') onChange(state.old, null);
          addressChanged();
        }
      }
    } catch (error) { if (current(ticket)) setAddressError(error); }
    finally { if (alive.current) setAddressBusy(false); }
  };
  const [repairField, setRepairField] = useState(null);
  const match = repairField && filePickerMatch(model, repairField.finding, repairField.clientField, originalField, originalSubject);
  const field = match ? repairField.finding.place : originalField;
  const subject = match ? match.path.slice(0, -1).reduce((value, key) => value?.[key], model) : originalSubject;
  const apply = repairField ? (address) => draft.update((current) => {
    const path = filePickerPath(current, repairField.finding, repairField.clientField);
    if (!path) return current;
    const replace = (value, depth) => {
      if (depth === path.length) return address;
      const key = path[depth];
      const copy = Array.isArray(value) ? [...value] : { ...value };
      copy[key] = replace(value[key], depth + 1);
      return copy;
    };
    return replace(current, 0);
  }) : originalApply;
  const kind = fieldKind(field);
  const { busy, error, run } = useAction();
  const [open, setOpen] = useState(false);
  const [dropError, setDropError] = useState(null);
  useEffect(() => {
    const choose = (request) => {
      if (request.opened || request.feedId !== feedId) return;
      const target = filePickerMatch(model, request.finding, request.clientField, originalField, originalSubject);
      if (!target) return;
      request.opened = true;
      setRepairField(target.direct ? null : request);
      setDropError(null);
      setOpen(true);
    };
    return subscribeFilePicker(choose);
  }, [feedId, originalField, originalSubject, model]);

  const [sent, setSent] = useState(0);
  const [size, setSize] = useState(0);
  // The address whose metadata the player reads now, and the result of a
  // read that did not give a duration.
  const [metadataFor, setMetadataFor] = useState(null);
  const [metadataFailed, setMetadataFailed] = useState(false);
  const metadataDone = (duration) => {
    setMetadataFor(null);
    setMetadataFailed(!duration);
    if (duration) onDuration(duration);
  };
  const finish = async (address, facts, source) => {
    addressChanged();
    const before = replacedAddresses(field, subject, address);
    apply(address, facts, source);
    setMetadataFailed(false);
    setMetadataFor(kind === 'audio' && needsMetadataRead(source) ? address : null);
    if (!(await draft.flush())) return;
    if (before.length === 0) return;
    await api(`/feeds/${feedId}/operations`, { method: 'POST', body: { op: 'delete_unused', urls: before } });
    onOpsChanged();
  };
  // A file of the list. The sheet closes at once.
  const choose = (file, source) => {
    stopSheetUpload();
    setOpen(false);
    setDropError(null);
    addressChanged();
    const ticket = addressTurn.current;
    run(async () => {
      const facts = selectedFacts(file);
      const request = selectedFactsRequest(kind, file);
      if (request) {
        const found = await api('/media/facts', { method: 'POST', body: request }).catch(() => null);
        facts.size = found?.length ?? null;
        facts.media_type ??= found?.media_type ?? null;
      }
      if (current(ticket)) await finish(file.address, facts, source);
    });
  };
  // A file from this computer: the button of the sheet and the drop. A file
  // of the wrong kind is removed again.
  const upload = async (file) => {
    setDropError(null);
    setSent(0);
    setSize(file.size);
    const stop = new AbortController();
    const fromSheet = open;
    if (fromSheet) sheetUpload.current = stop;
    const done = await run(async () => {
      if (!(await draft.flush())) return false;
      const place = fieldImportPlace(kind, field, subject, model.items, track);
      let staged;
      try {
        staged = await sendInParts(feedId, file, { ...uploadOptions(field, subject), stage: true, signal: stop.signal, onProgress: setSent });
      } catch (problem) {
        if (stop.signal.aborted) return false;
        throw problem;
      }
      // The browser reports a closed sheet later than it closes the sheet.
      if (stop.signal.aborted || (fromSheet && !sheet.current?.open)) {
        removeUploadedFiles(feedId, staged);
        return false;
      }
      // Examine the kind before the import. The library can have the same file
      // already, and a removal after the import takes that file away.
      if (!acceptsFile(field, staged)) {
        removeUploadedFiles(feedId, staged);
        throw pageError(wrongKindText(field, itemKind), 'wrong_kind');
      }
      const store = async () => {
        const facts = await finishPartUpload(staged.upload, place);
        await finish(facts.url, facts, 'computer');
      };
      await (fromSheet ? hold(store) : store());
      return true;
    });
    if (done) setOpen(false);
  };
  const drop = (files) => {
    const result = dropResult(field, files, itemKind);
    if (result.action === 'upload') upload(result.file);
    else if (result.action === 'error') setDropError(result.text);
  };
  // The properties of the `.field` element of the address: the drop state
  // and the drop (ADR 0062 items 20 and 21, ADR 0125 item 3).
  const { over, handlers } = useFileDrop({ busy, onFiles: drop });
  const areaDrop = useFileDrop({ busy, onFiles: drop, stop: true });
  const rootProps = {
    class: `field${busy ? '' : ' drop-target'}${over ? ' drop-over' : ''}`,
    ...handlers,
  };
  const errorText = dropError || (error ? importErrorText(error, itemKind) : null);
  return {
    addressValue, addressState, addressError, addressBusy, addressAction, addressBlur, addressChanged,
    addressFocus: (value) => { focusAddress.current = value; },
    addressOld: () => focusAddress.current, addressTicket: () => addressTurn.current, addressCurrent: current,
    findings: check?.check?.findings || [], onPressFinding,
    findingActionBusy: findingActionBusy || check?.reading || check?.repairing != null, entry: track?.guid,
    field, kind, itemKind, open, sheet, held, busy, over, sent, size, errorText, rootProps, areaDrop, choose, upload,
    metadataFor, metadataFailed, metadataDone,
    stopSheetUpload,
    openSheet: () => { setRepairField(null); setDropError(null); setOpen(true); },
    closeSheet: () => { stopSheetUpload(); setOpen(false); setRepairField(null); },
  };
}

// Remove the MP3 file of an upload from the library, and the FLAC file too when
// the upload has one (ADR 0033 items 1 and 3). A file that was on the host
// before the upload stays (ADR 0034 item 5).
function removeUploadedFiles(feedId, facts) {
  if (facts.upload) {
    api(`/uploads/${facts.upload}`, { method: 'DELETE' }).catch(() => {});
    return;
  }
  for (const file of [facts, facts.lossless]) {
    if (file && !file.on_host) api(`/feeds/${feedId}/files?file=${file.library_file_id}`, { method: 'DELETE' }).catch(() => {});
  }
}

// The list of a picker source. A `null` path gives an empty list.
function usePickerList(path) {
  const empty = { loading: false, error: null, files: [], truncated: false };
  const [state, setState] = useState(empty);
  useEffect(() => {
    if (!path) { setState(empty); return undefined; }
    let current = true;
    setState({ ...empty, loading: true });
    api(path).then(
      (result) => { if (current) setState({ ...empty, files: result.files, truncated: Boolean(result.truncated) }); },
      (error) => { if (current) setState({ ...empty, error }); },
    );
    return () => { current = false; };
  }, [path]);
  return state;
}

// One file of a list. A file with no public address shows its reason and
// cannot be selected (ADR 0062 item 9).
function PickerFile({ file, kind, onSelect, treeAttrs }) {
  const ok = canSelect(file);
  const facts = [file.size > 0 ? sizeText(file.size) : null, file.media_type ? formatLabel(file.media_type) : null, ok ? null : reasonText(file)];
  return html`<button class="link-row picker-file" type="button" ...${treeAttrs} aria-disabled=${treeAttrs ? (!ok ? 'true' : 'false') : undefined}
      disabled=${!treeAttrs && !ok} onClick=${() => { if (ok) onSelect(file); }}>
    ${kind === 'image' && html`<${ImageThumb} url=${ok ? file.address : null} glow="var(--c-track)" className="picker-thumb" always />`}
    <span class="title">${file.name}</span>
    <span class="summary">${facts.filter(Boolean).join(' · ')}</span>
  </button>`;
}

// A folder of files, with the folders in it. A list with no folders is one
// flat level.
function pickerTreeRows(node, parent = null, rows = [], indexes = new Map()) {
  for (const folder of node.folders) {
    const index = rows.length;
    indexes.set(`folder:${folder.path}`, index);
    rows.push({ kind: 'tree', parent, expandable: true });
    pickerTreeRows(folder, index, rows, indexes);
  }
  for (const file of node.files) {
    indexes.set(`file:${file.path}`, rows.length);
    rows.push({ kind: 'page', parent, expandable: false });
  }
  return { rows, indexes };
}

// `opened` holds the paths of the open folders, so that each render keeps the
// open condition of each folder and its `aria-expanded`.
function PickerTree({ node, kind, onSelect, indexes, parentIndex, current, opened, onFolder, folderOptions }) {
  return html`${node.folders.map((folder) => {
      const index = indexes.get(`folder:${folder.path}`);
      const open = opened.has(folder.path);
      return html`<details class="disclosure picker-folder" key=${folder.path} open=${open}
          onToggle=${(event) => onFolder(folder.path, event.currentTarget.open)}>
        <summary class=${`link-row ${folderOptions?.selected === folder.path ? 'selected' : ''}`}
          ...${folderOptions?.attrs?.(folder) || {}} onClick=${() => folderOptions?.onSelect(folder.path)}
          role="treeitem" tabindex=${index === current ? 0 : -1}
          aria-expanded=${String(open)} data-list-kind="tree" data-list-expandable="true"
          data-list-parent=${parentIndex === null ? undefined : String(parentIndex)}>
          <span class="label" data-fit-allow-break>${folder.name}</span>${folderOptions?.menu?.(folder)}</summary>
        <div class="picker-children" role="group"><${PickerTree} node=${folder} kind=${kind} onSelect=${onSelect}
          indexes=${indexes} parentIndex=${index} current=${current} opened=${opened} onFolder=${onFolder} folderOptions=${folderOptions} /></div>
      </details>`;
    })}
    ${node.files.map((file) => {
      const index = indexes.get(`file:${file.path}`);
      return html`<${PickerFile} key=${file.path} file=${file} kind=${kind} onSelect=${onSelect}
        treeAttrs=${{ role: 'treeitem', tabindex: index === current ? 0 : -1,
          'data-list-kind': 'page', 'data-list-parent': parentIndex === null ? undefined : String(parentIndex) }} />`;
    })}`;
}

// The Files sheet and the move sheet use the picker tree view.
export function HostFolderTree({ tree, selected, onSelect, menu, attrs }) {
  const [current, setCurrent] = useState(0);
  const [opened, setOpened] = useState(new Set(['']));
  useEffect(() => {
    setOpened((now) => {
      const next = new Set(now);
      next.add('');
      const parts = selected.split('/');
      for (let i = 1; i < parts.length; i += 1) next.add(parts.slice(0, i).join('/'));
      return next;
    });
  }, [selected]);
  const node = { folders: [tree], files: [] };
  const rows = pickerTreeRows(node);
  const currentIndex = Math.min(current, rows.rows.length - 1);
  return html`<div class="group rows host-folder-tree" role="tree" aria-label=${t('editor-folders')}
      onKeyDown=${(event) => { if (!event.target.closest('.sort')) onTreeKey(event, currentIndex, setCurrent); }}>
    <${PickerTree} node=${node} indexes=${rows.indexes} parentIndex=${null} current=${currentIndex} opened=${opened}
      onFolder=${(path, open) => setOpened((now) => { const next = new Set(now); if (open) next.add(path); else next.delete(path); return next; })}
      folderOptions=${{ selected, onSelect, menu, attrs }} />
  </div>`;
}

// The files of "This release" or of one host.
function PickerList({ path, kind, byName, onSelect }) {
  const [current, setCurrent] = useState(0);
  const [opened, setOpened] = useState(new Set());
  const onFolder = (folder, open) => setOpened((now) => {
    if (now.has(folder) === open) return now;
    const next = new Set(now);
    if (open) next.add(folder); else next.delete(folder);
    return next;
  });
  const list = usePickerList(path);
  if (list.loading) return html`<p class="hint" role="status">${t('editor-studio-reads-the-list')}</p>`;
  if (list.error) return html`<${ErrorNotice} error=${list.error} />`;
  const files = byName ? list.files.map((f) => ({ ...f, path: f.name })) : list.files;
  const node = hostTree(files);
  const tree = pickerTreeRows(node);
  const currentIndex = Math.min(current, tree.rows.length - 1);
  return html`${files.length > 0 && html`<div class="group rows" role="tree" aria-label=${t('editor-files')}
      onKeyDown=${(event) => onTreeKey(event, currentIndex, setCurrent)}>
    <${PickerTree} node=${node} kind=${kind} onSelect=${onSelect} indexes=${tree.indexes}
      parentIndex=${null} current=${currentIndex} opened=${opened} onFolder=${onFolder} />
  </div>`}
    ${pickerListNotices(files, list.truncated).map((text) => html`<p class="hint" key=${text}>${text}</p>`)}`;
}

// The sheet of the picker (ADR 0062 item 2). It has the three sources as
// segments.
function FilePicker({ pick, id = null }) {
  const { feedId, connectors, podcast } = useContext(PickerContext);
  const ref = useSheet(pick.open);
  // The upload of `pick` reads the sheet and holds it.
  useLayoutEffect(() => { pick.sheet.current = ref.current; });
  const [source, setSource] = useState('release');
  const [hostId, setHostId] = useState(null);
  const feedKind = podcast ? 'podcast' : 'release';
  const list = sources(pick.field, connectors, feedKind);
  const hosts = list[1].hosts;
  const host = hosts.find((h) => h.connectorId === hostId) || hosts[0] || null;
  useEffect(() => { if (pick.open) setSource('release'); }, [pick.open]);
  const inputId = `pick-input-${pick.field}${id == null ? '' : `-${id}`}`;
  const title = pick.kind === 'lyrics'
    ? t('editor-choose-a-lyrics-file', { kind: pick.itemKind })
    : PICKER_TITLE[pick.kind] || t('editor-choose-a-file');
  let path = null;
  if (pick.open && source === 'release') path = `/feeds/${feedId}/picker/release?kind=${pick.kind}`;
  if (pick.open && source === 'hosts' && host) path = `/connectors/${host.connectorId}/picker?kind=${pick.kind}`;
  // A drop on the sheet must not reach the field below it. The drop area of
  // "This computer" takes a file before this handler.
  const stop = (e) => {
    e.preventDefault();
    e.stopPropagation();
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'none';
  };
  return html`<dialog ref=${ref} class="sheet" aria-labelledby=${`${inputId}-title`} onCancel=${pick.stopSheetUpload} onClose=${pick.closeSheet}
      onDragOver=${stop} onDrop=${stop}>
    <header>
      <h2 id=${`${inputId}-title`}>${title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${pick.held} onClick=${pick.closeSheet}>✕</button>
    </header>
    <div class="body">
      <div class="segmented picker-tabs" role="group" aria-label=${t('editor-where-the-file-comes-from')} onKeyDown=${onSegmentKey}>
        ${list.map((s) => html`<button class="segment" type="button" key=${s.id} aria-pressed=${source === s.id} tabIndex=${source === s.id ? 0 : -1}
          onClick=${() => setSource(s.id)}>${s.label}</button>`)}
      </div>
      ${source === 'release' && html`<${PickerList} path=${path} kind=${pick.kind} byName onSelect=${(file) => pick.choose(file, 'release')} />`}
      ${source === 'hosts' && hosts.length === 0 && html`<p class="hint">${t('editor-no-file-host-is-connected')}</p>`}
      ${source === 'hosts' && host && html`<${HostPicker} groups=${hostPickerGroups('hosts', connectors)}
          value=${host.connectorId} Icon=${Icon} label=${t('editor-file-host')} onChange=${(entry) => setHostId(entry.connectorId)} />
        <${PickerList} key=${host.connectorId} path=${path} kind=${pick.kind} onSelect=${(file) => pick.choose(file, 'hosts')} />`}
      ${source === 'computer' && html`<div class="group rows">
          <div class=${dropAreaClass(pick.areaDrop.over, pick.busy)} ...${pick.areaDrop.handlers}>
            <p class="hint drop-text">${t('editor-drop-a-file-here')}</p>
            <input id=${inputId} class="visually-hidden" type="file" disabled=${pick.busy} accept=${list[2].accept}
              onChange=${(e) => { const [file] = e.target.files; e.target.value = ''; if (file) pick.upload(file); }} />
            <label for=${inputId} class="button action">${pick.busy ? t('editor-sending-percent', { percent: progressPercent(pick.sent, pick.size) }) : t('editor-select-a-file')}</label>
          </div>
          <p class="hint">${t('editor-studio-sends-the-file-to', { source: feedKind })}</p>
        </div>`}
      ${pick.errorText && html`<p class="field-error" role="alert">${pick.errorText}</p>`}
    </div>
    <footer>
      <button class="button" type="button" disabled=${pick.held} onClick=${pick.closeSheet}>${t('editor-cancel')}</button>
    </footer>
  </dialog>`;
}

function FileAddressLine({ pick, fields, value, onChange }) {
  pick.addressValue.current = value;
  const finding = fields.map((field) => missingFileFinding(pick.findings, field, pick.entry, value)).find(Boolean);
  const row = finding && checkRows({ findings: [finding] })[0];
  const line = pick.addressState?.new === value ? addressLine(pick.addressState) : null;
  return html`
    ${row && html`<div class="field-note" role="status">
      <span class="field-warning"><${Icon} name="alert" />${row.reason}</span>
      ${row.button && html`<button class=${`button${finding.repair === 'upload_the_file' ? ' action' : ''}`} type="button"
        aria-label=${t('editor-button-of-field', { button: row.button, field: pick.field, kind: pick.itemKind })} disabled=${pick.findingActionBusy}
        onClick=${() => pick.onPressFinding(row)}>${row.button}</button>`}
    </div>`}
    ${line && html`<div class="file-address-line" role="status">
      <span class="hint">${tNodes('editor-was-address', { code: (words) => html`<code data-fit-allow-break>${words}</code>` }, { address: pick.addressState.old })}</span>
      <span class=${line.level === 'warning' ? 'field-warning' : 'hint'}>
        ${line.level === 'warning' && html`<${Icon} name="alert" />`}${line.text}</span>
      <div class="actions">${line.buttons.map((button) => html`<button type="button"
        class=${`button${button.id === 'move' ? ' action' : ''}`} disabled=${pick.addressBusy}
        aria-label=${t('editor-button-of-field', { button: button.label, field: pick.field, kind: pick.itemKind })} onClick=${() => pick.addressAction(button.id, onChange)}>${button.label}</button>`)}</div>
    </div>`}
    ${pick.addressError && html`<${ErrorNotice} error=${pick.addressError} action=${t('editor-studio-could-not-change-the')} />`}`;
}

// The button "Choose…" with the sheet, the drop hint and the error below
// the field (ADR 0062 items 1, 5 and 21). `children` go before the button.
function ChooseFile({ pick, children }) {
  return html`<div class="file-choose">
      ${children}
      <button class="button action" type="button" id=${`choose-${pick.field}`} disabled=${pick.busy} aria-label=${t('editor-choose-field', { field: pick.field, kind: pick.itemKind })}
        onClick=${pick.openSheet}>${pick.busy ? t('editor-sending-2') : t('editor-choose-2')}</button>
      ${!pick.busy && !pick.over && html`<span class="hint drop-text">${t('editor-or-drop-a-file-here')}</span>`}
    </div>
    ${pick.over && html`<span class="hint" role="status">${t('editor-drop-the-file-here-to')}</span>`}
    ${!pick.open && pick.errorText && html`<span class="field-error" role="alert">${pick.errorText}</span>`}
    <${FilePicker} pick=${pick} />`;
}

// An image address field with its preview, "Choose…" and the drop.
function PickedImageField({ field, subject, track, apply, id, label, address, path, bad, value, onChange, glow, children }) {
  const pick = useFilePick(field, subject, apply, undefined, track);
  return html`<${TextField} id=${id} label=${label} type="url" address=${address} path=${path} bad=${bad} value=${value} onChange=${onChange}
      filePick=${pick} rootProps=${pick.rootProps}>
    <${ChooseFile} pick=${pick}><${ImageThumb} url=${value} glow=${glow} className="field-cover" /><//>
    ${children}
  <//>`;
}

// A file address field with "Choose…" and the drop, and no image. The lyrics
// address uses it.
function PickedFileField({ field, subject, track, apply, id, label, address, path, bad, value, onChange }) {
  const pick = useFilePick(field, subject, apply, undefined, track);
  return html`<${TextField} id=${id} label=${label} type="url" address=${address} path=${path} bad=${bad} value=${value} onChange=${onChange}
      filePick=${pick} rootProps=${pick.rootProps}><${ChooseFile} pick=${pick} /><//>`;
}

// ---- The import sheet (task 018d, ADR 0026, ADR 0032) ----
// The user selects music files and image files. The sheet sends each file to
// the draft, one file at a time, and shows its state and its facts. The add
// puts the audio files in the album, in the sequence of their track numbers.

// The text of the WAV notice and the FLAC notice (ADR 0033 item 9). The
// conversion is not an error, so each notice does not use the --error color.
const wavNotice = () => t('editor-studio-converts-this-wav-file');
const flacNotice = () => t('editor-studio-makes-an-mp3-file');

// Is this a WAV file, by its name? Studio shows the WAV notice for this file
// until the user removes the row, also after the file sends (ADR 0033 item
// 9, task architecture).
function isWavFile(file) {
  return /\.wav$/i.test(file.name);
}

// Is this a FLAC file, by its name? Studio shows the FLAC notice for this
// file until the user removes the row, also after the file sends (ADR 0033
// item 9, task architecture).
function isFlacFile(file) {
  return /\.flac$/i.test(file.name);
}

// Is this a GIF image, by its name? Studio accepts it, and tells the user
// that Apple Podcasts asks for JPEG or PNG art (ADR 0032 item 1).
function isGifFile(file) {
  return /\.gif$/i.test(file.name);
}

const gifNotice = () => t('editor-apple-podcasts-asks-for-jpeg');

const IMPORT_ERRORS = {
  get unsupported_media() { return t('editor-studio-does-not-read-this'); },
  get file_exists() { return t('editor-a-file-with-this-name'); },
  get no_public_address() { return t('editor-this-file-host-has-no'); },
  get invalid_name() { return t('editor-this-is-not-a-file'); },
};

// A refusal of the media type shows the text of the core, because it
// names the cause and the formats that Studio accepts (UI finding 4 of
// 2026-11-23).
function importErrorText(error, kind = 'track') {
  if (error.code === 'file_pending') return t('editor-a-track-or-an-image', { kind });
  if (error.code === 'unsupported_media' && error.text) return error.text;
  return IMPORT_ERRORS[error.code] || errorLine(error, t('editor-studio-could-not-import-this'));
}

function importStateText(row, fileKind, kind) {
  if (row.state === 'waiting') return t('editor-waiting-to-send');
  if (row.state === 'sending') {
    if (row.retrying) return t('editor-a-part-failed-trying-again');
    return row.sent ? t('editor-sending-percent', { percent: progressPercent(row.sent, row.file.size) }) : t('editor-sending-2');
  }
  if (row.state === 'failed') return importErrorText(row.error, kind);
  return fileKind === 'audio' ? t('editor-track-ready', { kind }) : t('editor-image-ready');
}

// One row of the import sheet: the name of the file, its state, the WAV
// notice when it is a WAV file, and its facts when it is ready. An image row
// also has the list of its use (task architecture).

// The files that Studio keeps for one import row. Each file is one row with
// its format, its name, its role and its size. A lossless import has two
// files (ADR 0033 item 1). A file that the import uses from the host gets
// a note of this fact (ADR 0034 item 5).
function FileRows({ facts, role }) {
  const files = [{ file: facts, role }];
  if (facts.lossless) files.push({ file: facts.lossless, role: t('editor-maximum-fidelity-lossless') });
  return html`<ul class="import-files" aria-label=${t('editor-files')}>
    ${files.map(({ file, role: text }) => html`<li class="import-file">
      <span class="badge">${formatLabel(file.media_type)}</span>
      <span class="name">
        <span class="file" title=${file.file_name}>${file.file_name}</span>
        <span class="role">${text}${file.on_host ? ` · ${t('editor-on-the-file-host-already')}` : ''}</span>
      </span>
      <span class="size">${sizeText(file.size)}</span>
    </li>`)}
  </ul>`;
}

function ImportRow({ kind: itemKind, row, audioOptions, busy, onRemove, onRetry, onImageUseChange, onNameChange }) {
  const kind = row.facts ? row.facts.kind : guessKind(row.file);
  const failed = row.state === 'failed';
  return html`<div class="import-row">
    <div class="import-head">
      <span class="title">${row.file.name}</span>
      <span class=${`state${failed ? ' failed' : ''}`} role=${failed ? 'alert' : undefined}
        data-fit-allow-break=${failed ? '' : undefined}>
        ${importStateText(row, kind, itemKind)}
      </span>
      <button class="button destructive" type="button" disabled=${busy || row.state === 'sending'}
        aria-label=${t('editor-remove-name', { name: row.file.name })} onClick=${() => onRemove(row)}>${t('editor-remove')}</button>
      ${failed && html`<button class="button action" type="button" disabled=${busy} aria-label=${t('editor-try-again-name', { name: row.file.name })} onClick=${() => onRetry(row)}>${t('editor-try-again')}</button>`}
    </div>
    ${row.state === 'sending' && html`<progress class="import-progress" max=${row.file.size} value=${row.sent || 0}
      aria-label=${t('editor-progress-of-name', { name: row.file.name })}></progress>`}
    ${row.isWav && html`<div class="notice"><strong>${row.file.name}</strong>${wavNotice()}</div>`}
    ${row.isFlac && html`<div class="notice"><strong>${row.file.name}</strong>${flacNotice()}</div>`}
    ${row.isGif && html`<div class="notice"><strong>${row.file.name}</strong>${gifNotice()}</div>`}
    ${row.state === 'ready' && html`<div class="field">
      <label for=${`import-name-${row.id}`}>${t('editor-name')}</label>
      <div class="inline import-name">
        <input id=${`import-name-${row.id}`} type="text" disabled=${busy}
          value=${row.typedName ?? importNameParts(row.startName || '').stem}
          onInput=${(e) => onNameChange(row, e.target.value)} />
        <span>${importNameParts(row.startName || '').extension}</span>
      </div>
    </div>`}
    ${row.state === 'ready' && kind === 'audio' && html`<dl class="facts">
      <dt>${t('editor-title')}</dt><dd>${row.facts.title || '—'}</dd>
      ${itemKind === 'track' && html`<dt>${t('editor-track-number', { kind: itemKind })}</dt><dd>${row.facts.track_number ?? '—'}</dd>`}
      <dt>${t('editor-duration')}</dt><dd>${row.facts.duration || '—'}</dd>
    </dl>
    <${FileRows} facts=${row.facts} role=${row.facts.lossless ? t('editor-standard-plays-in-each-app') : t('editor-track-file', { kind: itemKind })} />`}
    ${row.state === 'ready' && kind === 'image' && html`<${FileRows} facts=${row.facts} role=${t('editor-image')} />
    <div class="import-dest">
      <label for=${`import-dest-${row.id}`}>${t('editor-use-for')}</label>
      <select id=${`import-dest-${row.id}`} disabled=${busy} value=${row.imageUse}
        onChange=${(e) => onImageUseChange(row, e.target.value)}>
        <option value="album">${t('editor-cover-image')}</option>
        ${audioOptions.map((a) => html`<option key=${a.id} value=${`audio-${a.id}`}>${a.file.name}</option>`)}
        <option value="not-used">${t('editor-not-used')}</option>
      </select>
    </div>`}
  </div>`;
}

// The next client-only ID of a row of the import sheet. It is not a client
// ID of the draft model (ADR 0022): the sheet sends each row to the server
// before it joins the model.
let nextImportId = 1;

// The import sheet: a file field, one row for each selected file, and the
// add (task architecture). `feedId` sends each file to the draft of this
// feed. `hasAlbumImage` tells the sheet whether the album has an image
// already, for the default use of the first image. The browser file field
// is hidden. Its label is a button of the app, and the field keeps the
// focus, so the button works from the keyboard.
function ImportSheet({ feedId, open, trackCount, hasAlbumImage, onClose, onAdd, onAddress, kind = 'track' }) {
  const ref = useSheet(open);
  const [rows, setRows] = useState([]);
  const adding = useAction();
  // A copy of `rows`, for the parts of this component that read the current
  // rows between two turns of the event loop, where the state of a hook is
  // not yet the state of its last `set` call.
  const rowsRef = useRef([]);
  const setAllRows = (updater) => {
    const next = typeof updater === 'function' ? updater(rowsRef.current) : updater;
    const defaults = next.map((row) => row.facts?.kind === 'image' && !row.imageUseEdited
      ? { ...row, imageUse: defaultImageUse(row, next, hasAlbumImage) } : row);
    rowsRef.current = defaults;
    setRows(defaults);
  };
  // The sheet keeps the files that it sent, so that it can remove them from
  // the host when the user cancels (ADR 0026 item 8). `true` after the add,
  // so that the close of the sheet does not remove the files that are now in
  // the album.
  const addedRef = useRef(false);
  const activeRef = useRef(false);
  const sendingRef = useRef(false);

  useEffect(() => {
    if (!open) return;
    rowsRef.current = [];
    setRows([]);
    addedRef.current = false;
    activeRef.current = true;
  }, [open]);

  const updateRow = (id, patch) => setAllRows((rs) => rs.map((r) => (r.id === id ? { ...r, ...patch } : r)));

  // Send each waiting row, one at a time, in the sequence of selection
  // (task architecture). A file that a later call to `addFiles` adds joins
  // the queue, because each turn of this loop reads `rowsRef` again.
  const sendQueue = async () => {
    if (sendingRef.current) return;
    sendingRef.current = true;
    try {
      for (;;) {
        const index = rowsRef.current.findIndex((r) => r.state === 'waiting');
        if (index === -1) break;
        const row = rowsRef.current[index];
        updateRow(row.id, { state: 'sending' });
        try {
          const facts = await sendInParts(feedId, row.file, {
            stage: true,
            onProgress: (sent) => updateRow(row.id, { sent }),
            onRetry: (retrying) => updateRow(row.id, { retrying }),
          });
          if (!activeRef.current) {
            removeFiles(facts);
            continue;
          }
          // The import sheet takes audio files and image files only. The
          // upload route also accepts a lyrics file, so remove it and show
          // the error of an unsupported file (ADR 0318 item 24).
          if (facts.kind !== 'audio' && facts.kind !== 'image') {
            removeFiles(facts);
            throw { code: 'unsupported_media' };
          }
          updateRow(row.id, { state: 'ready', facts, error: null });
        } catch (e) {
          updateRow(row.id, { state: 'failed', error: e });
        }
      }
    } finally {
      sendingRef.current = false;
    }
  };

  const [refused, setRefused] = useState([]);
  const dropFiles = (files) => {
    const useful = files.filter(addsAsTrackFile);
    setRefused(files.filter((file) => !addsAsTrackFile(file)).map((file) => file.name));
    if (useful.length > 0) addFiles(useful);
  };
  const tracksDrop = useFileDrop({ busy: adding.busy, onFiles: dropFiles, stop: true });
  const addFiles = (fileList) => {
    const added = Array.from(fileList).map((file) => ({
      id: nextImportId++,
      file,
      isWav: isWavFile(file),
      isFlac: isFlacFile(file),
      isGif: isGifFile(file),
      state: 'waiting',
      error: null,
      facts: null,
      imageUse: null,
    }));
    setAllRows((rs) => [...rs, ...added]);
    sendQueue();
  };

  const removeFiles = (facts) => removeUploadedFiles(feedId, facts);

  // Remove a row. When the sheet already sent the file, remove it from the
  // host too ("Cancel", and a row that the user removes", task
  // architecture). An image row that used this row as its track loses that
  // use.
  const removeRow = (row) => {
    setAllRows((rs) => rs.filter((r) => r.id !== row.id)
      .map((r) => (r.imageUse === `audio-${row.id}` ? { ...r, imageUse: 'not-used' } : r)));
    if (row.state === 'ready' && row.facts) removeFiles(row.facts);
  };

  const changeImageUse = (row, value) => updateRow(row.id, { imageUse: value, imageUseEdited: true });

  // The close of the sheet, from Cancel, the ✕ button or the Escape key.
  // Remove each file that the sheet sent, unless the user added the files
  // to the album (task architecture).
  const close = () => {
    activeRef.current = false;
    if (!addedRef.current) {
      for (const row of rows) {
        if (row.state === 'ready' && row.facts) removeFiles(row.facts);
      }
    }
    onClose();
  };

  const readyAudio = rows.filter((r) => r.state === 'ready' && r.facts.kind === 'audio');
  const [nameError, setNameError] = useState(null);
  const [nameRetry, setNameRetry] = useState(0);
  const nameRequests = importRows(rows, kind).filter((row) => row.facts.upload).map((row) => ({
    id: row.id, upload: row.facts.upload, place: importPlace(row, orderedAudioRows(rows, kind), trackCount),
  }));
  const nameKey = JSON.stringify(nameRequests);
  useEffect(() => {
    if (adding.busy || !open) return;
    let active = true;
    setNameError(null);
    requestImportNames(JSON.parse(nameKey), async ({ upload, place }, reserved) => {
      const query = new URLSearchParams({ facts: 'true', place: JSON.stringify(place), reserved: JSON.stringify(reserved) });
      const result = await api(`/uploads/${upload}?${query}`);
      return result.facts.file_name;
    }).then((names) => {
      if (active) {
        for (const { id, startName } of names) updateRow(id, { startName, namePlace: nameKey });
        setNameError(null);
      }
    }).catch((error) => { if (active) setNameError(error); });
    return () => { active = false; };
  }, [nameKey, nameRetry, adding.busy, open]);
  const namesReady = nameRequests.every(({ id }) =>
    rows.find((row) => row.id === id)?.namePlace === nameKey);
  const shared = sharedTitles(readyAudio.map((r) => r.facts.title));
  const audioOptions = rows.filter(
    (r) => r.state !== 'failed' && (r.facts ? r.facts.kind === 'audio' : guessKind(r.file) === 'audio'),
  );
  const stillGoing = rows.some((r) => r.state === 'waiting' || r.state === 'sending');
  const albumArt = rows.find((r) => r.state === 'ready' && r.facts.kind === 'image' && r.imageUse === 'album');
  // An import of the album art alone is also an add.
  const canAdd = !stillGoing && namesReady && !nameError && (readyAudio.length > 0 || Boolean(albumArt));
  const addLabel = readyAudio.length > 0 || !albumArt
    ? t('editor-add-count-tracks', { count: readyAudio.length, kind })
    : t('editor-add-the-cover-image');

  // The add: the audio files in the sequence of their track numbers, then
  // the files with no number in the sequence of selection (ADR 0026 item 3).
  // Studio sets the final track numbers when it saves the draft (ADR 0024).
  const add = () => adding.run(async () => {
    const ordered = orderedAudioRows(rows, kind);
    for (const row of importRows(rows, kind)) {
      if (!row.facts.upload) continue;
      const place = importPlace(row, ordered, trackCount);
      const facts = await finishPartUpload(row.facts.upload, place);
      row.facts = facts;
      updateRow(row.id, { facts });
    }
    const imageFor = (rowId) => {
      const found = rows.find(
        (r) => r.state === 'ready' && r.facts.kind === 'image' && r.imageUse === `audio-${rowId}`,
      );
      return found ? found.facts.url : null;
    };
    const albumImage = albumArt;
    const tracks = ordered.map((row) => ({
      title: row.facts.title || null,
      description: null,
      guid: null,
      enclosure: { url: row.facts.url, length: String(row.facts.size), media_type: row.facts.media_type },
      alternate_enclosures: row.facts.alternate_enclosures || [],
      pub_date: null,
      pub_date_time: null,
      duration: null,
      duration_seconds: readDuration(row.facts.duration),
      episode: null,
      itunes_episode: null,
      image: imageFor(row.id),
      images: [],
      persons: [],
      fundings: [],
      transcripts: [],
      txts: [],
      license: null,
      values: [],
    }));
    // `onAdd` sets `open` to false. That closes the dialog (`useSheet`), and
    // its close event then runs `close` above, which does not remove these
    // files because `addedRef` is now true.
    addedRef.current = true;
    onAdd(tracks, albumImage ? albumImage.facts.url : null);
  });

  return html`<dialog ref=${ref} class="sheet" aria-labelledby="import-title" onClose=${close}
    onCancel=${(event) => { if (adding.busy) event.preventDefault(); }}>
    <header>
      <h2 id="import-title">${t('editor-add-tracks', { kind })}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${adding.busy} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body">
      <div class=${dropAreaClass(tracksDrop.over, false)} data-drop-many="" ...${tracksDrop.handlers}>
        <p class="hint drop-text">${t('editor-drop-music-and-image-files', { kind })}</p>
        <p class="hint" id="import-input-hint">
          ${t('editor-studio-reads-the-facts-of', { kind })}
        </p>
        <input id="import-input" class="visually-hidden" type="file" multiple disabled=${adding.busy}
          aria-describedby="import-input-hint"
          accept=${TRACK_FILES_ACCEPT}
          onChange=${(e) => { addFiles(e.target.files); e.target.value = ''; }} />
        <label for="import-input" class="button action">${t('editor-choose-music-and-image-files', { kind })}</label>
        ${refused.length > 0 && html`<p class="field-error" role="alert">${refusedText(refused)}</p>`}
      </div>
      ${!assetMode().holdAssets && html`<div class="notice" role="status">${addTracksNotice()}</div>`}
      ${rows.length === 0 && html`<button class="button link" type="button" onClick=${onAddress}>${t('editor-the-audio-is-already-online')}</button>`}
      ${rows.length === 0 && html`<p class="hint">${t('editor-select-the-files-to-import')}</p>`}
      ${rows.length > 0 && html`<div class="group rows">
        ${rows.map((row) => html`<${ImportRow} kind=${kind} key=${row.id} row=${row} audioOptions=${audioOptions} busy=${adding.busy}
          onRemove=${removeRow} onRetry=${(failed) => { updateRow(failed.id, { state: 'waiting', error: null }); sendQueue(); }} onImageUseChange=${changeImageUse} onNameChange=${(row, value) => updateRow(row.id, { typedName: value })} />`)}
      </div>`}
      ${shared.map((entry) => html`<div class="notice" role="status" key=${entry.title}>${sharedTitleText(entry, kind)}</div>`)}
    </div>
    <footer>
      <${ErrorNotice} error=${adding.error || nameError} />
      ${nameError && html`<button class="button action" type="button" disabled=${adding.busy}
        onClick=${() => setNameRetry((value) => value + 1)}>${t('editor-retry')}</button>`}
      <button class="button" type="button" disabled=${adding.busy} onClick=${() => ref.current.close()}>${t('editor-cancel')}</button>
      <button class="button primary" type="button" disabled=${!canAdd || adding.busy} aria-busy=${adding.busy} onClick=${add}>
        ${adding.busy ? t('editor-adding') : addLabel}
      </button>
    </footer>
  </dialog>`;
}

// ---- The diff, the write and the snapshots, in sheets (ADR 0029) ----

const VIEW_KEY = 'studio.review.view';
const VIEW_EVENT = 'studio-review-view';
let viewCounter = 0;

// The last view of the user, kept on this device only (ADR 0114 item 8).
function storedView() {
  try {
    return normalizeView(localStorage.getItem(VIEW_KEY));
  } catch {
    return 'simplified';
  }
}

function useReviewView() {
  const [view, setView] = useState(storedView);
  useEffect(() => {
    const onChange = () => setView(storedView());
    window.addEventListener(VIEW_EVENT, onChange);
    return () => window.removeEventListener(VIEW_EVENT, onChange);
  }, []);
  const choose = (next) => {
    try {
      localStorage.setItem(VIEW_KEY, next);
    } catch {
      // The choice then lasts for this page only.
    }
    setView(next);
    window.dispatchEvent(new Event(VIEW_EVENT));
  };
  return [view, choose];
}

// One row of the field view. The warning of a key shows in the error color.
function FieldRow({ row }) {
  return html`<div class="link-row static"><span class="text"><span class="label">${row.label}</span>
    <span class="summary">${breakableText(row.text)}</span>
    ${row.warning && html`<span class="summary field-error">${row.warning}</span>`}
</span></div>`;
}

// "What changes": the field changes of the core in words (ADR 0114 items 1 to
// 5). The core gives the changes and the count of the lines that it does not
// explain.
function FieldView({ diff }) {
  const profiles = useProfiles(changeKeys(diff.fields));
  const { choices } = usePodcastChoices(Boolean(diff.fields?.some(({ name }) => name === 'categories' || name === 'itunes_type')));
  const groups = fieldRows(diff.fields, profiles, choices);
  const guard = guardRow(diff.uncovered);
  if (groups.length === 0 && !guard) return null;
  // Adjacent groups with no label are rows of one channel field, and they
  // share one group. The guard row joins the last such group (mockup screen 4).
  const cards = [];
  groups.forEach((g) => {
    const last = cards[cards.length - 1];
    if (!g.label && last && last.plain) last.parts.push(g);
    else cards.push({ plain: !g.label, parts: [g] });
  });
  const guardView = guard && html`<div class="link-row static"><span class="text"><span class="label">${guard.title}</span>
    <span class="summary">${guard.text}</span></span></div>`;
  const lastPlain = cards.length > 0 && cards[cards.length - 1].plain;
  const part = (g, i) => html`
    ${g.label && html`<div class="link-row static" key=${`l${i}`}><span class="text"><span class="label">${g.label}</span>
      ${(g.summaries || (g.summary ? [g.summary] : [])).map((summary, j) => html`<span class="summary" key=${j}>${summary}</span>`)}
</span></div>`}
    ${g.rows.map((row, j) => html`<${FieldRow} row=${row} key=${`${i}-${j}`} />`)}
    ${g.more && html`<details class="disclosure" key=${`m${i}`}><summary class="link-row"><span class="summary">${g.more.summary}</span></summary>
      <div class="form">${g.more.rows.map((row, j) => html`<${FieldRow} row=${row} key=${j} />`)}</div></details>`}
    ${g.fold && html`<details class="disclosure" key=${`f${i}`}><summary class="link-row"><span class="summary">${g.fold.summary}</span></summary>
      <div class="form">${g.fold.names.map((name, j) => html`<div class="link-row static" key=${j}><span class="text">${name}</span></div>`)}</div></details>`}`;
  return html`<section class="page-section fieldview"><h2>${t('editor-what-changes')}</h2>
    ${cards.map((card, c) => html`<div class="group rows" key=${c}>
      ${card.parts.map(part)}
      ${lastPlain && c === cards.length - 1 && guardView}
    </div>`)}
    ${guard && !lastPlain && html`<div class="group rows">${guardView}</div>`}
  </section>`;
}

// The lines of a review: the view menu, the lines with the changed parts
// marked, and the links that open the hidden lines (ADR 0114 items 8 to 13).
// `diff` is the answer of the diff route.
export function DiffView({ diff, fullFile = false }) {
  const [preferredView, choosePreferredView] = useReviewView();
  const [fileView, chooseFileView] = useState('detailed');
  const view = fullFile ? fileView : preferredView;
  const chooseView = fullFile ? chooseFileView : choosePreferredView;
  const [whole, setWhole] = useState(false);
  const [opened, setOpened] = useState(() => new Set());
  const narrow = useMedia('(max-width: 760px)');
  const idRef = useRef(null);
  if (idRef.current === null) {
    viewCounter += 1;
    idRef.current = `review-view-${viewCounter}`;
  }
  const rows = shownLines(diff.lines || []);
  const segments = runs(rows, fullFile || whole);
  const open = (id) => setOpened((prev) => new Set(prev).add(id));
  const shown = segments.flatMap((s) => (s.hidden ? (opened.has(s.id) ? s.rows : []) : [s.row]));
  const indent = narrow ? commonIndent(shown) : 0;
  const line = (row, key) => {
    const note = localTimeNote(row);
    return html`<span key=${key} class=${`line ${row.kind === 'same' ? '' : row.kind}`}>${row.sign} ${
      codeRuns(codePieces(indent ? stripIndent(row.parts, indent) : row.parts)).map((run, i) => (run.changed
        ? html`<mark key=${i} class=${row.kind === 'remove' ? 'del' : 'ins'}>${run.text}</mark>`
        : (run.code === 'text' ? run.text : html`<span key=${i} class=${`code-${run.code}`}>${run.text}</span>`)))}\n</span>${note && html`<span class="line line-note">  ${note}\n</span>`}`;
  };
  const generatorNotice = replacedGeneratorNotice(diff.replaced_generator);
  return html`<div class="review-lines">
    ${generatorNotice && html`<div class="notice" role="status">${generatorNotice}</div>`}
    <div class="viewbar">
      <div class="field">
        <div class="segmented" role="group" aria-label=${t('editor-view')} aria-describedby=${`${idRef.current}-hint`} onKeyDown=${onSegmentKey}>
          ${VIEWS.map((v) => html`<button class="segment" type="button" aria-pressed=${view === v} tabIndex=${view === v ? 0 : -1}
            onClick=${() => chooseView(v)}>${VIEW_LABELS[v]}</button>`)}
        </div>
        <span class="hint" id=${`${idRef.current}-hint`}>${fullFile && view === 'detailed' ? fullFileHint() : VIEW_HINTS[view]}</span>
      </div>
      ${view === 'detailed' && !fullFile && html`<button class="button" type="button" onClick=${() => setWhole(!whole)}>${whole ? t('editor-show-only-the-changes') : t('editor-show-the-whole-file')}</button>`}
    </div>
    ${view === 'simplified' && html`<${FieldView} diff=${diff} />`}
    ${view === 'detailed' && html`<section class="page-section">
    <pre class="diff" tabindex="0" data-fit-allow-break aria-label=${t('editor-changes-between-the-hosted-file')}>${segments.map((s, index) => {
      if (!s.hidden) return line(s.row, `r${index}`);
      if (opened.has(s.id)) return s.rows.map((row, i) => line(row, `o${s.id}-${i}`));
      return html`<span key=${`h${s.id}`} class="line"><a class="more" href=${`#diff-run-${s.id}`}
        onClick=${(e) => { e.preventDefault(); open(s.id); }}><span aria-hidden="true">⋯ </span>${moreLabel(s.count)}</a>\n</span>`;
    })}</pre></section>`}
  </div>`;
}

// The merge of the hosted file into the draft (ADR 0129). The core gives the
// plan. A field that both sides changed shows the two values as text, and a
// short select menu with no start value, so a long value cannot make the
// menu wider than the screen.
function MergePanel({ merge, feeds, kind, busy, onChoose, onApply }) {
  const { choices } = usePodcastChoices(kind === 'episode');
  const rows = mergeRows(merge.plan, feeds, merge.link_role_values, kind, choices);
  return html`<div class="merge-panel">
    <div class="notice" role="status"><strong>${mergeTitle()}</strong>${mergeIntro()}</div>
    <${MergeFieldList} title=${MERGE_HEADINGS.kept} items=${rows.kept} value="mine" />
    <${MergeFieldList} title=${MERGE_HEADINGS.incoming} items=${rows.incoming} value="hosted" />
    ${rows.conflicts.length > 0 && html`<section class="page-section"><h2>${MERGE_HEADINGS.conflicts}</h2>
      <div class="group rows">${rows.conflicts.map((row) => html`<div class="field" key=${row.id}>
        <label for=${`merge-${row.id}`}>${row.label}</label>
        <div class="field-body"><span class="hint">${t('editor-your-edit-value', { value: row.mine })}</span>
          <span class="hint">${t('editor-hosted-file-value', { value: row.hosted })}</span>
          <select id=${`merge-${row.id}`} value=${merge.choices[row.id] || ''}
          onChange=${(e) => onChoose(row.id, e.target.value)}>
          <option value="">${t('editor-select-one')}</option>
          <option value="mine">${t('editor-your-edit-2')}</option>
          <option value="hosted">${t('editor-hosted-file-2')}</option>
        </select></div></div>`)}</div></section>`}
    <div class="actions"><button class="button primary" type="button"
      disabled=${busy || !mergeReady(merge.plan, merge.choices)} onClick=${onApply}>${t('editor-apply-to-the-draft')}</button></div>
  </div>`;
}

function MergeFieldList({ title, items, value }) {
  if (items.length === 0) return null;
  return html`<section class="page-section"><h2>${title}</h2>
    <div class="group rows">${items.map((row) => html`<div class="link-row static" key=${row.id}><span class="text">
      <span class="label" data-fit-allow-break>${row.label}</span>
      <span class="summary" data-fit-allow-break>${row[value]}</span></span></div>`)}</div></section>`;
}

export function OutsideReview({ feedId, feeds, merge, onClose, onChanged }) {
  const ref = useSheet(true);
  const [held, hold] = useHold(ref);
  const [result, setResult] = useState(null);
  const { busy, error, run, retry } = useAction();
  const path = merge ? `/feeds/${feedId}/draft/merge` : outsideReviewPath(feedId);
  useEffect(() => {
    let live = true;
    setResult(null);
    run(async () => {
      const answer = await api(path);
      if (live) setResult({ ...answer, choices: {} });
    });
    return () => { live = false; };
  }, [path]);
  const kind = isPodcast(feeds.find((feed) => feed.id === feedId) || {}) ? 'episode' : 'track';
  const { choices: podcastChoices } = usePodcastChoices(kind === 'episode' && !merge);
  const rows = result && !merge ? mergeRows(result.plan, feeds, result.link_role_values, kind, podcastChoices).incoming : [];
  const apply = () => run(() => hold(async () => {
    const { version, revision, choices } = result;
    await api(path, { method: 'POST', body: { version, revision, choices } });
    await onChanged();
    ref.current?.close();
  }));
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="outside-review-title" onClose=${onClose}>
    <header><h2 id="outside-review-title">${t('editor-review')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body">
      ${busy && !result && html`<p class="hint" role="status">${t('editor-studio-reads-the-public-feed')}</p>`}
      <${ErrorNotice} error=${error} onRetry=${result ? apply : retry} />
      ${result && (merge
        ? html`<${MergePanel} kind=${kind} merge=${result} feeds=${feeds} busy=${busy} onApply=${apply}
            onChoose=${(id, side) => setResult({ ...result, choices: { ...result.choices, [id]: side } })} />`
        : html`${result.track_order_changed && html`<p class="hint">${t('editor-the-track-order-changed', { kind })}</p>`}
          ${rows.length ? html`<${MergeFieldList} title=${MERGE_HEADINGS.incoming} items=${rows} value="hosted" />`
            : !result.track_order_changed && html`<p class="hint">${t('editor-the-public-feed-has-no')}</p>`}`)}
    </div>
    <footer><button class="button" type="button" disabled=${held} onClick=${() => ref.current.close()}>${t('editor-close')}</button></footer>
  </dialog>`;
}

// ---- Host operations, in the diff sheet and the Files page (task 021g,
// ADR 0036 items 10 to 14) ----

// The name of a connected host, by its ID. A host that the list does not
// have yet, for example right after a page load, falls back to a plain
// word.
function connectorName(connectors, id) {
  const found = connectors.find((c) => c.id === id);
  return found ? found.name : t('editor-file-host');
}

function operationKindLabel(kind) {
  switch (kind) {
    case 'upload': return t('editor-upload');
    case 'copy': return t('editor-copy');
    case 'delete': return t('editor-delete');
    case 'confirm': return t('editor-confirm');
    case 'hold': return t('editor-keep');
    default: return kind;
  }
}

// One row of a host operation of the diff: its kind, its host, its path
// and its size (ADR 0036 item 14). An upload has no draft operation of its
// own, so it has no **Undo** button. **Undo** takes the operation out of the
// draft. A row with no `onRemove` only shows the operation.
function HostOperationRow({ op, connectors, onRemove, busy }) {
  return html`<div class="host-op-row">
    <span class="kind">${operationKindLabel(op.kind)}</span>
    <span class="text">
      <span class="review-value">${connectorName(connectors, op.connector_id)}</span>
      <span class="review-value mono" data-fit-allow-break>${op.path}</span>
      <span class="review-note">${operationNote(op)}</span>
      ${op.waiting && html`<span class="review-note waiting">${t('editor-waiting-for-the-download-studio')}</span>`}
    </span>
    <span class="size">${sizeText(op.size)}</span>
    ${onRemove && op.operation_id !== null && html`<button class="button" type="button" disabled=${busy}
      onClick=${() => onRemove(op.operation_id)}>${t('editor-undo')}</button>`}
  </div>`;
}

// The move of the feed XML to a different host (ADR 0204 item 16). It
// is the first row of the operations. "Undo" puts the feed XML back on the
// host of the feed.
function FeedMoveRow({ move, connectors, onUndo, busy, fromConnectorId = null, addressMove = false }) {
  // A label and its values (ADR 0036 item 14). The file host of the
  // address before the move is the file host of the feed row.
  const pair = (label, address, connectorId) => html`<span class="review-pair">
    <span class="review-label">${label}</span>
    <span class="review-values"><span class="review-value mono" data-fit-allow-break>${address}</span>
      ${connectorId != null && html`<span class="review-value">${connectorName(connectors, connectorId)}</span>`}</span>
  </span>`;
  return html`<div class="host-op-row">
    <span class="kind">${t('editor-move')}</span>
    <span class="text">
      ${move.from_url && pair(t('editor-from'), move.from_url, fromConnectorId)}
      ${pair(t('editor-to'), move.url, move.connector_id)}
      ${!addressMove && html`<span class="review-note">${moveNote(move.method)}</span>`}
      ${move.replaces_pointer && html`<span class="review-note">${replacesPointerNote()}</span>`}
      ${replacesCopyNote(move) && html`<span class="review-note">${replacesCopyNote(move)}</span>`}
    </span>
    ${onUndo && html`<button class="button" type="button" disabled=${busy} onClick=${onUndo}>${t('editor-undo')}</button>`}
  </div>`;
}

// The refusal of a write by the core, with each hop and the repair buttons
// (ADR 0126 items 10 and 20). The core gives the condition, the hops and the
// repairs. This function only shows them.
export function LinkRefusal({ refusal, busy, onRepair, uploaded = false }) {
  const view = refusalView(refusal, uploaded);
  if (!view) return null;
  return html`<div class="notice error" role="alert"><strong>${view.title}</strong>
    <p>${view.source} ${view.text} ${view.danger}</p>
    ${view.hops.length > 0 && html`<ol class="hops">${view.hops.map((hop, i) => html`<li key=${i}>
      <span class="mono" data-fit-allow-break>${hop.url}</span>
      ${hop.finalUrl && html`<span class="why">${tNodes('editor-redirects-to', { address: (words) => html`<span class="mono" data-fit-allow-break>${words}</span>` }, { url: hop.finalUrl })}</span>`}
      <span class="why">${hop.why}</span></li>`)}</ol>`}
    <p>${view.state}</p>
    <p>${view.next}</p>
    ${view.indexLimit && html`<p>${view.indexLimit}</p>`}
    ${onRepair && view.repairs.length > 0 && html`<div class="actions">${view.repairs.map((r) => html`<button class="button" type="button"
      disabled=${busy} onClick=${() => onRepair(r.id)}>${r.label}</button>`)}</div>`}
  </div>`;
}

// The notice of a self link that differs from the address of the feed
// (ADR 0126 item 6). The write stays possible.
function LinkNotices({ report, busy, onRepair }) {
  const address = (words) => html`<span class="mono" data-fit-allow-break>${words}</span>`;
  return noticeViews(report).map((view) => html`<div class="notice" role="status"><strong>${view.title}</strong>${tNodes('editor-the-feed-names-self', { self: address, draft: address }, { selfUrl: view.selfUrl, draftUrl: view.draftUrl })} ${view.why} ${view.end}
    ${view.repairs.length > 0 && html`<div class="actions">${view.repairs.map((r) => html`<button class="button" type="button"
      disabled=${busy} onClick=${() => onRepair(r.id)}>${r.label}</button>`)}</div>`}
  </div>`);
}

// The wait of Music Index for a return, or `null`. Studio reads it only for a
// return (ADR 0190 item 1). The value is `null` while the read runs and after
// a failed read.
function useReturnWait(feedId, move) {
  const isReturn = Boolean(move && move.replaces_pointer);
  const [wait, setWait] = useState(null);
  useEffect(() => {
    setWait(null);
    if (!isReturn) return undefined;
    let live = true;
    api(`/feeds/${feedId}/return-wait`).then((answer) => { if (live) setWait(answer); }, () => {});
    return () => { live = false; };
  }, [feedId, isReturn]);
  return wait;
}

// The warning of a return (ADR 0128 items 7 to 9, ADR 0190 items 2 to 4). It
// does not stop the write. With no wait, it gives the text of item 4.
function ReturnWarning({ move, wait }) {
  const view = returnWarning(move, wait);
  return view && (view.tone === 'warning'
    ? html`<div class="notice warning" role="status"><strong><${Icon} name="alert" />${view.title}</strong>${view.text}</div>`
    : html`<div class="notice" role="status"><strong>${view.title}</strong>${view.text}</div>`);
}

// The domain line (ADR 0131 items 15 to 19). It has the style of a warning
// (ADR 0191 item 1). With no host, it shows nothing.
function DomainLine({ domain, deleted = false }) {
  const line = domainLine(domain, deleted);
  return line && html`<div class="notice warning" role="status"><strong><${Icon} name="alert" /><span>${breakableValues(line.title, domain)}</span></strong>${line.text}</div>`;
}

// The warning of a move that replaces a different file (ADR 0178 item 6). It
// does not stop the write.
function ReplaceWarning({ move }) {
  const view = replaceWarning(move);
  return view && html`<div class="notice" role="status"><strong>${view.title}</strong>${breakableValues(view.text, move.path)}</div>`;
}

// The notices of the build date (ADR 0127 items 8, 11 and 12). The core gives
// each state, and no notice stops a write.
function BuildDateNotices({ state }) {
  return buildDateNotices(state).map((view) => html`<div class="notice" role="status"><strong>${view.title}</strong>${view.text}
    ${view.value && html`${' '}<span class="mono" data-fit-allow-break>${view.value}</span>`}</div>`);
}

// A refused deletion uses the Warning color and kind (ADR 0036 item 13).
function BlockedDeleteRow({ blocked, connectors, onRemove, busy }) {
  const view = refusedDelete(blocked);
  return html`<div class="host-op-row warning" role="status">
    <span class="kind"><${Icon} name="alert" />${view.kind}</span>
    <span class="text">
      <span class="review-value">${connectorName(connectors, blocked.connector_id)}</span>
      <span class="review-value mono" data-fit-allow-break>${blocked.path}</span>
      <span class="review-note">${view.text}</span>
    </span>
    ${onRemove && html`<button class="button" type="button" disabled=${busy}
      onClick=${() => onRemove(blocked.operation_id)}>${t('editor-undo')}</button>`}
  </div>`;
}

// Each host operation of the diff (ADR 0036 item 14). The row of a linked
// feed and the page of a change set give no handler, so they have no **Undo**
// button (ADR 0369 item 20).
export function HostOperations({ diff, connectors, onRemove, onUndoMove, busy = false, fromConnectorId }) {
  if (!diff.operations?.length && !diff.blocked?.length && !diff.feed_move) return null;
  // The rows are in a fold that is closed when the sheet opens (ADR 0228
  // item 15).
  const count = diff.operations.length + diff.blocked.length + (diff.feed_move ? 1 : 0);
  return html`<details class="disclosure host-ops-fold">
    <summary class="link-row"><span class="label">${t('editor-file-operations', { count })}</span></summary>
    <div class="group rows host-ops">
    ${diff.feed_move && html`<${FeedMoveRow} move=${diff.feed_move} addressMove=${Boolean(diff.host_address_move)} connectors=${connectors} onUndo=${onUndoMove} busy=${busy} fromConnectorId=${fromConnectorId} />`}
    ${diff.operations.map((op) => html`<${HostOperationRow}
      key=${`${op.kind}-${op.connector_id}-${op.path}`} op=${op} connectors=${connectors} onRemove=${onRemove} busy=${busy} />`)}
    ${diff.blocked.map((b) => html`<${BlockedDeleteRow}
      key=${`blocked-${b.operation_id}`} blocked=${b} connectors=${connectors} onRemove=${onRemove} busy=${busy} />`)}
    </div>
  </details>`;
}

// The one announcement choice of a write (ADR 0136). Studio remembers it for
// the next write. `onChange` gets the diff again after a change. `enabled`
// is null until the first read.
export function useAnnounceChoice(onChange) {
  const [enabled, setEnabled] = useState(null);
  const { busy, error, run } = useAction();
  useEffect(() => { api('/settings/announcements').then((result) => setEnabled(result.enabled), () => {}); }, []);
  const change = (next) => run(async () => {
    const result = await api('/settings/announcements', { method: 'PUT', body: { enabled: next } });
    setEnabled(result.enabled);
    if (onChange) await onChange();
  });
  return { enabled, busy, error, change };
}

// The check box of the review page of a change set (ADR 0303 item 19).
export function AnnounceChoice({ choice, wait = null, folder = false, writing = false }) {
  const { enabled, busy, error, change } = choice;
  if (enabled === null) return null;
  return html`<div class="announce-choice">
    <label class="check"><input type="checkbox" checked=${enabled} disabled=${busy || writing} onChange=${(e) => change(e.target.checked)} />
      <span>${t('editor-tell-podcast-index-and-send')}</span></label>
    <p class="hint">${announceHint(enabled, wait, folder)}</p>
    <${ErrorNotice} error=${error} />
  </div>`;
}

// The check box in the footer of the review sheet, at the right side above
// the write button (ADR 0303 item 19). With no possible podping, a line gives
// the cause in the same position.
function AnnounceFooterChoice({ choice, skip, writing }) {
  if (skip) return html`<div class="announce-footer-row"><span class="hint">${skip}</span></div>`;
  if (choice.enabled === null) return null;
  return html`<div class="announce-footer-row">
    <div>
      <label class="check"><input type="checkbox" checked=${choice.enabled} disabled=${choice.busy || writing} onChange=${(e) => choice.change(e.target.checked)} />
        <span>${announceFooterLabel()}</span></label>
      <p class="hint">${t('editor-tells-podcast-apps-that-the')}</p>
    </div>
  </div>`;
}

// The name of the event that tells the feed page to load the announcements
// again, such as after a write.
export const ANNOUNCE_RELOAD = 'studio-announce-reload';

// A page sends this window event to open the review sheet, for example after
// "Go live". `DraftToolbar` listens to it.
export const OPEN_REVIEW = 'studio-open-review';
// The menu of a page opens the sheet of the versions (ADR 0305 item 37).
export const OPEN_VERSIONS = 'studio-open-versions';

export async function removeFeedFromCollection(feed, deleteUndo, onRemoved, current = () => true) {
  const name = feed.title || feed.path || t('editor-this-feed');
  let info;
  try {
    info = await api(`/feeds/${feed.id}/remove-info`);
  } catch (error) {
    if (!current()) return false;
    throw error;
  }
  if (!current()) return false;
  const confirmation = neverWritten(feed)
    ? CONFIRMS.discardFeed(name, typeCode(feed))
    : CONFIRMS.removeFeed(name, info.pending);
  if (!await askConfirm(confirmation) || !current()) return false;
  const result = await api(`/feeds/${feed.id}`, { method: 'DELETE' });
  if (result.undoable) deleteUndo.record(undoNoticeText.feedRemoved(feed.title || t('editor-untitled-feed')),
    () => api(`/feeds/${feed.id}`, { method: 'DELETE' }), 'overview');
  else deleteUndo.clear();
  await onRemoved?.();
  return true;
}
// Opens the Review sheet on the merge of the hosted file (ADR 0259 item 4).
export const OPEN_MERGE = 'studio-open-merge';
export const OPEN_FEED_MOVE = 'studio-open-feed-move';
export const OPEN_DELETE_REVIEW = 'studio-open-delete-review';
// Put the file of a deleted feed back. The route gives the feed its file host
// again, so the feed list loads before Review opens. Only the notice under the
// head uses this function (ADR 0299 item 124).
export async function restoreDeletedFile(feedId, onListChanged) {
  await api(`/feeds/${feedId}/delete/restore`, { method: 'POST' });
  if (onListChanged) await onListChanged();
  window.dispatchEvent(new Event(OPEN_DELETE_REVIEW));
}

// Sent after a write, with the ID of the written feed in `detail.id`. The
// outside checks read that feed again (task 210 item 3).
export const OUTSIDE_RECHECK = 'studio-outside-recheck';
// The event that sets the answer of the start step of one feed (ADR 0288).
// The detail gives `id` and `result`. A page write with a conflict gives
// `choose`, and a merge of the user gives `chosen`.
export const OUTSIDE_TAKE = 'studio-outside-take';

// A write found a different file on the host. The next Review of that feed
// opens the merge, also after the user closed this one (ADR 0370 item 38).
// A feed with no written file has no base for a merge. Its conflict asks for
// no merge.
export const mergeIsNecessary = (id, feed) => {
  if (!neverWritten(feed)) window.dispatchEvent(new CustomEvent(OUTSIDE_TAKE, { detail: { id, result: 'choose' } }));
};
const noMergeWaits = (id) => window.dispatchEvent(new CustomEvent(OUTSIDE_TAKE, { detail: { id, result: 'chosen' } }));

// A sheet opens with showModal() when `open` turns true, and closes with
// close() when `open` turns false. The close event covers the Escape key,
// and each caller passes its handler as `onClose` (ADR 0029 item 5 and 6).
export function useSheet(open) {
  const ref = useRef(null);
  useEffect(() => {
    const dialog = ref.current;
    if (!dialog) return;
    if (open) dialog.showModal();
    else if (dialog.open) dialog.close();
  }, [open]);
  return ref;
}

// Sign the planned events of a diff with the signer of the user. `choice` is
// the result of `signerChoice`. With no signer, nothing goes to the host. The
// review sheet and the write of a change set use this function.
export async function signPlanned(toSign, choice, onProgress, isOpen) {
  if (toSign.length === 0) return [];
  if (choice.kind === 'differs') throw new SignError('signer_key_differs', signErrorText('signer_key_differs'));
  let signer = window.nostr;
  if (!signer && choice.kind === 'remote') {
    signer = remoteSigner((event) => api('/signer/sign', { method: 'POST', body: { event } }));
  }
  if (!signer) throw new SignError('no_signer', signErrorText('no_signer'));
  return signAll(toSign, signer, onProgress, isOpen);
}

// The signer choice for the planned events of a diff, with the state of the
// NIP-46 signer from the API when the browser has no NIP-07 signer.
export async function currentSignerChoice(toSign) {
  const hasNip07 = !!window.nostr;
  const remote = hasNip07 || toSign.length === 0
    ? null
    : await api('/signer').catch(() => ({ state: 'none', pubkey: null }));
  return signerChoice({ hasNip07, remote, events: toSign });
}

// Show the addresses and the pointer file of a file host move.
export function HostAddressReview({ movement: initial, feedId, completed = false, busy = false }) {
  const [checked, setChecked] = useState(null);
  const [working, setWorking] = useState(false);
  // The result of a write hides the errors of its sheet, so each error shows here.
  const [failure, setFailure] = useState(null);
  if (!(checked ?? initial)) return null;
  // After a failed check, the last result is not sure. No pointer step shows.
  const movement = { ...(checked ?? initial), ...(failure?.check ? { pointer: false } : {}) };
  const checkAgain = async () => {
    setWorking(true); setFailure(null);
    try {
      setChecked(await api(`/feeds/${feedId}/host-address-move/check`, { method: 'POST' }));
    } catch (problem) { setFailure({ problem, check: true }); }
    finally { setWorking(false); }
  };
  return html`<div class="notice" role="status">
    <p>${movement.pointer
      ? completed ? t('editor-the-earlier-address-gives-a') : t('editor-upload-the-pointer-file-at')
      : t('editor-apps-that-use-the-old')}</p>
    <p data-fit-allow-break>${breakableText(movement.from_url)}</p>
    ${completed && movement.pointer && html`<p>${t('editor-check-again-before-you-upload')}</p>`}
    <${ErrorNotice} error=${failure?.problem} />
    <div class="actions">
      ${completed && html`<button class="button" type="button" disabled=${busy || working} onClick=${checkAgain}>${t('editor-check-again')}</button>`}
      ${movement.pointer && html`<button class="button action" type="button" disabled=${busy || working} onClick=${async () => {
        setWorking(true); setFailure(null);
        try {
          const answer = await api(`/feeds/${feedId}/pointer-file-ticket`, { method: 'POST' });
          saveTicket(answer.ticket);
        } catch (problem) { setFailure({ problem, check: false }); }
        finally { setWorking(false); }
      }}>${t('editor-save-the-pointer-file')}</button>`}
    </div>
  </div>`;
}

// The review sheet: the draft status, the diff and the write (ADR 0029 item
// 2). It is the same content as the former Changes panel.
export function GuidChangePanel({ change, id, text, onText, onKeep, busy }) {
  const guid = guidChangeView(change, text);
  if (!guid) return null;
  return html`<div class="notice error" role="alert"><strong>${guid.title}</strong>
    ${guid.guids && html`<p class="mono">${breakableValues(guid.guids, change.known, change.new)}</p>`}
    ${guid.lines.map((line) => html`<p>${breakableValues(line, change.known, change.new)}</p>`)}
    ${guid.keep && html`<div class="actions"><button class="button" type="button" disabled=${busy} onClick=${onKeep}>${guid.keep}</button></div>`}
    <div class="field"><label for=${id} data-fit-allow-break>${guid.prompt}</label>
      <input id=${id} value=${text} onInput=${(event) => onText(event.target.value)} /></div>
  </div>`;
}

// The incorrect values of one feed in a review (ADR 0369 item 41).
export function InvalidValues({ view, busy, onOpen }) {
  return view && html`<div class="notice error" role="alert">
    <strong>${view.title}</strong>
    <p>${view.text}</p>
    <div class="group rows">${view.rows.map((row) => html`<div class="link-row static"><span class="text">
      <span class="label" data-fit-allow-break>${row.place}</span>
      <span class="summary mono" data-fit-allow-break>${row.value || t('editor-no-address')}</span></span>
      <button class="button" type="button" disabled=${busy} onClick=${() => onOpen(row.target)}>${row.button}</button></div>`)}</div>
  </div>`;
}

function ReviewSheet({ feed, feedId, feedConnectorId, draft, open, mergeRequest, onWritten, onClose, connectors, feeds = [], onListChanged, onMakeArtist, artistLinkError = null, clearArtistLinkError, linkedPage, setLinkedPage, onOpenHosts, onOpsChanged, onOpsCleared, go }) {
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  const [diff, setDiff] = useState(null);
  const [proposalAnswer, setProposalAnswer] = useState(null);
  const returnWait = useReturnWait(feedId, diff && diff.feed_move);
  const { busy, error, run, retry } = useAction();
  // The progress of the signer while a write signs the planned events.
  const [progress, setProgress] = useState(null);
  const [result, setResult] = useState(null);
  const [resultHostId, setResultHostId] = useState(null);
  const [selectedPage, setSelectedPage] = useState('');
  const [selectedLinkedPages, setSelectedLinkedPages] = useState({});
  const [guidTexts, setGuidTexts] = useState({});
  const [discarding, setDiscarding] = useState(false);
  const [manualUploadOpen, setManualUploadOpen] = useState(false);
  const [folderWrittenIds, setFolderWrittenIds] = useState([]);
  const [linkedManualUpload, setLinkedManualUpload] = useState(null);
  const deleteUndo = useDeleteUndo();
  const resultTitle = useRef(null);
  useEffect(() => { if (result) resultTitle.current?.focus(); }, [result]);
  // A diff is for one draft. After a user edit, the diff is not current.
  useEffect(() => { setDiff(null); }, [draft.edits]);
  const links = diff?.link_check;
  const checkLinks = async () => {
    const report = await api(`/feeds/${feedId}/link-check`).catch(() => null);
    setDiff((before) => before && report ? {
      ...before, link_check: report, index_unread: before.index_unread || report.index_unread,
    } : before);
  };
  // A new read keeps the Undo history (ADR 0280 item 5). The proposals are
  // for each feed of the review, also the linked feeds (ADR 0280 item 3).
  // An edit that the user made after Review closed stays, and a closed Review
  // reads no diff. `visit` is one opening of the sheet, or null.
  const visit = useRef(null);
  const refreshReviewDiff = async (updatedDiff) => {
    const started = visit.current;
    const current = () => started !== null && visit.current === started;
    if (!(await draft.flush())) return;
    // The notice of the draft gives the error of a failed read.
    if (!(await draft.load(true)) || !current()) return;
    const read = updatedDiff || await api(`/feeds/${feedId}/diff`);
    if (!current()) return;
    setDiff(read);
    const scope = [feedId, ...((read && read.also_write) || []).map((page) => page.id)];
    const answer = await api('/people/proposals', { method: 'POST', body: { feed_ids: scope } }).catch(() => ({ people: [] }));
    if (current()) setProposalAnswer(answer);
  };
  // A merge that did not load is still necessary (ADR 0370 item 35).
  const examine = () => { setDiscarding(false); return run(async () => {
    if (!(await draft.flush())) return;
    if (mergeWanted) await loadMerge();
    else await refreshReviewDiff();
  }); };
  const refreshDiff = refreshReviewDiff;
  // The announcement choice of the footer (ADR 0303 item 19).
  const announce = useAnnounceChoice(refreshDiff);
  // The sheet examines the draft each time that it opens.
  const seenMerge = useRef(null);
  useEffect(() => {
    visit.current = open ? {} : null;
    if (open) {
      setResult(null);
      setProgress(null);
      setFolderWrittenIds([]);
      setAlsoOff(new Set());
      if (!mergeRequest || mergeRequest === seenMerge.current) examine();
    } else {
      setDiff(null);
      setMerge(null);
      setMergeDetails(null);
      setMergeWanted(false);
      setAlsoState(null);
      setGuidTexts({});
    }
  }, [open]);
  useEffect(() => () => { visit.current = null; }, []);
  // The error that ends a write with no message, because its sheet closed.
  const closedError = () => Object.assign(new Error('closed'), { uploadClosed: true });
  const removeOperation = (operationId) => run(async () => {
    await api(`/feeds/${feedId}/operations/${operationId}`, { method: 'DELETE' });
    onOpsChanged?.();
    await refreshReviewDiff();
  });
  // "Undo" of a feed move sets the host of the feed again. The route
  // changes the self link in the draft, so the shell loads the draft again.
  // A read-only feed has no host to go back to, so "Undo" removes the choice.
  const readOnly = isReadOnly({ connector_id: feedConnectorId });
  // UI finding 86: a feed with a done delete and no restore draft shows the
  // delete notice in place of the file host panel. After **Put the File
  // Back**, the diff has the restore, and Review gives its usual write.
  const deleted = pageStateView(feed, draft).review === 'restore' && !(diff && diff.changed);
  const setHost = (connectorId) => run(async () => {
    const updatedDiff = await api(`/feeds/${feedId}/feed-host`, { method: 'PUT', body: { connector_id: connectorId } });
    await refreshReviewDiff(updatedDiff);
    onOpsChanged?.();
  });
  // A repair of ADR 0126 item 20 changes the draft in the core. The sheet
  // loads the draft again and examines the diff again.
  const repair = (id) => run(async () => {
    await draft.saveFirst();
    const current = await api(`/feeds/${feedId}/draft`);
    draft.show(await api(`/feeds/${feedId}/draft/${repairRoute(id)}`, { method: 'POST', body: { revision: current.revision } }));
    await refreshReviewDiff();
  });
  const useStreamType = (problem) => run(async () => {
    draft.update((model) => setLiveStreamType(model, problem.guid, problem.server_type));
    if (!(await draft.flush())) return;
    await refreshReviewDiff();
  });
  const undoMove = () => setHost(readOnly ? null : feedConnectorId);
  // The hosts that can take the file of a read-only feed. The core refuses
  // a host with no public address, and Review shows its error.
  const targets = connectors || [];
  const [target, setTarget] = useState(null);
  const targetId = targets.some((c) => c.id === target) ? target : (targets[0] ? targets[0].id : null);
  const host = reviewHost({ hasHost: draft.hasHost, isReadOnly: readOnly, feedMove: diff && diff.feed_move });
  const choosing = !deleted && !!diff && host.kind === 'choose';
  const toSign = diff ? eventsToSign(diff) : [];
  // The host of the feed XML after the write: the target of a move, or the
  // host of the feed now.
  const hostId = diff && diff.feed_move ? diff.feed_move.connector_id : feedConnectorId;
  const manualHost = (connectors || []).find((connector) => connector.id === hostId)?.kind === 'manual';
  const manualSourceHost = (connectors || []).find((connector) => connector.id === feedConnectorId && connector.kind === 'manual');
  // A verified upload by hand ends as a write does (ADR 0293 item 20).
  // The sheet gives the written feed, or null when the person closes it to
  // continue later (ADR 0293 item 24). Review then writes the linked pages
  // as after each other write (item 30).
  const manualFinish = useRef(null);
  const uploadRelease = () => new Promise((resolve, reject) => {
    manualFinish.current = { resolve, reject };
    setManualUploadOpen(true);
  });
  const endManualUpload = (settle) => {
    const waits = manualFinish.current;
    manualFinish.current = null;
    setManualUploadOpen(false);
    if (waits) settle(waits);
  };
  const manualWritten = async (feed) => endManualUpload((waits) => waits.resolve(feed));
  const manualClosed = () => endManualUpload((waits) => waits.resolve(null));
  // The hosted file of the release changed. The write stops, and Review
  // opens the merge (ADR 0370 item 38).
  const manualConflict = (problem) => endManualUpload((waits) => waits.reject(problem));
  // The signer of the write: the NIP-07 signer of the browser, or else the
  // NIP-46 signer of the workspace (ADR 0056 items 17 and 18).
  const [remote, setRemote] = useState(null);
  const [connecting, setConnecting] = useState(false);
  const hasNip07 = !!window.nostr;
  const loadRemote = () => api('/signer').then(setRemote, () => setRemote({ state: 'none', pubkey: null }));
  useEffect(() => { if (open && !hasNip07) loadRemote(); }, [open]);
  const choice = signerChoice({ hasNip07, remote, events: toSign });
  const { needed: needsSigner, label: signerLabel } = signerNeed({ hasNip07, remote, events: toSign });
  const connected = () => { setConnecting(false); loadRemote(); };
  // The artist pages that Review writes with a new release (ADR 0231 items 7
  // to 10). The diff of each page is the diff of its own write.
  const [alsoState, setAlsoState] = useState(null);
  const [alsoOff, setAlsoOff] = useState(() => new Set());
  const [alsoReload, setAlsoReload] = useState(0);
  const [correcting, setCorrecting] = useState(null);
  const alsoList = diff?.also_write || [];
  const alsoKey = JSON.stringify([diff?.id, alsoReload, alsoList.map(({ id }) => id)]);
  useEffect(() => {
    if (!open || !alsoList.length) return undefined;
    let current = true;
    Promise.all(alsoList.map(async ({ id }) => [id, await api(`/feeds/${id}/diff`)])).then((rows) => {
      if (current) setAlsoState({ key: alsoKey, diffs: Object.fromEntries(rows) });
    }, (error) => { if (current) setAlsoState({ key: alsoKey, error }); });
    return () => { current = false; };
  }, [open, alsoKey]);
  const linked = alsoList.length && alsoState?.key === alsoKey ? alsoState : null;
  const alsoError = linked?.error;
  const reviewRows = reviewDiffs(feedId, diff, alsoList, linked?.diffs);
  const checkToken = reviewCheckToken(reviewRows);
  const alsoShown = alsoRows(alsoList, linked?.diffs, alsoOff, draft.model?.title);
  const titleOfFeed = (id) => feeds.find((feed) => feed.id === id)?.title || t('editor-untitled-feed');
  const findings = useReviewFindings({
    rows: reviewRows, active: open, onOldDiff: () => refreshAfterRepair(),
    token: checkToken === null ? null : JSON.stringify([checkToken, alsoReload]), titleOf: titleOfFeed,
  });
  const refreshAfterRepair = async () => {
    setDiff(null);
    setAlsoReload((n) => n + 1);
    await refreshReviewDiff();
  };
  const useAllPeople = (group) => findings.act(async () => {
    const used = await api(`/people/${group.personId}/proposals/use`, { method: 'POST', body: { feed_ids: reviewRows.map(({ id }) => id) } });
    clearHistories(used.feeds || []);
    await refreshAfterRepair();
  });
  const repairShortAddresses = () => findings.act(async () => {
    if (!(await draft.flush())) return;
    try {
      await repairAddresses(findings.address, (id, body) => api(`/feeds/${id}/check/repair`, { method: 'POST', body }));
    } finally {
      await refreshAfterRepair();
    }
  });
  const afterCorrection = () => findings.act(refreshAfterRepair);
  const folderReview = folderWriteReview({ id: feedId, diff }, alsoShown);
  const linkedStops = alsoList.filter((row) => row.refusal);
  const linkedStopViews = linkedStops.map((row) => {
    const candidates = pageLinkCandidates(feeds, null).filter((page) => page.id !== feedId);
    return { row, candidates, view: linkedRefusalView(row) };
  }).filter((entry) => entry.view);
  const linkedStop = !deleted && linkedStopViews.length > 0;
  const toggleAlso = (id, on) => setAlsoOff((prev) => {
    const next = new Set(prev);
    if (on) next.delete(id); else next.add(id);
    return next;
  });
  // Each upload has its own result. A late answer of an earlier upload does
  // not end the sheet of the next feed.
  const endLinkedUpload = (upload) => setLinkedManualUpload((shown) => (shown === upload ? null : shown));
  // The write of one artist page signs its own planned events.
  // `isOpen` tells that Review did not close while the signer worked.
  const writePage = async (row, isOpen) => {
    const linkedFeed = feeds.find((feed) => feed.id === row.id);
    const linkedHost = (connectors || []).find((connector) => connector.id === linkedFeed?.connector_id);
    if (linkedHost?.kind === 'manual') {
      try {
        return await new Promise((resolve, reject) => {
          setLinkedManualUpload({ row, hostName: linkedHost.name, resolve, reject });
        });
      } catch (e) {
        if (e.code === 'conflict') mergeIsNecessary(row.id, linkedFeed);
        throw e;
      }
    }
    const pageSign = eventsToSign(row.diff);
    try {
      if (pageSign.length > 0) setProgress({ done: 0, total: pageSign.length });
      const pageChoice = await currentSignerChoice(pageSign);
      const signed = await signPlanned(pageSign, pageChoice, (done, total) => { if (isOpen()) setProgress({ done, total }); }, isOpen);
      if (!isOpen()) throw closedError();
      return await hold(() => api(`/feeds/${row.id}/write`, { method: 'POST', body: { diff_id: row.diff.id, signed_events: signed, confirm_guid_change: guidText(guidTexts, row.id, row.diff.guid_change) } }));
    } catch (e) {
      if (e.code === 'conflict') mergeIsNecessary(row.id, linkedFeed);
      throw e;
    } finally {
      if (isOpen()) setProgress(null);
    }
  };
  // **Try Again** runs the write with the current checks and confirmations. The
  // sheet stays open while Studio writes. While a signer works, the user can
  // close it, because a signer can give no answer. Then Studio writes nothing more.
  const performWrite = useRef(null);
  const write = () => run(() => performWrite.current());
  // After a conflict, the diff is not against the hosted file. Hide it and
  // its write button.
  const showConflict = async (problem) => {
    setDiff(null);
    // A feed with no written file has no base for a merge.
    if (neverWritten(thisFeed)) return;
    setMergeDetails(problem.details || {});
    mergeIsNecessary(feedId, thisFeed);
    await loadMerge();
  };
  performWrite.current = async () => {
    if (writeBlocked) return;
    setDiscarding(false);
    const started = visit.current;
    const isOpen = () => started !== null && visit.current === started && !!ref.current?.open;
    const linkedRows = rowsToWrite(alsoShown);
    const upload = manualHost;
    if ((diff?.newer_writer === true || linkedRows.some((row) => row.diff?.newer_writer === true))
      && !await askConfirm(CONFIRMS.olderStudioWrite())) return;
    const beforeRows = linkedRows.filter((row) => row.side === 'release');
    const pageRows = linkedRows.filter((row) => row.side === 'page');
    const writeRelease = upload ? async () => {
      let feed;
      try {
        feed = await uploadRelease();
      } catch (e) {
        if (e.code === 'conflict') await showConflict(e);
        throw e;
      }
      if (!feed) throw closedError();
      return feed;
    } : async () => {
      let feed;
      let signedEvents = [];
      try {
        if (toSign.length > 0) setProgress({ done: 0, total: toSign.length });
        signedEvents = await signPlanned(toSign, choice, (done, total) => { if (isOpen()) setProgress({ done, total }); }, isOpen);
        if (!isOpen()) throw closedError();
        feed = await hold(() => api(`/feeds/${feedId}/write`, { method: 'POST', body: { diff_id: diff.id, signed_events: signedEvents, confirm_guid_change: guidText(guidTexts, feedId, diff.guid_change) } }));
      } catch (e) {
        if (e.code === 'conflict') await showConflict(e);
        // After an expired plan, the new diff has a new plan.
        if (e.code === 'plan_expired') await refreshReviewDiff();
        // After a refusal of stage 2, the diff is not the same: the move
        // has a placed file (ADR 0126 item 19). Examine again.
        if (e.code === 'bad_move_link') {
          try { await refreshReviewDiff(); } catch (_) { /* The user can examine again. */ }
        }
        // A signer that fails may be gone. Ask for its state again.
        if (!hasNip07 && e.code === 'signer_refused') loadRemote();
        throw e;
      } finally {
        if (isOpen()) setProgress(null);
      }
      return feed;
    };
    // The release is written first. When it fails, no page is written. When
    // a page fails, the release stays written (ADR 0231 item 9).
    let written;
    try {
      written = await writeInOrder({
        before: beforeRows.map((row) => ({ id: row.id, title: row.title, run: () => writePage(row, isOpen) })),
        release: writeRelease,
        // An upload by hand gives the release its address only now, and the
        // core puts it into each linked draft (ADR 0293 item 32). That draft
        // then needs its own Review.
        pages: pageRows.map((row) => ({ id: row.id, title: row.title, run: upload ? async () => {
          const fresh = await hold(() => api(`/feeds/${row.id}/diff`));
          if (fresh.id !== row.diff.id) throw Object.assign(new Error('The page has a new change.'), { code: 'page_needs_review' });
          return writePage(row, isOpen);
        } : () => writePage(row, isOpen) })),
        onReleaseWritten: (written) => hold(async () => {
          setDiff(null);
          await draft.load();
          onOpsCleared?.();
          onWritten(written);
          // The feed page loads the new announcements. A new version of the
          // feed starts its own check. A new audio file at the same address
          // can keep the version.
          const newVersion = JSON.stringify(written.last_version) !== JSON.stringify(feed.last_version);
          window.dispatchEvent(new CustomEvent(ANNOUNCE_RELOAD, { detail: { newVersionOf: newVersion ? written.id : null } }));
          window.dispatchEvent(new CustomEvent(OUTSIDE_RECHECK, { detail: { id: written.id } }));
        }),
        onLinkedWritten: (linkedFeed) => hold(async () => {
          window.dispatchEvent(new CustomEvent(OUTSIDE_RECHECK, { detail: { id: linkedFeed.id } }));
          await onListChanged?.();
        }),
      });
    } catch (e) {
      // A closed upload sheet is not an error. The session stays. An error
      // that comes after Review closed does not show in a later opening.
      if (e.uploadClosed || !isOpen()) return;
      const completed = new Set((e.writtenFeeds || []).map((feed) => feed.id));
      const folderIds = folderReview.rows.filter((row) => completed.has(row.id)).map((row) => row.id);
      if (folderIds.length) { setFolderWrittenIds(folderIds); setManualUploadOpen(true); }
      throw e;
    }
    // The callback above reads `feed` of the sheet. Do not hide that name here.
    const { feed: writtenFeed, beforeFeeds, pageFeeds } = written;
    setFolderWrittenIds(folderReview.rows.map((row) => row.id));
    if (deletion) {
      ref.current.close();
    } else {
      const writtenConnectorId = writtenFeed.connector_id || hostId;
      const writtenConnector = targets.find((item) => item.id === writtenConnectorId);
      if (writtenConnector) {
        setResultHostId(writtenConnectorId);
        const outcome = writeResult(writtenFeed, writtenConnector, linkedPage, [...beforeFeeds, ...pageFeeds].map((item) => item.id));
        const addressMoves = [writtenFeed, ...beforeFeeds, ...pageFeeds].filter((item) => item.host_address_move);
        setResult({ ...outcome, addressMoves });
        if (outcome.upload || folderReview.rows.length) setManualUploadOpen(true);
        setLinkedPage(null);
      }
      else ref.current.close();
    }
  };
  const discard = async () => {
    const feed = feeds.find((item) => item.id === feedId) || {};
    if (neverWritten(feed)) {
      setDiscarding(true);
      run(() => hold(async () => {
        const removed = await removeFeedFromCollection(feed, deleteUndo, onListChanged);
        if (removed) onClose();
      }));
      return;
    }
    if (!await askConfirm(CONFIRMS.discardDraft())) return;
    setDiscarding(true);
    run(() => hold(async () => {
      await api(`/feeds/${feedId}/draft`, { method: 'DELETE' });
      // With no draft, no merge is necessary.
      noMergeWaits(feedId);
      setDiff(null);
      onOpsCleared?.();
      await draft.load();
      // The list gives the medium of the draft (ADR 0250 item 8), so it
      // loads again after a discard.
      await onListChanged?.();
      // With no draft, Review has nothing to show, so the sheet closes.
      onClose();
    }));
  };
  // A merge keeps each edit of the draft (ADR 0129). The Review sheet then
  // examines the new draft. An open merge keeps Write off until the user
  // applies it (ADR 0288 item 12).
  const [merge, setMerge] = useState(null);
  const [mergeDetails, setMergeDetails] = useState(null);
  // True from the request of a merge until the user applies it or closes
  // Review. It stops the write also while the merge did not load.
  const [mergeWanted, setMergeWanted] = useState(false);
  const mergeRead = useRef(null);
  const loadMerge = async () => {
    const started = visit.current;
    const request = {};
    mergeRead.current = request;
    setMergeWanted(true);
    if (!(await draft.flush())) return;
    // A late answer or a late error does not change a newer merge.
    const current = () => mergeRead.current === request && started !== null && visit.current === started;
    try {
      const found = await api(`/feeds/${feedId}/draft/merge`);
      if (current()) setMerge({ ...found, choices: {} });
    } catch (e) {
      if (!current()) return;
      // With no hosted file, no merge is possible. The next Review shows the
      // changes again.
      if (e.code === 'not_found') {
        setMergeWanted(false);
        noMergeWaits(feedId);
      }
      throw e;
    }
  };
  const openMerge = (details) => {
    if (details) setMergeDetails(details);
    return run(loadMerge);
  };
  useEffect(() => {
    if (!mergeRequest) return;
    if (!open || seenMerge.current === mergeRequest) return;
    seenMerge.current = mergeRequest;
    openMerge(mergeRequest.details);
  }, [open, mergeRequest]);
  // **Try Again** uses the current plan. With no plan, it reads a new one.
  const performMerge = useRef(null);
  const applyMerge = () => run(() => performMerge.current());
  performMerge.current = async () => {
    if (!merge) {
      await loadMerge();
      return;
    }
    const started = visit.current;
    try {
      await draft.show(await api(`/feeds/${feedId}/draft/merge`, { method: 'POST', body: { version: merge.version, revision: merge.revision, choices: merge.choices } }));
    } catch (e) {
      // The user closed this Review, so the error is not for the next one.
      if (visit.current !== started) return;
      // The hosted file or the draft changed again, so this plan is old. The
      // user examines the new plan.
      if (e.code === 'conflict' || e.code === 'stale_revision') {
        setMerge(null);
        if (e.code === 'stale_revision') await draft.load(true);
        await loadMerge();
        if (visit.current !== started) return;
      }
      throw e;
    }
    setMerge(null);
    setMergeDetails(null);
    setMergeWanted(false);
    // The feed no longer waits for a choice (ADR 0288 item 12).
    noMergeWaits(feedId);
    await refreshReviewDiff();
  };
  // An operation waits for a download of its file (ADR 0204 item 12). The
  // write refuses the draft until each download is complete.
  const waiting = !!diff && diff.operations.some((op) => op.waiting);
  // While an operation waits, the sheet examines the draft again each
  // 1.5 seconds, so that the mark goes out when the download is complete.
  useEffect(() => {
    if (!open || !waiting) return undefined;
    const timer = setInterval(async () => {
      try { setDiff(await api(`/feeds/${feedId}/diff`)); } catch (_) { /* The next pass tries again. */ }
    }, 1500);
    return () => clearInterval(timer);
  }, [open, waiting, feedId]);
  // The error of a page that Review wrote after the release has the title of
  // the page. The release stays written, so no other notice uses that error
  // (ADR 0231 item 9).
  const pageFailure = error && error.pageTitle ? error : null;
  const releaseError = pageFailure ? null : error;
  const conflict = mergeDetails || (releaseError?.code === 'conflict' ? releaseError.details || {} : null);
  const conflictText = conflictNotice(conflict, Boolean(merge) || neverWritten(feeds.find((f) => f.id === feedId)));
  // The refusal of the check, else the refusal of the last write.
  const refusal = (links && links.refusal) || refusalOfError(releaseError);
  // Studio cannot write while an address of the draft is not correct. A
  // host operation of `diff` does not block the write on its own: Studio
  // skips a deletion that `diff.blocked` names, and the user sees it here.
  // The addresses with a finding `short_address` show in the address panel
  // and not in this list (ADR 0245 item 6).
  // A deletion writes no address, so it shows no panel.
  const addressPanel = !deleted && diff && !deleteWrite(diff) ? findings.address : null;
  const shownFindings = diff && deleteWrite(diff) ? { ...findings, address: null, people: null } : findings;
  const badValues = new Map(reviewRows.map((row) => [
    row.id, badValuesView(feeds.find((feed) => feed.id === row.id) || { id: row.id }, row.diff, addressPanel, row.id === feedId ? draft.model : null),
  ]));
  const addressesBlocked = [...badValues.values()].some(Boolean);
  const stale = releaseError && (releaseError.code === 'diff_not_approved' || (mergeWanted && releaseError.code === 'stale_revision'));
  // The files that the write sends. On a server that holds no assets,
  // Studio then removes its copies (ADR 0105 item 19).
  const sentCount = diff && !assetMode().holdAssets ? diff.operations.filter((op) => op.kind === 'upload').length : 0;
  const streamRows = diff ? streamProblemRows(diff.stream_problems, draft.model && draft.model.live_items) : [];
  const streamRefusal = streamRows.some((problem) => problem.blocksWrite);
  const deletion = diff && deleteWrite(diff);
  // The pages of the menu "Link to an artist or label page" (ADR 0218 item 3).
  const thisFeed = feeds.find((f) => f.id === feedId) || {};
  const isRelease = diff?.page_refusal === 'no_artist_page';
  const eligiblePages = pageLinkCandidates(feeds, draft.model);
  const pageCandidates = isRelease ? refusalPageCandidates(feeds, thisFeed.medium, eligiblePages) : eligiblePages;
  // A feed with a done delete and no change has nothing to write, so it
  // shows no panel that stops a write (UI finding 86).
  const pageRefusal = !deleted && diff && pageRefusalView(diff.page_refusal, Boolean(selectedPage), diff.page_refusal_link, pageCandidates.length);
  const setGuidText = (id, change, text) => setGuidTexts((before) => ({ ...before, [guidTextKey(id, change)]: text }));
  const keepKnownGuid = (id, change) => run(async () => {
    const answer = await api(`/feeds/${id}/keep-known-guid`, { method: 'POST' });
    if (id === feedId) draft.show(answer);
    setGuidText(id, change, '');
    await refreshAfterRepair();
  });
  const makeArtistLink = () => run(async () => {
    const current = await api(`/feeds/${feedId}/draft`);
    const repaired = await api(`/feeds/${feedId}/check/repair`, {
      method: 'POST',
      body: {
        kind: 'no_artist_page',
        repair: 'make_it_the_artist_link',
        revision: current.revision,
      },
    });
    draft.show(repaired.draft);
    await refreshReviewDiff();
  });
  // The link of the section, then a new diff (ADR 0218 item 4).
  const linkAndContinue = () => run(async () => {
    if (!selectedPage || !(await draft.flush())) return;
    clearArtistLinkError?.();
    let page;
    if (isRelease) {
      // A release links its artist page through the credits route (ADR 0257 item 19).
      await api(`/feeds/${feedId}/credits`, { method: 'PUT', body: { role: 'artist', page: Number(selectedPage) } });
      page = pageCandidates.find((item) => String(item.id) === selectedPage);
    } else {
      page = (await linkPublisherPage(selectedPage, feedId)).find((item) => item.id !== feedId);
    }
    if (page) setLinkedPage({ id: page.id, title: page.title || t('editor-untitled-feed') });
    setSelectedPage('');
    await draft.load();
    await onListChanged?.();
    await refreshDiff();
  });
  const resolveLinkedStop = (row, pageId) => run(async () => {
    if (!pageId || !(await draft.flush())) return;
    clearArtistLinkError?.();
    await linkPublisherPage(pageId, row.id);
    setSelectedLinkedPages((selected) => ({ ...selected, [row.id]: '' }));
    await draft.load();
    await onListChanged?.();
    await refreshDiff();
    setAlsoReload((n) => n + 1);
  });
  const keepLinkedRelease = (row) => run(async () => {
    if (!(await draft.flush())) return;
    clearArtistLinkError?.();
    await linkPublisherPage(feedId, row.id);
    await draft.load();
    await onListChanged?.();
    await refreshDiff();
    setAlsoReload((n) => n + 1);
  });
  const chooseNewArtist = (linkedId = null) => {
    ref.current.close();
    // After a failed link, a second click must not make the page again.
    if (linkedId === null) setSelectedPage('');
    else setSelectedLinkedPages((selected) => ({ ...selected, [linkedId]: '' }));
    onMakeArtist({ id: linkedId ?? feedId, credits: linkedId === null && isRelease });
  };
  // The error of a write shows in the footer, directly above the check box
  // "Send a podping" (ADR 0228 item 16).
  const writeError = pageFailure && pageFailure.code === 'page_needs_review'
    ? html`<div class="notice" role="status"><p>${tNodes('editor-the-release-is-written', { strong: (words) => html`<strong>${words}</strong>` }, { title: pageFailure.pageTitle })}</p>
        <div class="actions"><button class="button" type="button" disabled=${held} onClick=${() => { ref.current.close(); go({ name: 'feed', id: pageFailure.pageId }); }}>${t('editor-open-title', { title: pageFailure.pageTitle })}</button></div></div>`
    : pageFailure
    ? html`<div>${pageFailure.code === 'signer_refused'
        ? html`<div class="notice error" role="alert"><strong>${signErrorText(pageFailure.code, pageFailure.writtenFeeds, pageFailure.pageTitle)}</strong></div>`
        : html`<${ErrorNotice} error=${pageFailure} action=${pageWriteFailed(pageFailure.pageTitle)} />`}
        ${pageFailure.code === 'conflict' && pageFailure.pageId != null && html`<div class="actions"><button class="button" type="button" data-fit-allow-break disabled=${held} onClick=${() => { ref.current.close(); go(conflictFeedView(feeds.find((f) => f.id === pageFailure.pageId), pageFailure)); }}>${t('editor-open-title', { title: pageFailure.pageTitle })}</button></div>`}</div>`
    : releaseError?.code === 'conflict' && conflict
      ? null
      : stale
      ? html`<div class="notice error" role="alert"><strong>${t('editor-the-draft-changed-after-you')}</strong>${t('editor-examine-the-changes-again')}</div>`
      : refusalOfError(error)
        ? null
        : signErrorText(error && error.code)
          ? html`<div class="notice error" role="alert"><strong>${signErrorText(error.code, error.writtenFeeds)}</strong></div>`
          : html`<${ErrorNotice} error=${error} action=${discarding ? discardFailureTitle() : mergeWanted ? (merge ? t('editor-studio-could-not-apply-your') : t('editor-studio-could-not-read-the-hosted')) : isPublisher(feeds.find((f) => f.id === feedId) || {}) ? t('editor-studio-could-not-write-the') : t('editor-studio-could-not-write-the-release', { source: isPodcast(feed || {}) ? 'podcast' : 'release' })} onRetry=${retry} />`;
  const hasWork = !pageRefusal && !linkedStop && !addressPanel && diffHasWork(diff);
  const writeBlocked = busy || announce.busy || waiting || needsSigner || streamRefusal || !findings.ready || findings.acting
    || Boolean(addressPanel || addressesBlocked || pageRefusal || linkedStop || choosing || merge || mergeWanted || conflict)
    || blocksWrite(links) || reviewGuidBlocked(reviewRows, guidTexts);
  const openTarget = (target) => { ref.current.close(); go(target); };
  const invalidValues = (id) => html`<${InvalidValues} view=${badValues.get(id)} busy=${held || busy}
    onOpen=${openTarget} />`;
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="review-title" onClose=${onClose}>
    <header>
      <h2 id="review-title" ref=${result ? resultTitle : undefined} tabIndex=${result ? -1 : undefined}>${result ? result.title : t('editor-review-changes')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body">
      ${result ? html`<div class="write-result">
        <p class="write-result-line"><${Icon} name="check" />${result.line}</p>
        ${result.changedPage && html`<div class="actions"><span>${t('editor-title-also-changed', { title: result.changedPage.title })}</span>
          <button class="button" type="button" disabled=${held} onClick=${() => { ref.current.close(); go({ name: 'feed', id: result.changedPage.id }); }}>${t('editor-open-title', { title: result.changedPage.title })}</button></div>`}
        ${result.address && html`<div class="write-result-address"><div class="notice-label">${t('editor-public-address')}</div>
          <div class="write-result-url"><span class="mono" data-fit-allow-break>${result.address}</span><${CopyButton} text=${result.address} label=${t('editor-the-public-address')} /></div></div>`}
        ${result.addressMoves.map((item) => html`<${HostAddressReview} key=${item.id} movement=${item.host_address_move}
          feedId=${item.id} completed busy=${busy} />`)}
        ${result.warning && html`<div class="notice warning" role="status"><strong><${Icon} name="alert" />${result.warning.title}</strong>
          <p>${result.warning.text}</p><div class="actions"><button class="button action" type="button" disabled=${held} onClick=${() => {
            ref.current.close();
            go({ name: 'hosts', edit: resultHostId });
          }}>${t('editor-put-it-online')}</button></div></div>`}
      </div>` : html`
      ${draftStatusText(draft) && html`<p class="hint" role="status">${draftStatusText(draft)}</p>`}
      ${diff && html`<${ReturnWarning} move=${diff.feed_move} wait=${returnWait} />`}
      ${!diff && html`<${ErrorNotice} error=${findings.actError} action=${t('editor-studio-could-not-read-the-changes')} onRetry=${() => findings.act(refreshAfterRepair)} alwaysRetry=${true} />`}
      ${diff && html`<${ReviewPanels} findings=${shownFindings} feeds=${feeds} busy=${busy} proposals=${proposalAnswer} onUseAll=${useAllPeople} onRepair=${repairShortAddresses}
        onUse=${(group) => setCorrecting({ personId: group.personId, feedIds: group.feedIds })} />`}
      ${draft.error && draft.error.code === 'stale_revision'
        ? html`<div class="notice error" role="alert"><strong>${t('editor-the-draft-changed-in-a')}</strong>
            ${t('editor-load-the-draft-again-to')}
            <div class="actions"><button class="button" type="button" onClick=${draft.load}>${t('editor-load-the-draft-again')}</button></div></div>`
        : html`<${DraftErrorNotice} feedId=${feedId} draft=${draft} feed=${feed} />`}
      ${conflict && html`<div class="notice error" role="alert"><strong>${conflictText.heading}</strong>
        ${conflictText.times.map((line) => html`<div>${line}</div>`)}
        <p>${conflictText.cause}</p>
        ${conflictText.showAction && html`<div class="actions"><button class="button" type="button" disabled=${busy}
          onClick=${() => openMerge(conflict)}>${t('editor-apply-my-edits-to-the')}</button></div>`}</div>`}
      ${merge && html`<${MergePanel} kind=${isPodcast(feed || {}) ? 'episode' : 'track'} merge=${merge} feeds=${feeds} busy=${busy} onApply=${applyMerge}
            onChoose=${(id, side) => setMerge((m) => {
              const choices = { ...m.choices };
              if (side) choices[id] = side; else delete choices[id];
              return { ...m, choices };
            })} />`}
      ${invalidValues(feedId)}
      ${refusal && html`<${LinkRefusal} refusal=${refusal} busy=${busy} onRepair=${repair} />`}
      ${diff && html`<${IndexWarning} reason=${diff.index_warning} title=${draft.model?.title || thisFeed.title} />`}
      <${ErrorNotice} error=${pageRefusal || linkedStop ? artistLinkError : null} />
      ${pageRefusal && html`<div class="notice error" role="alert"><strong>${pageRefusal.title}</strong><p>${pageRefusal.line}</p>
        ${pageRefusal.noRole && html`<p>${pageRefusal.noRole.line}</p><div class="actions">
          <button class="button action" type="button" disabled=${busy} onClick=${makeArtistLink}>${pageRefusal.noRole.button}</button></div>`}
        ${pageRefusal.menu && html`<div class="group rows"><${ChoiceSelect} id="review-page" label=${pageRefusal.label} value=${selectedPage}
          placeholder=${pageRefusal.placeholder} options=${[...pageCandidates.map((c) => [String(c.id), c.title || t('editor-untitled-feed')]), [NEW_PAGE_CHOICE, pageRefusal.newChoice]]}
          onChange=${setSelectedPage} /></div>`}
        <div class="actions"><button class="button action" type="button" disabled=${busy || pageRefusal.linkDisabled}
          onClick=${!pageRefusal.menu || selectedPage === NEW_PAGE_CHOICE ? () => chooseNewArtist() : linkAndContinue}>${pageRefusal.button}</button></div>
      </div>`}
      ${linkedStop && linkedStopViews.map(({ row: linkedRow, candidates, view }) => html`<div class="notice error" role="alert" key=${`linked-stop-${linkedRow.id}`}>
        <strong>${view.title}</strong><p>${view.line}</p>
        ${view.menu && html`<div class="group rows"><${ChoiceSelect} id=${`review-linked-page-${linkedRow.id}`} label=${view.label}
          value=${selectedLinkedPages[linkedRow.id] || ''} placeholder=${view.placeholder}
          options=${[...candidates.map((candidate) => [String(candidate.id), candidate.title || t('editor-untitled-feed')]), [NEW_PAGE_CHOICE, view.newChoice]]}
          onChange=${(value) => setSelectedLinkedPages((selected) => ({ ...selected, [linkedRow.id]: value }))} /></div>`}
        <div class="actions">
          ${view.menu && html`<button class="button action" type="button" disabled=${busy || !selectedLinkedPages[linkedRow.id]}
            onClick=${selectedLinkedPages[linkedRow.id] === NEW_PAGE_CHOICE ? () => chooseNewArtist(linkedRow.id)
              : () => resolveLinkedStop(linkedRow, selectedLinkedPages[linkedRow.id])}>${view.link}</button>`}
          <button class="button" type="button" disabled=${busy} onClick=${() => keepLinkedRelease(linkedRow)}>${view.keep}</button>
        </div>
      </div>`)}
      ${diff && diff.index_unread && html`<p class="notice" role="status">${t('editor-studio-could-not-ask-music')}</p>`}
      <${GuidChangePanel} change=${diff?.guid_change} id="guid-confirm" text=${guidText(guidTexts, feedId, diff?.guid_change)}
        onText=${(text) => setGuidText(feedId, diff.guid_change, text)} onKeep=${() => keepKnownGuid(feedId, diff.guid_change)} busy=${busy} />
      ${streamRows.map((problem) => problem.blocksWrite
        ? html`<div class="notice error" role="alert" key=${problem.guid + problem.text}>
            <strong>${problem.title}</strong> ${problem.text}
            ${problem.button && html`<div class="actions"><button class="button" type="button" disabled=${busy} onClick=${() => useStreamType(problem)}>${problem.button}</button></div>`}
          </div>`
        : html`<p class="field-warning" role="status" key=${problem.guid + problem.text}>${tNodes('editor-title-and-text', { strong: (words) => html`<strong>${words}</strong>` }, { title: problem.title, text: problem.text })}</p>`)}
      ${diff && (diff.changed
        ? html`<${DiffView} diff=${diff} />`
        : !deleted && !hasWork && !pageRefusal && !linkedStop && !addressPanel && html`<p>${sameDraftText()}</p>`)}
      ${deleted && html`<div class="notice" role="status"><p>${t('editor-the-feed-file-is-deleted')}</p>
        <div class="actions"><button class="button action" type="button" disabled=${busy} onClick=${() => run(async () => { await restoreDeletedFile(feedId, onListChanged); await refreshReviewDiff(); })}>${t('editor-put-the-file-back')}</button></div></div>`}
      ${diff && hasWork && folderReview.rows.length > 0 && html`<section class="group rows">
        <p class="hint">${folderReview.text}</p>
        ${folderReview.rows.map((row) => html`<div class="change-row" key=${row.id}><span class="title">${row.label}</span>
          <span class="sub" data-fit-allow-break>${breakableText(row.path)}</span></div>`)}
      </section>`}
      ${diff && alsoShown.length > 0 && html`<div class="group also-write">
        ${alsoShown.map((row) => html`<div key=${row.id} class="also-write-row">
          <label class="check"><input type="checkbox" checked=${row.checked} disabled=${busy || row.locked}
            onChange=${(e) => toggleAlso(row.id, e.target.checked)} /><span data-fit-allow-break>${row.label}</span></label>
          <p class="hint" data-fit-allow-break>${row.note}</p>
          <${GuidChangePanel} change=${row.diff.guid_change} id=${`guid-confirm-linked-${row.id}`} text=${guidText(guidTexts, row.id, row.diff.guid_change)}
            onText=${(text) => setGuidText(row.id, row.diff.guid_change, text)}
            onKeep=${() => keepKnownGuid(row.id, row.diff.guid_change)} busy=${busy} />
          ${invalidValues(row.id)}
          <${IndexWarning} reason=${row.diff.index_warning} title=${row.title} />
          ${row.diff.changed && html`<${DiffView} diff=${row.diff} />`}
          <${HostOperations} diff=${row.diff} connectors=${connectors} fromConnectorId=${feeds.find((item) => item.id === row.id)?.connector_id} />
        </div>`)}
        <p class="hint">${alsoWriteHint()}</p>
      </div>`}
      ${diff && html`<${ErrorNotice} error=${alsoError} action=${t('editor-studio-could-not-examine-the')} onRetry=${() => setAlsoReload((n) => n + 1)} />`}
      ${diff && missingFileRows(diff.missing_files).map((row) => html`<div class=${`notice missing-file${row.warning ? ' warning' : ''}`} role="status">
        <strong>${row.warning && html`<${Icon} name="alert" />`}<span>${breakableText(t('editor-level-line', { level: row.level, text: row.text }))}</span></strong>
        ${row.button && html`<button class="button" type="button" disabled=${busy} onClick=${() => {
          onClose();
          go({ name: 'feed', id: feedId, page: 'album', missingFile: row.finding });
        }}>${row.button}</button>`}
      </div>`)}
      ${diff && fileMoveRows(diff.file_moves).map((row) => html`<div class="notice missing-file warning" role="status">
        <strong><${Icon} name="alert" /><span>${t('editor-level-line', { level: row.level, text: row.text })}</span></strong>
        <p>${tNodes('editor-old-address', { code: (words) => html`<code data-fit-allow-break>${words}</code>` }, { address: row.old })}</p>
      </div>`)}
      ${diff && audioReplacementRows(diff.audio_replacements).map((row) => html`<div class="notice warning" role="status">
        <strong><${Icon} name="alert" />${breakableText(t('editor-level-line', { level: row.level, text: row.title }))}</strong><p>${row.text}</p>
      </div>`)}
      ${diff && html`<${HostOperations} diff=${diff} connectors=${connectors} onRemove=${removeOperation} onUndoMove=${undoMove} busy=${busy} fromConnectorId=${feedConnectorId} />`}
      ${!deleted && diff && diff.guid_change?.kind !== 'replaced_file' && html`<${ReplaceWarning} move=${diff.feed_move} />`}
      ${diff && html`<${LinkNotices} report=${links} busy=${busy} onRepair=${repair} />`}
      ${diff && html`<${BuildDateNotices} state=${diff.build_date} />`}
      ${sentCount > 0 && html`<div class="notice" role="status">${reviewNotice(sentCount)}</div>`}
      ${choosing && html`<div class="group rows">
        <p class="hint">${t('editor-studio-cannot-write-to-the')}</p>
        <div class="actions">
          <button class="button action" type="button" disabled=${held || busy} onClick=${() => { ref.current.close(); onOpenHosts(); }}>${t('editor-connect-the-file-host-of')}</button>
        </div>
        ${targets.length === 0
          ? html`<div class="field"><span class="label">${t('editor-move-to-a-file-host')}</span>
              <p class="hint">${t('editor-no-file-host-is-connected-yet')}</p></div>`
          : html`<${HostPicker} groups=${hostPickerGroups('hosts', targets)} value=${targetId} Icon=${Icon}
              label=${t('editor-move-to-a-file-host')} disabled=${busy} onChange=${(entry) => setTarget(entry.connectorId)} />`}
        <div class="actions">
          <button class="button action" type="button" disabled=${busy || targetId === null} onClick=${() => setHost(targetId)}>${t('editor-move-to-this-file-host')}</button>
        </div>
      </div>`}
      ${diff && host.kind === 'move' && html`<div class="notice" role="status">
        ${t('editor-the-file-at-the-address')}</div>`}
      <${HostAddressReview} movement=${diff?.host_address_move} feedId=${feedId} busy=${busy} />
      ${diff?.feed_move && manualSourceHost && html`<div class="notice" role="status">
        <p>${tNodes('editor-the-old-files-stay-on', { strong: (words) => html`<strong>${words}</strong>` }, { name: manualSourceHost.name })}</p>
        <button class="button action" type="button" disabled=${busy} onClick=${async () => {
          try {
            const answer = await api(`/feeds/${feedId}/pointer-file-ticket`, { method: 'POST' });
            saveTicket(answer.ticket);
          } catch (problem) { run(async () => { throw problem; }); }
        }}>${t('editor-save-the-pointer-file')}</button>
      </div>`}
      ${showHiddenReviewNotice(draft, diff) && html`<div class="notice" role="status">
        ${t('editor-this-feed-is-hidden-music')}</div>`}
      <${ErrorNotice} error=${announce.error} />
      ${waiting && html`<p class="hint" role="status">${t('editor-wait-for-each-download-then')}</p>`}
      ${diff && toSign.length > 0 && html`<p class="hint" role="status">${signSummary(toSign.length)}</p>`}
      ${diff && choice.kind === 'differs' && html`<div class="notice error" role="alert"><strong>${signErrorText('signer_key_differs')}</strong></div>`}
      ${diff && needsSigner && choice.kind !== 'loading' && !connecting && html`<div class="actions">
        <button class="button action" type="button" disabled=${busy} onClick=${() => setConnecting(true)}>
          ${signerLabel}</button>
      </div>`}
      ${diff && connecting && html`<${SignerConnect} onConnected=${connected} onCancel=${() => setConnecting(false)} />`}
      ${showsExamine({ merge, diff, stale }) && html`<div class="actions">
        <button class="button" type="button" disabled=${busy || draft.status === 'loading'} onClick=${examine}>${t('editor-examine-the-changes')}</button>
      </div>`}
      `}
      ${!result && pageRefusal && html`<p class="hint" role="status">${pageRefusal.write}</p>`}
      ${!result && linkedStop && linkedStopViews.map(({ row, view }) => html`<p class="hint" role="status" key=${row.id}>${view.write}</p>`)}
      ${!result && addressPanel && html`<p class="hint" role="status">${addressPanel.write}</p>`}
    </div>
    <footer>
      ${!deleted && !result && html`
      <div class="footer-error" role="group" tabindex="0" aria-label=${t('editor-write-error')}>${writeError}</div>
      ${diff && hasWork && !addressesBlocked && !choosing && html`<${AnnounceFooterChoice} choice=${announce} writing=${busy} skip=${announceSkipLine(diff, manualHost)} />`}
      ${deletion && diff && hasWork && !addressesBlocked && !choosing && html`<button class="button destructive" type="button" disabled=${writeBlocked} onClick=${write}>
        ${progress ? signProgressLabel(progress) : busy ? t('editor-writing') : deletion.label}</button>`}
      <button class=${`button${deletion ? '' : ' destructive'}`} type="button" disabled=${busy || (!deletion && !draft.changed)} onClick=${discard}>${deletion && deletion.cancel ? deletion.cancel : reviewRemoveLabel(feeds.find((f) => f.id === feedId) || {})}</button>
      ${!deletion && diff && (pageRefusal || linkedStop || addressPanel || addressesBlocked) && html`<button class="button primary" type="button" disabled>${busy ? t('editor-writing') : t('editor-write-to-the-file-host')}</button>`}
      ${!deletion && diff && hasWork && !addressesBlocked && !choosing && html`<button class="button primary" type="button" disabled=${writeBlocked} onClick=${write}>
        ${progress ? signProgressLabel(progress) : busy ? t('editor-writing') : manualHost ? t('editor-upload-it-yourself') : folderReview.rows.length ? folderReview.button : t('editor-write-to-the-file-host')}</button>`}
      `}
      ${result && html`<button class="button primary" type="button" disabled=${held} onClick=${() => ref.current.close()}>${t('editor-close')}</button>`}
    </footer>
    <${ReviewCorrectSheet} target=${correcting} feeds=${feeds} onApplied=${afterCorrection} onClose=${() => setCorrecting(null)} />
    <${ManualUploadSheet} feedId=${feedId} feedIds=${folderWrittenIds} hostName=${(connectors || []).find((connector) => connector.id === hostId)?.name || t('editor-file-host-2')} diff=${diff} guidTexts=${guidTexts}
      feeds=${feeds} onOpen=${openTarget} open=${manualUploadOpen} onClose=${manualClosed} onReview=${async () => { await refreshReviewDiff(); }} onConflict=${manualConflict}
      onWritten=${manualWritten} afterWrite=${Boolean(result?.upload || folderWrittenIds.length)} />
    ${linkedManualUpload && html`<${ManualUploadSheet} key=${linkedManualUpload.row.id} feedId=${linkedManualUpload.row.id} hostName=${linkedManualUpload.hostName}
      diff=${linkedManualUpload.row.diff} guidTexts=${guidTexts} feeds=${feeds} onOpen=${openTarget} open=${true} onReview=${async () => { await checkLinks(); }}
      onConflict=${(problem) => { endLinkedUpload(linkedManualUpload); linkedManualUpload.reject(problem); }}
      onClose=${() => { endLinkedUpload(linkedManualUpload); linkedManualUpload.reject(pageError(t('editor-upload-was-canceled'))); }}
      onWritten=${async (feed) => { endLinkedUpload(linkedManualUpload); linkedManualUpload.resolve(feed); }} />`}
  </dialog>`;
}

// Show each file and keep its session.
// The tickets let the person keep each file (ADR 0293 items 14 to 22).
export function ManualUploadSheet({ feedId, hostName, diff, guidTexts = {}, feeds = [], onOpen = null, open, onClose, onReview = null, onConflict = null, onWritten, afterWrite = false, checkAtOpen = false, feedIds = [] }) {
  const ref = useSheet(open);
  const [, hold] = useHold(ref);
  const [view, setView] = useState(null);
  const [addresses, setAddresses] = useState({});
  const [pastedGuidText, setPastedGuidText] = useState('');
  const [error, setError] = useState(null);
  const [busy, setBusy] = useState(false);
  const [savedPath, setSavedPath] = useState(null);
  const [addressText, setAddressText] = useState('');
  const [unmatched, setUnmatched] = useState([]);
  const [selectedFiles, setSelectedFiles] = useState({});
  const [checked, setChecked] = useState(null);
  const [writing, setWriting] = useState(false);
  const nav = useContext(NavContext);
  const startedDiff = useRef(null);
  // The diff that the person approved in this opening. Each action sends it,
  // so a later approval in a different window stops the action (ADR 0377
  // item 73). A sheet with a saved session has the diff of its view.
  const approvedDiff = useRef(null);
  const shownDiff = (shown = view) => approvedDiff.current ?? shown?.feed.diff_id;
  // The number of the opening. An answer that comes after the sheet closed
  // changes nothing in a later opening or on the page.
  const opening = useRef(0);
  const sameOpening = () => { const mine = opening.current; return () => opening.current === mine; };
  // The diff that the checked files made. The user approves it before Studio
  // gives the feed file (ADR 0366 item 22).
  const [newDiff, setNewDiff] = useState(null);
  const newBad = badValuesView((feeds || []).find((feed) => feed.id === feedId) || { id: feedId }, newDiff);
  useEffect(() => {
    if (open) { setNewDiff(null); setChecked(null); setError(null); setSavedPath(null); setAddresses({}); setPastedGuidText(''); setAddressText(''); setUnmatched([]); setSelectedFiles({}); setBusy(false); setWriting(false); }
    approvedDiff.current = null;
    opening.current += 1;
    return () => { opening.current += 1; };
  }, [open, feedId]);
  const sessionIds = afterWrite && feedIds.length ? feedIds : [feedId];
  const load = async () => {
    const isOpen = sameOpening();
    const views = await Promise.all(sessionIds.map(async (id) => ({ ...await api(`/feeds/${id}/upload-session`), feed_id: id })));
    const next = folderUploadView(views);
    if (next.temporary && views.length > 1) {
      const withFeeds = views.slice(1).map((view) => view.feed_id).join(',');
      const { zip_ticket } = await api(`/feeds/${next.feed_id}/upload-session?with=${withFeeds}`);
      next.zip_ticket = zip_ticket;
    }
    if (isOpen()) {
      setView(next);
      // A saved session opens with its diff. A later load can find the diff of
      // a different window, and this opening did not show it.
      if (!next.folder_upload) approvedDiff.current ??= next.feed?.diff_id ?? null;
    }
    return next;
  };
  // Each action can find a changed hosted file. Review then opens the merge
  // (ADR 0370 item 38).
  const fail = (problem) => {
    if (problem.code === 'conflict' && onConflict) onConflict(problem);
    else setError(problem);
  };
  const start = async (approved) => {
    const isOpen = sameOpening();
    setBusy(true); setError(null); setNewDiff(null); setChecked(null);
    try {
      await api(`/feeds/${feedId}/upload-session`, { method: 'POST', body: {
        diff_id: approved.id, confirm_guid_change: guidText(guidTexts, feedId, approved.guid_change),
      } });
      if (!isOpen()) return;
      approvedDiff.current = approved.id;
      await load();
    } catch (problem) {
      if (!isOpen()) return;
      // After the files of item 18, the draft has a newer diff than Review.
      // The saved session then shows, and its feed row offers Review the Feed.
      // It can be the session of a different window, so no action uses its diff.
      if (problem.code === 'diff_not_approved') {
        approvedDiff.current = approved.id;
        try { await load(); return; } catch (_) { /* The first error shows. */ }
        if (!isOpen()) return;
      }
      if (problem.code === 'guid_change_unconfirmed' || refusalOfError(problem)) setView(null);
      fail(problem);
    }
    finally { if (isOpen()) setBusy(false); }
  };
  useEffect(() => {
    if (!open) { startedDiff.current = null; return; }
    if (afterWrite) {
      const isOpen = sameOpening();
      load().then((next) => { if (isOpen() && (uploadSheetModel(next).autoCheck || checkAtOpen)) checkUpload(next); })
        .catch((problem) => { if (isOpen()) setError(problem); });
      return;
    }
    // Only the diff that the user approved in Review starts the session. A
    // later diff needs its own approval.
    if (diff?.id && startedDiff.current === null) {
      startedDiff.current = diff.id;
      setView(null);
      start(diff);
    }
  }, [open, diff?.id, afterWrite]);
  const runUpload = async (action) => {
    const isOpen = sameOpening();
    setBusy(true); setError(null);
    try { await action(isOpen); } catch (problem) { if (isOpen()) fail(problem); }
    finally { if (isOpen()) { setBusy(false); setWriting(false); } }
  };
  const review = () => runUpload(async (isOpen) => {
    await onReview?.();
    const next = await api(`/feeds/${feedId}/diff`);
    if (isOpen()) setNewDiff(next);
  });
  // The sheet stays open while Studio records the write, so that its result
  // goes to this feed.
  const writeFeed = (path, address) => hold(async () => {
    setBusy(true); setWriting(true); setError(null);
    try {
      const answer = await api(`/feeds/${feedId}/upload-session/feed/${path}`, { method: 'POST', body: {
        address, diff_id: shownDiff(), confirm_guid_change: pastedGuidText,
      } });
      // The write is complete. The sheet stays open for the warning of ADR 0368 item 18.
      if (answer.index_unread) { setView(null); setChecked({ written: true, feed: answer.feed, index_unread: true }); return; }
      await onWritten(answer.feed);
      ref.current?.close();
    }
    catch (problem) { fail(problem); await load().catch(() => {}); }
    finally { setBusy(false); setWriting(false); }
  });
  const saveFeed = () => writeFeed('address', addresses.feed || '');
  const useNewAddress = () => writeFeed('new-address', error.details.now);
  // A draft edit or a different approval ended the approval of this sheet. The
  // row then shows its present state (ADR 0366 item 25).
  const runApproved = (action) => runUpload(async (isOpen) => {
    try { await action(isOpen); } catch (problem) {
      if (isOpen() && ['diff_not_approved', 'no_upload_session'].includes(problem.code)) await load().catch(() => {});
      throw problem;
    }
  });
  // The page cannot read the answer of a download, so Studio makes the live
  // check first and gives a new ticket (ADR 0366 items 15 and 23). A temporary
  // area has written its feeds, so its package needs no check (item 64).
  const download = (name, feedFile = false) => runApproved(async (isOpen) => {
    const ticket = view?.temporary ? (await load()).zip_ticket
      : (await api(`/feeds/${feedId}/upload-session/download-check`, { method: 'POST', body: { diff_id: shownDiff(), feed_file: feedFile } })).ticket;
    if (isOpen()) saveTicket(ticket, name);
  });
  const save = async (row) => {
    if (!view?.save_folder) { await download(row.path, true); return; }
    await runApproved(async (isOpen) => {
      const answer = await api(`/feeds/${feedId}/upload-session/save`, { method: 'POST', body: {
        file_id: row.kind === 'file' ? row.file_id : null, diff_id: shownDiff(),
      } });
      if (isOpen()) setSavedPath(answer);
    });
  };
  const matchAddresses = () => runUpload(async (isOpen) => {
    const answer = await api(`/feeds/${feedId}/upload-session/addresses`, { method: 'POST', body: { address: addressText } });
    if (!isOpen()) return;
    setUnmatched(answer.addresses.filter((row) => !row.file_id));
    await load();
  });
  const useAddress = (entry) => runUpload(async (isOpen) => {
    const file = selectedFiles[entry.address];
    const answer = await api(`/feeds/${feedId}/upload-session/rows/${file}/address`, { method: 'POST', body: { address: entry.address } });
    if (!isOpen()) return;
    if (answer.status === 'different') await api(`/feeds/${feedId}/upload-session/rows/${file}/accept`, { method: 'POST' });
    if (!isOpen()) return;
    setUnmatched((rows) => rows.filter((row) => row.address !== entry.address));
    await load();
  });
  const saveAll = () => runUpload(async (isOpen) => {
    const answer = await api(`/feeds/${feedId}/upload-session/save-all`, { method: 'POST' });
    const path = answer.paths[0];
    if (path && isOpen()) setSavedPath({ path, name: t('editor-count-files', { count: answer.paths.length }) });
  });
  // The check of a host that keeps names can record the write, so the sheet
  // stays open until its result comes (ADR 0366 item 39).
  const checkUpload = (shown = view) => runApproved(async (isOpen) => {
    if (!shown?.folder_upload) setWriting(true);
    const body = shown?.folder_upload ? {} : { diff_id: shownDiff(shown) };
    const read = () => Promise.all(sessionIds.map(async (id) => ({
      ...await api(`/feeds/${id}/upload-session/check`, { method: 'POST', body }), feed_id: id,
    })));
    const answers = await (shown?.folder_upload ? read() : hold(read));
    if (!isOpen()) return;
    setChecked({ ...answers[0], rows: answers.flatMap((answer) => answer.rows.map((row) => ({ ...row, feed_id: answer.feed_id }))),
      matched: answers.reduce((sum, answer) => sum + answer.matched, 0), count: answers.reduce((sum, answer) => sum + answer.count, 0) });
  });
  const showFolder = () => runUpload(() => view.folder_upload
    ? api(`/connectors/${view.connector_id}/show-folder`, { method: 'POST' })
    : api('/show-in-folder', { method: 'POST', body: { path: savedPath?.path || view.folder_path } }));
  const source = isPodcast(feeds.find((feed) => feed.id === feedId) || {}) ? 'podcast' : 'release';
  const sheet = uploadSheetModel(view || {}, Boolean(view?.save_folder), source);
  const available = (view?.rows || []).filter((row) => !['checked', 'accepted'].includes(row.status));
  const model = manualUploadRows(view?.folder_upload ? view.rows.map((row) => ({ ...row, temporary: view.temporary,
    matches: checked?.rows.find((check) => check.feed_id === row.feed_id && check.path === row.path && check.address === row.address)?.matches,
  })) : view?.rows, shownUploadFeed(view?.feed, approvedDiff.current, sheet.keepsNames), hostName);
  const progressText = uploadProgress(view, model.progress, t('editor-reading-the-files'));
  // A draft with the bytes of the hosted feed has no upload (ADR 0366 item 25).
  const sameDraft = Boolean(newDiff) && !diffHasWork(newDiff);
  const pastedGuidChange = error?.code === 'guid_change_unconfirmed' ? error.details?.guid_change : null;
  const guidUnconfirmed = error?.code === 'guid_change_unconfirmed' && !pastedGuidChange;
  const moveRefusal = refusalOfError(error);
  const addressWarning = manualNewAddressWarning(error?.code === 'new_address' ? error.details : null, hostName);
  // The address of a host that keeps names comes from its settings, so
  // the pasted address and Paste Again show only for a host that renames files.
  const addressNotice = addressWarning && html`<div class="notice warning" role="status">
    <p class="upload-address" data-fit-allow-break><${Icon} name="alert" /> ${addressWarning.before}</p>
    <p class="upload-address" data-fit-allow-break>${addressWarning.now}</p>${!sheet.keepsNames && html`<p>${addressWarning.text}</p>`}
    <div class="actions">${!sheet.keepsNames && html`<button class="button" type="button" disabled=${busy} onClick=${() => { setAddresses({ ...addresses, feed: '' }); setError(null); }}>${addressWarning.pasteAgain}</button>`}
      <button class="button primary" type="button" disabled=${busy} onClick=${useNewAddress}>${addressWarning.useNewAddress}</button></div>
  </div>`;
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="manual-upload-title" onClose=${() => checked?.written ? onWritten(checked.feed) : onClose()}
    onCancel=${(event) => { if (writing) event.preventDefault(); }}>
    <header><h2 id="manual-upload-title">${sheet.title || MANUAL_UPLOAD_TEXT.title(view?.host_name || hostName)}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${writing} onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body">${checked?.index_unread && html`<div class="notice" role="status"><strong>${t('editor-the-feed-is-written')}</strong><p>${t('editor-studio-could-not-ask-music')}</p></div>`}
      ${progressText && !checked?.index_unread && (view || !error) && html`<p class="hint" role="status">${progressText}</p>`}
      <${ErrorNotice} error=${error?.code === 'new_address' || moveRefusal || guidUnconfirmed || pastedGuidChange ? null : error} />
      ${guidUnconfirmed && html`<div class="notice error" role="alert"><strong>${t('editor-this-write-changes-the-feed')}</strong><p>${t('editor-type-the-feed-title-in')}</p></div>`}
      ${moveRefusal && html`<${LinkRefusal} refusal=${moveRefusal} uploaded=${true} />`}
      ${sheet.keepsNames && addressNotice}
      <${SaveNotice} saved=${savedPath} showFolder=${view?.show_folder} />
      ${view && html`<section class="group rows">
        <div class="upload-intro"><p>${sheet.instruction}</p>
        <div class="actions">
          ${sheet.saveFolder ? html`${sheet.saveFiles && html`<button class="button" type="button" disabled=${busy} onClick=${saveAll}>${sheet.save}</button>`}
            ${sheet.showFolder && html`<button class="button" type="button" disabled=${busy || !(savedPath?.path || view.folder_path)} onClick=${showFolder}>${sheet.folderLabel}</button>`}`
            : html`<button class="button" type="button" disabled=${busy || sameDraft || checked?.written || !sheet.download} onClick=${() => download('upload.zip')}>${sheet.save}</button>`}
          ${sheet.check && html`<button class="button primary" type="button" disabled=${busy || sameDraft || checked?.written} onClick=${() => checkUpload()}>${sheet.checkLabel}</button>`}
        </div>
        ${checked && sheet.showCheckCount && html`<p role="status">${t('editor-of-match', { matched: checked.matched, count: checked.count })}</p>
          ${!sheet.folderUpload && checked.rows.filter((row) => !row.matches).map((row) => html`<p key=${row.path}><span class="breakable-value" data-fit-allow-break>${row.path}</span> · ${sheet.notAtAddress}</p>`)}`}
        </div>
        ${sheet.needsAddress && html`<p class="hint">${sheet.addressHint}</p><div class="actions"><button class="button" type="button" onClick=${() => { ref.current.close(); nav?.go({ name: 'hosts', edit: view.connector_id }); }}>${t('editor-edit')}</button></div>`}
        ${!sheet.keepsNames && html`<${AreaField} id="manual-addresses" label=${t('editor-addresses')} value=${addressText} onInput=${(event) => setAddressText(event.target.value)} />
          <div class="actions"><button class="button action" type="button" disabled=${busy || !addressText.trim()} onClick=${matchAddresses}>${t('editor-check-addresses')}</button></div>
          ${unmatched.map((entry) => html`<div key=${entry.address} class="notice">
            <p>${breakableText(entry.address)}</p><p>${entry.readable ? sheet.noMatch : MANUAL_UPLOAD_TEXT.readFailed}</p>
            <div class="actions"><button class="button" type="button" onClick=${() => { setAddressText(entry.address); document.getElementById('manual-addresses')?.focus(); }}>${t('editor-paste-again')}</button>
              </div>
              ${entry.readable && html`<${ChoiceSelect} id=${`manual-file-${encodeURIComponent(entry.address)}`} label=${t('editor-file')} placeholder=${t('editor-select-a-file-2')}
                value=${selectedFiles[entry.address] || ''} options=${available.map((row) => [row.file_id, row.path])} disabled=${busy}
                onChange=${(value) => setSelectedFiles({ ...selectedFiles, [entry.address]: value })} />
                <div class="actions"><button class="button" type="button" disabled=${busy || !available.some((row) => String(row.file_id) === selectedFiles[entry.address])} onClick=${() => useAddress(entry)}>${t('editor-use-it-anyway')}</button></div>`}</div>`)}`}
      </section>`}
      ${sheet.folderUpload && model.rows.map((row) => html`<section class="group upload-row" key=${`${row.feed_id}:${row.kind}:${row.path}`}>
        <strong class="breakable-value" data-fit-allow-break>${row.label}</strong><p class="upload-address" data-fit-allow-break>${breakableText(row.address)}</p>
        ${row.text && html`<p role="status">${row.text}</p>`}
        ${row.kind === 'pointer_file' && html`<button class="button action" type="button" disabled=${busy} onClick=${() => runUpload(async () => {
          const answer = await api(`/feeds/${row.feed_id || feedId}/pointer-file-ticket`, { method: 'POST' });
          saveTicket(answer.ticket);
        })}>${t('editor-save-the-pointer-file')}</button>`}
      </section>`)}
      ${!sheet.keepsNames && (view?.rows || []).map((row) => html`<p key=${row.file_id}><span class="breakable-value" data-fit-allow-break>${row.path}</span>${row.size != null ? ` · ${sizeText(row.size)}` : ''} · ${['checked', 'accepted'].includes(row.status) ? t('editor-upload-status', { status: row.status }) : t('editor-no-address-yet')}</p>`)}
      ${model.rows.filter((row) => row.replacement).map((row) => html`<div class="notice" role="status">
        <strong class="breakable-value" data-fit-allow-break>${row.label}</strong><p>${tNodes('editor-old-audio-file', { address: (words) => html`<span class="breakable-value" data-fit-allow-break>${words}</span>` }, { address: row.replacement.address })}</p>
        <p>${row.replacement.text}</p>
      </div>`)}
      ${model.rows.filter((row) => row.kind === 'feed').map((row) => html`<section class="group upload-row" key=${row.kind === 'feed' ? 'feed' : row.file_id}>
        <div class="upload-row-head"><strong class="breakable-value" data-fit-allow-break>${row.label}</strong>
          ${row.kind === 'file' && html`<span class="hint">${sizeText(row.size)}</span>`}
          ${['checked', 'accepted'].includes(row.status) && html`<span class="upload-row-done" role="status">✓ ${t('editor-upload-status', { status: row.status })}</span>`}</div>
        ${!sheet.keepsNames && addressNotice}
            ${row.status === 'ready' && row.ticket && html`<div class="actions"><button class="button" type="button" disabled=${busy} onClick=${() => save(row)}>${t('editor-save-file')}</button></div>`}
            <p class="hint">${sameDraft ? sameDraftText() : row.text}</p>
            ${row.status === 'review_required' && newDiff && diffHasWork(newDiff) && html`<${DiffView} diff=${newDiff} />`}
            ${row.status === 'review_required' && html`<${InvalidValues} view=${newBad} busy=${busy}
              onOpen=${(target) => { ref.current.close(); (onOpen || nav?.go)?.(target); }} />`}
            ${row.status === 'review_required' && !sameDraft && html`<div class="actions"><button class="button primary" type="button" disabled=${busy || Boolean(newBad)}
              onClick=${newDiff ? () => start(newDiff) : review}>${newDiff ? MANUAL_UPLOAD_TEXT.approve : MANUAL_UPLOAD_TEXT.review}</button></div>`}
            ${row.status === 'ready' && html`<${Field} id=${`manual-feed-address-${feedId}`} label=${t('editor-address')} type="url" readOnly=${busy} value=${addresses.feed || ''} onInput=${(event) => {
              setAddresses({ ...addresses, feed: event.target.value });
              setPastedGuidText('');
              if (pastedGuidChange) setError(null);
            }} />
              <${GuidChangePanel} change=${pastedGuidChange} id=${`manual-guid-confirm-${feedId}`} text=${pastedGuidText} onText=${setPastedGuidText} busy=${busy} />
              <div class="actions"><button class="button primary" type="button" disabled=${busy || !(addresses.feed || '').trim()
                || (pastedGuidChange && !guidChangeView(pastedGuidChange, pastedGuidText).confirmed)} onClick=${saveFeed}>${t('editor-save-the-feed')}</button></div>`}
      </section>`)}
    </div><footer><button class="button" type="button" disabled=${writing} onClick=${() => ref.current.close()}>${t('editor-close')}</button></footer>
  </dialog>`;
}

// The versions sheet: the snapshots that each write kept (ADR 0029 item 3).
// It is the same content as the former Snapshots panel, with no details
// element: the sheet itself is the one open view.
export function VersionsSheet({ feedId, draft, open, onClose, onListChanged }) {
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  const [list, setList] = useState(null);
  const [loadError, setLoadError] = useState(null);
  const load = () => { setLoadError(null); return api(`/feeds/${feedId}/snapshots`).then(setList, (e) => { setList([]); setLoadError(e); }); };
  const { busy, error, run } = useAction();
  useEffect(() => {
    if (!open) return;
    setList(null);
    load();
  }, [feedId, open]);
  const restore = async (snapshot) => {
    // An edit that is not saved yet does not show in `draft.changed`.
    if ((draft.changed || draft.status !== 'saved') && !await askConfirm(CONFIRMS.replaceDraft())) return;
    run(() => hold(async () => {
      await draft.saveFirst();
      draft.show(await api(`/feeds/${feedId}/snapshots/${snapshot.id}/draft`, { method: 'POST' }));
      // The new draft can remove the change set of the old one (finding 255).
      await onListChanged?.();
      ref.current.close();
    }));
  };
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="versions-title" onClose=${onClose}>
    <header>
      <h2 id="versions-title">${t('editor-earlier-versions')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body">
      <p class="hint">${draft ? t('editor-before-each-write-draft') : t('editor-before-each-write')}</p>
      <${ErrorNotice} error=${error} />
      ${loadError && html`<${LoadErrorNotice} list="snapshots" onRetry=${load} />`}
      ${list && list.length === 0 && !loadError && html`<p class="hint">${t('editor-no-earlier-versions-yet')}</p>`}
      ${list && list.length > 0 && html`<div class="group"><ul class="snapshots">${list.map((s) => html`<li key=${s.id}>
        <span><span class="when">${displayDateTime(s.taken_at * 1000)}</span>
          <span class="mono sub" data-fit-allow-break>${versionLabel(s.version)}</span></span>
        ${draft && html`<button class="button" type="button" disabled=${busy} onClick=${() => restore(s)}>${t('editor-put-in-the-draft')}</button>`}
      </li>`)}</ul></div>`}
    </div>
  </dialog>`;
}

// The shell gives the toolbar the open change set.
export const OpenChangeSetContext = createContext(null);

export function useOpenVersions(feedId, onOpen) {
  useEffect(() => {
    if (feedId == null) return undefined;
    const open = (event) => {
      if (event.detail?.feedId !== feedId) return;
      onOpen();
      event.detail?.opened?.();
    };
    window.addEventListener(OPEN_VERSIONS, open);
    return () => window.removeEventListener(OPEN_VERSIONS, open);
  }, [feedId, onOpen]);
}

// The warning does not prevent a write (ADR 0267 item 9).
export function IndexWarning({ reason, title }) {
  const view = indexWarningView(reason, title);
  return view && html`<div class="notice warning" role="status"><strong><${Icon} name="alert" />${view.title}</strong><p>${view.text}</p></div>`;
}

// The form of AddFeedRowSheet that makes a page of one role (ADR 0240 item
// 14).
const ARTIST_PAGE_FORM = 'publisher';

// The toolbar of the editor: the draft status, and the buttons that open
// the review sheet and the versions sheet (ADR 0029 items 1 to 3).
export function DraftToolbar({ feed, feedId, feedConnectorId, draft, onWritten, connectors, feeds, onListChanged, onOpenHosts, onOpsChanged, onOpsCleared, go, needsMerge = false, headStatus = null, onReviewClose, mergeRequest: incomingMerge, onMergeOpened }) {
  // null, 'review' or 'versions': the sheet that is open now.
  const [open, setOpen] = useState(null);
  const [mergeRequest, setMergeRequest] = useState(null);
  // The page whose draft a link in Review changed (ADR 0218 item 7).
  const [linkedPage, setLinkedPage] = useState(null);
  // The form that makes an artist page from Review (ADR 0218 item 6).
  const [making, setMaking] = useState(null);
  useUndoKeys(draft.undo, draft.redo);
  const makingRef = useRef(null);
  makingRef.current = making;
  const [artistLinkError, setArtistLinkError] = useState(null);
  const madeArtist = async (page, info) => {
    const request = making;
    let failure = null;
    // Only the form that makes a page holds its sheet until the link is ready.
    if (info?.openId || info?.copied) setMaking(null);
    if (!request || !page || !(await draft.flush())) { setMaking(null); return; }
    try {
      if (request.credits) {
        await api(`/feeds/${request.id}/credits`, { method: 'PUT', body: { role: 'artist', page: page.id } });
      } else {
        await linkPublisherPage(page.id, request.id);
      }
      if (request.id === feedId) setLinkedPage({ id: page.id, title: page.title || t('editor-untitled-feed') });
      await draft.reload();
    } catch (error) {
      // The artist page exists. A second try in the sheet would make it again,
      // so Review shows the error, and its menu has the new page.
      failure = error;
    }
    await onListChanged?.();
    setArtistLinkError(failure);
    // The user can have opened a different sheet after the selection of an existing artist.
    if (makingRef.current && makingRef.current !== request) return;
    setMaking(null);
    setOpen((current) => current ?? 'review');
  };
  // A request for one feed opens only the Review of that feed. The page of a
  // different feed can still be open when the request comes.
  useEffect(() => {
    if (!incomingMerge) return;
    setMergeRequest(incomingMerge);
    setOpen('review');
    onMergeOpened?.();
  }, [incomingMerge]);
  const feedIdRef = useRef(feedId);
  feedIdRef.current = feedId;
  const showReview = () => { setOpen('review'); if (needsMerge) setMergeRequest({}); };
  const showReviewRef = useRef(null);
  showReviewRef.current = showReview;
  useOpenVersions(feedId, () => setOpen('versions'));
  useEffect(() => {
    const openReview = (event) => {
      const wanted = event.detail?.feedId;
      if (wanted != null && wanted !== feedIdRef.current) return;
      showReviewRef.current();
      event.detail?.opened?.();
    };
    window.addEventListener(OPEN_REVIEW, openReview);
    const openMerge = (event) => {
      if (event.detail?.feedId != null && event.detail.feedId !== feedIdRef.current) return;
      setOpen('review');
      setMergeRequest({});
    };
    window.addEventListener(OPEN_MERGE, openMerge);
    return () => {
      window.removeEventListener(OPEN_REVIEW, openReview);
      window.removeEventListener(OPEN_MERGE, openMerge);
    };
  }, []);
  const changeSet = useContext(OpenChangeSetContext);
  const showSet = showsChangeSet(feedId, draft, changeSet);
  const status = toolbarStatus(draft, showSet && !draft.stepError ? changeSet : null);
  const parts = editorBarParts(quietBarOn(), draft, status, showSet);
  // A hidden status stays in the page for a screen reader, which reads only a
  // change of a live region that is already there.
  return html`<div class="draft-toolbar">
    ${parts.undo && html`<${UndoButtons} canUndo=${draft.canUndo} canRedo=${draft.canRedo} undo=${draft.undo} redo=${draft.redo} />`}
    <span class=${`draft-status${status.error ? ' error' : ''}${statusInHead(status, headStatus) ? ' in-head' : ''}${parts.status ? '' : ' visually-hidden'}`} role="status">${status.text}</span>
    ${(parts.versions || isPersonFeed(feed)) && html`<button class="button icon-text-button draft-versions" type="button" aria-label=${t('editor-versions')} title=${t('editor-versions')} onClick=${() => setOpen('versions')}>
      <span class="button-icon"><${Icon} name="history" /></span>
      <span class="button-text">${t('editor-versions')}</span></button>`}
    <button class="button primary draft-review" type="button" onClick=${() => { if (showSet && !needsMerge) go(changeSetView(changeSet)); else showReview(); }}>${t('editor-review')}</button>
    <${ReviewSheet} feed=${feed} feedId=${feedId} feedConnectorId=${feedConnectorId} draft=${draft} open=${open === 'review'} mergeRequest=${mergeRequest}
      onWritten=${onWritten} onClose=${() => { setOpen(null); setMergeRequest(null); setArtistLinkError(null); onReviewClose?.(); }} connectors=${connectors} onOpenHosts=${onOpenHosts}
      feeds=${feeds} onListChanged=${onListChanged} onMakeArtist=${setMaking} artistLinkError=${artistLinkError} clearArtistLinkError=${() => setArtistLinkError(null)} linkedPage=${linkedPage} setLinkedPage=${setLinkedPage}
      onOpsChanged=${onOpsChanged} onOpsCleared=${onOpsCleared} go=${go} />
    ${making && html`<${AddFeedRowSheet} open=${ARTIST_PAGE_FORM} connectors=${connectors} feeds=${feeds || []}
      start=${{ title: making.credits ? draft.model?.author || '' : '', role: 'artist' }} onAdded=${madeArtist}
      onConnect=${onOpenHosts} onClose=${() => setMaking(null)} />`}
    <${VersionsSheet} feedId=${feedId} draft=${draft} open=${open === 'versions'} onClose=${() => setOpen(null)} onListChanged=${onListChanged} />
  </div>`;
}

// The undo and redo controls shared by each editable page (ADR 0227 item 2).
export function UndoButtons({ canUndo, canRedo, undo, redo, hideRedo = false }) {
  return html`<button class="button icon-button undo" type="button" aria-label=${t('editor-undo')} title=${t('editor-undo-ctrl-z')} disabled=${!canUndo} onClick=${undo}><${Icon} name="undo-2" /></button>
    ${(!hideRedo || canRedo) && html`<button class="button icon-button redo" type="button" aria-label=${t('editor-redo')} title=${t('editor-redo-ctrl-shift-z')} disabled=${!canRedo} onClick=${redo}><${Icon} name="undo-2" mirrored=${true} /></button>`}`;
}

// The page takes undo keys before the desktop script. An open sheet keeps its own undo.
export function useUndoKeys(undo, redo, enabled = true) {
  useEffect(() => {
    if (!enabled) return undefined;
    const onKeyDown = (event) => {
      const action = undoKey(event);
      if (!action || event.target?.closest?.('dialog[open]')) return;
      event.preventDefault();
      (action === 'undo' ? undo : redo)();
    };
    document.addEventListener('keydown', onKeyDown, true);
    return () => document.removeEventListener('keydown', onKeyDown, true);
  }, [undo, redo, enabled]);
}

// The bar controls of the delete step (ADR 0320 items 1 to 5). A page that
// opens after Delete Person or Remove from Collection shows them in its bar.
// The bar shows nothing while no delete step exists.
export function DeleteUndoBar() {
  const step = useDeleteUndo();
  const model = step.forPage(useContext(NavContext)?.destination);
  const shown = model.canUndo || model.canRedo || model.text !== '';
  useUndoKeys(step.undo, step.redo, model.canUndo || model.canRedo);
  if (!shown) return null;
  return html`<div class="bar-undo"><${UndoButtons} hideRedo=${true} canUndo=${model.canUndo} canRedo=${model.canRedo} undo=${step.undo} redo=${step.redo} />
    <span class=${`draft-status bar-undo-status${model.error ? ' error' : ''}`} role="status">${model.text}</span></div>`;
}

// The page status of a delete stays until the page closes (ADR 0320 items 6 to 9).
export function DeleteUndoLine() {
  const { forPage, leaveLine } = useDeleteUndo();
  const model = forPage(useContext(NavContext)?.destination);
  const shown = useRef(false);
  if (model.line) shown.current = true;
  useEffect(() => () => {
    if (shown.current) leaveLine();
  }, []);
  if (!model.line) return null;
  return html`<p class=${`delete-undo-line${model.error ? ' error' : ''}`} role="status">${model.line}</p>`;
}

// ---- The editor pages (ADR 0029 items 5 to 10) ----

// The Feed facts row of the album page (task 014c step 5): the facts that
// the former Facts section showed, and the Remove from collection button.
function FeedFacts({ feed }) {
  // The announcements of the feed, the newest first (ADR 0303 item 34). The
  // list loads when the page opens, after each write, and each 5 seconds
  // while the newest one waits.
  const [announcements, setAnnouncements] = useState(null);
  const loadAnnouncements = () => api(`/feeds/${feed.id}/announcements`).then(setAnnouncements, () => {});
  useEffect(() => {
    setAnnouncements(null);
    loadAnnouncements();
    window.addEventListener(ANNOUNCE_RELOAD, loadAnnouncements);
    return () => window.removeEventListener(ANNOUNCE_RELOAD, loadAnnouncements);
  }, [feed.id]);
  const waiting = isWaiting(announcements);
  useEffect(() => {
    if (!waiting) return undefined;
    const timer = setInterval(loadAnnouncements, 5000);
    return () => clearInterval(timer);
  }, [waiting, feed.id]);
  const announcementText = announcements
    ? announceStatus(announcements, (seconds) => displayDateTime(seconds * 1000))
    : t('editor-not-loaded-yet');
  const tag = newFeedAddress(feed);
  // Feed facts comes before the Retire block, so that it keeps its place in
  // each state (operator choice of 2026-12-01). "Remove from Collection" is a
  // row of its own below them, so that it shows with the facts closed.
  return html`<details class="disclosure">
    <summary class="link-row"><span class="label">${t('editor-feed-facts')}</span><span class="summary">${t('editor-address-guid-file-version-and')}</span></summary>
    <div class="form">
      <dl class="facts">
        <dt>${t('editor-feed-address')}</dt><dd class="mono" data-fit-allow-break>${feed.public_url || '—'}</dd>
        <dt>${t('editor-address-source')}</dt><dd>${feed.public_url ? addressSource(feed.address_source) : '—'}</dd>
        ${tag && html`<dt>${t('editor-new-feed-address')}</dt><dd class="mono" data-fit-allow-break>${tag.url}</dd>`}
        ${tag && tag.note && html`<dd class="facts-note">${tag.note}</dd>`}
        <dt>${t('editor-feed-guid')}</dt><dd class="mono" data-fit-allow-break>${feed.podcast_guid || '—'}</dd>
        ${feed.placeholder_guid && html`<dd class="facts-note">${HOST_STEP.placeholderGuid}</dd>`}
        <dt>${t('editor-file')}</dt><dd class="mono" data-fit-allow-break>${feed.path || t('editor-read-only-connect-the-folder')}</dd>
        <dt>${t('editor-version')}</dt><dd class="mono" data-fit-allow-break=${feed.last_version ? true : undefined}>${feed.last_version ? versionLabel(feed.last_version) : t('editor-not-read-yet')}</dd>
        <dt>${t('editor-announcement')}</dt><dd data-fit-allow-break>${announcementText.split('\n').map((line, i) => html`${i > 0 && html`<br />`}${line}`)}</dd>
      </dl>
    </div>
  </details>
  `;
}

function RetireAndRemove({ feed, draft, onRemoved, onListChanged }) {
  const { busy, error, run } = useAction();
  const deleteUndo = useDeleteUndo();
  const remove = () => run(() => removeFeedFromCollection(feed, deleteUndo, onRemoved));
  return html`<section class="page-section"><h2 id="section-retire" data-feed=${feed.id} tabIndex="-1">${t('editor-retire-and-remove')}</h2><div class="group">
    <div class="retire-domain"><${DomainLine} domain=${feed.address_host} deleted=${feed.host_deleted} /></div>
    <${FeedDelete} feed=${feed} draft=${draft} onListChanged=${onListChanged} />
    <div class="actions"><button class="button destructive" type="button" disabled=${busy} onClick=${remove}>${removeLabel(feed)}</button></div>
    <${ErrorNotice} error=${error} />
  </div></section>`;
}

// The action "Delete from File Host", its two sheets and the retire page
// (ADR 0131 items 1 to 10). The retire page shows while "Hide from apps" is
// on in the draft. It reads the state of the steps when it opens and at
// **Check Again**, so a request to the index goes out only then (item 6).
function FeedDelete({ feed, draft, onListChanged }) {
  const [firstOpen, setFirstOpen] = useState(false);
  const [finalOpen, setFinalOpen] = useState(false);
  const [retireOpen, setRetireOpen] = useState(false);
  const [retire, setRetire] = useState(null);
  const [retireCheckedAt, setRetireCheckedAt] = useState(null);
  const [automaticTick, setAutomaticTick] = useState(0);
  const [deleteState, setDeleteState] = useState(null);
  const [preview, setPreview] = useState(null);
  const [typed, setTyped] = useState('');
  const [withFiles, setWithFiles] = useState(false);
  const [selectedFiles, setSelectedFiles] = useState([]);
  const [filesOpen, setFilesOpen] = useState(false);
  const deleteDraftStarted = useRef(false);
  const discardFailed = useRef(false);
  const action = useAction();
  // The first sheet shows no error of an earlier try (ADR 0261 item 24).
  // `errorNow` is the error of the last render. `dismissed` is the error
  // that was there when the sheet opened.
  const errorNow = useRef(null);
  errorNow.current = action.error;
  const dismissed = useRef(null);
  const firstRef = useSheet(firstOpen);
  const finalRef = useSheet(finalOpen);
  const [firstHeld, holdFirst] = useHold(firstRef);
  const [finalHeld, holdFinal] = useHold(finalRef);
  useEffect(() => {
    const open = (event) => {
      if (event.detail !== feed.id) return;
      dismissed.current = errorNow.current;
      setFirstOpen(true);
    };
    window.addEventListener('studio-open-feed-delete', open);
    return () => window.removeEventListener('studio-open-feed-delete', open);
  }, [feed.id]);
  const deleteStateRequest = useRef(0);
  useEffect(() => {
    if (!firstOpen) return;
    const request = ++deleteStateRequest.current;
    setDeleteState(null);
    api(`/feeds/${feed.id}/retire/state`, { method: 'POST' })
      .then((answer) => { if (request === deleteStateRequest.current) setDeleteState(answer); })
      .catch(() => { if (request === deleteStateRequest.current) setDeleteState(null); });
    return () => { deleteStateRequest.current += 1; };
  }, [firstOpen, feed.id]);
  const retiring = !feed.host_deleted && (retireOpen || Boolean(draft && draft.hidden));
  // A write changes the version of the feed, and a delete sets
  // `host_deleted`. Each of them reads the retire state again, so the steps
  // do not show the state before the write (finding 6 of the rc.22 test).
  const written = `${JSON.stringify(feed.last_version)}|${feed.host_deleted}`;
  // Only the answer of the last request sets the state. An earlier answer
  // that arrives late does not show the state before the write again.
  const retireRequest = useRef(0);
  const showRetire = (state) => {
    setRetire(state);
    setRetireCheckedAt(clockTime(Date.now(), { seconds: true }));
  };
  const loadRetire = () => {
    const request = ++retireRequest.current;
    return action.run(async () => {
      const state = await api(`/feeds/${feed.id}/retire/state`, { method: 'POST' });
      if (request === retireRequest.current) showRetire(state);
    });
  };
  useEffect(() => {
    setRetireCheckedAt(null);
    if (!retiring) { retireRequest.current += 1; setRetire(null); return; }
    loadRetire();
  }, [retiring, feed.id, written]);
  const loadPreview = (include, files = null) => action.run(() => holdFinal(async () => {
    // The old preview stays while the request runs. The sheet keeps its
    // height, and the check box and Delete are off (`action.busy`). A failed
    // request removes it, because its diff has no permission to delete.
    setWithFiles(include);
    const body = { with_files: include };
    if (include && files !== null) body.files = files;
    let answer;
    try {
      answer = await api(`/feeds/${feed.id}/delete/draft`, { method: 'POST', body });
    } catch (error) {
      setPreview(null);
      throw error;
    }
    deleteDraftStarted.current = !answer.manual;
    discardFailed.current = false;
    if (include && files === null) setSelectedFiles((answer.candidates || []).map(({ id }) => id));
    setPreview(answer);
  }));
  const openFinal = () => {
    setTyped('');
    setPreview(null);
    setSelectedFiles([]);
    deleteDraftStarted.current = false;
    discardFailed.current = false;
    setFinalOpen(true);
  };
  useEffect(() => {
    if (finalOpen) loadPreview(false);
  }, [finalOpen]);
  const startRetire = () => action.run(() => holdFirst(async () => {
    if (draft) await draft.saveFirst();
    const answer = await api(`/feeds/${feed.id}/retire`, { method: 'POST' });
    if (draft) draft.show(answer);
    setFirstOpen(false);
    setRetireOpen(true);
  }));
  const stopRetire = () => action.run(async () => {
    if (draft) await draft.saveFirst();
    const answer = await api(`/feeds/${feed.id}/retire`, { method: 'DELETE' });
    if (draft) draft.show(answer);
    setRetireOpen(false);
  });
  const cancelDelete = () => {
    // After a failed discard, the next Cancel closes the sheet. The draft
    // stays, and Review can discard it.
    if (!deleteDraftStarted.current || discardFailed.current) { setFinalOpen(false); return; }
    action.run(() => holdFinal(async () => {
      discardFailed.current = true;
      await api(`/feeds/${feed.id}/draft`, { method: 'DELETE' });
      deleteDraftStarted.current = false;
      discardFailed.current = false;
      setPreview(null);
      setFinalOpen(false);
    }));
  };
  const startDelete = () => {
    if (!preview || !deleteButtonEnabled(preview.names.confirm_text, typed)) return;
    if (preview.manual) {
      return action.run(() => holdFinal(async () => {
        const answer = await api(`/feeds/${feed.id}/delete/manual-confirm`, {
          method: 'POST', body: { with_files: withFiles },
        });
        if (answer.done) {
          await onListChanged?.();
          setFinalOpen(false);
        } else {
          setPreview((current) => ({ ...current, manual_remaining: answer.still_answers }));
        }
      }));
    }
    window.dispatchEvent(new Event(OPEN_DELETE_REVIEW));
    setFinalOpen(false);
  };
  const rows = preview && preview.summary;
  const fileList = preview && deleteFileList(preview.candidates, selectedFiles);
  const removedFiles = rows ? Math.max(0, rows.deletes.length - 1) : 0;
  const pointerStays = rows ? rows.stays.filter((file) => file.reason === 'pointer_file').length : 0;
  const manualDelete = preview?.manual ? manualDeleteView(preview.names.host_name, preview.manual_remaining || rows?.deletes?.map((file) => file.path) || [], Boolean(preview.manual_remaining)) : null;
  const usedStays = rows ? rows.stays.filter((file) => file.reason === 'used_by_feeds').length : 0;
  const steps = retire && retireSteps(retire, retireCheckedAt, Math.floor(Date.now() / 1000));
  const activeRetire = !feed.host_deleted && retireBlockShown(retire);
  const automaticWindow = retire && retireCheckWindow(retire.hide_written_at, Math.floor(Date.now() / 1000), retire.removal_done);
  useEffect(() => {
    if (!retiring || !automaticWindow) return undefined;
    const delay = Math.max(0, automaticWindow.nextCheckAt * 1000 - Date.now());
    const timer = setTimeout(() => {
      api(`/feeds/${feed.id}/retire/state`, { method: 'POST' }).then(showRetire, () => {}).finally(() => setAutomaticTick((tick) => tick + 1));
    }, delay);
    return () => clearTimeout(timer);
  }, [retiring, feed.id, retire, retireCheckedAt, automaticTick]);
  // During a retire, step 3 is the only way to the delete (ADR 0299 item 95).
  const showDeleteAction = !neverWritten(feed) && feed.connector_id != null && !feed.host_deleted && !retiring && !activeRetire;
  return html`
    ${activeRetire && html`<div class="retire-head"><span class="label">${t('editor-retire')}</span><span class="summary">${retireHeadLine(retire)}</span></div>
      ${steps.map((row) => html`<div class=${`delete-step${row.done ? ' done' : ''}`} key=${row.number}>
          <span class="num">${row.done ? '✓' : row.number}</span><span class="text"><span class="label">${row.title}</span><span class="summary">${row.text}</span>
            ${row.note && html`<span class="summary" role="status">${row.note}</span>`}</span>
          ${row.action === 'delete' && html`<button class="button destructive" type="button" disabled=${action.busy} onClick=${openFinal}>${row.button}</button>`}
          ${row.action === 'check' && html`<button class="button" type="button" disabled=${action.busy} onClick=${loadRetire}>${row.button}</button>`}
          ${row.buttons?.includes('stop') && html`<button class="button" type="button" disabled=${action.busy} onClick=${stopRetire}>${t('editor-stop-retiring')}</button>`}
          ${row.buttons?.includes('review') && html`<button class="button primary" type="button" disabled=${action.busy} onClick=${() => window.dispatchEvent(new Event(OPEN_REVIEW))}>${t('editor-review')}</button>`}
        </div>`)}
      <${ErrorNotice} error=${action.error} />`}
    ${showDeleteAction && html`<div class="actions"><button class="button destructive" type="button"
      onClick=${() => window.dispatchEvent(new CustomEvent('studio-open-feed-delete', { detail: feed.id }))}>${t('editor-delete-from-file-host')}</button></div>`}
    <dialog ref=${firstRef} class="sheet small" aria-labelledby="delete-host-title" onClose=${() => setFirstOpen(false)}>
      <header><h2 id="delete-host-title">${t('editor-what-do-you-want-to')}</h2><button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${firstHeld} onClick=${() => firstRef.current.close()}>✕</button></header>
      <div class="body">${leftoverLine(deleteState) && html`<p class="hint">${breakableText(leftoverLine(deleteState))}</p>`}<div class="group rows">
          ${deleteChoices(deleteState).map((choice) => html`<button class=${`delete-choice link-row${choice.destructive ? ' destructive' : ''}`} type="button" key=${choice.action} disabled=${firstHeld}
            onClick=${choice.action === 'retire' ? startRetire : choice.action === 'move' ? () => {
              setFirstOpen(false); window.dispatchEvent(new CustomEvent(OPEN_FEED_MOVE, { detail: feed.id }));
            } : () => { setFirstOpen(false); openFinal(); }}>
            <span class="text"><span class="label">${choice.title}</span><span class="summary">${choice.text}</span></span><span class="go">›</span></button>`)}
        </div><${DomainLine} domain=${feed.address_host} /><${ErrorNotice} error=${action.error === dismissed.current ? null : action.error} /></div>
      <footer><button class="button" type="button" disabled=${firstHeld} onClick=${() => firstRef.current.close()}>${t('editor-cancel')}</button></footer>
    </dialog>
    <dialog ref=${finalRef} class="sheet small" aria-labelledby="delete-feed-title" onClose=${() => setFinalOpen(false)} onCancel=${(event) => {
      event.preventDefault();
      cancelDelete();
    }} onKeyDown=${(event) => {
      if (finalHeld || !cancelOnEnter({ role: 'destructive' }, event.key, Boolean(event.target.closest('button, summary')))) return;
      event.preventDefault();
      cancelDelete();
    }}>
      <header><h2 id="delete-feed-title">${t('editor-delete-the-feed')}</h2><button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${finalHeld} onClick=${cancelDelete}>✕</button></header>
      <div class="body">
        ${preview && html`<div class="group rows"><div class="facts delete-facts"><span class="label">${t('editor-file-host')}</span><span>${preview.names.host_name}</span><span class="label">${t('editor-path')}</span><span class="mono" data-fit-allow-break>${preview.names.path}</span></div></div>`}
        <ul class="delete-points">${deletePoints(!preview && Boolean(action.error)).map((point) => html`<li key=${String(point.text)}><span class="mark" aria-hidden="true">${point.mark}</span><span>${[point.text].flat().map((part) => (part.strong ? html`<strong>${part.strong}</strong>` : part))}</span></li>`)}</ul>
        <${DomainLine} domain=${feed.address_host} />
        ${manualDelete && html`<p class="notice" role="status">${manualDelete.text}</p>
          <ul class="delete-points">${manualDelete.addresses.map((address) => html`<li key=${address}><span class="mark" aria-hidden="true">•</span><span class="mono" data-fit-allow-break>${address}</span></li>`)}</ul>`}
        <div class="group rows"><label class="check delete-files"><input type="checkbox" ref=${(node) => { if (node) node.indeterminate = fileList?.checkbox === 'mixed'; }} checked=${withFiles && fileList?.checkbox !== 'off'} disabled=${action.busy}
          onChange=${(event) => loadPreview(event.target.checked)} /><span>${preview?.manual ? t('editor-also-include-the-audio-and') : t('editor-also-delete-the-audio-and')}<span class="delete-count">${preview?.manual ? '' : rows && !withFiles ? t('editor-studio-deletes-only-the-feed') : rows ? t('editor-studio-deletes-files', { files: removedFiles, stays: rows.stays.length, pointers: pointerStays, used: usedStays }) : action.busy ? t('editor-studio-is-counting-the-files') : ''}</span></span></label></div>
        ${withFiles && fileList && html`<details class="disclosure delete-file-list" open=${filesOpen} onToggle=${(event) => setFilesOpen(event.currentTarget.open)}>
          <summary class="link-row"><span class="label">${t('editor-show-the-files', { count: fileList.rows.length })}</span></summary>
          <div class="form"><div class="actions"><button class="button" type="button" disabled=${action.busy} onClick=${() => { setSelectedFiles(fileList.selectAll); loadPreview(true, fileList.selectAll); }}>${t('editor-select-all')}</button>
            <button class="button" type="button" disabled=${action.busy} onClick=${() => { setSelectedFiles([]); loadPreview(true, []); }}>${t('editor-deselect-all')}</button></div>
            ${fileList.rows.map((file) => html`<label class="check delete-file-row" key=${file.id}><input type="checkbox" checked=${file.check === 'on'} disabled=${action.busy}
              onChange=${(event) => { const next = event.target.checked ? [...selectedFiles, file.id] : selectedFiles.filter((id) => id !== file.id); setSelectedFiles(next); loadPreview(true, next); }} />
              <span><span class="label breakable-value" data-fit-allow-break>${file.path}</span><span class="summary">${({ audio: t('editor-audio'), image: t('editor-image') })[file.file_type] || t('editor-file')} · ${sizeText(file.size)}</span></span></label>`)}
            ${rows?.stays?.map((file) => html`<div class="delete-file-row" key=${file.path}><span class="label breakable-value" data-fit-allow-break>${file.path}</span><span class="summary">${file.reason === 'pointer_file' ? t('editor-pointer-file') : t('editor-a-different-feed-uses-this')}</span></div>`)}</div>
        </details>`}
        ${preview && preview.names.publishers.map((publisher) => html`<p class="hint" key=${publisher.id}>${t('editor-links-to-this-feed', { title: publisher.title || t('editor-untitled-feed') })}</p>`)}
        <div class="field"><label for=${`delete-title-${feed.id}`}>${t('editor-type-the-title-of-the', { title: preview ? preview.names.confirm_text : '' })}</label>
          <input id=${`delete-title-${feed.id}`} autocomplete="off" value=${typed} onInput=${(event) => setTyped(event.target.value)} /></div>
        <${ErrorNotice} error=${action.error} />
      </div>
      <footer><button class="button destructive" type="button" disabled=${action.busy || !preview || !deleteButtonEnabled(preview.names.confirm_text, typed)} onClick=${startDelete}>${preview?.manual ? t('editor-i-deleted-these-files') : t('editor-delete-the-feed')}</button>
        <button class="button" type="button" disabled=${finalHeld} onClick=${cancelDelete}>${t('editor-cancel')}</button></footer>
    </dialog>`;
}

// The refusal of a move names each feed that stops it.
export function MoveRefusal({ error, feeds, onAddHost, onOpenChanges, onOpen, disabled = false }) {
  if (error && ['file_in_use', 'feed_file_move_refused'].includes(error.code)) {
    return html`<div class="move-refusal"><${ErrorNotice} error=${error} />
      ${(error.details?.feeds || []).map((feed) => html`<div class="link-row" key=${feed.id}>
        <span class="label">${feed.title}</span><button class="button" type="button" disabled=${disabled} onClick=${() => onOpen?.(feed.id)}>${t('editor-open-3')}</button>
      </div>`)}
    </div>`;
  }
  if (!error || !['read_only', 'in_change_set'].includes(error.code)) return html`<${ErrorNotice} error=${error} />`;
  const rows = error.details?.feeds || [];
  const isReadOnly = error.code === 'read_only';
  // The shape of ErrorNotice: one line for each feed, then the actions. Each
  // open change set gets one button (ADR 0243 items 5 and 6).
  const sets = [...new Set(rows.map((feed) => feed.change_set_id).filter((id) => id != null))];
  return html`<div class="notice error move-refusal" role="alert">
    ${rows.map((feed) => html`<p key=${feed.id}>${isReadOnly
      ? t('editor-studio-cannot-change-page', { name: feed.title ? 'given' : 'none', title: feed.title || '' })
      : t('editor-page-has-changes-to-write', { name: feed.title ? 'given' : 'none', title: feed.title || '' })}</p>`)}
    <div class="actions">${isReadOnly
      ? html`<button class="button action" type="button" disabled=${disabled} onClick=${onAddHost}>${t('editor-add-a-file-host')}</button>`
      : sets.map((id) => html`<button class="button action" type="button" key=${id} disabled=${disabled} onClick=${() => onOpenChanges(id)}>${t('editor-open-changes')}</button>`)}</div>
  </div>`;
}

// The sheet of a page action (ADR 0254 items 22 to 28). The sheet shows
// "Now", the search field and the list of pages, the releases of the page
// and the result. The preview route gives the start selection and the result
// texts (ADR 0065). The button calls the change route. `action` is a name of
// `PAGE_ACTION_NAMES`, and `above` is the page above the tree row that opened
// the sheet, or null. `prepare` runs before the call, and its error stops the
// change.
export function PageChangeSheet({ page, action, above, startSelected, feeds, connectors, prepare, onChanged, onListChanged, onAddHost, onOpenChanges, onClose }) {
  const ref = useSheet(true);
  const [held, hold] = useHold(ref);
  const { busy, error, run } = useAction();
  const sheet = pageSheet(page, action);
  const [making, setMaking] = useState(false);
  const [query, setQuery] = useState('');
  // `undefined` is no selected row, and `null` is the row "Self-published".
  const [selected, setSelected] = useState(startSelected);
  // The checked releases. `null` is the time before the start selection.
  const [checked, setChecked] = useState(null);
  const [preview, setPreview] = useState(null);
  const [previewError, setPreviewError] = useState(null);
  // The preview route gives the line "Now" (ADR 0065). The tree text shows
  // until the first answer.
  const [now, setNow] = useState(null);
  const checkedKey = checked === null ? null : checked.join(',');
  useEffect(() => {
    let current = true;
    // The first preview gives the start selection (ADR 0254 item 28).
    // A drop supplies the selected page before the first preview.
    let target;
    if (sheet.role === null) target = null;
    else if (selected !== undefined) target = selected;
    else target = checked === null ? null : undefined;
    if (target === undefined) { setPreview(null); return undefined; }
    const path = previewPath(page, action, { selected: target, above, releases: checked === null ? undefined : checked });
    api(path).then((answer) => {
      if (!current) return;
      setPreviewError(null);
      setPreview(answer);
      if (answer?.now) setNow(answer.now);
      if (checked === null) setChecked(startSelection(answer));
    }).catch((failure) => {
      if (current) { setPreview(null); setPreviewError(failure); }
    });
    return () => { current = false; };
  }, [selected, checkedKey]);
  const result = pageSheetResult(page, action, selected, preview);
  const groups = pageChoiceRows(feeds, page, action, query);
  const releases = pageReleaseRows(feeds, page, checked || []);
  const toggle = (id) => setChecked((before) => {
    const list = before || [];
    return list.includes(id) ? list.filter((value) => value !== id) : [...list, id];
  });
  const change = () => run(() => hold(async () => {
    if (prepare) await prepare();
    const answer = await api(`/feeds/${page.id}/page-change`, { method: 'POST', body: pageChangeBody(action, selected, checked || []) });
    await onChanged(answer);
    ref.current?.close();
  }));
  return html`<dialog ref=${ref} class="sheet small page-change" aria-labelledby="page-change-title" onClose=${onClose}>
    <header><h2 id="page-change-title">${sheet.title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body"><div class="form">
      <p class="page-change-now"><span class="label">${t('editor-now')}</span><span>${now || pageNow(page, feeds)}</span></p>
      ${sheet.role !== null && html`<${SearchField} label=${sheet.searchLabel} value=${query} onInput=${(event) => setQuery(event.target.value)} />
        ${groups.map((group) => html`<section aria-label=${group.title}>
          <h3 class="page-change-heading">${group.title}</h3>
          <div class="group rows page-change-list">
            ${group.rows.map((row) => row.make
              ? html`<button class="link-row add" type="button" key=${row.id} disabled=${busy} onClick=${() => setMaking(true)}>${row.title}</button>`
              : html`<button class="link-row pick-row" type="button" key=${row.id ?? 'none'} aria-pressed=${selected === row.id ? 'true' : 'false'}
                onClick=${() => setSelected(row.id)}>
                <span class=${row.dot ? `dot ${row.dot}` : 'dot-slot'} aria-hidden="true"></span>
                <span class="text"><span class="label">${row.title}</span>${row.sub && html`<span class="summary">${row.sub}</span>`}</span>
                ${row.now && html`<span class="now-mark">${t('editor-now-2')}</span>`}</button>`)}
            ${group.rows.length === 0 && html`<p class="empty">${sheet.role === 'label' ? t('editor-no-label-matches') : t('editor-no-publisher-matches')}</p>`}
          </div>
        </section>`)}`}
      ${releases.length > 0 && html`<h3 class="page-change-heading">${sheet.listTitle}</h3>
        <div class="group rows">${releases.map((row) => html`<${FeedCheckRow} key=${row.id} title=${row.title} checked=${row.checked}
          onChange=${() => toggle(row.id)} />`)}</div>`}
      <div class="page-change-result" aria-live="polite">
        ${result.hint && html`<p class="hint">${result.hint}</p>`}
        ${result.after && result.after.map((line) => html`<p key=${line}>${line}</p>`)}
        ${result.changes && html`<p>${result.changes}</p>`}
        ${result.keeps && html`<p class="hint">${result.keeps}</p>`}
      </div>
      <${MoveRefusal} disabled=${held} error=${error || previewError} feeds=${feeds} onAddHost=${onAddHost} onOpenChanges=${onOpenChanges} />
      <div class="actions"><button class="button" type="button" disabled=${held} onClick=${() => ref.current.close()}>${t('editor-cancel')}</button>
        <button class="button primary" type="button" disabled=${busy || !result.ready} onClick=${change}>${sheet.button}</button></div>
    </div></div>
  </dialog>
    ${making && html`<${AddFeedRowSheet} open=${ARTIST_PAGE_FORM} connectors=${connectors} feeds=${feeds} start=${{ role: sheet.role }}
      onAdded=${async (made) => {
        await onListChanged?.();
        setSelected(made.id);
        setQuery('');
        setMaking(false);
      }} onConnect=${onAddHost} onClose=${() => setMaking(false)} />`}`;
}

// The Add sheet signs or publishes pages (ADR 0254 items 18 to 21).
export function GatherPagesSheet({ page, role, feeds, prepare, onMoved, onMake, renderSearch, onAddHost, onOpenChanges, onClose, releases = false }) {
  const ref = useSheet(true);
  const [held, hold] = useHold(ref);
  const { busy, error, run, clear } = useAction();
  const [selected, setSelected] = useState(() => releases ? addReleasesSheet(feeds, page).selectedIds : []);
  const [text, setQuery] = useState('');
  const fields = useFieldList({ id: 'catalog-add-search', value: text, setValue: setQuery });
  const query = fields.query;
  // The releases also come from Music Index (ADR 0383 item 71). An empty text
  // sends no request.
  const search = useLookup(releases ? query : '', '/musicindex/search');
  const [picked, setPicked] = useState([]);
  const view = releases ? {
    ...addReleasesSheet(feeds, page, query, selected, { hits: search.feeds, picked, items: page.remote_items }),
    newLabel: t('editor-make-a-new-release'),
  } : gatherPagesModel(feeds, page, role, selected, query);
  const groups = releases ? view.groups.map((group) => ({ ...group,
    rows: group.rows.map((row) => ({ ...row, text: row.author })),
  })) : [{ title: t('editor-in-your-collection'), rows: view.rows.map((row) => ({ ...row,
    text: `${row.role} · ${t('editor-release-count', { count: row.releases })} · ${row.place}`,
  })) }];
  const selectedIds = view.selectedIds;
  // The error is about the earlier selection, so a change of the selection clears it.
  const toggle = (id) => {
    clear();
    setSelected((current) => (current.includes(id) ? current.filter((value) => value !== id) : [...current, id]));
  };
  const toggleHit = (guid, row) => {
    clear();
    setPicked((current) => toggleMusicIndexPick(current, row));
  };
  const move = () => run(() => hold(async () => {
    if (prepare) await prepare();
    const answer = releases ? await addReleasesToArtist(page.id, selectedIds, view.musicIndexRequest)
      : await api(`/feeds/${page.id}/gather`, { method: 'POST', body: { role, page_ids: selectedIds } });
    await onMoved(answer, selectedIds);
    if (ref.current) ref.current.close();
  }));
  return html`<dialog ref=${ref} class="sheet small search-sheet" aria-labelledby="gather-pages-title" onClose=${onClose}>
    <header><h2 id="gather-pages-title">${view.title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body"><div class="form">
      <div class="pinned-form"><${Field} id="catalog-add-search" label=${releases ? t('editor-name') : t('editor-search')} type="search" placeholder=${t('editor-name')} autofocus
        value=${text} ...${fields.input}>${fields.list}<//></div>
      ${groups.map((group, index) => html`<section class="page-section" aria-labelledby=${`catalog-add-collection-${index}`}>
        <h3 id=${`catalog-add-collection-${index}`} class="page-change-heading">${group.title}</h3>
        <div class="group rows">${group.rows.map((row) => html`<${FeedCheckRow} key=${row.id} title=${row.title}
          text=${row.text} checked=${row.checked} onChange=${() => toggle(row.id)} />`)}</div>
        ${!group.rows.length && html`<p class="empty">${releases ? t('editor-no-release-matches') : t('editor-no-other-page-of-your')}</p>`}
      </section>`)}
      <section class="page-section" aria-labelledby="catalog-add-index">
        <h3 id="catalog-add-index" class="page-change-heading">${t('editor-on-music-index')}</h3>
        ${releases ? html`${view.musicIndexHint && html`<p class="hint">${view.musicIndexHint}</p>`}
          <${SearchResults} query=${query} search=${{ ...search, rows: search.rows && [], feeds: view.musicIndex }}
            listOpen=${fields.open} emptyText=${t('editor-no-release-on-music-index')}
            selection=${{ label: t('editor-on-music-index'), selected: view.musicIndexSelected,
              toggle: toggleHit,
              lines: (row) => [row.host], tag: (row) => (row.listed ? t('editor-on-this-page') : null) }} />`
          : renderSearch(fields, () => ref.current?.open === true)}
      </section>
      <section class="page-section" aria-labelledby=${releases ? undefined : 'catalog-add-new'} aria-label=${releases ? t('editor-new') : undefined}>
        ${!releases && html`<h3 id="catalog-add-new" class="page-change-heading">${t('editor-new')}</h3>`}
        <button class="link-row add" type="button" disabled=${held || busy} onClick=${() => onMake(query.trim())}>${view.newLabel}</button>
      </section>
      <div aria-live="polite">
        ${view.note && html`<p class="hint">${view.note}</p>`}
        ${view.result && html`<p>${view.result}</p>${view.hint && html`<p class="hint">${view.hint}</p>`}`}
        ${view.ownerLine && html`<p>${view.ownerLine}</p>`}
      </div>
      ${releases ? html`<${ErrorNotice} error=${error} action=${t('editor-studio-could-not-add-the')} />`
        : html`<${MoveRefusal} disabled=${held} error=${error} feeds=${feeds} onAddHost=${onAddHost} onOpenChanges=${onOpenChanges} />`}
      <div class="actions"><button class="button" type="button" disabled=${held} onClick=${() => ref.current.close()}>${t('editor-cancel')}</button>
        <button class="button primary" type="button" disabled=${busy || !view.ready} onClick=${move}>${view.button}</button></div>
    </div></div>
  </dialog>`;
}

// The section "Artists and labels" of an album or a playlist: its publisher
// feeds, in the sequence of `podcast:publisher` (ADR 0303 item 9, ADR 0086
// item 4). Each link changes this draft and the draft of the other feed.
function ArtistsAndLabels({ feed, feeds, model, update, draft, go, onListChanged }) {
  const linkAction = useAction();
  // The feeds whose draft the last link change altered.
  const [changed, setChanged] = useState([]);
  const [chosen, setChosen] = useState('');
  // The publisher feeds of this release, in the sequence of
  // `podcast:publisher` (ADR 0303 item 9). The first one is the primary.
  const publishers = model.publisher ? model.publisher.remote_items : [];
  const rows = publishers.map((entry, index) => ({ index, entry, match: entryFeed(feeds, entry) }));
  const candidates = pageLinkCandidates(feeds, model);
  const twoDrafts = (action, call) => changeTwoDrafts(action, { feedId: feed.id, draft, onListChanged, setChanged, call });
  // Swap this publisher feed with the one above or below it. No other feed
  // changes (ADR 0303 item 9).
  const movePublisher = (index, by) => update((m) => set(m, 'publisher',
    set(m.publisher, 'remote_items', move(m.publisher.remote_items, index, by))));
  const removeRow = (row) => {
    if (!row.match) {
      // Studio keeps no link to a feed that is not in the collection. The
      // entry leaves this release only. Without entries, the element goes
      // (ADR 0303 item 13).
      update((m) => {
        const rest = m.publisher.remote_items.filter((_, i) => i !== row.index);
        return set(m, 'publisher', rest.length === 0 ? null : set(m.publisher, 'remote_items', rest));
      });
      return;
    }
    twoDrafts(linkAction, async () => (await api(`/feeds/${row.match.id}/links/${feed.id}`, { method: 'DELETE' })).changed);
  };
  const addPublisher = async () => {
    const done = await twoDrafts(linkAction, () => linkPublisherPage(chosen, feed.id));
    if (done) setChosen('');
  };
  return html`<section id="linked-artist-and-label-pages" class="page-section"><h2>${t('editor-linked-artist-and-label-pages')}</h2>
    <div class="group">
      <${ChangedNotices} changed=${changed} go=${go} onClose=${(id) => setChanged((list) => list.filter((c) => c.id !== id))} />
      ${rows.length === 0 && html`<p class="hint">${t('editor-not-linked-to-an-artist')}</p>`}
      ${rows.map((row) => html`<div class="release-row" key=${row.entry._cid}>
        <span class="title">${row.entry.title || row.entry.feed_url}</span>
        <span class="sub">${publisherLine(draft.linkRoleValues[row.entry.rel]?.label, row.match, row.index)}</span>
        <div class="actions">
          <button class="button destructive" type="button" disabled=${linkAction.busy}
            aria-label=${t('editor-remove-name', { name: row.entry.title || t('editor-this-feed') })} onClick=${() => removeRow(row)}>${t('editor-remove')}</button>
          <button class="button" type="button" disabled=${row.index === 0 || linkAction.busy}
            aria-label=${t('editor-move-up-name', { name: row.entry.title || t('editor-this-feed') })}
            onClick=${() => movePublisher(row.index, -1)}>${t('editor-move-up')}</button>
          <button class="button" type="button" disabled=${row.index === rows.length - 1 || linkAction.busy}
            aria-label=${t('editor-move-down-name', { name: row.entry.title || t('editor-this-feed') })}
            onClick=${() => movePublisher(row.index, 1)}>${t('editor-move-down')}</button>
        </div>
      </div>`)}
      ${!feed.host_deleted && candidates.length > 0 && html`<div class="field">
        <label for="album-publisher">${t('editor-link-to-an-artist-or')}</label>
        <div class="field-body">
          <select id="album-publisher" value=${chosen} onChange=${(e) => setChosen(e.target.value)}>
            <option value="">${t('editor-select-a-page')}</option>
            ${candidates.map((f) => html`<option value=${f.id}>${f.title || f.path || t('editor-untitled-feed')}</option>`)}
          </select>
        </div>
      </div>
      <div class="actions"><button class="button action" type="button" disabled=${!chosen || linkAction.busy}
        onClick=${addPublisher}>${t('editor-link-to-this-page')}</button></div>`}
      ${!feed.host_deleted && candidates.length === 0 && html`<p class="hint">${t('editor-studio-has-no-other-artist')}</p>`}
      <${ErrorNotice} error=${publisherError(linkAction.error, t('editor-open-that-feed-and-select'))} />
    </div>
  </section>`;
}

// The pages that a feed can link to: each publisher feed on a host that the
// feed has no link to. The section and Review use it (ADR 0218 item 3).
export function pageLinkCandidates(feeds, model) {
  const publisher = model?.publisher?.remote_items || [];
  const linkedIds = new Set(publisher.map((entry) => entryFeed(feeds || [], entry)?.id).filter(Boolean));
  return (feeds || []).filter((candidate) => candidate.connector_id && mediumOf(candidate) === 'publisher' && !linkedIds.has(candidate.id));
}

// Links a release to a page. It gives the feeds whose drafts changed.
async function linkPublisherPage(pageId, releaseId) {
  return (await api(`/feeds/${pageId}/links`, { method: 'POST', body: { release: releaseId } })).changed || [];
}

// The album page: the album fields, the album details and the tracks
// (task 014c step 3).
// The second line of a publisher row on the album page: the role, the link
// state and the primary mark (ADR 0303 items 6 and 9).
function publisherLine(label, match, index) {
  const parts = [label || t('editor-no-role')];
  if (!match) parts.push(t('editor-not-in-the-collection'));
  if (index === 0) parts.push(t('editor-primary'));
  return parts.join(' · ');
}

// The cover field of a channel (ADR 0060). It shows the cover of the model
// and keeps the form of the feed on a change. When the two cover tags have
// different addresses, it shows the second address with an action that
// puts one address in both. A write puts the field address in both
// (ADR 0060 item 8).
function CoverField({ id, model, update, bad }) {
  const conflict = coverConflict(model);
  const change = (address) => update((m) => ({ ...m, image: address ?? '' }));
  return html`<${PickedImageField} field="cover" subject=${model} apply=${change} id=${id} label=${t('editor-cover-image-address')}
          address=${['image', 'rss_image/url']} bad=${bad} value=${coverOf(model)} onChange=${change}>
          ${conflict && html`<div class="field-note">
            <span>${tNodes('editor-the-rss-image-tag', { address: (words) => html`<span class="mono" data-fit-allow-break>${words}</span>` }, { url: conflict })}</span>
            <button class="button action" type="button" onClick=${() => change(conflict)}>${t('editor-use-this-address')}</button>
          </div>`}
        <//>`;
}

// The row "Artwork" of a page. It opens the Artwork sheet (ADR 0070 item 9)
// and shows the image of the page (ADR 0147 item 2). When the image does not
// load, the tile shows the logo mark in `glow` (UI finding 117).
function ArtworkRow({ summary, image, onOpen, changed = false, glow = 'var(--c-feed)' }) {
  const { src } = useImage(image || null);
  const changedPlaces = useContext(ChangeContext).changedPlaces;
  const paths = ['image', 'rss_image/url', 'images'];
  const count = changeCountForPaths(paths, changedPlaces);
  return html`<div class=${changed ? 'changed-field' : undefined}><button class="link-row" type="button" onClick=${onOpen}>
      ${src ? html`<img class="row-preview" src=${src} alt="" />` : image && html`<span class="row-preview" aria-hidden="true"><span class="mark" style=${{ '--glow': glow }}></span></span>`}
      <span class="label">${t('editor-artwork')}${count > 0 && html` <${ChangedCount} paths=${paths} label=${t('editor-artwork')} />`}</span><span class="summary">${summary}</span>
      <span class="go" aria-hidden="true">›</span>
    </button></div>`;
}

// The channel fields that the album page and the playlist page share. The
// list `fields` gives the sequence of the page (ADR 0318). The language is
// on the page "Feed settings".
// The row "Nostr profile" of the album, the publisher feed and the playlist:
// the feed key, a `podcast:txt` with `purpose="npub"` (ADR 0074).
function FeedKeyRow({ feedId, model, update, bad }) {
  const { changedPlaces } = useContext(ChangeContext);
  const key = feedKey(model);
  const index = (model.txts || []).findIndex((txt) => txt.purpose === 'npub');
  const entry = index >= 0 ? model.txts[index] : null;
  const badPath = `txts/${index}/value`;
  const changedPath = entry ? `txts/${entry._cid}/value` : null;
  const changed = isChangedField(changedPath, changedPlaces);
  return html`<div class=${changed ? 'changed-field' : undefined}><${NostrRow} id="feed-nostr-profile" label=${t('editor-nostr-profile')} value=${key} feedId=${feedId}
    bad=${(bad || []).some((b) => b.field === badPath)}
    onSet=${(npub) => update((m) => withFeedKey(m, npub))} />
    ${changed && html`<${ChangedMark} path=${changedPath} label=${t('editor-nostr-profile')} target="feed-nostr-profile" />`}</div>`;
}

// The core supplies each credit and the publisher that follows (ADR 0065).
// **New Artist Page…** starts with the author of the release as its name, as a
// start value (finding 48 of docs/reviews/2026-11-23-ui-findings.md).
function ReleaseCreditFields({ feed, feeds, draft, model, update, go, onListChanged }) {
  const { connectors = [] } = useContext(PickerContext) || {};
  const { changedPlaces } = useContext(ChangeContext);
  const action = useAction();
  const [credits, setCredits] = useState(null);
  const [alias, setAlias] = useState('');
  const [aliasOpen, setAliasOpen] = useState(false);
  const [making, setMaking] = useState(null);
  const changing = useRef(false);
  const [readError, setReadError] = useState(null);
  const accept = (value) => {
    setCredits(value);
    setAlias(value.alias || '');
    if (value.alias !== null) setAliasOpen(true);
  };
  useEffect(() => {
    if (draft.status !== 'saved') return;
    let active = true;
    api(`/feeds/${feed.id}/credits`).then((value) => {
      if (active) { accept(value); setReadError(null); }
    }, (error) => { if (active) setReadError(error); });
    return () => { active = false; };
  }, [feed.id, draft.status, model.author, feeds]);
  // The load keeps the history. Each change is one step, and the Undo of one
  // step must not remove the earlier steps (UI finding 106, ADR 0227).
  const reload = async () => {
    await draft.load(true);
    await onListChanged();
  };
  const change = (suffix, method, body) => {
    if (changing.current) return;
    changing.current = true;
    return action.run(async () => {
      try {
        if (!(await draft.flush())) return;
        const answer = await api(`/feeds/${feed.id}/credits${suffix}`, { method, body });
        accept(answer.credits);
        await reload();
        // The change is a Catalog step. The Undo of the page puts it back,
        // because no notice shows (ADR 0290 items 7 and 9). A Catalog step
        // has no Redo.
        const step = answer.change_set?.catalog_step_ids.at(-1);
        if (step != null && !answer.nothing_changes && !answer.change_set.undo_closed) {
          draft.recordOperation({ undo: async () => {
            if (!(await draft.flush())) throw pageError(t('editor-studio-could-not-save-the'));
            await api('/catalog/undo', {
              method: 'POST', body: { change_set_id: answer.change_set_id, step },
            });
            await reload();
          } });
        }
      } finally { changing.current = false; }
    });
  };
  const select = (role, value) => {
    if (value.startsWith(NEW_PAGE_PREFIX)) { setMaking(role); return; }
    return change('', 'PUT', { role, page: value === '' ? null : Number(value) });
  };
  const made = async (page) => {
    const role = making;
    setMaking(null);
    await onListChanged();
    await select(role, String(page.id));
  };
  const editAlias = (value) => {
    setAlias(value || '');
    if (value) update((current) => set(current, 'author', value));
    else change('/alias/clear', 'POST');
  };
  const view = credits ? releaseCreditFields(credits, feeds) : null;
  return html`<${ErrorNotice} error=${readError || action.error} />
    ${!view && !readError && html`<p class="hint">${t('editor-loading-credits')}</p>`}
    ${view && view.menus.map((menu) => html`<${ChoiceSelect} key=${menu.role} id=${`release-${menu.role}`} label=${menu.changed ? html`${menu.label} <${ChangedCount} count=${1} label=${menu.label} />` : menu.label} changed=${menu.changed}
      value=${menu.value} options=${menu.options} placeholder=${menu.placeholder} placeholderDisabled=${true} hint=${menu.hint} hintAfter=${true}
      disabled=${action.busy || draft.status === 'loading' || !feed.connector_id || feed.host_deleted}
      onChange=${(value) => select(menu.role, value)}>
      ${menu.otherHint && html`<div class="hint">${menu.otherHint}
        <button class="button action" type="button" disabled=${action.busy || !feed.connector_id || feed.host_deleted}
          onClick=${() => change('/remove-others', 'POST', { role: menu.role })}>${t('editor-remove-the-others')}</button></div>`}
      ${menu.role === 'artist' && html`<details class="disclosure" open=${aliasOpen} onToggle=${(event) => setAliasOpen(event.currentTarget.open)}>
        <summary>${t('editor-release-alias')}</summary>
        <${TextField} id="release-alias" label=${t('editor-release-alias')} path="author" labelHidden=${true} value=${alias} hintAfter=${true} placeholder=${view.aliasPlaceholder}
          disabled=${action.busy || !feed.connector_id || feed.host_deleted} onChange=${editAlias} hint=${view.aliasHint} />
      </details>`}
      ${menu.role === 'hosting' && view.followLabel && html`<div class="actions"><button class="button action" type="button"
        disabled=${action.busy || view.followDisabled || !feed.connector_id || feed.host_deleted}
        onClick=${() => change('', 'PUT', { role: 'hosting', page: view.follows })}>${view.followLabel}</button></div>`}
    <//>`)}
    ${making && html`<${AddFeedRowSheet} open=${ARTIST_PAGE_FORM} connectors=${connectors} feeds=${feeds}
      start=${{ role: making, ...(making === 'artist' && model?.author ? { title: model.author } : {}) }}
      onAdded=${made} onConnect=${() => go({ name: 'hosts' })} onClose=${() => setMaking(null)} />`}`;
}

// Each release and track group has its own block (ADR 0314 item 1).
function GroupBlock({ group, children }) {
  return html`<section class="page-section"><h2>${group.heading}</h2>
    ${group.hint && html`<p class="hint">${group.hint}</p>`}
    <div class="group">${children}</div>
  </section>`;
}

function usePodcastChoices(enabled = true) {
  const [choices, setChoices] = useState(null);
  const { error, run, retry } = useAction();
  useEffect(() => {
    if (enabled) run(async () => setChoices(await api('/podcast-choices')));
  }, [enabled]);
  return { choices, error, retry };
}

function keptChoices(choices, value) {
  return value && !choices.some(([key]) => key === value)
    ? [...choices, [value, podcastChoiceLabel(choices, value)]]
    : choices;
}

function PodcastCategories({ categories, choices, onChange }) {
  const { changedPlaces } = useContext(ChangeContext);
  const [newEntry, setNewEntry] = useState(null);
  const [current, setCurrent] = useState(0);
  const entries = newEntry ? [...categories, newEntry] : categories;
  useEffect(() => {
    if (newEntry) document.getElementById(`category-${newEntry._cid}`)?.focus();
  }, [newEntry]);
  const options = choices?.categories.map(({ category }) => category) || [];

  return html`<div class="group rows podcast-categories">
    <h3 class="group-text">${t('editor-categories')} <${ChangedCount} path="categories" label=${t('editor-categories')} /></h3>
    ${!entries.length && html`<p class="hint group-text">${t('editor-add-a-category-hint')}</p>`}
    ${entries.map((entry, i) => {
      const adding = entry === newEntry;
      const id = `category-${entry._cid}`;
      const path = `categories/${entry._cid}`;
      const subcategory = entry.subcategory?.text;
      const subcategories = choices?.categories.find(({ category }) => category[0] === entry.text)?.subcategories || [];
      const name = podcastChoiceLabel(options, entry.text) || t('editor-select-a-category');
      const subName = podcastChoiceLabel(subcategories, subcategory);
      const edit = (value) => onChange(setAt(categories, i, value));
      const categoryPath = `${path}/text`;
      const subPaths = [`${path}/subcategory/text`, `${path}/subcategory`];
      const subPath = subPaths.find((field) => isChangedField(field, changedPlaces));
      return html`<${EntryRow} key=${entry._cid} group="podcast-categories" cid=${entry._cid}
        summary=${html`<span class="title">${name}</span>${subName && html`<span class="sub">${subName}</span>`}`}
        listIndex=${i} current=${Math.min(current, entries.length - 1)} setCurrent=${setCurrent}
        changedPath=${path} changedLabel=${t('editor-category')}>
        <${ChoiceSelect} id=${id} label=${t('editor-category')} value=${entry.text ?? ''} disabled=${!choices}
          placeholder=${entry.text ? null : t('editor-select-a-category')} placeholderDisabled
          options=${keptChoices(options, entry.text)} onChange=${(value) => {
            const selected = { ...entry, text: value, subcategory: null };
            if (adding) {
              setNewEntry(null);
              onChange([...categories, selected]);
            } else {
              edit(selected);
            }
          }}>
          ${isChangedField(categoryPath, changedPlaces) && html`<${ChangedMark} path=${categoryPath} label=${t('editor-category')} target=${id} />`}
        <//>
        <${ChoiceSelect} id=${`${id}-sub`} label=${t('editor-subcategory')} value=${subcategory ?? ''}
          placeholder=${t('editor-no-subcategory')} disabled=${!choices || (!subcategories.length && !entry.subcategory)}
          options=${keptChoices(subcategories, subcategory)}
          onChange=${(value) => edit(set(entry, 'subcategory', value ? { text: value } : null))}>
          ${subPath && html`<${ChangedMark} path=${subPath} label=${t('editor-subcategory')} target=${`${id}-sub`} />`}
        <//>
        ${adding
          ? html`<div class="actions"><button class="button" type="button" onClick=${() => setNewEntry(null)}>${t('editor-cancel')}</button></div>`
          : html`<${EntryActions} list=${categories} index=${i} name=${name} onChange=${onChange} />`}
      <//>`;
    })}
    <button class="link-row add" type="button" disabled=${!choices || Boolean(newEntry)}
      onClick=${() => { setCurrent(categories.length); setNewEntry(addOpen([], { text: null, subcategory: null })[0]); }}>
      <span class="num" aria-hidden="true">+</span><span class="title">${t('editor-add-a-category')}</span>
    </button>
  </div>`;
}

function PodcastShowType({ value, choices, onChange }) {
  const { changedPlaces } = useContext(ChangeContext);
  const shown = value ?? choices?.default_show_type ?? '';
  return html`<${ChoiceSelect} id="ch-episode-show-type" label=${t('editor-show-type')} value=${shown}
    options=${keptChoices(choices?.show_types || [], value)} disabled=${!choices} onChange=${onChange}>
    ${isChangedField('itunes_type', changedPlaces) && html`<${ChangedMark} path="itunes_type" label=${t('editor-show-type')} target="ch-episode-show-type" />`}
  <//>`;
}

function ChannelFields({ feedId, draft, model, update, bad, artistLabel, onArtwork, fields, groups, kindField = null, creditsField = null, podcastChoices = null }) {
  const proposalState = useContext(ProposalContext);
  const { changedPlaces } = useContext(ChangeContext);
  const field = (name) => (value, undoField) => update((m) => set(m, name, value), undoField);
  const shown = {
    title: () => html`<${TextField} id="ch-title" label=${t('editor-title')} path="title" value=${model.title} onChange=${field('title')} />`,
    kind: () => kindField,
    'release-credits': () => creditsField,
    author: () => html`<${TextField} id="ch-author" label=${artistLabel} path="author" hint=${isPodcast(model) ? undefined : t('editor-the-artist-name-that-podcast')} value=${model.author} onChange=${field('author')} />`,
    nostr: () => html`<${FeedKeyRow} feedId=${feedId} model=${model} update=${update} bad=${bad} />`,
    description: () => html`<${TextArea} id="ch-description" label=${t('editor-description')} path="description" value=${model.description} onChange=${field('description')} />`,
    artwork: () => {
      const changed = isChangedField('image', changedPlaces) || isChangedField('rss_image/url', changedPlaces)
        || isChangedEntry('images', changedPlaces) || isChangedList('images', changedPlaces);
      return html`<${ArtworkRow} summary=${artworkSummary(model, 'feed')} image=${artworkPreview(model, 'feed')} changed=${changed} onOpen=${() => onArtwork({ kind: 'feed' })} />`;
    },
    link: () => { const proposal = proposalAt('link', proposalState.proposals); return html`<${TextField} id="ch-link" label=${t('editor-website')} type="url" address="link" path="link" bad=${bad} value=${model.link} onChange=${field('link')}
      proposal=${proposal} onUseProposal=${() => proposalState.useProposal(proposal)} />`; },
    listing: () => html`<${ListingField} id="ch-listing" feedId=${feedId} draft=${draft} model=${model} />`,
    categories: () => html`<${PodcastCategories} categories=${model.categories || []} choices=${podcastChoices} onChange=${field('categories')} />`,
    'show-type': () => html`<${PodcastShowType} value=${model.itunes_type} choices=${podcastChoices} onChange=${field('itunes_type')} />`,
    explicit: () => html`<${ExplicitField} id="ch-explicit" model=${model} update=${update} />`,
  };
  if (groups) return groups.map((group) => html`<${GroupBlock} key=${group.id} group=${group}>
    ${group.fields.map((id) => shown[id]())}
  <//>`);
  return fields.map((id) => shown[id]());
}

// Show the sections of a page in the sequence of `list`. `shown` maps each
// section ID to a function that gives the section.
const showSections = (list, shown) => list.map((section) => shown[section.id](section));

// Show the fields or the rows of a section. `shown` maps each ID to a
// function that gives its markup.
const showEach = (ids, shown) => ids.map((id) => shown[id]());

// The explicit switch of a channel (ADR 0318 item 19, ADR 0065). The switch
// shows off when the feed has no `itunes:explicit`, and Studio sets no value
// until the user changes it. A change sends `true` or `false`. The core
// keeps the form of the feed at the draft save.
function ExplicitField({ id, model, update, path = 'explicit' }) {
  const { changedPlaces } = useContext(ChangeContext);
  const changed = isChangedField(path, changedPlaces);
  const explicit = isExplicit(model.explicit);
  return html`<div class=${`field${changed ? ' changed-field' : ''}`}>
      <label for=${id}>${t('editor-explicit')}</label>
      <div class="field-body">
        <label class="check"><input id=${id} type="checkbox" checked=${explicit}
          onChange=${(e) => update((m) => set(m, 'explicit', e.target.checked ? 'true' : 'false'))} /></label>
        <span class="hint">${t('editor-off-means-clean-studio-adds')}</span>
        ${changed && html`<${ChangedMark} path=${path} label=${t('editor-explicit')} target=${id} />`}
      </div>
    </div>`;
}

// The menu "Kind" of a release. A change saves at once and is not a part
// of the draft (ADR 0256 items 13 and 16).
// The change is one step of the history of the feed editor (ADR 0228 item 2).
function ReleaseKindField({ feed, draft, onListChanged }) {
  const action = useAction();
  // The core gives the kind of the tracks in the feed list (`kind_from_tracks`).
  // After a save that changes the count of the tracks, the list loads again,
  // so that the first option names the current tracks (UI finding 7 of
  // 2026-11-23). `asked` keeps one load for each count.
  const draftCount = draft.model ? draft.model.items.length : null;
  const asked = useRef(null);
  useEffect(() => {
    if (draft.status !== 'saved' || draftCount === null || draftCount === feed.track_count) return;
    if (asked.current === draftCount) return;
    asked.current = draftCount;
    onListChanged();
  }, [draft.status, draftCount, feed.track_count]);
  const save = (kind) => action.run(async () => {
    const before = feed.release_kind || null;
    const after = kind || null;
    const send = async (value) => {
      await api(`/feeds/${feed.id}/kind`, { method: 'PUT', body: { kind: value } });
      await onListChanged();
    };
    await send(after);
    draft.recordOperation({ undo: () => send(before), redo: () => send(after) });
  });
  // No wrapper: the menu is a direct row of the group, as each other field.
  return html`<${ChoiceSelect} id="release-kind" label=${t('editor-kind')} value=${feed.release_kind || ''}
      options=${releaseKindOptions(feed.kind_from_tracks, feed.track_count)} hint=${t('editor-saves-at-once-the-feed')} onChange=${save} />
    <${ErrorNotice} error=${action.error} />`;
}

// The page "Feed settings": the language, the owner, the keywords, the lock
// and the two editor fields (ADR 0318 items 18 to 22, ADR 0318 item 37). An empty field gives `null`, so that
// Studio writes no empty element. No field refuses a value that is not an
// email address. The core removes the space at the ends of each text.
// "Retire and remove" is the last section (ADR 0349 items 1 to 3).
function SettingsPage({ model, update, album, op3Tracks, feedId, bad, feed, draft, onRemoved, onListChanged }) {
  const { changedPlaces } = useContext(ChangeContext);
  const field = (name) => (value) => update((m) => set(m, name, value));
  const owner = model.owner || { name: null, email: null };
  const setOwner = (name, value) => update((m) => {
    const next = { ...(m.owner || { name: null, email: null }), [name]: value };
    return set(m, 'owner', next.name === null && next.email === null ? null : next);
  });
  const locked = model.locked;
  // The UI sends only the value of the switch. The core changes the
  // addresses (ADR 0076 item 12).
  const setOp3 = (on) => update((m) => set(m, 'op3', on));
  const kind = isPodcast(feed) ? 'episode' : 'track';
  const hint = op3Hint(op3Tracks, kind);
  const shown = {
    language: () => html`<section class="page-section"><h2>${t('editor-language')}</h2>
      <div class="group">
        <${TextField} id="ch-language" label=${t('editor-language')} path="language" hint=${t('editor-for-example-en-or-de')} value=${model.language} onChange=${field('language')} />
      </div>
    </section>`,
    owner: () => html`<section class="page-section"><h2>${t('editor-owner')}</h2>
      <div class="group">
        <${TextField} id="set-owner-name" label=${t('editor-owner-name')} path="owner/name" value=${owner.name} onChange=${(v) => setOwner('name', v)} />
        <${TextField} id="set-owner-email" label=${t('editor-owner-email')} path="owner/email" value=${owner.email} onChange=${(v) => setOwner('email', v)} />
      </div>
    </section>`,
    keywords: () => html`<section class="page-section"><h2>${t('editor-keywords')}</h2>
      <div class="group">
        <${TextField} id="set-keywords" label=${t('editor-keywords')} hint=${t('editor-words-that-apps-can-search')}
          path="keywords" value=${model.keywords} onChange=${field('keywords')} />
      </div>
    </section>`,
    locked: () => html`<section class="page-section"><h2>${t('editor-lock-against-import')}</h2>
      <div class="group">
        ${locked ? html`<p class="hint">${lockLine(locked)}</p>
          ${locked.owner && html`<p class="hint">${t('editor-lock-owner-email', { email: locked.owner })}</p>`}
          <div class="actions"><button class="button action" type="button"
            onClick=${() => field('locked')(null)}>${t('editor-remove-the-lock')}</button></div>`
          : html`<p class="hint">${t('editor-the-lock-is-removed-from')}
            <${ChangedMark} path="locked" label=${t('editor-lock-against-import')} /></p>`}
      </div>
    </section>`,
    op3: () => html`<section class="page-section"><h2>${t('editor-op3-statistics')}</h2>
      <div class="group">
        <div class=${changeCount('op3', changedPlaces) ? 'field changed-field' : 'field'}>
          <label for="set-op3">${t('editor-op3-statistics')} <${ChangedCount} path="op3" label=${t('editor-op3-statistics')} /></label>
          <div class="field-body">
            <label class="check"><input id="set-op3" type="checkbox" checked=${!!model.op3}
              onChange=${(e) => setOp3(e.target.checked)} /></label>
            <span class="hint">${t('editor-op3-counts-the-downloads-of', { kind })}</span>
            ${hint && html`<span class="hint" id="set-op3-count">${hint}</span>`}
            ${model.op3 && model.podcast_guid && html`<div class="actions"><a class="button action" href=${op3Page(model.podcast_guid)} target="_blank" rel="noopener">${t('editor-op3-statistics-2')}</a></div>`}
          </div>
        </div>
      </div>
    </section>`,
    editors: () => html`<section class="page-section"><h2>${t('editor-editors')}</h2>
      <div class="group">
        <${TextField} id="set-managing-editor" label=${t('editor-managing-editor')} path="managing_editor" value=${model.managing_editor} onChange=${field('managing_editor')} />
        <${TextField} id="set-web-master" label=${t('editor-webmaster')} path="web_master" value=${model.web_master} onChange=${field('web_master')} />
      </div>
    </section>`,
    podroll: () => html`<${RecommendedMusic} model=${model} update=${update} feedId=${feedId} feedGuid=${model.podcast_guid} />`,
    license: () => html`<section class="page-section"><${ChangedHeading} path="license" label=${t('editor-license')} />
      <div class="group"><${LicenseFields} license=${model.license} bad=${bad}
        onChange=${(license, undoField) => update((m) => set(m, 'license', license), undoField)} /></div>
    </section>`,
    retire: () => html`<${RetireAndRemove} feed=${feed} draft=${draft} onRemoved=${onRemoved} onListChanged=${onListChanged} />`,
  };
  return showSections(pageSequence('settings', { album, locked, changedPlaces }), shown);
}

// The listing control of a channel (ADR 0063, ADR 0065). One switch hides the
// feed from apps, or shows it again. A block for one platform is in
// "Advanced", which shows only when the feed has such a block. The core
// applies the rule: each change calls a core route and shows the new draft.
function ListingField({ id, feedId, draft, model }) {
  const action = useAction();
  const hidden = draft.hidden;
  const platforms = platformBlocks(model);
  const { changedPlaces } = useContext(ChangeContext);
  const change = (path, value) => action.run(async () => {
    await draft.changeSaved(() => api(`/feeds/${feedId}/listing${path}`, { method: 'POST', body: { hidden: value } }));
  });
  return html`<div class=${changeCount('itunes_block', changedPlaces) ? 'field changed-field' : 'field'}>
      <label for=${`${id}-hidden`}>${t('editor-hide-from-apps')} <${ChangedCount} path="itunes_block" label=${t('editor-hide-from-apps')} /></label>
      <div class="field-body">
        <label class="check"><input id=${`${id}-hidden`} type="checkbox" checked=${hidden} disabled=${action.busy}
          onChange=${(e) => change('', e.target.checked)} /></label>
        <span class="hint">${t('editor-apps-and-directories-do-not')}</span>
        ${action.error && html`<${ErrorNotice} error=${action.error} />`}
      </div>
    </div>
    ${platforms.length > 0 && html`<details class="disclosure">
      <summary class="link-row"><span class="label">${t('editor-advanced')} <${ChangedCount} path="blocks" label=${t('editor-advanced')} /></span>
        <span class="summary">${t('editor-rules-for-one-platform', { platforms: platforms.map((row) => row.id).join(', ') })}</span></summary>
      <div class="form">
        ${platforms.map((row) => html`<label class="check" key=${row.block._cid}>
          <input type="checkbox" checked=${row.hidden} disabled=${action.busy}
            onChange=${(e) => change(`/${encodeURIComponent(row.id)}`, e.target.checked)} />
          <span>${tNodes('editor-hide-from', { platform: (words) => html`<span class="mono" data-fit-allow-break>${words}</span>` }, { platform: row.id })}</span></label>`)}
      </div>
    </details>`}`;
}

function PodcastPage({ feed, model, update, bad, draft, onArtwork, go, onImporting }) {
  const proposalState = useContext(ProposalContext);
  const [query, setQuery] = useState('');
  const [expanded, setExpanded] = useState(false);
  const { choices, error, retry } = usePodcastChoices();
  const episodes = podcastEpisodes(model);
  const searchable = episodes.length > 20;
  const matches = searchable
    ? episodes.filter((episode) => episode.title.toLowerCase().includes(query.trim().toLowerCase()))
    : episodes;
  const shownEpisodes = expanded ? matches : matches.slice(0, 20);
  const shown = {
    channel: (section) => html`<section class="page-section"><h2>${t('editor-podcast')}</h2><div class="group">
      <${ErrorNotice} error=${error} action=${t('editor-podcast-choices-error')} onRetry=${retry} />
      <${ChannelFields} feedId=${feed.id} draft=${draft} model=${model} update=${update} bad=${bad}
        artistLabel=${t('editor-author')} onArtwork=${onArtwork} fields=${section.fields} podcastChoices=${choices} />
    </div></section>`,
    episodes: () => html`<section class="page-section"><h2>${t('editor-episodes')}</h2>
      <${RowList} className="group" selector=":scope > button.link-row:not(.add)">
        ${episodes.length === 0 && html`<p class="hint group-text">${t('editor-no-episodes-yet')}</p>`}
        <button class="link-row add" type="button" onClick=${() => onImporting(true)}>
          <span class="num" aria-hidden="true">+</span><span class="title">${t('editor-add-an-episode')}</span>
        </button>
        ${searchable && html`<div class="group-text"><${SearchField} label=${t('editor-search-episodes')} value=${query}
          onInput=${(event) => { setQuery(event.target.value); setExpanded(false); }} /></div>`}
        ${shownEpisodes.map((episode) => html`<button class="link-row" key=${episode.key} type="button"
          onClick=${() => go({ name: 'feed', id: feed.id, page: 'track', track: episode.key })}>
          <span class="text"><span class="title">${fromPeopleSummary(episode.title, proposalUnder(`items/${episode.cid}/`, proposalState.proposals))}</span>
            <span class="sub">${episode.date ? timeText(episode.date) : t('editor-no-date')}</span></span>
          <${ChangedCount} path=${`items/${episode.cid}`} label=${episode.title} />
          <span class="go" aria-hidden="true">›</span>
        </button>`)}
        ${matches.length === 0 && searchable && html`<p class="hint" role="status">${t('editor-no-episode-matches')}</p>`}
        ${!expanded && matches.length > shownEpisodes.length && html`<div class="actions"><button class="button" type="button"
          onClick=${() => setExpanded(true)}>${t('editor-show-more-episodes', { count: matches.length - shownEpisodes.length })}</button></div>`}
      <//>
    </section>`,
    feed: (section) => html`<section class="page-section"><h2>${t('editor-feed')}</h2><div class="group feed-group">
      <${ChannelFields} feedId=${feed.id} draft=${draft} model=${model} update=${update} bad=${bad} fields=${section.fields} />
      <${FeedFacts} feed=${feed} />
    </div></section>`,
  };
  return showSections(podcastSections(), shown);
}

function AlbumPage({ feed, feeds, model, update, bad, draft, go, onAdding, onImporting, onRemoved, onListChanged, onArtwork, release = false }) {
  const proposalState = useContext(ProposalContext);
  const openPage = (page) => go({ name: 'feed', id: feed.id, ...page });
  // No wrapper: each section is a direct row of .page, with the gap of
  // .page between sections (review of task 014c, defect 2).
  const shown = {
    // Only a flat album section keeps its heading and outer block (ADR 0314 items 2 and 5).
    album: (s) => {
      const fields = html`<${ChannelFields} feedId=${feed.id} draft=${draft} model=${model} update=${update} bad=${bad} artistLabel=${t('editor-artist')} onArtwork=${onArtwork} fields=${s.fields} groups=${s.groups}
          creditsField=${release ? html`<${ReleaseCreditFields} key=${feed.id} feed=${feed} feeds=${feeds} draft=${draft} model=${model} update=${update} go=${go} onListChanged=${onListChanged} />` : null}
          kindField=${release ? html`<${ReleaseKindField} feed=${feed} draft=${draft} onListChanged=${onListChanged} />` : null} />`;
      return release ? fields : html`<section class="page-section"><h2>${t('editor-album')}</h2>
        <div class="group">${fields}</div>
      </section>`;
    },
    publishers: () => html`<${ArtistsAndLabels} feed=${feed} feeds=${feeds} model=${model} update=${update} draft=${draft} go=${go} onListChanged=${onListChanged} />`,
    feed: (s) => html`<section class="page-section"><h2>${t('editor-feed')}</h2>
      <div class="group feed-group">
        <${ChannelFields} feedId=${feed.id} draft=${draft} model=${model} update=${update} bad=${bad} artistLabel=${t('editor-artist')} onArtwork=${onArtwork} fields=${s.fields} />
        ${showEach(s.rows, {
          facts: () => html`<${FeedFacts} feed=${feed} />`,
        })}
      </div>
    </section>`,
    tracks: () => html`<section class="page-section"><${ChangedHeading} path="items" label=${t('editor-tracks')} />
      <div class="group">
        <${AlbumTrackRows} update=${update} items=${model.items} cover=${coverOf(model)}
          onMove=${(from, to) => update((m) => set(m, 'items', moveTo(m.items, from, to)))}
          onOpen=${(track) => openPage({ page: 'track', track })}
          proposalState=${proposalState} changedPlaces=${draft.changedPlaces} />
        <button class="link-row add" type="button" onClick=${() => onImporting(true)}>
          <span class="num">+</span><span class="title">${t('editor-add-tracks', { kind: 'track' })}</span>
        </button>
      </div>
      <p class="note">${t('editor-studio-sets-the-track-numbers')}</p>
    </section>`,
  };
  return showSections(pageSequence('album', { release }), shown);
}

// The drag of a row among its slots (musicindex ADR 0080 R-LIST-2 and
// R-LIST-3, ADR 0296 items 6 and 28). The drag starts only from the handle,
// and `drop-before` or `drop-after` marks the place of the drop.
function useRowDrag({ slots, busy, onMove }) {
  const dragFrom = useRef(null);
  const [drag, setDrag] = useState(null);
  const endDrag = () => { dragFrom.current = null; setDrag(null); };
  const placeOf = (event, position) => {
    const box = event.currentTarget.getBoundingClientRect();
    return event.clientY < box.top + box.height / 2 ? position : position + 1;
  };
  const markOf = (position) => {
    if (!drag || drag.at === null) return '';
    if (drag.at === drag.from || drag.at === drag.from + 1) return '';
    if (drag.at === position) return ' drop-before';
    return drag.at === slots.length && position === slots.length - 1 ? ' drop-after' : '';
  };
  const dropTargets = (position) => ({
    onDragOver: (event) => {
      if (dragFrom.current === null) return;
      event.preventDefault();
      event.dataTransfer.dropEffect = 'move';
      const at = placeOf(event, position);
      if (!drag || drag.at !== at) setDrag({ from: dragFrom.current, at });
    },
    onDrop: (event) => {
      if (dragFrom.current === null) return;
      event.preventDefault();
      const from = dragFrom.current;
      const at = placeOf(event, position);
      endDrag();
      const to = at > from ? at - 1 : at;
      if (to !== from && !busy) onMove(slots, from, to);
    },
  });
  const dragHandle = (position, draggable, title) => ({
    draggable: draggable && !busy ? 'true' : undefined,
    title: draggable ? t('editor-drag', { title }) : undefined,
    onDragStart: (event) => {
      if (!draggable || busy) { event.preventDefault(); return; }
      event.stopPropagation();
      event.dataTransfer.effectAllowed = 'move';
      event.dataTransfer.setData('application/x-studio-release', String(position));
      dragFrom.current = position;
      setTimeout(() => { if (dragFrom.current === position) setDrag({ from: position, at: null }); }, 0);
    },
    onDragEnd: endDrag,
  });
  return { drag, endDrag, markOf, dropTargets, dragHandle };
}

function AlbumTrackRows({ items, cover, onMove, onOpen, proposalState, changedPlaces, update }) {
  const drag = useRowDrag({ slots: items.map((_, i) => i), busy: false, onMove: (_, from, to) => onMove(from, to) });
  const keys = trackKeys(items);
  return items.map((item, i) => html`<${AlbumTrackRow} key=${keys[i]} track=${keys[i]} item=${item} i=${i} count=${items.length}
    cover=${cover} onMove=${onMove} onOpen=${onOpen} proposalState=${proposalState}
    changedPlaces=${changedPlaces} update=${update} drag=${drag} />`);
}

function AlbumTrackRow({ track, item, i, count, cover, onMove, onOpen, proposalState, changedPlaces, update, drag }) {
  const editItem = (edit) => update((model) => set(model, 'items', model.items.map((entry) => entry._cid === item._cid ? edit(entry) : entry)));
  const pick = useFilePick('track-audio', item,
    (_address, facts, source) => editItem((entry) => withNewAudio(entry, facts, needsMetadataRead(source))),
    (duration) => editItem((entry) => set(entry, 'duration_seconds', duration)));
  const art = trackArt(item, cover);
  const moves = trackMenu(i, count);
  // The core sets the track number (ADR 0081 item 7). A feed with no number
  // shows the place of the row, as the Catalog panel does.
  const number = item.episode || item.itunes_episode || String(i + 1);
  const title = item.title || t('editor-untitled-track', { kind: 'track' });
  const duration = item.duration_seconds != null ? durationText(item.duration_seconds) : item.duration;
  const notice = pick.metadataFailed && item.duration_seconds == null
    ? trackAudioNotice(item.enclosure, { failed: true })
    : null;
  return html`<div class=${`track-row${notice ? ' track-row-with-status' : ''}${drag.drag && drag.drag.from === i ? ' dragging' : ''}${drag.markOf(i)}`} ...${drag.dropTargets(i)}>
    <span class="drag-handle" aria-hidden="true" ...${drag.dragHandle(i, true, title)}><${Icon} name="grip" /></span>
    <span class="track-number">${number}</span>
    <${ImageThumb} url=${art.url} glow="var(--c-track)" className=${`releases-cover track-art${art.fallback ? ' track-art-fallback' : ''}`} always />
    <button class="link-row track-open" type="button" onClick=${() => onOpen(track)}>
      <span class="title">${fromPeopleSummary(title, proposalUnder(`items/${item._cid}/`, proposalState.proposals))}</span>
      ${isChangedEntry(`items/${item._cid}`, changedPlaces) && html`<${ChangedCount} path=${`items/${item._cid}`} label=${title} />`}
      ${duration && html`<span class="dur">${duration}</span>`}<span class="go" aria-hidden="true">›</span>
    </button>
    <${MenuControl} row=${true} Icon=${Icon} buttonLabel=${t('editor-more')} accessibleName=${t('editor-more-for', { title })} menuLabel=${t('editor-more-for', { title })}
      items=${moves.map((entry) => entry.id === 'replace-audio' ? { ...entry, disabled: pick.busy } : entry)} onSelect=${(entry) => {
        if (entry.id === 'replace-audio') { pick.openSheet(); return; }
        const move = moves.find((row) => row.id === entry.id);
        if (move) onMove(i, move.to);
      }} />
    <${FilePicker} pick=${pick} id=${`row-${item._cid}`} />
    ${pick.metadataFor && html`<div hidden><${AudioPlayer} id=${`track-row-${item._cid}`} url=${pick.metadataFor} pick=${pick} /></div>`}
    ${notice && html`<p class="hint track-row-status" role="status">${notice}</p>`}
    ${pick.errorText && html`<span class="field-error" role="alert">${pick.errorText}</span>`}
  </div>`;
}

// The playlist page (ADR 0053 item 4): the channel fields and the feed facts.
function PlaylistPage({ feed, feeds, draft, model, update, bad, go, onRemoved, onListChanged, onArtwork }) {
  const shown = {
    publishers: () => html`<${ArtistsAndLabels} feed=${feed} feeds=${feeds} model=${model} update=${update} draft=${draft} go=${go} onListChanged=${onListChanged} />`,
    channel: (s) => html`<section class="page-section"><h2>${t('editor-playlist')}</h2>
      <div class="group">
        <${ChannelFields} feedId=${feed.id} draft=${draft} model=${model} update=${update} bad=${bad} artistLabel=${t('editor-author')} onArtwork=${onArtwork} fields=${s.fields} />
      </div>
    </section>`,
    feed: (s) => html`<section class="page-section"><h2>${t('editor-feed')}</h2>
      <div class="group feed-group">
        <${ChannelFields} feedId=${feed.id} draft=${draft} model=${model} update=${update} bad=${bad} artistLabel=${t('editor-author')} onArtwork=${onArtwork} fields=${s.fields} />
        ${showEach(s.rows, {
          facts: () => html`<${FeedFacts} feed=${feed} />`,
        })}
      </div>
    </section>`,
  };
  return showSections(pageSequence('playlist'), shown);
}

// The Tracks page of a playlist: one row for each remote item, with the
// buttons to move it and to remove it, then "Add a track" (ADR 0053 item 4).
function PlaylistTracksPage({ feed, model, update }) {
  const [picking, setPicking] = useState(false);
  const items = model.remote_items || [];
  // Each change applies to the current model, as `update` gives it.
  const change = (step) => update((m) => set(m, 'remote_items', step(m.remote_items || [])));
  return html`<section class="page-section"><h2>${t('editor-tracks')}</h2>
      <p class="hint" role="status">${tracksSummary(items)}</p>
      <div class="group">
        ${items.map((item, i) => {
          const row = trackRow(item);
          return html`<div class="release-row" key=${item._cid}>
            <div class="order-line">
              <${PositionSelect} id=${`playlist-position-${i}`} index=${i} count=${items.length} name=${row.title}
                onMove=${(to) => change((list) => moveTo(list, i, to))} />
              <span class="title">${row.title}</span>
            </div>
            <span class="sub mono" data-fit-allow-break>${row.sub}</span>
            <div class="actions">
              <button class="button destructive" type="button"
                aria-label=${t('editor-remove-name', { name: row.title })} onClick=${() => change((list) => removeTrack(list, i))}>${t('editor-remove')}</button>
            </div>
          </div>`;
        })}
        <div class="actions"><button class="button action" type="button" onClick=${() => setPicking(true)}>${t('editor-find-tracks-to-add')}</button></div>
      </div>
      <${PlaylistPickerSheet} feedId=${feed.id} open=${picking} remoteItems=${items}
        onClose=${() => setPicking(false)} onAdd=${(pick) => change((list) => addTrack(list, withCids([remoteItemFromPick(pick)])[0]))} />
    </section>`;
}

// One track row of the picker: the title and "Add", or "In the playlist".
function PickerTrack({ pick, remoteItems, onAdd }) {
  const taken = hasTrack(remoteItems, pick);
  return html`<div class="link-row playlist-pick">
    <span class="text"><span class="label">${pick.title || t('editor-untitled-track', { kind: 'track' })}</span></span>
    ${taken
      ? html`<span class="summary">${t('editor-in-the-playlist')}</span>`
      : html`<button class="button action" type="button" aria-label=${t('editor-add-name', { name: pick.title || t('editor-this-track') })}
          onClick=${() => onAdd(pick)}>${t('editor-add')}</button>`}
  </div>`;
}

// The picker sheet of a playlist (ADR 0053 item 4): a search of musicindex
// and the releases of the collection. "Add" keeps the sheet open.
function PlaylistPickerSheet({ open, remoteItems, onAdd, onClose, wholeFeeds = false, feedId, feedGuid }) {
  const ref = useSheet(open);
  const [tab, setTab] = useState('index');
  const [query, setQuery] = useState('');
  const [hits, setHits] = useState(null);
  const [searchedFor, setSearchedFor] = useState(null);
  const fields = useFieldList({ id: 'playlist-search', value: query, setValue: setQuery });
  const [note, setNote] = useState(null);
  const [opened, setOpened] = useState(null);
  const [mine, setMine] = useState(null);
  const search = useAction();
  const load = useAction();
  const own = useAction();
  useEffect(() => {
    if (!open) return;
    setTab('index');
    setQuery('');
    setHits(null);
    setNote(null);
    setOpened(null);
    setMine(null);
  }, [open]);
  useEffect(() => {
    if (open && tab === 'mine' && mine === null) own.run(async () => setMine(await api(wholeFeeds ? '/feeds' : '/playlist/tracks')));
  }, [open, tab]);
  const runSearch = (event) => {
    event.preventDefault();
    const submitted = fields.submission;
    if (!submitted) return;
    search.run(async () => {
      setOpened(null);
      setHits(null);
      setNote(null);
      const found = await api(`/search?q=${encodeURIComponent(submitted)}`);
      setHits(found.feeds);
      setSearchedFor(submitted);
      setNote(found.note);
    });
  };
  const openFeed = (guid) => {
    if (opened && opened.guid === guid) { setOpened(null); return; }
    load.run(async () => setOpened({ guid, ...(await api(`/musicindex/feeds/${encodeURIComponent(guid)}/tracks`)) }));
  };
  const excluded = (pick) => pick.id === feedId || (feedGuid && pick.feed_guid === feedGuid);
  // The tracks of the collection, grouped by the title of their feed.
  const groups = [];
  for (const track of wholeFeeds ? [] : mine || []) {
    const title = track.feed_title || t('editor-untitled-feed');
    let group = groups.find((g) => g.key === track.feed_guid);
    if (!group) { group = { key: track.feed_guid, title, tracks: [] }; groups.push(group); }
    group.tracks.push({ feed_guid: track.feed_guid, item_guid: track.item_guid, feed_url: track.feed_url, title: track.title });
  }
  // The feeds of the collection in one group (ADR 0268 item 8).
  const ownFeeds = wholeFeeds ? (mine || []).map(pickFromCollectionFeed).filter((pick) => pick && !excluded(pick)) : [];
  const markOf = (pick) => recommendedMark(remoteItems, pick);
  const feedRow = (pick) => {
    const mark = markOf(pick);
    return html`<div class="link-row playlist-pick" key=${pick.feed_guid}>
      <span class="text"><span class="label" data-fit-allow-break=${!pick.title || undefined}>${pick.title || pick.feed_url || pick.feed_guid}</span></span>
      ${mark ? html`<span class="summary">${mark}</span>` : html`<button class="button action" type="button" aria-label=${t('editor-add-name', { name: pick.title || t('editor-this-feed') })} onClick=${() => onAdd(pick)}>${t('editor-add')}</button>`}
    </div>`;
  };
  return html`<dialog ref=${ref} class="sheet search-sheet" aria-labelledby="playlist-picker-title" onClose=${onClose}>
    <header>
      <h2 id="playlist-picker-title">${wholeFeeds ? t('editor-find-music-to-recommend') : t('editor-find-tracks-to-add-2')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body">
      <div class="segmented playlist-tabs" role="group" aria-label=${t('editor-where-the-tracks-come-from')} onKeyDown=${onSegmentKey}>
        <button class="segment" type="button" aria-pressed=${tab === 'index'} tabIndex=${tab === 'index' ? 0 : -1} onClick=${() => setTab('index')}>${t('editor-search-music-index')}</button>
        <button class="segment" type="button" aria-pressed=${tab === 'mine'} tabIndex=${tab === 'mine' ? 0 : -1} onClick=${() => setTab('mine')}>${t('editor-my-releases')}</button>
      </div>
      ${tab === 'index' && html`<section class="page-section pinned-form">
        <form class="form" onSubmit=${runSearch} role="search">
          <div class="field">
            <label for="playlist-search">${t('editor-search-music-index')}</label>
            <div class="inline">
              <${SearchInput} id="playlist-search" value=${query} placeholder=${t('editor-artist-or-feed-name')}
                ...${fields.input} />
              <${SubmitButton} busy=${search.busy} off=${!fields.submission} className="button">
                ${search.busy ? t('editor-searching') : t('editor-search')}<//>
            </div>
            ${fields.list}
          </div>
        </form></section>
      <section class="page-section">
        <${ErrorNotice} error=${load.error} />
        <${SearchResults} query=${query} listOpen=${fields.open}
            search=${{ rows: [], feeds: (hits || []).filter((h) => !excluded(h)), note, error: search.error,
              searched: hits?.length === 0, searchedFor }}
            onPick=${(h) => wholeFeeds
              ? onAdd({ feed_guid: h.feed_guid, feed_url: h.feed_url, title: h.title })
              : openFeed(h.feed_guid)}
            markOf=${wholeFeeds ? markOf : undefined}
            feedDisabled=${wholeFeeds ? (h) => Boolean(markOf(h)) : undefined}
            renderFeed=${wholeFeeds ? null : (h) => html`<div key=${h.feed_guid}>
            <button class="link-row playlist-feed" type="button" disabled=${load.busy} aria-expanded=${opened && opened.guid === h.feed_guid ? 'true' : 'false'}
              onClick=${() => openFeed(h.feed_guid)}>
              <${PersonArt} person=${{ img: h.image_url, name: h.title || '' }} />
              <span class="text"><span class="label" data-fit-allow-break=${!h.title || undefined}>${h.title || h.feed_guid}</span><span class="summary">${h.artist || ''}</span></span>
              <span class=${opened && opened.guid === h.feed_guid ? 'go open' : 'go'} aria-hidden="true">›</span>
            </button>
            ${!wholeFeeds && opened && opened.guid === h.feed_guid && html`<div>
              ${opened.tracks.length === 0 && html`<p class="hint group-text">${t('editor-this-feed-has-no-tracks')}</p>`}
              ${opened.tracks.map((found) => html`<${PickerTrack} key=${found.track_guid} pick=${pickFromIndex(opened, found)}
                remoteItems=${remoteItems} onAdd=${onAdd} />`)}
            </div>`}
          </div>`} />
      </section>`}
      ${tab === 'mine' && html`<section class="page-section">
        <${ErrorNotice} error=${own.error} />
        ${mine === null && !own.error && html`<p class="hint" role="status">${t('editor-loading-your-releases')}</p>`}
        ${mine && mine.length === 0 && html`<p class="hint">${wholeFeeds ? t('editor-your-collection-has-no-feeds') : t('editor-your-collection-has-no-release')}</p>`}
        ${wholeFeeds && mine && mine.length > 0 && ownFeeds.length === 0 && html`<p class="hint">${t('editor-your-collection-has-no-other')}</p>`}
        ${ownFeeds.length > 0 && html`<div class="group rows">${ownFeeds.map(feedRow)}</div>`}
        ${groups.map((g) => html`<div class="group rows" key=${g.key}>
          <h3 class="pick-head">${g.title}</h3>
          ${g.tracks.map((pick) => html`<${PickerTrack} key=${pick.item_guid} pick=${pick} remoteItems=${remoteItems} onAdd=${onAdd} />`)}
        </div>`)}
      </section>`}
    </div>
    <footer class="pick-footer">
      <div class="pick-footer-row"><span class="spacer"></span>
        <button class="button primary" type="button" onClick=${() => ref.current.close()}>${t('editor-done')}</button></div>
    </footer>
  </dialog>`;
}

// ---- The artwork list (ADR 0318 items 25 to 27) ----

const BLANK_IMAGE = { href: '', alt: null, aspect_ratio: null, width: null, height: null, media_type: null, purpose: null };

// The facts of the image at an address (ADR 0318 items 25 to 27, ADR 0109).
// The browser reads the size of the image from its host. The core reads the
// type of the response (item 7 of the ADR). A held file comes through
// Studio. A failure gives `null`.
async function readImageFacts(url) {
  try {
    const source = mediaSource(url, await heldFilesNow());
    let src;
    let type = null;
    if (source.kind === 'held') {
      const blob = await api(`/images?file=${source.file}`, { raw: true });
      type = blob.type;
      src = await new Promise((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = () => resolve(reader.result);
        reader.onerror = reject;
        reader.readAsDataURL(blob);
      });
    } else if (source.kind === 'direct') {
      src = source.src;
      const facts = await api('/media/facts', { method: 'POST', body: { url: source.src } }).catch(() => null);
      type = facts && facts.media_type;
    } else {
      return null;
    }
    const size = await new Promise((resolve, reject) => {
      const image = new Image();
      image.onload = () => resolve({ width: image.naturalWidth, height: image.naturalHeight });
      image.onerror = reject;
      image.src = src;
    });
    if (!(size.width > 0 && size.height > 0)) return null;
    return imageFacts(size.width, size.height, type);
  } catch (_) {
    return null;
  }
}

// One image of an artwork list. `edit(change)` changes the image list of the
// parent, also after a long load. `address` is the model path of the entry.
function ArtworkEntry({ id, track, list, index, onChange, edit, bad, address, changedPath = null }) {
  const image = list[index];
  const same = (x) => x._cid === image._cid;
  const change = (name) => (value) => edit((all) => all.map((x) => (same(x) ? set(x, name, value) : x)));
  const apply = (href) => change('href')(href);
  // The facts fill only after a new address. An entry that Studio read from
  // the feed keeps its values.
  const handled = useRef(image.href);
  const [unreadable, setUnreadable] = useState(false);
  useEffect(() => {
    const href = image.href;
    if (href === handled.current) return undefined;
    if (!href) {
      handled.current = href;
      setUnreadable(false);
      return undefined;
    }
    let current = true;
    // The wait lets the user finish a typed address.
    const timer = setTimeout(async () => {
      handled.current = href;
      const facts = await readImageFacts(href);
      if (!current) return;
      setUnreadable(facts === null);
      // A fact with no value does not change the value of the entry.
      const found = facts && Object.fromEntries(Object.entries(facts).filter(([, v]) => v !== null));
      if (found) edit((all) => all.map((x) => (same(x) && x.href === href ? { ...x, ...found } : x)));
    }, 400);
    return () => { current = false; clearTimeout(timer); };
  }, [image.href]);
  // The purpose shows as RSS tokens in code form, also in the summary line
  // (musicindex ADR 0102 R-WORD-4 item 6).
  const tokens = purposeTokens(image.purpose);
  const unknown = tokens.filter((token) => !PURPOSES.includes(token));
  const size = image.width && image.height ? `${image.width} × ${image.height}` : '';
  const summary = html`<span class="title">${tokens.length > 0 ? html`<code>${tokens.join(' ')}</code>` : t('editor-no-purpose')}</span>
    <span class="sub">${size}</span>`;
  return html`<${EntryRow} group=${`${id}-images`} cid=${image._cid} summary=${summary} changedPath=${changedPath && `${changedPath}/${image._cid}`}>
    <${PickedImageField} field="artwork" subject=${image} track=${track} apply=${apply} id=${`${id}-href`} label=${t('editor-image-address')}
      address=${`${address}/href`} path=${changedPath && `${changedPath}/${image._cid}/href`} bad=${bad} value=${image.href} onChange=${change('href')} glow="var(--c-feed)">
      ${unreadable && html`<span class="hint">${t('editor-studio-cannot-read-this-image')}</span>`}
    <//>
    <${TextField} id=${`${id}-alt`} label=${t('editor-description')} path=${changedPath && `${changedPath}/${image._cid}/alt`} hint=${t('editor-a-short-text-for-people')} value=${image.alt} onChange=${change('alt')} />
    <div class="field">
      <label for=${`${id}-purpose-${PURPOSES[0]}`}>${t('editor-purpose')}</label>
      <div class="field-body">
        ${PURPOSES.map((token) => html`<label class="check"><input id=${`${id}-purpose-${token}`} type="checkbox" checked=${tokens.includes(token)}
          onChange=${(e) => change('purpose')(withPurpose(image.purpose, token, e.target.checked))} /><code>${token}</code></label>`)}
        ${unknown.length > 0 && html`<p class="hint">${tNodes('editor-other-purpose-in-the-feed', { code: (words) => html`<code>${words}</code>` }, { tokens: unknown.join(' ') })}</p>`}
      </div>
    </div>
    <div class="grid2">
      <${TextField} id=${`${id}-width`} label=${t('editor-width')} inputmode="numeric" value=${image.width} onChange=${change('width')} />
      <${TextField} id=${`${id}-height`} label=${t('editor-height')} inputmode="numeric" value=${image.height} onChange=${change('height')} />
      <${TextField} id=${`${id}-ratio`} label=${t('editor-ratio')} value=${image.aspect_ratio} onChange=${change('aspect_ratio')} />
      <${TextField} id=${`${id}-type`} label=${t('editor-type')} hint=${t('editor-for-example-image-png')} value=${image.media_type} onChange=${change('media_type')} />
    </div>
    <${EntryActions} list=${list} index=${index} name=${t('editor-this-image')} onChange=${onChange} />
  <//>`;
}

// The `podcast:image` entries of one parent, the album or a track. `edit`
// changes the image list of the parent. `path` is the model path of the list.
function ArtworkList({ id, track, images, edit, bad, path, changedPath = path }) {
  return html`${images.length === 0 && html`<p class="hint">${t('editor-no-more-images-yet')}</p>`}
    ${images.map((entry, i) => html`<${ArtworkEntry} track=${track} key=${entry._cid} id=${`${id}-image-${entry._cid}`} list=${images} index=${i}
      onChange=${(list) => edit(() => list)} edit=${edit} bad=${bad} address=${`${path}/${i}`} changedPath=${changedPath} />`)}
    <button class="link-row add" type="button" onClick=${() => edit((list) => addOpen(list, BLANK_IMAGE))}>
      <span class="num">+</span><span class="title">${t('editor-add-an-image')}</span>
    </button>`;
}

// The Artwork sheet of a feed or a track (ADR 0070 items 5 to 7). It holds
// the image field, the note about the RSS image, the button "Use the Album
// Cover" and the list "More artwork". Each change goes into the draft at
// once, as a change of a field on a page. `artwork` is `{ kind: 'feed' }` or
// `{ kind: 'track', key }`. `trackIndex` is the index of the track, or -1.
// A playlist and a publisher feed have no list of other images.
function ArtworkSheet({ feed, model, update, bad, artwork, trackIndex, onClose }) {
  const ref = useSheet(true);
  const kind = isPodcast(feed) ? 'episode' : 'track';
  const isTrackSheet = artwork.kind === 'track';
  const item = isTrackSheet ? model.items[trackIndex] : null;
  const path = `items/${trackIndex}/`;
  const editItem = (edit) => update((m) => set(m, 'items', m.items.map((i) => (i._cid === item._cid ? edit(i) : i))));
  const title = isTrackSheet ? item.title || t('editor-untitled-track', { kind }) : model.title || feed.title || t('editor-untitled-feed');
  const hasList = isTrackSheet || (!isPublisher(feed) && !isPlaylist(feed));
  const preview = isTrackSheet ? item.image || coverOf(model) : coverOf(model);
  return html`<dialog ref=${ref} class="sheet" aria-labelledby="artwork-title" onClose=${onClose}>
    <header>
      <h2 id="artwork-title">${t('editor-artwork')} · ${title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body">
      <${ImageThumb} url=${preview} glow=${isTrackSheet ? 'var(--c-track)' : 'var(--c-feed)'} className="artwork-preview" always />
      ${isTrackSheet && !item.image && html`<p class="hint">${t('editor-uses-the-release-cover', { kind })}</p>`}
      <div class="group rows">
        ${isTrackSheet
          ? html`<${PickedImageField} field="track-image" subject=${item} apply=${(address) => editItem((i) => set(i, 'image', address))}
              id="artwork-image" label=${t('editor-track-image-address', { kind })} address=${`${path}image`} bad=${bad} value=${item.image}
              onChange=${(address) => editItem((i) => set(i, 'image', address))} glow="var(--c-track)" />`
          : html`<${CoverField} id="artwork-image" model=${model} update=${update} bad=${bad} />`}
      </div>
      ${isTrackSheet && item.image && html`<div class="actions">
        <button class="button" type="button" onClick=${() => editItem((i) => set(i, 'image', null))}>${t('editor-use-the-release-cover', { kind })}</button>
      </div>`}
      ${hasList && html`<section class="page-section"><h2>${t('editor-more-artwork')}</h2>
        <div class="group rows">${isTrackSheet
          ? html`<${ArtworkList} track=${item} id="artwork-track" images=${item.images} bad=${bad} path=${`${path}images`} changedPath=${`items/${item._cid}/images`}
              edit=${(change) => editItem((i) => set(i, 'images', change(i.images)))} />`
          : html`<${ArtworkList} id="artwork-album" images=${model.images} bad=${bad} path="images"
              edit=${(change) => update((m) => set(m, 'images', change(m.images)))} />`}
        </div>
      </section>`}
    </div>
    <footer>
      <button class="button primary" type="button" onClick=${() => ref.current.close()}>${t('editor-done')}</button>
    </footer>
  </dialog>`;
}

// The Credits page has the People section (ADR 0306 item 4).
function CreditsPage({ model, update, bad }) {
  return html`<section class="page-section"><${ChangedHeading} path="persons" label=${t('editor-people')} />
      <div class="group"><${Persons} prefix="ch" persons=${model.persons} bad=${bad}
        onChange=${(persons, undoField) => update((m) => set(m, 'persons', persons), undoField)} /></div>
    </section>`;
}

// The section "Recommended music": the podcast:podroll of the channel
// (ADR 0268 items 5 to 12). An entry is not edited as text.
function RecommendedMusic({ model, update, feedId, feedGuid }) {
  const [picking, setPicking] = useState(false);
  const entries = model.podroll?.remote_items || [];
  const change = (next) => update((m) => set(m, 'podroll', next ? { ...(m.podroll || {}), remote_items: next } : null));
  return html`<section class="page-section"><h2>${t('editor-recommended-music')}</h2><div class="group">
    ${entries.map((entry, i) => {
      const row = recommendedRow(entry);
      return html`<div class="release-row" key=${entry._cid || entry.feed_guid}>
        <div class="order-line"><${PositionSelect} id=${`podroll-position-${i}`} index=${i} count=${entries.length} name=${row.title}
          onMove=${(to) => change(moveTo(entries, i, to))} /><span class="title">${!entry.title && entry.feed_url ? breakableText(row.title, true) : row.title}</span></div>
        ${row.typeLabel && html`<span class="sub">${row.typeLabel}</span>`}
        <div class="actions"><button class="button destructive" type="button" aria-label=${t('editor-remove-name', { name: row.title })}
          onClick=${() => change(removeRecommended(entries, i))}>${t('editor-remove')}</button></div>
      </div>`;
    })}
    <button class="link-row add" type="button" onClick=${() => setPicking(true)}><span class="num">+</span><span class="title">${t('editor-find-music-to-recommend-2')}</span></button>
  </div><${PlaylistPickerSheet} open=${picking} wholeFeeds=${true} feedId=${feedId} feedGuid=${feedGuid} remoteItems=${entries}
    onClose=${() => setPicking(false)} onAdd=${(pick) => change(addRecommended(entries, withCids([remoteFeedFromPick(pick)])[0]))} />
  </section>`;
}

// The Payments page has payments and Support links (ADR 0306 item 3).
// The page is at most 560 px wide (ADR 0318 item 15).
function RecipientsPage({ model, update, bad, openAdd, onAddOpened, wrongAddresses, kind }) {
  return html`<div class="value-routes"><p class="hint">${t('editor-podcast-apps-send-the-payments')}</p><${AlbumPayments} kind=${kind} model=${model} update=${update} openAdd=${openAdd} onAddOpened=${onAddOpened} wrongAddresses=${wrongAddresses} />
    <section class="page-section"><${ChangedHeading} path="fundings" label=${t('editor-support-links')} />
      <div class="group"><${Fundings} fundings=${model.fundings} bad=${bad}
        onChange=${(fundings, undoField) => update((m) => set(m, 'fundings', fundings), undoField)} /></div>
    </section>
  </div>`;
}

// The media types of a lyrics file. A feed can have another value, and the
// menu then offers it too.
const LYRICS_TYPES = ['text/plain', 'text/html', 'text/vtt', 'application/json', 'application/srt'];

// The file name of an address, for the summary line. This is a display value.
const addressName = (url) => (url || '').split(/[?#]/)[0].split('/').filter(Boolean).pop() || '';

// One lyrics file of a track. `onChange` sets the list. `edit(change)` changes the transcript list of
// the item, also after a long upload. `address` is the model path of the entry.
function LyricsEntry({ id, kind, track, list, index, onChange, edit, bad, address, changedPath = null }) {
  const { changedPlaces } = useContext(ChangeContext);
  const lyrics = list[index];
  const same = (x) => x._cid === lyrics._cid;
  const change = (name) => (value, undoField) => edit((list) => list.map((x) => (same(x) ? set(x, name, value) : x)), undoField);
  const apply = (url, facts) => edit((list) => list.map((x) => (same(x) ? { ...x, url, media_type: (facts && facts.media_type) || x.media_type } : x)));
  const types = LYRICS_TYPES.includes(lyrics.media_type) || !lyrics.media_type ? LYRICS_TYPES : [...LYRICS_TYPES, lyrics.media_type];
  const summary = html`<span class="title">${addressName(lyrics.url) || t('editor-new-lyrics-file', { kind })}</span>
    <span class="sub">${[lyrics.media_type, lyrics.language].filter(Boolean).join(' · ')}</span>`;
  return html`<${EntryRow} group=${`${id}-lyrics`} cid=${lyrics._cid} summary=${summary} changedPath=${changedPath && `${changedPath}/${lyrics._cid}`}>
    <${PickedFileField} field="lyrics" subject=${lyrics} track=${track} apply=${apply} id=${`${id}-url`} label=${t('editor-lyrics-file-address', { kind })}
      address=${`${address}/url`} path=${changedPath && `${changedPath}/${lyrics._cid}/url`} bad=${bad} value=${lyrics.url} onChange=${change('url')} />
    <div class=${`field${isChangedField(changedPath && `${changedPath}/${lyrics._cid}/media_type`, changedPlaces) ? ' changed-field' : ''}`}>
      <label for=${`${id}-type`}>${t('editor-type')}</label>
      <div class="field-body"><select id=${`${id}-type`} value=${lyrics.media_type || 'text/plain'}
        onChange=${(e) => change('media_type')(e.target.value)}>
        ${types.map((type) => html`<option value=${type}>${type}</option>`)}
      </select></div>
      ${isChangedField(changedPath && `${changedPath}/${lyrics._cid}/media_type`, changedPlaces) && html`<${ChangedMark} path=${`${changedPath}/${lyrics._cid}/media_type`} label=${t('editor-type')} target=${`${id}-type`} />`}
    </div>
    <${TextField} id=${`${id}-language`} label=${t('editor-language')} path=${changedPath && `${changedPath}/${lyrics._cid}/language`} hint=${t('editor-for-example-en-or-de')} value=${lyrics.language} onChange=${change('language')} />
    <div class=${`field${isChangedField(changedPath && `${changedPath}/${lyrics._cid}/rel`, changedPlaces) ? ' changed-field' : ''}`}>
      <label for=${`${id}-captions`}>${t('editor-captions')}</label>
      <div class="field-body"><label class="check"><input id=${`${id}-captions`} type="checkbox" checked=${lyrics.rel === 'captions'}
        onChange=${(e) => change('rel')(e.target.checked ? 'captions' : null)} />
        <span>${t('editor-these-are-captions')}</span></label>
        <span class="hint">${t('editor-apps-show-the-lines', { kind })}</span></div>
      ${isChangedField(changedPath && `${changedPath}/${lyrics._cid}/rel`, changedPlaces) && html`<${ChangedMark} path=${`${changedPath}/${lyrics._cid}/rel`} label=${t('editor-captions')} target=${`${id}-captions`} />`}
    </div>
    <${EntryActions} list=${list} index=${index} name=${addressName(lyrics.url) || t('editor-this-lyrics-file', { kind })} onChange=${onChange} />
  <//>`;
}

// The track page: the track before it and the track after it, then its
// fields, its audio file, its recipients and its other facts (task 014c
// step 3).
function TrackPage({ feed, model, update, bad, trackIndex, go, onArtwork, view }) {
  const { changedPlaces } = useContext(ChangeContext);
  const items = model.items;
  const item = items[trackIndex];
  const episode = isPodcast(feed);
  const kind = episode ? 'episode' : 'track';
  const tabs = trackTabs({ kind });
  const tab = tabs.some((entry) => entry.id === view.tab) ? view.tab : 'track';
  const title = item.title || t('editor-untitled-track', { kind });
  const tabCounts = trackTabChangeCounts(changedPlaces, item._cid);
  const id = `track-${item._cid}`;
  const path = `items/${trackIndex}/`;
  const changedPath = `items/${item._cid}`;
  const changeItems = (nextItems) => update((m) => set(m, 'items', nextItems));
  // Apply each edit to the current item.
  const editItem = (edit, undoField) => update((m) => set(m, 'items', m.items.map((i) => (i._cid === item._cid ? edit(i) : i))), undoField);
  const change = (name) => (value, undoField) => editItem((current) => set(current, name, value), undoField);
  const pickAudio = useFilePick(
    'track-audio',
    item,
    (_address, facts, source) => editItem((i) => withNewAudio(i, facts, needsMetadataRead(source))),
    (duration) => editItem((i) => set(i, 'duration_seconds', duration)),
  );
  // Remove the season when its number and name are empty.
  const changeSeason = (name) => (value) => editItem((current) => {
    const next = { value: '', name: null, ...current.season, [name]: value };
    const empty = !next.value && next.name === null;
    return set(current, 'season', empty ? null : { ...next, value: next.value || '' });
  });
  const numberPath = (...fields) => {
    const paths = fields.map((field) => `${changedPath}/${field}`);
    return paths.find((path) => isChangedField(path, changedPlaces)) ?? paths[0];
  };
  const episodeTypes = [
    ['full', t('editor-full-episode')],
    ['trailer', t('editor-trailer')],
    ['bonus', t('editor-bonus')],
  ];
  const episodeType = item.itunes_episode_type ?? 'full';
  if (!episodeTypes.some(([value]) => value === episodeType)) {
    episodeTypes.push([episodeType, episodeType || t('editor-not-set')]);
  }
  const editTranscripts = (edit) => editItem((i) => set(i, 'transcripts', edit(i.transcripts)));
  const blankLyrics = { url: '', media_type: 'text/plain', language: null, rel: null };
  const ownCredits = !usesAlbumCredits(item);
  const ownFundings = !usesAlbumFundings(item);
  // A change to the credits. The copy gets its client IDs here. An album
  // with no persons gives one empty person as a start value.
  const useTrackCredits = () => editItem((i) => {
    const next = withTrackCredits(i, model.persons);
    return set(next, 'persons', next.persons.length > 0 ? withCids(next.persons) : addOpen([], BLANK_PERSON));
  });
  const changeCredits = async (e) => {
    // The event target is not valid after the wait, so keep the select.
    const select = e.target;
    if (select.value === 'track') { useTrackCredits(); return; }
    if (await askConfirm(CONFIRMS.removeTrackCredits(kind))) {
      editItem(withAlbumCredits);
    } else {
      select.value = 'track';
    }
  };
  const useTrackFundings = () => editItem((i) => {
    const next = withTrackFundings(i, model.fundings || []);
    return set(next, 'fundings', model.fundings?.length ? withCids(next.fundings) : addOpen([], next.fundings[0]));
  });
  const changeFundings = async (e) => {
    const select = e.target;
    if (select.value === 'track') { useTrackFundings(); return; }
    if (await askConfirm(CONFIRMS.removeTrackFundings(kind))) editItem(withAlbumFundings);
    else select.value = 'track';
  };
  const keys = trackKeys(items);
  const key = keys[trackIndex];
  const { newer: previous, older: next } = episode ? episodeNeighbors(model, key) : {
    newer: keys[trackIndex - 1],
    older: keys[trackIndex + 1],
  };
  const openTrack = (track) => go({ name: 'feed', id: feed.id, page: 'track', track });
  const moveTrack = (to) => {
    const moved = moveOpenTrack(items, trackIndex, to);
    if (!moved) return;
    changeItems(moved.items);
    if (moved.track !== view.track) go({ ...view, track: moved.track }, { replace: true });
  };
  const removeTrack = () => {
    changeItems(items.filter((_, i) => i !== trackIndex));
    go({ name: 'feed', id: feed.id });
  };
  // No wrapper: the head and each section are direct rows of .page, with
  // the gap of .page between them (review of task 014c, defect 2).
  const shown = {
    // The groups are direct sections of the page (ADR 0314 items 1 and 2).
    track: (s) => s.groups.map((group) => html`<${GroupBlock} key=${group.id} group=${group}>
        ${showEach(group.fields, {
          title: () => html`<${TextField} id=${`${id}-title`} label=${t('editor-title')} path=${`${changedPath}/title`} value=${item.title} onChange=${change('title')} />`,
          audio: () => html`<${Enclosure} id=${id} path=${path} changedPath=${`items/${item._cid}/`} bad=${bad} enclosure=${item.enclosure} onChange=${change('enclosure')} pick=${pickAudio}
            duration=${{ value: item.duration_seconds, sourceText: item.duration, changed: isChangedField(`${changedPath}/duration`, changedPlaces), onChange: change('duration_seconds') }} />`,
          alternates: () => html`<${AlternateEnclosures} list=${item.alternate_enclosures} changedPath=${`${changedPath}/alternate_enclosures`} onChange=${change('alternate_enclosures')} />`,
          // No wrapper element, so that the field gets the inner space of a
          // row (UI finding 111). The core gives the release date.
          pub_date: () => html`<${DateTimeField} id=${`${id}-date`} label=${t('editor-publication-date')} changed=${isChangedField(`${changedPath}/pub_date`, changedPlaces)}
              value=${item.pub_date_time} sourceText=${item.pub_date} onChange=${(time, undoField) => editItem((entry) => withItemDate(entry, time), undoField)} releaseDate=${feed.release_date || null}
              note=${trackPublicationNote(kind)}>
            ${isChangedField(`${changedPath}/pub_date`, changedPlaces) && html`<${ChangedMark} path=${`${changedPath}/pub_date`} label=${t('editor-publication-date')} target=${`${id}-date`} />`}<//>`,
          artwork: () => {
            const imagesPath = `${changedPath}/images`;
            const changed = isChangedField(`${changedPath}/image`, changedPlaces)
              || isChangedEntry(imagesPath, changedPlaces) || isChangedList(imagesPath, changedPlaces);
            return html`<${ArtworkRow} summary=${artworkSummary(item, 'track', kind)} image=${artworkPreview(item, 'track', model)} changed=${changed} glow="var(--c-track)" onOpen=${() => onArtwork({ kind: 'track', key })} />`;
          },
          description: () => html`<${TextArea} id=${`${id}-description`} label=${t('editor-description')} path=${`${changedPath}/description`} value=${item.description} onChange=${change('description')} />`,
          explicit: () => html`<${ExplicitField} id=${`${id}-explicit`} model=${item} update=${editItem} path=${`${changedPath}/explicit`} />`,
        })}
      <//>`),
    credits: () => html`<section class="page-section"><${ChangedHeading} path=${`${changedPath}/persons`} label=${t('editor-credits')} />
      <div class="group">
        <div class="field">
          <label for=${`${id}-credits`}>${t('editor-credits')}</label>
          <div class="field-body"><select id=${`${id}-credits`} value=${ownCredits ? 'track' : 'album'} onChange=${changeCredits}>
            <option value="album">${t('editor-use-the-release-credits', { kind })}</option>
            <option value="track">${t('editor-credits-for-this-track', { kind })}</option>
          </select></div>
        </div>
        ${ownCredits
          ? html`<${Persons} prefix=${id} persons=${item.persons} bad=${bad} path=${`${path}persons`} proposalPath=${`items/${item._cid}/persons`}
              onChange=${(persons, undoField) => editItem((i) => set(i, 'persons', persons), undoField)} />`
          : html`<p class="hint">${t('editor-this-track-uses-the-release', { kind })}</p>`}
        <div class="field"><label for=${`${id}-fundings`}>${t('editor-support-links')}</label><div class="field-body">
          <select id=${`${id}-fundings`} value=${ownFundings ? 'track' : 'album'} onChange=${changeFundings}>
            <option value="album">${t('editor-same-as-the-release', { kind })}</option><option value="track">${t('editor-support-links-of-this-track', { kind })}</option>
          </select></div></div>
        ${ownFundings ? html`<${Fundings} fundings=${item.fundings} bad=${bad} path=${`${path}fundings`} changedPath=${`items/${item._cid}/fundings`}
          onChange=${(fundings, undoField) => editItem((i) => set(i, 'fundings', fundings), undoField)} />` : html`<p class="hint">${t('editor-this-track-uses-the-release-support', { kind })}</p>`}
      </div>
    </section>`,
    lyrics: () => html`<section class="page-section"><${ChangedHeading} path=${`${changedPath}/transcripts`} label=${t('pages-lyrics', { kind })} />
      <div class="group">
        ${item.transcripts.length === 0 && html`<p class="hint">${t('editor-no-lyrics-files-yet', { kind })}</p>`}
        ${item.transcripts.map((entry, i) => html`<${LyricsEntry} kind=${kind} track=${item} key=${entry._cid} id=${`${id}-lyrics-${entry._cid}`} list=${item.transcripts} index=${i}
          onChange=${(list) => editTranscripts(() => list)} edit=${editTranscripts} bad=${bad} address=${`${path}transcripts/${i}`} changedPath=${`items/${item._cid}/transcripts`} />`)}
        <button class="link-row add" type="button" onClick=${() => editTranscripts((list) => addOpen(list, blankLyrics))}>
          <span class="num">+</span><span class="title">${t('editor-add-a-lyrics-file', { kind })}</span>
        </button>
      </div>
    </section>`,
    payments: () => html`<${TrackPayments} id=${id} item=${item} albumBlocks=${model.values} onChange=${change('values')} noun=${kind} source=${episode ? 'podcast' : 'release'} heading=${html`<${ChangedHeading} path=${`${changedPath}/values`} label=${t('editor-payments')} />`} />`,
    more: (s) => html`<section class="page-section"><h2>${t('editor-more')}</h2>
      <div class="group">
        ${showEach(s.rows, {
          identity: () => episode ? html`
            <${TextField} id=${`${id}-episode-number`} label=${t('editor-track-number', { kind })}
              path=${numberPath('episode', 'itunes_episode')}
              inputmode="numeric" value=${item.episode_number_edit ?? item.episode ?? item.itunes_episode}
              onChange=${(value) => change('episode_number_edit')(value ?? '')} />
            <${TextField} id=${`${id}-season-number`} label=${t('editor-disc-number', { kind })}
              path=${numberPath('season/value', 'itunes_season')}
              inputmode="numeric" value=${item.season_number_edit ?? (item.season?.value || item.itunes_season)}
              onChange=${(value) => change('season_number_edit')(value ?? '')} />
            <${TextField} id=${`${id}-season-name`} label=${t('editor-disc-name', { kind })}
              path=${`${changedPath}/season/name`} value=${item.season?.name} onChange=${changeSeason('name')} />
            <${ChoiceSelect} id=${`${id}-episode-type`} label=${t('editor-episode-type')} value=${episodeType} options=${episodeTypes}
              changed=${isChangedField(`${changedPath}/itunes_episode_type`, changedPlaces)} onChange=${change('itunes_episode_type')}>
              ${isChangedField(`${changedPath}/itunes_episode_type`, changedPlaces) && html`<${ChangedMark}
                path=${`${changedPath}/itunes_episode_type`} label=${t('editor-episode-type')} target=${`${id}-episode-type`} />`}
            <//>
            <dl class="facts group-text">
              <dt>${t('editor-track-guid', { kind })}</dt><dd class="mono" data-fit-allow-break=${item.guid ? true : undefined}>${itemGuidText(item)}</dd>
            </dl>
          ` : html`<details class="disclosure">
          <summary class="link-row"><span class="label">${t('editor-identity')}</span>
            <span class="summary">${t('editor-track-and-disc', { kind, disc: item.season ? 'given' : 'none',
              track: String(item.episode || item.itunes_episode || '—'), name: item.season ? String(item.season.value || item.season.name) : '' })}</span>${isChangedEntry(`${changedPath}/season`, changedPlaces) && html`<${ChangedCount} path=${`${changedPath}/season`} label=${t('editor-disc', { kind })} />`}</summary>
          <div class="form">
            <dl class="facts">
              <dt>${t('editor-track-number', { kind })}</dt><dd>${item.episode || item.itunes_episode || '—'}</dd>
              <dt>${t('editor-track-guid', { kind })}</dt><dd class="mono" data-fit-allow-break=${item.guid ? true : undefined}>${itemGuidText(item)}</dd>
            </dl>
            <details class="disclosure">
              <summary class="link-row"><span class="label">${t('editor-disc', { kind })} ${!episode && html`<span class="badge-experimental">${t('editor-experimental')}</span>`}</span>
                <span class="summary">${item.season ? item.season.value || item.season.name : t('editor-not-set')}</span></summary>
              <div class="form">
                ${!episode && html`<p class="hint">${tNodes('editor-studio-writes-this-as-season', { code: (words) => html`<code>${words}</code>` })}</p>`}
                <div class="grid2">
                  <${TextField} id=${`${id}-season-number`} label=${t('editor-disc-number', { kind })} path=${`${changedPath}/season/value`} inputmode="numeric" value=${item.season && item.season.value} onChange=${changeSeason('value')} />
                  <${TextField} id=${`${id}-season-name`} label=${t('editor-disc-name', { kind })} path=${`${changedPath}/season/name`} value=${item.season && item.season.name} onChange=${changeSeason('name')} />
                </div>
              </div>
            </details>
          </div>
        </details>`,
        })}
      </div>
    </section>`,
  };
  return html`<header class="head">
      <${ImageThumb} url=${item.image || coverOf(model)} glow="var(--c-track)" className="cover" always
        onOpen=${() => onArtwork({ kind: 'track', key })} label=${t('editor-artwork-of', { name: title })} />
      <div class="text"><span class="eyebrow"><span class="dot track"></span>${episode ? t('pages-track', { kind }) : t('editor-track-of', { number: trackIndex + 1, count: items.length })}</span>
        <h1>${title}</h1></div>
      <div class="pager">
        <button class="button icon-button" type="button" aria-label=${t('editor-the-track-before-this-one', { kind })}
          disabled=${!previous} onClick=${() => openTrack(previous)}>‹</button>
        <button class="button icon-button" type="button" aria-label=${t('editor-the-track-after-this-one', { kind })}
          disabled=${!next} onClick=${() => openTrack(next)}>›</button>
      </div>
    </header>

    <div class="settings-tabs"><${PageTabs} tabs=${tabs.map((entry) => ({ ...entry, count: tabCounts.get(entry.id) || 0 }))}
      current=${tab} onSelect=${(next) => go({ ...view, tab: next })} label=${t('editor-track-tabs', { kind })} scrollNarrow=${true} /></div>
    ${showSections(pageSequence('track', { kind }).filter((section) => section.tab === tab), shown)}

    <div class="actions">
      ${!episode && html`<label class="position-field" for="track-position">${t('editor-position')}
        <${PositionSelect} id="track-position" index=${trackIndex} count=${items.length} name=${title}
          onMove=${moveTrack} /></label>`}
      <button class="button destructive" type="button" onClick=${removeTrack}>${t('editor-remove-the-track', { kind })}</button>
    </div>`;
}

// ---- The live item page (task 033b, ADR 0303) ----

// The start time of a live item in the language of the user, for the
// summary line.
const timeText = (text) => displayDateTime(text) || '';

// A small sheet that asks for the title and the start time of a new live
// show (ADR 0303 item 37). `onAdd` gets the title and the start as RFC 3339 text.
// `ended` is the ended show that the new show copies (ADR 0380 items 56 to 58).
function AddLiveSheet({ open, ended = null, onOpen, onClose, onAdd, busy, error }) {
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  const [title, setTitle] = useState('');
  const [start, setStart] = useState(null);
  // Clear the sheet each time that it opens.
  useEffect(() => {
    if (!open) return;
    onOpen();
    setTitle((ended && ended.item.title) || '');
    setStart(null);
  }, [open]);
  const ready = title.trim() && start && !busy;
  const submit = (event) => {
    event.preventDefault();
    if (ready) hold(() => onAdd({ title: title.trim(), start }));
  };
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="add-live-title" onClose=${onClose}>
    <header>
      <h2 id="add-live-title">${ended ? t('editor-plan-the-next-show') : t('editor-add-a-live-show')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <form class="body" id="add-live-form" onSubmit=${submit}>
      <div class="group rows">
        <${Field} id="new-live-title" label=${t('editor-title')} required value=${title} onInput=${(e) => setTitle(e.target.value)} />
        <${DateTimeField} id="new-live-start" label=${t('editor-start-time')} required value=${start} onChange=${setStart} />
        ${ended && html`<p class="hint">${t('editor-next-show-copied')}</p>
          <p class="hint">${t('editor-next-show-not-copied')}</p>`}
        <${ErrorNotice} error=${error} />
      </div>
    </form>
    <footer>
      <button class="button" type="button" disabled=${held} onClick=${() => ref.current.close()}>${t('editor-cancel')}</button>
      <${SubmitButton} off=${!ready} form="add-live-form">${t('editor-add-the-show')}<//>
    </footer>
  </dialog>`;
}

// The content links of a live item, each as one entry row (ADR 0028). A
// show needs one link before Studio writes it (ADR 0303 item 39).
function ContentLinks({ id, links, onChange, changedPath }) {
  const blank = { href: null, label: '' };
  return html`${links.length === 0 && html`<p class="hint">${t('editor-a-content-link-is-recommended')}</p>`}
    ${links.map((link, i) => {
      const change = (name) => (value, undoField) => onChange(setAt(links, i, set(link, name, value)), undoField);
      const rowId = `${id}-link-${link._cid}`;
      const summary = html`<span class="title">${link.label || t('editor-new-content-link')}</span>
        <span class="sub mono" data-fit-allow-break=${link.href ? true : undefined}>${link.href || t('editor-no-address')}</span>`;
      return html`<${EntryRow} key=${link._cid} group=${`${id}-links`} cid=${link._cid} summary=${summary} changedPath=${`${changedPath}/${link._cid}`}>
        <${TextField} id=${`${rowId}-href`} label=${t('editor-link-address')} path=${`${changedPath}/${link._cid}/href`} type="url" value=${link.href} onChange=${change('href')} />
        <${TextField} id=${`${rowId}-label`} label=${t('editor-link-text')} path=${`${changedPath}/${link._cid}/label`} value=${link.label} onChange=${change('label')} />
        <${EntryActions} list=${links} index=${i} name=${link.label || t('editor-this-content-link')} onChange=${onChange} />
      <//>`;
    })}
    <button class="link-row add" type="button" onClick=${() => onChange(addOpen(links, blank))}>
      <span class="num">+</span><span class="title">${t('editor-add-a-content-link')}</span>
    </button>`;
}

// The page of one live item. It edits the show, the stream, the content
// links, the live value and the value routes. "Go live" and "End the show"
// change the draft and open the review sheet (ADR 0303 items 38 and 40).
// The tab "Live Shows" of an album (ADR 0239 item 5): one row for each show,
// then the button that opens the sheet "Add a live show".
function LiveShowsPage({ feed, model, go, onAdding, connectors, draft }) {
  const proposalState = useContext(ProposalContext);
  const changeState = useContext(ChangeContext);
  const lives = model.live_items || [];
  return html`<section class="page-section"><h2>${t('editor-live-shows')}</h2>
    ${lives.length === 0
      ? html`<p class="hint">${t('editor-no-live-show-yet')}</p>`
      : html`<div class="group">${lives.map((live) => html`<button key=${live._cid} class="link-row live-row" type="button"
          onClick=${() => go({ name: 'feed', id: feed.id, page: 'live', track: liveKey(live) })}>
          <span class="label">${fromPeopleSummary(live.item.title || t('editor-untitled-show'), proposalUnder(`live_items/${live._cid}/`, proposalState.proposals))}${isChangedEntry(`live_items/${live._cid}`, changeState.changedPlaces) && html` <${ChangedCount} path=${`live_items/${live._cid}`} label=${t('editor-live-show')} />`}</span>
          <span class="summary">${statusLabel(live.status)}</span>
          <span class="go" aria-hidden="true">›</span>
        </button>`)}</div>`}
    <div class="actions"><button class="button action" type="button" onClick=${() => onAdding('live')}>${t('editor-add-a-live-show-2')}</button></div>
  </section>
  <${FeedConnectedApps} feed=${feed} model=${model} connectors=${connectors} draft=${draft} />`;
}

// The feed grant section and its approval sheet (ADR 0328 items 19 to 23).
function FeedConnectedApps({ feed, model, connectors, draft }) {
  const [data, setData] = useState(null);
  const [open, setOpen] = useState(false);
  const [selected, setSelected] = useState('');
  const { busy, error, run } = useAction();
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  const load = async () => {
    const [grants, apps] = await Promise.all([api(`/feeds/${feed.id}/grants`), api('/apps')]);
    setData({ grants, apps });
  };
  useEffect(() => {
    setData(null);
    run(load);
    const reload = () => run(load);
    window.addEventListener(ANNOUNCE_RELOAD, reload);
    return () => window.removeEventListener(ANNOUNCE_RELOAD, reload);
  }, [feed.id]);
  const rows = feedGrantRows(data?.grants);
  const choices = feedGrantChoices(data?.apps, data?.grants);
  const choice = choices.find((app) => app.value === selected);
  const signer = grantBoxState(hostUsesSigner((connectors || []).find((host) => host.id === feed.connector_id)));
  const remove = async (grant) => {
    if (!await askConfirm(CONFIRMS.removeFeedGrant(grant.name))) return;
    run(async () => {
      if (!await draft.flush()) return;
      await api(`/feeds/${feed.id}/grants/${grant.id}`, { method: 'DELETE' });
      await draft.load(true);
      await load();
      window.dispatchEvent(new Event(ANNOUNCE_RELOAD));
    });
  };
  const allow = (event) => {
    event.preventDefault();
    if (!choice || busy) return;
    run(() => hold(async () => {
      if (!await draft.flush()) return;
      await api(`/feeds/${feed.id}/grants`, { method: 'POST', body: { app_id: Number(choice.value) } });
      await draft.load(true);
      await load();
      setOpen(false);
      window.dispatchEvent(new Event(ANNOUNCE_RELOAD));
    }));
  };
  const stamp = (seconds) => displayDateTime(seconds * 1000);
  const writes = grantHistory(data?.grants, model.live_items || [], stamp);
  return html`<section class="page-section"><h2>${t('editor-connected-apps')}</h2><div class="group settings-group">
    ${!data && !error && html`<p class="hint">${t('editor-loading-connected-apps')}</p>`}
    ${data && !data.apps.some((app) => app.state === 'active') && html`<p class="hint">${t('editor-add-an-app-on-the')}</p>`}
    ${data && rows.length === 0 && html`<p class="hint">${t('editor-no-app-has-a-feed')}</p>`}
    ${rows.length > 0 && html`<ul class="app-list">${rows.map((grant) => html`<li key=${grant.id}>
      <span class="app-name">${grant.name}<span class="hint" data-fit-allow-break>${t('editor-live-value-address', { address: grant.live_value_origin ?? '' })}</span></span>
      <span class="app-buttons"><button class="button destructive" type="button" disabled=${busy}
        aria-label=${t('editor-remove-the-grant-of', { name: grant.name })} onClick=${() => remove(grant)}>${grant.removeLabel}</button></span>
    </li>`)}</ul>`}
    <div class="actions"><button class="button action" type="button" disabled=${busy || !data || choices.length === 0 || signer.disabled}
      onClick=${() => { setSelected(choices[0]?.value || ''); setOpen(true); }}>${t('editor-let-an-app-manage-live')}</button></div>
    ${signer.note && html`<p class="hint">${signer.note}</p>`}
    ${data && choices.length === 0 && data.apps.some((app) => app.state === 'active') && html`<p class="hint">${t('editor-each-active-app-already-has')}</p>`}
    ${writes.length > 0 && html`<h3>${t('editor-granted-writes')}</h3><ul class="grant-writes">${writes.map((write, index) =>
      html`<li key=${index} data-fit-allow-break>${write}</li>`)}</ul>`}
    ${!open && html`<${ErrorNotice} error=${error} />`}
    ${!data && error && html`<button class="button action" type="button" disabled=${busy} onClick=${() => run(load)}>${t('editor-try-again')}</button>`}
  </div></section>
  <dialog ref=${ref} class="sheet small" aria-labelledby="feed-grant-title" onClose=${() => setOpen(false)}>
    <header><h2 id="feed-grant-title">${t('editor-let-an-app-manage-live-shows')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${held || busy} onClick=${() => setOpen(false)}>✕</button></header>
    <form class="body" id="feed-grant-form" onSubmit=${allow}><div class="group rows">
      <${ChoiceSelect} id="feed-grant-app" label=${t('editor-app')} value=${selected} options=${choices.map((app) => [app.value, app.text])} disabled=${busy} onChange=${setSelected} />
      ${choice && html`<p class="hint" data-fit-allow-break>${t('editor-live-value-address-of-app', { address: choice.origin ?? '' })}</p>`}
      <div class="live-line"><p>${t('editor-this-app-can-do-these')}</p>
      <ul>${feedGrantPermissions().map((text) => html`<li key=${text}>${text}</li>`)}</ul></div>
      <p class="hint">${t('editor-the-feed-grant-stays-until')}</p>
      <${ErrorNotice} error=${error} />
    </div></form>
    <footer><button class="button" type="button" disabled=${held || busy} onClick=${() => setOpen(false)}>${t('editor-cancel')}</button>
      <${SubmitButton} busy=${busy} off=${!choice} form="feed-grant-form">${t('editor-allow')}<//></footer>
  </dialog>`;
}

function LiveValueField({ id, value, busy, onChange }) {
  const [text, setText] = useState(value.uri);
  useEffect(() => setText(value.uri), [value.uri]);
  return html`<${Field} id=${id} label=${value.label} value=${text}
    onInput=${(event) => setText(event.target.value)}
    onBlur=${() => { if (text !== value.uri) onChange(optional(text)); }}
    readOnly=${busy} aria-describedby=${value.warning ? `${id}-warning` : undefined}>
    ${value.warning && html`<p id=${`${id}-warning`} class="live-line field-warning">${value.warning}</p>`}
  <//>`;
}

function LivePage({ feed, model, update, bad, liveIndex, draft, go, onAdding }) {
  const lives = model.live_items;
  const live = lives[liveIndex];
  const id = `live-${live._cid}`;
  const action = useAction();
  // A change that works on the current model, also after a long upload or the
  // answer of the live value route.
  const editLive = (edit) => update((m) => set(m, 'live_items', m.live_items.map((l) => (l._cid === live._cid ? edit(l) : l))));
  const field = (name) => (value) => editLive((l) => set(l, name, value));
  const itemField = (name) => (value) => editLive((l) => set(l, 'item', set(l.item, name, value)));
  const stream = live.item.enclosure || { url: null, length: null, media_type: null };
  // A change of the stream. `make(current)` gives the fields to change. It
  // works on the current model, so that two changes in a row, such as the
  // address and the type, do not lose one another.
  const editStream = (make) => editLive((l) => {
    const current = l.item.enclosure || { url: null, length: null, media_type: null };
    const next = { ...current, ...make(current) };
    const empty = next.url === null && next.length === null && next.media_type === null;
    return set(l, 'item', set(l.item, 'enclosure', empty ? null : next));
  });
  // Whether the user selected a type while this page is open. A type that is
  // not blank at page load counts as selected (ADR 0162 item 5). The page
  // keeps the flag only here.
  const selectedType = useRef(typeIsSelected(stream.media_type));
  const [otherPicked, setOtherPicked] = useState(false);
  const streamUrl = useRef(stream.url);
  streamUrl.current = stream.url;
  const [check, setCheck] = useState(null);
  const [checking, setChecking] = useState(false);
  const [checkError, setCheckError] = useState(null);
  const fillType = (candidate) => editStream((current) => ({ media_type: filledType(current.media_type, selectedType.current, candidate) }));
  // The core gives the type for the extension of the address (ADR 0162
  // item 5). The page has no table of extensions.
  const changeAddress = (text) => {
    streamUrl.current = text;
    setCheck(null);
    setCheckError(null);
    editStream(() => ({ url: text }));
    if (!text || (selectedType.current && typeIsSelected(stream.media_type))) return;
    api('/stream/type', { method: 'POST', body: { url: text } }).then((answer) => {
      if (streamUrl.current === text) fillType(answer.media_type);
    }, () => {});
  };
  // A change of the type ends the warning of the last check (ADR 0162
  // item 9). The warning compared the type before the change.
  const endTypeWarning = () => setCheck((c) => c && { ...c, typeWarning: null });
  const pickType = (choice) => {
    selectedType.current = true;
    endTypeWarning();
    setOtherPicked(choice === OTHER_TYPE);
    if (choice !== OTHER_TYPE) editStream(() => ({ media_type: choice || null }));
  };
  const typeText = (text) => {
    selectedType.current = true;
    endTypeWarning();
    editStream(() => ({ media_type: optional(text) }));
  };
  const runCheck = async () => {
    const url = streamUrl.current;
    setChecking(true);
    setCheckError(null);
    try {
      const result = await api('/stream/check', { method: 'POST', body: { url, media_type: stream.media_type } });
      if (streamUrl.current !== url) return;
      setCheck({
        result,
        at: clockTime(Date.now()),
        typeWarning: checkTypeWarning(result, selectedType.current),
      });
      fillType(result.fill_type);
    } catch (e) {
      if (streamUrl.current === url) setCheckError(e);
    } finally {
      setChecking(false);
    }
  };
  const typeMenu = typeMenuState(stream.media_type, draft.streamTypes || [], otherPicked);
  const checkResult = check && checkLine(check.result, check.at);
  const liveValues = liveValueView(live, draft.liveProblems || []);
  const changeValue = (protocol, uri) => action.run(() => draft.changeSaved(() =>
    api(`/feeds/${feed.id}/live-items/${encodeURIComponent(live.item.guid)}/live-value`, {
      method: 'PUT', body: { protocol, uri },
    })));
  const links = live.content_links;
  const next = nextAction(live.status);
  const problems = (draft.liveProblems || []).filter((p) => p.guid === live.item.guid);
  // Each problem shows at the end of the group of its field (ADR 0173).
  const problemLines = (group, field = null) => problems.filter((p) => problemGroup(p) === group
    && (field === 'end' ? p.field === 'end' : field === 'other' ? p.field !== 'end' : true))
    .map((p) => html`<p class=${`live-line ${p.level === 'refusal' ? 'field-error' : 'field-warning'}`} key=${p.field + p.text}>${p.text}</p>`);
  const start = timeText(live.start);
  const changeStatus = (status) => action.run(async () => {
    // Send each edit first, so that the status route works on the draft that
    // the user sees.
    if (!(await draft.flush())) return;
    const response = await api(`/feeds/${feed.id}/live-items/${encodeURIComponent(live.item.guid)}/status`, {
      method: 'POST',
      body: { status },
    });
    draft.show(response);
    window.dispatchEvent(new CustomEvent(OPEN_REVIEW, { detail: { feedId: feed.id } }));
  });
  const removeShow = async () => {
    if (!await askConfirm(CONFIRMS.removeLiveShow(live.item.title, live))) return;
    update((current) => withoutLive(current, liveKey(live)));
    go({ name: 'feed', id: feed.id, page: 'lives' });
  };
  return html`<header class="head">
      <${ImageThumb} url=${live.item.image || coverOf(model)} glow="var(--c-track)" className="cover" always />
      <div class="text"><span class="eyebrow"><span class=${`dot ${liveDot(live.status)}`}></span>${t('editor-live-show')}</span>
        <h1>${live.item.title || t('editor-untitled-show')}</h1>
        <p class="sub">${showSummary(live, start)}</p></div>
    </header>

    <section class="page-section"><h2>${t('editor-status')}</h2>
      <div class="group">
        <p class="live-line">${statusLabel(live.status)}</p>
        ${problemLines('status')}
        <${ErrorNotice} error=${action.error} />
        ${next && html`<div class="actions"><button class="button primary" type="button"
          disabled=${action.busy || !live.item.guid} onClick=${() => changeStatus(next.status)}>${next.label}</button></div>`}
        ${next && html`<p class="hint">${t('editor-the-button-changes-the-draft')}</p>`}
        ${live.status === 'ended' && html`<div class="actions"><button class="button action" type="button"
          disabled=${!live.item.guid} onClick=${() => onAdding({ nextAfter: live.item.guid })}>${t('editor-plan-the-next-show-button')}</button></div>`}
      </div>
    </section>

    <section class="page-section"><h2>${t('editor-show')}</h2>
      <div class="group">
        <${TextField} id=${`${id}-title`} label=${t('editor-title')} value=${live.item.title} onChange=${itemField('title')} />
        <${TextArea} id=${`${id}-description`} label=${t('editor-description')} value=${live.item.description} onChange=${itemField('description')} />
        <${DateTimeField} id=${`${id}-start`} label=${t('editor-start-time')} required value=${live.start} onChange=${field('start')} />
        <${DateTimeField} id=${`${id}-end`} label=${t('editor-end-time')} value=${live.end} onChange=${field('end')} />
        ${problemLines('show', 'end')}
        <${PickedImageField} field="live-image" subject=${live.item} apply=${(address) => editLive((l) => set(l, 'item', set(l.item, 'image', address)))}
          id=${`${id}-image`} label=${t('editor-image-address')} address=${`live_items/${liveIndex}/item/image`} bad=${bad}
          value=${live.item.image} onChange=${itemField('image')} glow="var(--c-track)" />
        ${problemLines('show', 'other')}
      </div>
    </section>

    <section class="page-section"><h2>${t('editor-stream')}</h2>
      <div class="group">
        <${TextField} id=${`${id}-stream-url`} label=${t('editor-stream-address')} type="url" address=${`live_items/${liveIndex}/item/enclosure/url`} bad=${bad}
          value=${stream.url} onChange=${changeAddress} />
        <div class="field">
          <label for=${`${id}-stream-type-menu`}>${t('editor-stream-type')}</label>
          <div class="field-body">
            <select id=${`${id}-stream-type-menu`} value=${typeMenu.value} onChange=${(e) => pickType(e.target.value)}>
              <option value="">${t('editor-choose-a-type')}</option>
              ${(draft.streamTypes || []).map((option) => html`<option key=${option.media_type} value=${option.media_type}>${option.label}</option>`)}
              <option value=${OTHER_TYPE}>${t('editor-other')}</option>
            </select>
            ${typeMenu.showText && html`<input id=${`${id}-stream-type`} type="text" aria-label=${t('editor-other-stream-type')}
              value=${typeMenu.text} onInput=${(e) => typeText(e.target.value)} />
              <span class="hint">${t('editor-for-example-application-x-mpegurl')}</span>`}
          </div>
        </div>
        <div class="field">
          <label for=${`${id}-stream-check`}>${t('editor-check-stream')}</label>
          <div class="field-body">
            <div class="actions"><button id=${`${id}-stream-check`} class="button" type="button"
              disabled=${checking || !stream.url} onClick=${runCheck}>${checking ? t('editor-checking') : t('editor-check')}</button></div>
            ${checkResult && html`<span class=${checkResult.warning ? 'field-warning' : 'hint'} role="status">${checkResult.text}</span>`}
            ${check && check.typeWarning && html`<span class="field-warning" role="status">${check.typeWarning.text}</span>
              <div class="actions"><button class="button" type="button" onClick=${() => pickType(check.typeWarning.fillType)}>${t('editor-use-name', { name: check.typeWarning.fillLabel })}</button></div>`}
            ${checkError && html`<span class="field-warning" role="status">${errorStep(checkError)}</span>`}
          </div>
        </div>
        ${problemLines('stream')}
      </div>
    </section>

    <section class="page-section"><${ChangedHeading} path=${`live_items/${live._cid}/content_links`} label=${t('editor-content-links')} />
      <div class="group">
        <${ContentLinks} id=${id} links=${links} onChange=${field('content_links')} changedPath=${`live_items/${live._cid}/content_links`} />
        ${problemLines('links')}
      </div>
    </section>

    <section class="page-section"><h2>${t('editor-live-value')}</h2>
      <div class="group">
        ${liveValues.fields.map((value) => html`<${LiveValueField} key=${value.protocol}
          id=${`${id}-value-${value.protocol}`} value=${value} busy=${action.busy}
          onChange=${(uri) => changeValue(value.protocol, uri)} />`)}
        ${liveValues.rows.map((value, index) => html`<div class="link-row" key=${value.key ?? index}>
          <span class="label">${value.protocol || t('editor-no-protocol')}</span>
          <span class="summary" data-fit-allow-break>${value.uri || t('editor-no-address')}</span>
          <button class="button destructive" type="button" disabled=${action.busy}
            onClick=${() => changeValue(value.protocol, null)}>${t('editor-remove')}</button>
        </div>`)}
      </div>
    </section>

    <${TrackPayments} id=${id} item=${live.item} albumBlocks=${model.values} onChange=${itemField('values')} noun="show" source=${isPodcast(feed) ? 'podcast' : 'release'}
      heading=${html`<${ChangedHeading} path=${`live_items/${live._cid}/item/values`} label=${t('editor-payments')} />`} />

    <section class="page-section"><h2>${t('editor-more')}</h2>
      <div class="group">
        <details class="disclosure">
          <summary class="link-row"><span class="label">${t('editor-identity')}</span>
            <span class="summary">${live.item.guid ? t('editor-has-a-guid') : t('editor-no-guid-yet')}</span></summary>
          <div class="form">
            <dl class="facts">
              <dt>${t('editor-live-item-guid')}</dt><dd class="mono" data-fit-allow-break=${live.item.guid ? true : undefined}>${itemGuidText(live.item, live)}</dd>
            </dl>
          </div>
        </details>
      </div>
    </section>

    <section class="page-section"><div class="group"><div class="actions">
      <button class="button destructive" type="button" onClick=${removeShow}>${t('editor-remove-the-show')}</button>
    </div></div></section>`;
}

// ---- The publisher feed page (task 025c, ADR 0303) ----

// The medium of a feed in lower case, or an empty text.
function mediumOf(feed) {
  return (feed.medium || '').toLowerCase();
}

// The text of an error of a publisher change. A missing role has its own
// text, and each page gives that text (ADR 0303 item 4).
function publisherError(error, roleText) {
  if (!error || error.code !== 'role_required') return error;
  return pageError(roleText, error.code);
}

// The steps of a change of two drafts (task 025c, ADR 0303 item 8). `call`
// makes the change and returns the `changed` list of the route. The
// notices name each feed of that list, but not the open feed `feedId`.
// The helper returns true when the change worked.
async function changeTwoDrafts(action, { feedId, draft, onListChanged, setChanged, call }) {
  const done = await action.run(async () => {
    setChanged([]);
    await draft.saveFirst();
    const named = (await call()).filter((c) => c.id !== feedId);
    await draft.reload();
    await onListChanged();
    setChanged(named);
    return true;
  });
  return done === true;
}

// One notice for each feed whose draft a change altered (ADR 0303 item 8).
// Each notice has a button that opens its feed, and a close button.
function ChangedNotices({ changed, go, onClose }) {
  return changed.map((c) => {
    const title = c.title || t('editor-untitled-feed');
    return html`<div class="notice" role="status" key=${c.id}>
      <span>${t('editor-studio-also-changed-the-draft', { title })}</span>
      <div class="actions"><button class="button" type="button"
        onClick=${() => go({ name: 'feed', id: c.id })}>${t('editor-open-title', { title })}</button>
        ${onClose && html`<button class="button quiet icon-button" type="button" aria-label=${t('editor-close-the-notice-about', { title })}
          onClick=${() => onClose(c.id)}>✕</button>`}</div>
    </div>`;
  });
}

const publisherRoleText = () => t('editor-select-the-role-of-this');

// The sheet changes the roles of one release link (ADR 0253 item 21).
function LinkRolesSheet({ row, pageRoles, otherRoles, linkRoles, onSave, onClose }) {
  const ref = useSheet(true);
  const action = useAction();
  const [choices, setChoices] = useState(() => linkRoleChoices(pageRoles, otherRoles, linkRoles));
  const selected = choices.filter((choice) => choice.checked);
  const title = row.entry.title || row.match.title || t('editor-untitled-release');
  const save = async () => {
    if (action.busy || selected.length === 0) return;
    const done = await onSave(action, {
      roles: selected.filter((choice) => !choice.other).map((choice) => choice.role),
      other_roles: selected.filter((choice) => choice.other).map((choice) => choice.role),
    });
    if (done && ref.current) ref.current.close();
  };
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="link-roles-title" onClose=${onClose}
    onCancel=${(event) => { if (action.busy) event.preventDefault(); }}>
    <header><h2 id="link-roles-title">${t('editor-roles-on', { title })}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${action.busy}
        onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body"><div class="form">
      <div class="role-choices" role="group" aria-label=${t('editor-roles')}>
        ${choices.map((choice) => html`<label class="check" key=${choice.role}>
          <input type="checkbox" checked=${choice.checked} disabled=${action.busy}
            onChange=${(event) => {
              const checked = event.target.checked;
              setChoices((current) => current.map((item) => item.role === choice.role ? { ...item, checked } : item));
            }} /> ${choice.label}</label>`)}
      </div>
      <${ErrorNotice} error=${action.error} action=${t('editor-studio-could-not-change-the-roles')} />
      <div class="actions"><button class="button" type="button" disabled=${action.busy}
        onClick=${() => ref.current.close()}>${t('editor-cancel')}</button>
        <button class="button primary" type="button" disabled=${action.busy || selected.length === 0} onClick=${save}>${t('editor-save')}</button></div>
    </div></div>
  </dialog>`;
}

function RoleMoveSheet({ move, busy, error, onApply, onClose }) {
  const ref = useSheet(!!move);
  const apply = async () => {
    if (busy) return;
    if (await onApply()) ref.current?.close();
  };
  return move && html`<dialog ref=${ref} class="sheet small" aria-labelledby="role-move-title" onClose=${onClose}
    onCancel=${(event) => { if (busy) event.preventDefault(); }}>
    <header><h2 id="role-move-title">${move.sheet.title}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${busy}
        onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body"><div class="form">
      ${move.sheet.lines.map((line, index) => html`<p class="hint" key=${index}>${[line].flat().map((part) => (part.strong
        ? html`<strong>${part.strong}</strong>` : part))}</p>`)}
      <${ErrorNotice} error=${error} action=${t('editor-studio-could-not-change-the-role')} />
      <div class="actions"><button class="button" type="button" disabled=${busy}
        onClick=${() => ref.current.close()}>${t('editor-cancel')}</button>
        <button class="button primary" type="button" disabled=${busy} onClick=${apply}>${move.sheet.action}</button></div>
    </div></div>
  </dialog>`;
}

// The path above the head of a publisher page (ADR 0254 items 12 and 12a).
// Each name opens its page, with " › " between two names. A feed with no feed
// above it shows "Top level".
export function PublisherPath({ feeds, feed, from, go }) {
  const path = pagePath(feeds, feed.id, from);
  return html`<nav class="page-path" aria-label=${t('editor-path')}>
    ${path.top
      ? html`<span class="muted">${t('editor-top-level')}</span>`
      : path.names.map((name, i) => html`${i > 0 && html`<span class="page-path-sep" aria-hidden="true"> › </span>`}
        <button class="button link" type="button" key=${name.id} onClick=${() => go(name.view)}>${name.title}</button>`)}
  </nav>`;
}

// One group of a publisher page (ADR 0296 items 1 to 9). Release rows follow
// the channel. `onMove` gets its slots, the row position and the new position.
// The shared hook `useRowDrag` keeps the start position of a drag in a ref,
// because WebKit stops a drag if the page changes during `dragstart` (task 254).
function PageGroup({ group, busy, onMove, onOpen, pageId, onAddRelease, onAddPage, onRemoveRelease, onAddToList, onChangeRoles, linkCandidates = [], chosen = '', setChosen = () => {}, onAddLinkedRelease = () => {}, spaced = 0, onCorrectSpaces = () => {}, error = null, addMenu = null, onAsk = () => {}, askBusy = false }) {
  const [linkOpen, setLinkOpen] = useState(false);
  const headingId = `page-group-${group.id}`;
  const channel = group.rows.filter((row) => row.position !== null && row.position !== undefined);
  const anyHandle = group.rows.some((row) => row.draggable);
  const rowDrag = useRowDrag({ slots: group.slots, busy, onMove });
  const heading = html`<h2 id=${headingId}>${group.heading}</h2>`;
  return html`<section class="page-section page-group" aria-labelledby=${headingId}>
    ${addMenu ? html`<div class="page-group-heading">${heading}${addMenu}</div>` : heading}
    ${spaced > 0 && html`<div class="group"><div class="release-row"><span class="sub">${spaceNotice(spaced).text}</span>
      <div class="actions"><button class="button" type="button" disabled=${busy} onClick=${onCorrectSpaces}>${spaceNotice(spaced).action}</button></div></div></div>`}
    <div class="group">
      ${group.rows.length === 0 && html`<p class="hint">${group.empty}</p>`}
      ${group.rows.map((row) => {
        const isRelease = row.summary !== undefined;
        const summary = isRelease ? row.summary : [row.typeLabel, row.countText].filter(Boolean).join(' · ');
        const moves = row.moves || [];
        const position = row.position;
        const link = row.linkState;
        return html`<div class=${`panel-row-with-menu page-group-row${link?.canAsk ? ' has-action' : ''}${rowDrag.drag && rowDrag.drag.from === position ? ' dragging' : ''}${position === null || position === undefined ? '' : rowDrag.markOf(position)}`} key=${row.entry?._cid || row.id} ...${position === null || position === undefined ? {} : rowDrag.dropTargets(position)}>
          ${anyHandle && html`<span class=${`drag-handle${row.draggable ? '' : ' drag-handle-space'}`} aria-hidden="true"
            ...${rowDrag.dragHandle(position, row.draggable, row.title)}>${row.draggable && html`<${Icon} name="grip" />`}</span>`}
          <button class="link-row" type="button" disabled=${row.outside} onClick=${() => row.view && onOpen(row.view)}>
            ${isRelease
              ? row.outside ? html`<span class="releases-cover"></span>` : html`<${ArtWithDot} dot=${row.dot}><${ImageThumb} url=${row.image} glow=${row.glow} className="releases-cover" always /><//>`
              : html`<span class=${`dot ${row.dot}`} aria-hidden="true"></span>`}
            <span class="text"><span class="label" data-fit-allow-break>${row.title}</span>
              ${summary && html`<span class="summary">${summary}</span>`}
              ${link && link.lines.map((line) => html`<span class="summary" data-fit-allow-break>${line}</span>`)}
              ${row.artistLine && html`<span class="summary" data-fit-allow-break>${row.artistLine}</span>`}
              ${isRelease && row.note && html`<span class="summary" data-fit-allow-break>${row.note}</span>`}
              ${row.roleLine && html`<span class="summary" data-fit-allow-break>${row.roleLine}</span>`}
              ${row.spacedAddress && html`<span class="field-error" data-fit-allow-break>${t('editor-address-has-a-space', { address: row.spacedAddress })}</span>`}
              ${isRelease && row.unlistedLine && html`<span class="summary">${row.unlistedLine}</span>`}
              ${isRelease && html`<span class="summary">${row.draftLabel}</span>`}</span>
            ${!row.outside && html`<span class="go" aria-hidden="true">›</span>`}</button>
          ${!isRelease
            ? html`<${CatalogRowMenu} item=${{ group: row.id, label: row.title }} rowMenu=${row.menu}
              open=${() => onOpen(row.view)} go=${onOpen} above=${pageId} />`
            : row.menu.length > 0 && html`<${MenuControl} row=${true} Icon=${Icon} buttonLabel=${t('editor-more')} accessibleName=${t('editor-more-for', { title: row.title })}
            menuLabel=${t('editor-more-for', { title: row.title })} items=${row.menu}
            onSelect=${(entry) => {
              if (entry.id === 'add-to-list') { onAddToList(row); return; }
              if (entry.id === 'remove') { onRemoveRelease(row); return; }
              if (entry.id === 'roles') { onChangeRoles(row); return; }
              const to = moveTarget(entry.id, row.position, channel.length);
              if (to !== null && !busy) onMove(group.slots, row.position, to);
            }} />`}
          ${link?.canAsk && html`<div class="actions"><button class="button" type="button" disabled=${askBusy}
            aria-label=${t('editor-ask-to-confirm-name', { title: row.title })} onClick=${() => onAsk(link.link)}>${t('editor-ask-to-confirm')}</button></div>`}
        </div>`;
      })}
      ${group.add.map((add) => add.id === 'link-release' ? html`<div key=${add.id}>
        <button class="link-row add" type="button" onClick=${() => setLinkOpen(!linkOpen)}><span class="title">${t('editor-link-a-release')}</span></button>
        ${linkOpen && html`<div class="group"><div class="field"><label for="page-release">${t('editor-release')}</label><div class="field-body">
          <select id="page-release" value=${chosen} onChange=${(event) => setChosen(event.target.value)}><option value="">${t('editor-select-a-release')}</option>
            ${linkCandidates.map((feed) => html`<option value=${feed.id}>${feed.title || feed.path || t('editor-untitled-feed')}</option>`)}</select></div></div>
          <div class="actions"><button class="button action" type="button" disabled=${!chosen || busy} onClick=${onAddLinkedRelease}>${t('editor-add-the-release')}</button></div></div>`}
        </div>` : html`<button class="link-row add" type="button" key=${add.id} disabled=${!add.ready}
          onClick=${add.id === 'add-release' ? onAddRelease : () => onAddPage(add)}><span class="title">${add.label}</span></button>`)}
    </div>
    <${ErrorNotice} error=${error} />
  </section>`;
}

// The publisher page: the fields, the role and the releases (ADR 0303 item
// 3). Each link changes the draft of this feed and the draft of the release,
// so the page loads both drafts and names each release that changed.
function PublisherPage({ feed, feeds, model, update, bad, draft, go, from, view, onListChanged, onArtwork, onRemoved, connectors }) {
  const narrow = useNarrow();
  const field = (name) => (value, undoField) => update((m) => set(m, name, value), undoField);
  const nav = useContext(NavContext);
  const roleAction = useAction();
  const linkAction = useAction();
  const askAction = useAction();
  const asker = useAskConfirm(askAction, nav.setInbox);
  const [linkRolesRow, setLinkRolesRow] = useState(null);
  // The feeds whose draft the last link or role change altered.
  const [changed, setChanged] = useState([]);
  // The notices of a role change show below the role field, so that the
  // check boxes do not move (task 254 check, finding 1).
  const [roleChanged, setRoleChanged] = useState([]);
  const [chosen, setChosen] = useState('');
  // The row of the Add feeds page that is open, from the first steps (ADR 0260).
  const [addOpen, setAddOpen] = useState(null);
  const openHosts = () => go({ name: 'hosts' });
  // The start role of the form that a row of a new hosting page opens (ADR 0240 item 3).
  const [addRole, setAddRole] = useState(null);
  // The start values of the form that the menu + Add or the add row of a
  // group opens (ADR 0254 items 15 and 17).
  const [addStart, setAddStart] = useState(null);
  // The members of this feed, from `GET /feeds/{id}/members` (ADR 0118 item 9).
  const [members, setMembers] = useState([]);
  const [membersError, setMembersError] = useState(null);
  const memberLoad = useRef(0);
  const loadMembers = () => {
    const request = ++memberLoad.current;
    return api(`/feeds/${feed.id}/members`).then((r) => {
      if (request === memberLoad.current) { setMembers(r.members || []); setMembersError(null); }
    }, (e) => { if (request === memberLoad.current) { setMembers([]); setMembersError(e); } });
  };
  useEffect(() => { loadMembers(); }, [feed.id]);
  const items = model.remote_items;
  // The releases in the sequence of the model (ADR 0303 item 10).
  const rows = items
    .map((entry, index) => ({ index, entry, match: entryFeed(feeds, entry) }))
    .filter((row) => isReleaseEntry(row.entry));
  const linkedIds = new Set(rows.filter((row) => row.match).map((row) => row.match.id));
  const spaced = rows.filter((row) => hasSpace(row.entry.feed_url)).length;
  // The core corrects each address in the draft, and Review shows the change
  // (ADR 0023 item 9).
  const correctSpaces = () => {
    askAction.clear();
    return linkAction.run(async () => {
      if (!await draft.flush()) return;
      const current = await api(`/feeds/${feed.id}/draft`);
      draft.show(await api(`/feeds/${feed.id}/draft/encode-link-spaces`, { method: 'POST', body: { revision: current.revision } }));
    });
  };
  // A release is an album or a playlist (ADR 0086 item 1).
  const candidates = feeds.filter((f) => f.connector_id && isRelease(f) && !linkedIds.has(f.id));
  const roles = feed.publisher_roles || [];
  const otherRoles = (feed.other_roles || []).map(({ role }) => role);
  const savedOtherText = otherRoles.join(', ');
  const [otherText, setOtherText] = useState(null);
  useEffect(() => setOtherText(null), [feed.id, savedOtherText]);
  // "Custom" shows the check boxes also before the first change (ADR 0082
  // item 7).
  const [custom, setCustom] = useState(false);
  const choice = custom ? 'custom' : roleChoice(roles, otherRoles);
  // A role change writes the links, so it needs the host of the feed, as a
  // link does (ADR 0303 item 5).
  const readOnly = !feed.connector_id;
  const roleHintText = roleHint(feed, readOnly);
  // The artist add row of the Releases group. It does not show with a
  // first-step row (ADR 0164 item 1).
  const more = nextStep(feed) === null ? releaseAdd(feed, model.title) : null;
  // The form of a release with the artist of this page as its parent (ADR
  // 0254 item 15).
  const closeAdd = () => { setAddOpen(null); setAddStart(null); };
  const openReleaseForm = (start) => {
    nav.clearReleaseLinkError();
    setAddStart(start || {});
    setAddOpen('release-form');
  };
  const openAddRelease = (start) => {
    start = start || releaseAdd(feed, model.title)?.start || {};
    if (!readOnly && roles.includes('artist')) {
      setAddStart(start || {});
      setAddOpen('artist-releases');
    } else openReleaseForm(start);
  };
  // The groups of the page (ADR 0254 item 13). The group Releases has the
  // sequence of the draft of this feed (ADR 0296 item 1).
  const groups = publisherGroups(feed, feeds, { items, from: view && view.from, linkRoles: draft.linkRoleValues }).map((group) => group.id === 'releases'
    ? {
      ...group,
      spaced,
      rows: group.rows.map((row) => (row.outside ? { ...row,
        linkState: releaseLinkState(nav.inbox, model.podcast_guid || feed.podcast_guid, row.entry.feed_guid) } : row)),
      add: [...group.add, ...(candidates.length > 0 && !readOnly ? [{ id: 'link-release', label: t('editor-link-a-release') }] : [])],
    }
    : group);
  // A move in the group Releases is one edit of the draft of this feed. The
  // history of the draft records it, so that the Undo of the bar removes it
  // (ADR 0296 item 6a). `slots` are the entries that the group shows.
  const moveInGroup = (slots, from, to) => {
    update((m) => set(m, 'remote_items', moveRelease(m.remote_items, slots, from, to)));
  };
  // The menu + Add of the page head (ADR 0254 item 17). `addMenuEntries`
  // leaves out the values that this page cannot add.
  const headAdd = addMenuEntries(releaseAdd(feed, model.title), feed);
  const pickAdd = (entry) => {
    if (entry.id === 'release') { openAddRelease(entry.start); return; }
    setAddRole(entry.start && entry.start.role ? entry.start.role : null);
    setAddStart(entry.start || {});
    setAddOpen(entry.open);
  };

  // The steps of this page for one change of two drafts.
  // The group Releases shows one error, so each action removes the old one.
  const twoDrafts = (action, call) => {
    askAction.clear();
    return changeTwoDrafts(action, { feedId: feed.id, draft, onListChanged, setChanged, call });
  };
  const askConfirm = (link) => {
    linkAction.clear();
    return asker.ask(link);
  };
  // Save and confirm a set of roles (ADR 0082 items 5 and 8).
  // The releases that keep a page of a role (ADR 0257 item 10a).
  const [keptFolds, setKeptFolds] = useState([]);
  const [roleMove, setRoleMove] = useState(null);
  const putRoles = async (body) => {
    const response = await api(`/feeds/${feed.id}/role`, { method: 'PUT', body });
    setKeptFolds(keptRoleFolds(response.kept_role_releases));
    return response.changed;
  };
  // A role change also changes the drafts of other feeds, so it is one
  // operation for Undo (ADR 0228 item 2). The load of the draft keeps the
  // history, so Redo stays after Undo.
  const applyRoles = async (list) => {
    setKeptFolds([]);
    setRoleChanged([]);
    const named = (await putRoles(list)).filter((c) => c.id !== feed.id);
    await draft.load(true);
    await onListChanged();
    setRoleChanged(named);
  };
  const applyRoleSet = async (next) => {
    const before = { roles, other_roles: otherRoles };
    setKeptFolds([]);
    const done = await changeTwoDrafts(roleAction, { feedId: feed.id, draft, onListChanged, setChanged: setRoleChanged, call: () => putRoles(next) });
    setOtherText(null);
    if (done) {
      if (roles.length || otherRoles.length) {
        draft.recordOperation({ undo: () => applyRoles(before), redo: () => applyRoles(next) });
      }
    }
    return done;
  };
  const setRoles = async (next, customChange = false) => {
    if (roleAction.busy) return;
    const result = await roleAction.run(() => api(`/feeds/${feed.id}/role/moves`, { method: 'POST', body: next }));
    if (result === undefined) { setOtherText(null); return; }
    const sheet = roleMovesModel(result, feeds, feed, next.roles, customChange);
    if (sheet) setRoleMove({ sheet, next });
    else await applyRoleSet(next);
  };
  const choose = (value) => {
    if (value === 'custom') { setCustom(true); return; }
    setCustom(false);
    if (FIRST_CLASS_ROLES.includes(value)) setRoles({ roles: [value], other_roles: [] });
  };
  const linkRelease = async (row) => {
    const done = await twoDrafts(linkAction, async () => (await api(`/feeds/${feed.id}/links`, {
      method: 'POST',
      body: { release: row.id },
    })).changed);
    return done;
  };
  const addRelease = async () => {
    if (await linkRelease({ id: Number(chosen) })) setChosen('');
  };
  const removeRow = (row) => {
    if (!row.match) {
      // Studio keeps no link to a feed that is not in the collection. Only
      // this feed changes (ADR 0303 item 13).
      update((m) => set(m, 'remote_items', m.remote_items.filter((e) => e._cid !== row.entry._cid)));
      return;
    }
    twoDrafts(linkAction, async () => (await api(`/feeds/${feed.id}/links/${row.match.id}`, { method: 'DELETE' })).changed);
  };
  const openPage = (page) => go({ name: 'feed', id: feed.id, ...page });
  const shown = {
    channel: (s) => html`<section class="page-section"><h2>${feedKind(feed).label}</h2>
      <div class="group">
        ${showEach(s.fields, {
          title: () => html`<${TextField} id="pub-title" label=${t('editor-title')} value=${model.title} onChange=${field('title')} />`,
          author: () => html`<${TextField} id="pub-author" label=${t('editor-name')} hint=${t('editor-the-name-that-podcast-apps')} value=${model.author} onChange=${field('author')} />`,
          nostr: () => html`<${FeedKeyRow} feedId=${feed.id} model=${model} update=${update} bad=${bad} />`,
          description: () => html`<${TextArea} id="pub-description" label=${t('editor-description')} value=${model.description} onChange=${field('description')} />`,
          artwork: () => html`<${ArtworkRow} summary=${artworkSummary(model, 'feed')} image=${artworkPreview(model, 'feed')} onOpen=${() => onArtwork({ kind: 'feed' })} />`,
          link: () => html`<${TextField} id="pub-link" label=${t('editor-website')} type="url" address="link" bad=${bad} value=${model.link} onChange=${field('link')} />`,
          listing: () => html`<${ListingField} id="pub-listing" feedId=${feed.id} draft=${draft} model=${model} />`,
          explicit: () => html`<${ExplicitField} id="pub-explicit" model=${model} update=${update} />`,
        })}
      </div>
    </section>`,
    members: () => (members.length > 0 || membersError) && html`<section class="page-section"><h2>${t('editor-people')}</h2>
      ${membersError && html`<${LoadErrorNotice} list="members" onRetry=${loadMembers} />`}
      <p class="hint">${memberSectionNote(feedWord(feed))}</p>
      <div class="group">${members.map((m) => html`<button class="link-row" type="button" key=${m.person_id}
        onClick=${() => go({ name: 'person', id: m.person_id })}>
        <${PersonArt} person=${m} />
        <span class="text"><span class="label">${m.name}</span><span class="summary">${memberRowLine(m)}</span></span><span class="go">›</span></button>`)}</div>
    </section>`,
    role: () => html`<section class="page-section"><h2>${t('editor-role')}</h2>
      <div class="group">
        <div class="field">
          <label for="pub-role">${t('editor-role')}</label>
          <div class="field-body">
            <select id="pub-role" value=${choice} disabled=${roleAction.busy || readOnly} onChange=${(e) => choose(e.target.value)}>
              ${choice === '' && html`<option value="" disabled>${t('editor-select-a-role')}</option>`}
              ${FIRST_CLASS_ROLES.map((role) => html`<option value=${role}>${roleWord(role)}</option>`)}
              <option value="custom">${t('editor-custom')}</option>
            </select>
            ${readOnly && html`<span class="hint">${t('editor-to-change-the-roles-connect')}</span>`}
            ${roleHintText && html`<span class="hint">${roleHintText}</span>`}
            ${choice === 'custom' && html`<div class="role-choices" role="group" aria-label=${t('editor-roles')}>
              ${ROLES.map((role) => html`<label class="check"><input type="checkbox" id=${`pub-role-${role}`}
                checked=${roles.includes(role)} disabled=${roleAction.busy || readOnly || (otherRoles.length === 0 && roles.length === 1 && roles[0] === role)}
                onChange=${(e) => setRoles({ roles: toggleRole(roles, role, e.target.checked, otherRoles), other_roles: otherRoles }, true)} /> ${roleWord(role)}</label>`)}
            </div>
            <span class="hint">${t('editor-a-feed-has-one-or')}</span>`}
          </div>
        </div>
        ${choice === 'custom' && html`<${TextField} id="pub-role-other" label=${t('editor-other-roles')}
          hint=${t('editor-a-role-that-is-not')}
          value=${otherText ?? savedOtherText} disabled=${roleAction.busy || readOnly}
          onChange=${(value) => setOtherText(value ?? '')} onBlur=${(event) => {
            const text = event.currentTarget.value;
            if (text !== savedOtherText) {
              setRoles({ roles, other_roles: text.split(',') }, true);
            }
          }} />`}
        ${keptFolds.map((fold, i) => html`<details class="disclosure" key=${`k${i}`}><summary class="link-row"><span class="summary">${fold.summary}</span></summary>
          <div class="form">${fold.names.map((name, j) => html`<div class="link-row static" key=${j}><span class="text">${name}</span></div>`)}</div></details>`)}
        <${ChangedNotices} changed=${roleChanged} go=${go} onClose=${(id) => setRoleChanged((list) => list.filter((c) => c.id !== id))} />
        <${ErrorNotice} error=${publisherError(roleAction.error, publisherRoleText())} />
      </div>
    </section>`,
    feed: (s) => html`<section class="page-section"><h2>${t('editor-feed')}</h2>
      <div class="group feed-group">
        <${ChannelFields} feedId=${feed.id} draft=${draft} model=${model} update=${update} bad=${bad} artistLabel=${t('editor-name')} onArtwork=${onArtwork} fields=${s.fields} />
        ${showEach(s.rows, {
          facts: () => html`<${FeedFacts} feed=${feed} />`,
        })}
      </div>
    </section>`,
  };
  // The first steps of a new publisher feed with no release (ADR 0260 item 8),
  // and the add row of the Releases section (ADR 0164). Each row opens a
  // sheet of the Add feeds page. A new album or playlist becomes a release
  // of this feed before its page opens (ADR 0164 item 3). When the link
  // fails, this page stays and shows the error.
  const first = nextStep(feed);
  const addedFeed = async (f, makeInfo) => {
    if (makeInfo?.linkError) {
      closeAdd();
      await nav.showReleaseLinkError(makeInfo);
      return;
    }
    const linkedByNewFeedRoute = addOpen === 'release-form' || (addOpen === 'album' && first === 'album');
    if (f && !readOnly && !linkedByNewFeedRoute && ['music', 'musicl'].includes(mediumOf(f))) {
      const done = await twoDrafts(linkAction, async () => (await api(`/feeds/${feed.id}/links`, {
        method: 'POST',
        body: { release: f.id },
      })).changed);
      // The new feed is in the collection, so the sheet closes. A second try
      // in the sheet would make a second feed.
      if (!done) { closeAdd(); await onListChanged(); return; }
    } else {
      await onListChanged();
    }
    // A new release with no track opens the import sheet (ADR 0224 item 7).
    if (f && nav && shouldAddTracksAfterNewRelease(makeInfo)) nav.addTracksNext(f.id);
    go(f ? newFeedView(f.id, from) : { name: 'overview' });
  };
  const addMenu = html`<${MenuControl} className="add-menu" buttonLabel=${t('editor-add-2')} accessibleName=${t('editor-add')} menuLabel=${t('editor-add')}
    items=${headAdd} onSelect=${pickAdd} />`;
  const addInGroup = narrow && groups.length > 0;
  const newReleaseError = nav.releaseLinkError?.artistId === feed.id ? nav.releaseLinkError.error : null;
  const releaseError = askAction.error || publisherError(linkAction.error || newReleaseError, publisherRoleText());
  return html`<${ChangedNotices} changed=${changed} go=${go} onClose=${(id) => setChanged((list) => list.filter((c) => c.id !== id))} />
    ${linkRolesRow && html`<${LinkRolesSheet} row=${linkRolesRow} pageRoles=${roles} otherRoles=${feed.other_roles}
      linkRoles=${draft.linkRoleValues[linkRolesRow.entry.rel]?.roles}
      onSave=${(action, selected) => twoDrafts(action, async () => (await api(`/feeds/${feed.id}/links/${linkRolesRow.match.id}`, {
        method: 'PUT', body: selected,
      })).changed)} onClose=${() => setLinkRolesRow(null)} />`}
    ${first === 'album' && html`<div class="group first-step">
      <div class="link-row static first-step-row">
        <span class="step-icon" aria-hidden="true"><${Icon} name=${FIRST_STEPS.album.icon} /></span>
        <span class="text"><span class="label">${FIRST_STEPS.album.title}</span><span class="summary">${FIRST_STEPS.album.line}</span></span>
        <button class="button primary" type="button" onClick=${() => openAddRelease()}>${FIRST_STEPS.album.action}</button>
      </div>
    </div>`}
    ${(first === 'label' || first === 'hosting') && html`<div class="group">${FIRST_STEPS[first].map((step) => html`<button class="link-row" type="button" key=${step.title}
      onClick=${() => { setAddRole(step.role || null); setAddOpen(step.open); }}><span class="step-icon" aria-hidden="true"><${Icon} name=${step.icon} /></span>
      <span class="text"><span class="label">${step.title}</span><span class="summary">${step.line}</span></span><span class="go" aria-hidden="true">›</span></button>`)}</div>`}
    ${addOpen === 'artist-releases' && html`<${GatherPagesSheet} releases=${true} page=${{ ...feed, title: model.title, remote_items: model.remote_items }} feeds=${feeds}
      prepare=${draft.saveFirst} onMoved=${(answer) => nav.catalogChanged(answer)}
      onMake=${() => openReleaseForm(addStart || (more && more.start))} onClose=${closeAdd} />`}
    ${addOpen === 'release-form' && html`<${AddFeedRowSheet} open="album" connectors=${connectors} feeds=${feeds}
      start=${addStart || {}} onAdded=${addedFeed} onConnect=${openHosts} onClose=${closeAdd} />`}
    ${addOpen && addOpen !== 'release-form' && addOpen !== 'artist-releases' && html`<${AddFeedRowSheet} open=${addOpen} connectors=${connectors} feeds=${feeds}
      start=${addStart || firstStart(first, addOpen, model, feed.id, addRole)} onAdded=${addedFeed} onConnect=${openHosts} onClose=${closeAdd} />`}
    ${!addInGroup && html`<div class="page-tools">${addMenu}</div>`}
    ${!groups.some((group) => group.id === 'releases') && html`<${ErrorNotice} error=${releaseError} />`}
    ${groups.map((group, index) => html`<${PageGroup} key=${group.id} group=${group} busy=${linkAction.busy} onMove=${moveInGroup}
      addMenu=${addInGroup && index === 0 ? addMenu : null}
      spaced=${group.spaced || 0} onCorrectSpaces=${correctSpaces} error=${group.id === 'releases' ? releaseError : null}
      onAsk=${askConfirm} askBusy=${askAction.busy}
      linkCandidates=${candidates} chosen=${chosen} setChosen=${setChosen} onAddLinkedRelease=${addRelease}
      onRemoveRelease=${(row) => removeRow({ entry: row.entry, match: feeds.find((f) => f.id === row.id) || null })}
      onAddToList=${linkRelease}
      onChangeRoles=${(row) => setLinkRolesRow({ entry: row.entry, match: feeds.find((f) => f.id === row.id) })}
      pageId=${feed.id}
      onOpen=${(target) => go(target)} onAddRelease=${() => openAddRelease(more && more.start)}
      onAddPage=${(add) => nav.addCatalogPage({ id: feed.id, role: add.id === 'publish-label' ? 'label' : 'artist' })} />`)}
    ${asker.sheet}
    ${showSections(pageSequence('publisher'), shown)}
    <${RoleMoveSheet} move=${roleMove} busy=${roleAction.busy} error=${roleAction.error}
      onApply=${() => applyRoleSet(roleMove.next)} onClose=${() => { setRoleMove(null); setCustom(false); setOtherText(null); }} />`;
}

// ---- The Files page (task 021g, ADR 0036 items 4, 7 to 14) ----
// The user starts a copy or a deletion, and sees each host file of the
// release folder that is not a copy of a library file.

// The summary text of a file that is not in the library (ADR 0204 items
// 6 and 7). `download` is the row of the downloads route, or undefined.
function downloadSummary(download) {
  if (!download) return t('editor-not-in-the-library');
  if (download.state === 'queued') return t('editor-queued');
  if (download.state === 'failed') return t('editor-download-failed');
  return t('editor-downloading-percent', { percent: downloadPercent(download) });
}

function downloadPercent(download) {
  if (!download.total) return 0;
  return Math.min(100, Math.floor((download.bytes / download.total) * 100));
}

// The download controls of an open remote entry (ADR 0204 items 6 and 7,
// ADR 0037): "Download" and "Try again" are actions. "Stop" is normal.
function DownloadControls({ download, busy, onDownload, onStop }) {
  if (!download) {
    return html`<div class="actions">
      <button class="button action" type="button" disabled=${busy} onClick=${onDownload}>${t('editor-download')}</button>
    </div>`;
  }
  if (download.state === 'failed') {
    return html`<div class="download-state">
      <p class="hint error-text" role="alert">${t('editor-the-download-failed')}</p>
      ${download.message && html`<details class="disclosure"><summary class="link-row"><span class="summary">${t('app-details')}</span></summary><p>${download.message}</p></details>`}
      <div class="actions">
        <button class="button action" type="button" disabled=${busy} onClick=${onDownload}>${t('editor-try-again')}</button>
      </div>
    </div>`;
  }
  const percent = downloadPercent(download);
  return html`<div class="download-state">
    <div class="download-bar" role="progressbar" aria-label=${t('editor-download')} aria-valuemin="0" aria-valuemax="100"
      aria-valuenow=${percent}><span style=${`width: ${percent}%`}></span></div>
    <p class="hint">${download.state === 'queued' ? t('editor-queued') : download.total ? t('editor-size-of-size', { done: sizeText(download.bytes), total: sizeText(download.total) }) : sizeText(download.bytes)}</p>
    <div class="actions">
      <button class="button" type="button" disabled=${busy} onClick=${onStop}>${t('editor-stop')}</button>
    </div>
  </div>`;
}

// The text of a pending operation on a file.
const PENDING_TEXT = { get delete() { return t('editor-deletion-pending'); }, get hold() { return t('editor-stays-after-the-write'); } };

// One copy of a library file on a host (ADR 0180 items 13 to 16). The copy
// that the feed uses has no action. Every other copy can become the copy
// that the feed uses, or can be deleted.
function CopyRow({ copy, connectors, busy, onReference, onDelete, onUndo }) {
  const name = connectorName(connectors, copy.connector_id);
  if (copy.pending) {
    const text = PENDING_TEXT[copy.pending.kind] || t('editor-copy-pending');
    return html`<div class="copy-row">
      <span class="title">${name}</span>
      <span class="sub mono" data-fit-allow-break>${copy.path}</span>
      <span class="sub">${text}</span>
      <div class="actions">
        <button class="button" type="button" disabled=${busy} onClick=${() => onUndo(copy.pending.operation_id)}>${t('editor-undo')}</button>
      </div>
    </div>`;
  }
  if (copy.in_use) {
    return html`<div class="copy-row">
      <span class="title">${name}</span>
      <span class="sub mono" data-fit-allow-break>${copy.path}</span>
      ${copy.url && html`<span class="sub mono" data-fit-allow-break>${copy.url}</span>`}
      <span class="sub">${t('editor-used-by-the-feed')}</span>
    </div>`;
  }
  return html`<div class="copy-row">
    <span class="title">${name}</span>
    <span class="sub mono" data-fit-allow-break>${copy.path}</span>
    ${copy.url && html`<span class="sub mono" data-fit-allow-break>${copy.url}</span>`}
    <div class="actions">
      <button class="button destructive" type="button" disabled=${busy} onClick=${() => onDelete(copy.connector_id, copy.path)}>${t('editor-delete')}</button>
      <button class="button action" type="button" disabled=${busy} onClick=${() => onReference(copy.connector_id)}>${t('editor-use-this-copy')}</button>
    </div>
  </div>`;
}

// One library file, as a summary line that opens to show each of its
// copies (ADR 0028, ADR 0036 items 11 and 12). The badge reuses the
// format label of `FileRows` above. `.file-rows` holds the open rows with
// no empty space between them (review of milestone 7a).
//
// The entry shows one "Copy to" button for each host that has no copy of
// the file and no pending copy of it yet (ADR 0037). Each pending copy of
// the file, from `pending_copies`, shows its own row with its actions.
function FileEntry({ file, defaultHost, connectors, busy, download, onDownload, onStop, onOperation, onUndo, onAgain, onSave }) {
  // On a server that holds no assets, the status line names the state of
  // the file (ADR 0105). `mode.holdAssets` is true on the desktop.
  const mode = assetMode();
  const state = fileState(file, mode);
  const status = fileStatus(file, mode) ?? (file.local
    ? t('editor-copy-count', { count: file.copies.length })
    : downloadSummary(download));
  const summary = html`<span class="badge">${formatLabel(file.media_type)}</span>
    <span class="title">${file.path}</span>
    <span class=${state === null ? 'sub' : 'sub file-status'}>${file.in_use ? t('editor-in-use') : t('editor-not-in-use')} · ${status}</span>`;
  const hostName = connectorName(connectors, defaultHost);
  const reference = (connectorId) => onOperation({ op: 'reference', file: file.id, connector_id: connectorId, from_url: file.url });
  const del = (connectorId, path) => onOperation({ op: 'delete', connector_id: connectorId, path });
  // A copy of a remote file asks first (ADR 0204 item 12). The size comes
  // from the row.
  const askFirst = async () => file.local || !mode.holdAssets
    || await askConfirm(CONFIRMS.downloadFirst(file.size > 0 ? sizeText(file.size) : null));
  const copyTo = async (connectorId) => {
    if (await askFirst()) onOperation({ op: 'copy', file: file.id, connector_id: connectorId });
  };
  const sizeDiffers = file.local && file.length_in_feed != null && file.length_in_feed > 0
    && file.length_in_feed !== file.size;
  const takenHosts = [
    ...file.copies.map((c) => c.connector_id),
    ...file.pending_copies.map((p) => p.connector_id),
  ];
  const copyTargets = canCopyFile(file) ? connectors.filter((c) => !takenHosts.includes(c.id)) : [];
  return html`<${EntryRow} group="library-files" cid=${file.id} summary=${summary}>
    <div class="file-rows">
      ${state === 'removed' && html`<div class="notice error" role="alert"><strong>${ENTRY_TEXT.removed().strong}</strong> ${ENTRY_TEXT.removed().text}</div>
        <${AddFileAgain} file=${file} busy=${busy} onAgain=${onAgain} />`}
      ${state === 'pending' && ENTRY_TEXT.pending(displayDate(file.expires_at * 1000), hostName).map((text) => html`<p class="hint" key=${text}>${text}</p>`)}
      ${state === 'on_host' && html`<p class="hint">${ENTRY_TEXT.on_host(connectorName(connectors, file.copies[0].connector_id))}</p>`}
      ${state === 'server_only' && html`<div class="notice error" role="alert"><strong>${ENTRY_TEXT.server_only(hostName).strong}</strong> ${ENTRY_TEXT.server_only(hostName).text}</div>`}
      ${!file.local && mode.holdAssets && html`<p class="hint">${t('editor-not-in-the-library-studio')}</p>`}
      ${!file.local && mode.holdAssets && html`<${DownloadControls} download=${download} busy=${busy}
        onDownload=${() => onDownload(file.id)} onStop=${() => onStop(file.id)} />`}
      ${sizeDiffers && html`<p class="hint">${t('editor-the-feed-gives-size', { feed: sizeText(file.length_in_feed), file: sizeText(file.size) })}</p>`}
      ${file.local && file.copies.length === 0 && file.pending_copies.length === 0 && state === null
        && html`<p class="hint">${t('editor-studio-sends-this-file-to')}</p>`}
      ${canDownloadToDevice(file, mode) && html`<div class="actions">
        <button class="button action" type="button" disabled=${busy} onClick=${() => onSave(file.id)}>${t('editor-download-to-this-device')}</button>
      </div>`}
      ${canCopyFile(file) && file.copies.map((copy) => html`<${CopyRow} key=${`${copy.connector_id}-${copy.path}`} copy=${copy}
        connectors=${connectors} busy=${busy} onReference=${reference} onDelete=${del} onUndo=${onUndo} />`)}
      ${file.pending_copies.map((pending) => html`<div class="copy-row" key=${`pending-${pending.operation_id}`}>
        <span class="title">${t('editor-copy-to-pending', { host: connectorName(connectors, pending.connector_id) })}</span>
        <span class="sub mono" data-fit-allow-break>${pending.path}</span>
        <div class="actions">
          <button class="button destructive" type="button" disabled=${busy} onClick=${() => onUndo(pending.operation_id)}>${t('editor-delete')}</button>
          <button class="button action" type="button" disabled=${busy} onClick=${() => reference(pending.connector_id)}>${t('editor-use-this-copy')}</button>
        </div>
      </div>`)}
      ${copyTargets.length > 0 && html`<div class="actions">
        ${copyTargets.map((c) => html`<button key=${c.id} class="button action" type="button" disabled=${busy}
          onClick=${() => copyTo(c.id)}>${t('editor-copy-to', { host: c.name })}</button>`)}
      </div>`}
    </div>
  <//>`;
}

// "Add the File Again" for a removed file (ADR 0105 item 10). The user
// selects the same file. The upload route checks the name and the bytes.
function AddFileAgain({ file, busy, onAgain }) {
  const input = useRef(null);
  const [sent, setSent] = useState(null);
  const again = useAction();
  const choose = (e) => {
    const [picked] = e.target.files;
    e.target.value = '';
    if (!picked) return;
    setSent(0);
    again.run(() => onAgain(file, picked, setSent)).finally(() => setSent(null));
  };
  return html`<div class="actions">
    <input ref=${input} class="visually-hidden" type="file" tabindex="-1" aria-label=${t('editor-select-file-again', { path: file.path })}
      accept=${file.media_type || undefined} onChange=${choose} />
    <button class="button action" type="button" disabled=${busy || again.busy} onClick=${() => input.current.click()}>
      ${again.busy ? t('editor-adding-percent', { percent: progressPercent(sent || 0, file.size) }) : t('editor-add-the-file-again')}</button>
  </div>
  <${ErrorNotice} error=${again.error} />`;
}

// A host file of the release folder that is not a copy of a library file
// (ADR 0036 item 11, ADR 0037). A pending operation takes over the row
// with "Undo". A file that the feed uses keeps its "Delete" button, but
// disabled, since the user must take the file out of the feed first.
function OtherFileRow({ file, connectors, busy, onDelete, onUndo }) {
  const base = `${connectorName(connectors, file.connector_id)} · ${sizeText(file.size)}`;
  if (file.pending) {
    const text = PENDING_TEXT[file.pending.kind] || t('editor-copy-pending');
    return html`<div class="alt-enclosure">
      <span class="title">${file.path}</span>
      <span class="sub">${base} · ${text}</span>
      <button class="button" type="button" disabled=${busy} onClick=${() => onUndo(file.pending.operation_id)}>${t('editor-undo')}</button>
    </div>`;
  }
  if (file.pointer) {
    return html`<div class="alt-enclosure">
      <span class="title">${file.path}</span>
      <span class="sub">${base} · ${t('editor-pointer-to-the-new-address')}</span>
    </div>`;
  }
  // The feed XML of a feed of the library is the feed itself. The page
  // does not offer to delete it (ADR 0035 item 17).
  if (file.feed_xml) {
    return html`<div class="alt-enclosure">
      <span class="title">${file.path}</span>
      <span class="sub">${base} · ${t('editor-the-feed-file')}</span>
    </div>`;
  }
  if (file.in_use) {
    return html`<div class="alt-enclosure">
      <span class="title">${file.path}</span>
      <span class="sub">${base} · ${t('editor-used-by-the-feed')} · ${t('editor-remove-it-from-the-feed')}</span>
      <button class="button destructive" type="button" disabled>${t('editor-delete')}</button>
    </div>`;
  }
  return html`<div class="alt-enclosure">
    <span class="title">${file.path}</span>
    <span class="sub">${base}</span>
    <button class="button destructive" type="button" disabled=${busy} onClick=${() => onDelete(file.connector_id, file.path)}>${t('editor-delete')}</button>
  </div>`;
}

// One difference of the library folder (ADR 0204 items 13 to 15, ADR
// 0037). `file` is the row of the files route for a missing or a changed
// file. `onAct` sends the decision of the user. An error shows in the row.
function ChangeRow({ difference, file, busy, onAct }) {
  const row = useAction();
  const act = (body) => row.run(() => onAct(body));
  const off = busy || row.busy;
  const path = (words) => html`<span class="mono" data-fit-allow-break>${words}</span>`;
  let text;
  let buttons;
  if (difference.kind === 'new') {
    text = tNodes('editor-new-file', { path }, { path: difference.path, size: sizeText(difference.size) });
    buttons = html`<button class="button action" type="button" disabled=${off}
      onClick=${() => act({ action: 'add', path: difference.path })}>${t('editor-add-to-the-library')}</button>`;
  } else if (difference.kind === 'missing') {
    const hasSource = fileHasSource(file);
    text = tNodes('editor-missing-file', { path }, { path: difference.path });
    buttons = html`<button class="button destructive" type="button" disabled=${off}
        onClick=${async () => {
          if (hasSource || await askConfirm(CONFIRMS.forgetFile(difference.path))) {
            await act({ action: 'forget', file: difference.file });
          }
        }}>${hasSource ? t('editor-forget-the-file') : t('editor-forget-the-file-2')}</button>
      ${hasSource && html`<button class="button action" type="button" disabled=${off}
        onClick=${() => act({ action: 'download', file: difference.file })}>${t('editor-download-again')}</button>`}`;
  } else {
    const hasCopy = file && file.copies.length > 0;
    text = file
      ? tNodes('editor-changed-file-was', { path }, { path: difference.path, size: sizeText(difference.size), was: sizeText(file.size) })
      : tNodes('editor-changed-file', { path }, { path: difference.path, size: sizeText(difference.size) });
    buttons = html`<button class="button destructive" type="button" disabled=${off || !hasCopy}
        onClick=${async () => {
          if (await askConfirm(CONFIRMS.restoreHostedCopy(difference.path))) {
            await act({ action: 'restore', file: difference.file });
          }
        }}>${t('editor-restore-the-hosted-copy')}</button>
      <button class="button action" type="button" disabled=${off}
        onClick=${() => act({ action: 'use_new', file: difference.file })}>${t('editor-use-the-new-file')}</button>
      ${!hasCopy && html`<span class="sub">${t('editor-no-copy-on-a-file')}</span>`}`;
  }
  return html`<div class="change-row">
    <span class="title">${text}</span>
    <div class="actions">${buttons}</div>
    <${ErrorNotice} error=${row.error} />
  </div>`;
}

// The sheet "Move This Release…" (ADR 0148 items 1 to 6, ADR 0180 item 2).
// The core gives the plan of each file host and each value of "What moves".
// `start` is the first file host of the select.
function MoveReleaseSheet({ open, feed, connectors, start, onDone, onClose }) {
  const source = isPodcast(feed) ? 'podcast' : 'release';
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  const [target, setTarget] = useState(null);
  const [plan, setPlan] = useState(null);
  const [deleteLater, setDeleteLater] = useState(true);
  const [wait, setWait] = useState(30);
  const [what, setWhat] = useState(MOVE_SCOPES[0].value);
  const { busy, error, run } = useAction();
  const other = connectors.find((c) => c.id !== feed.connector_id);
  const chosen = target ?? start ?? (other ? other.id : null);
  useEffect(() => {
    if (!open || chosen === null) { setPlan(null); return undefined; }
    let live = true;
    setPlan(null);
    run(async () => {
      const found = await api(`/feeds/${feed.id}/move/plan?connector_id=${chosen}&what=${what}`);
      if (live) { setPlan(found); setWait(found.default_wait_days); }
    });
    return () => { live = false; };
  }, [open, chosen, what, feed.id]);
  // `replace` is true only from "Replace the File" (ADR 0178 item 6).
  const add = (replace) => run(() => hold(async () => {
    await api(`/feeds/${feed.id}/move`, { method: 'POST', body: { connector_id: chosen, delete_later: deleteLater, wait_days: wait, what, replace } });
    await onDone();
    ref.current.close();
  }));
  const stays = plan ? stayRows(plan) : [];
  const refusal = existsRefusalView(error, connectors);
  const hasOld = plan && plan.from_connector_ids.length > 0;
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="move-release-title" onClose=${() => { setTarget(null); setWhat(MOVE_SCOPES[0].value); onClose(); }}>
    <header>
      <h2 id="move-release-title">${t('editor-move-release', { title: feed.title || t('editor-this-release', { source }) })}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body form">
      <div class="group move-group">
        <div class="field"><label for="move-release-what">${t('editor-what-moves')}</label>
          <select id="move-release-what" class="button" value=${what} disabled=${busy}
            onChange=${(e) => setWhat(e.target.value)}>
            ${MOVE_SCOPES.map((scope) => html`<option value=${scope.value}>${scope.label}</option>`)}
          </select></div>
        <${HostPicker} groups=${hostPickerGroups('hosts', connectors)} value=${chosen} Icon=${Icon} label=${t('editor-to-this-file-host')}
          disabled=${busy} onChange=${(entry) => setTarget(Number(entry.id))} />
      </div>
      ${refusal
        ? html`<div class="notice error" role="alert"><strong>${refusal.title}</strong>
          <p>${breakableValues(refusal.text, error.details.path)}</p>
          ${refusal.facts.map((row) => html`<p key=${row.label}>${tNodes('editor-label-and-value', {
            value: (words) => html`<span class=${row.mono ? 'mono breakable-value' : ''} data-fit-allow-break=${row.mono || undefined}>${words}</span>`,
          }, { label: row.label, value: row.value })}</p>`)}
          <p>${refusal.note}</p>
          <div class="actions"><button class="button" type="button" disabled=${busy}
            onClick=${() => add(true)}>${refusal.replace}</button></div></div>`
        : html`<${ErrorNotice} error=${error} />`}
      ${plan && html`<section class="page-section"><h2>${t('editor-the-plan')}</h2>
        <div class="group move-group">
          ${planRows(plan, connectors).map((row) => html`<div class="link-row static" key=${row.label}>
            <span class="label">${row.label}</span><span class="summary">${row.value}</span></div>`)}
          ${stays.map((row) => html`<div class="link-row static" key=${row.name}>
            <span class="label mono key-text">${row.name}</span><span class="summary">${row.text}</span></div>`)}
        </div>
        ${plan.nothing_to_move && html`<p class="hint">${t('editor-each-file-of-this-release', { source })}</p>`}
      </section>`}
      ${plan && plan.feed.moves && html`<${DomainLine} domain=${feed.address_host} />`}
      ${hasOld && html`<div class="group move-group">
        <div class="move-check"><label class="check"><input type="checkbox" checked=${deleteLater}
            onChange=${(e) => setDeleteLater(e.target.checked)} /> ${deleteLabel(plan, connectors)}</label>
          <p class="hint">${deleteNote(deleteLater)}</p></div>
        <div class="field"><label for="move-release-wait">${t('editor-keep-the-old-files-for')}</label>
          <select id="move-release-wait" class="button" value=${wait} disabled=${!deleteLater}
            onChange=${(e) => setWait(Number(e.target.value))}>
            ${plan.wait_choices.map((days) => html`<option value=${days}>${waitLabel(days)}</option>`)}
          </select></div>
      </div>`}
    </div>
    <footer>
      <button class="button" type="button" disabled=${held} onClick=${() => ref.current.close()}>${t('editor-cancel')}</button>
      <button class="button primary" type="button" disabled=${addDisabled(plan, busy, error)} onClick=${() => add(false)}>${t('editor-add-to-the-draft')}</button>
    </footer>
  </dialog>`;
}

// The sheet "Move All Releases…" of a file host (ADR 0148 items 16 to 19). The
// result is a change set, so the shell opens its review.
export function MoveAllSheet({ open, connector, connectors, onMoved, onClose }) {
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  const others = connectors.filter((c) => c.id !== connector.id);
  const [target, setTarget] = useState(null);
  const [deleteLater, setDeleteLater] = useState(true);
  const [wait, setWait] = useState(30);
  const { busy, error, run } = useAction();
  const chosen = target ?? (others[0] ? others[0].id : null);
  const add = () => run(() => hold(async () => {
    const made = await api('/change-sets/move', {
      method: 'POST',
      body: { from: connector.id, to: chosen, delete_later: deleteLater, wait_days: wait },
    });
    await onMoved(made.id);
    ref.current?.close();
  }));
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby=${`move-all-title-${connector.id}`} onClose=${onClose}>
    <header>
      <h2 id=${`move-all-title-${connector.id}`}>${t('editor-move-all-releases-from', { host: connector.name })}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button>
    </header>
    <div class="body form">
      <div class="group move-group">
        <${HostPicker} groups=${hostPickerGroups('hosts', others)} value=${chosen} Icon=${Icon} label=${t('editor-to-this-file-host')}
          disabled=${busy} onChange=${(entry) => setTarget(Number(entry.id))} />
      </div>
      <div class="group move-group">
        <div class="move-check"><label class="check"><input type="checkbox" checked=${deleteLater}
            onChange=${(e) => setDeleteLater(e.target.checked)} /> ${deleteAllLabel(connector.name)}</label>
          <p class="hint">${deleteNote(deleteLater)}</p></div>
        <div class="field"><label for=${`move-all-wait-${connector.id}`}>${t('editor-keep-the-old-files-for')}</label>
          <select id=${`move-all-wait-${connector.id}`} class="button" value=${wait} disabled=${!deleteLater}
            onChange=${(e) => setWait(Number(e.target.value))}>
            ${[7, 30, 90].map((days) => html`<option value=${days}>${waitLabel(days)}</option>`)}
          </select></div>
      </div>
      <p class="hint">${t('editor-the-next-page-shows-the')}</p>
      <${ErrorNotice} error=${error} />
    </div>
    <footer>
      <button class="button" type="button" disabled=${held} onClick=${() => ref.current.close()}>${t('editor-cancel')}</button>
      <button class="button primary" type="button" disabled=${busy || chosen === null} onClick=${add}>${t('editor-review-the-changes')}</button>
    </footer>
  </dialog>`;
}

// One move that waits, or that is ready (ADR 0148 items 8, 10 and 11). The core
// gives its state.
function WaitingMoveEntry({ move, connectors, busy, onDelete, onKeep, onDeleteNow }) {
  if (move.ready) {
    const notice = readyNotice(move, connectors);
    return html`<div class="notice download-notice" role="status">
      <span><strong>${notice.strong}</strong> ${notice.text}</span>
      <div class="actions">
        <button class="button action" type="button" disabled=${busy} onClick=${() => onDelete(move)}>${t('editor-review-the-deletion')}</button>
        <button class="button" type="button" disabled=${busy} onClick=${() => onKeep(move)}>${t('editor-keep-the-files')}</button>
      </div>
    </div>`;
  }
  const view = waitingView(move, connectors);
  return html`<div class="group">
      <div class="link-row static"><span class="label">${view.title}</span><span class="summary">${view.summary}</span></div>
      ${view.rows.map((row) => html`<div class="link-row static" key=${row.label}>
        <span class="label">${row.label}</span><span class="summary">${row.value}</span></div>`)}
    </div>
    <div class="actions">
      <button class="button destructive" type="button" disabled=${busy} onClick=${() => onDeleteNow(move)}>${t('editor-delete-now')}</button>
      <button class="button" type="button" disabled=${busy} onClick=${() => onKeep(move)}>${t('editor-keep-the-files')}</button>
    </div>`;
}

// The sheet of "Change…" for the library folder of a release (ADR 0180 items
// 5 to 11). The desktop app opens the folder dialog of the system. A different
// shell shows the folders of the library folder, one level at a time. The core
// refuses a path outside the library folder, with its cause.
function LibraryFolderSheet({ open, path, defaultPath, onMove, onClose }) {
  const ref = useSheet(open);
  const [held, hold] = useHold(ref);
  const [folders, setFolders] = useState([]);
  const [target, setTarget] = useState(path || '');
  const [parent, setParent] = useState('');
  const [newFolderName, setNewFolderName] = useState('');
  const [addingFolder, setAddingFolder] = useState(false);
  const action = useAction();
  useEffect(() => {
    if (!open) return;
    setTarget(path || '');
    action.run(async () => {
      const answer = await api(`/library/folders${parent ? `?parent=${encodeURIComponent(parent)}` : ''}`);
      setFolders(answer.folders || []);
    });
  }, [open, path, parent]);
  const choose = () => action.run(async () => {
    // The dialog starts at the typed folder (ADR 0226 items 1 to 4).
    const answer = await api('/choose-folder', { method: 'POST', body: { start: target } });
    if (answer.path) setTarget(answer.path);
  });
  const makeFolder = () => action.run(async () => {
    const name = newFolderName.trim();
    if (!name) return;
    const answer = await api('/library/folders', { method: 'POST', body: { parent, name } });
    setFolders((items) => byName([...items, name], (item) => item));
    setParent(answer.parent || parent);
    setTarget(answer.path);
    setNewFolderName('');
    setAddingFolder(false);
  });
  const desktopApp = inDesktopApp();
  const move = () => action.run(() => hold(async () => {
    await onMove(target);
    ref.current.close();
  }));
  return html`<dialog ref=${ref} class="sheet small" aria-labelledby="library-folder-title" onClose=${onClose}>
    <header><h2 id="library-folder-title">${t('editor-change-library-folder')}</h2>
      <button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${held} onClick=${() => ref.current.close()}>✕</button></header>
    <div class="body form">
      <div class="group rows">
        <div class="link-row static"><span class="text"><span class="label">${t('editor-selected-folder')}</span>
          <span class="summary mono address-text" data-fit-allow-break aria-live="polite">${target}</span></span></div>
      </div>
      <div class="actions">
        ${desktopApp && html`<button class="button" type="button" disabled=${action.busy} onClick=${choose}>${t('editor-choose-folder')}</button>`}
        <button class="button" type="button" disabled=${action.busy} onClick=${() => setTarget(defaultPath || '')}>${t('editor-default')}</button>
        ${!desktopApp && !addingFolder && html`<button class="button" type="button" onClick=${() => setAddingFolder(true)}>${t('editor-new-folder')}</button>`}
      </div>
      ${!desktopApp && addingFolder && html`<div class="group rows">
        <div class="field"><label for="new-library-folder">${parent ? t('editor-new-folder-in', { folder: parent }) : t('editor-new-folder-2')}</label>
          <input id="new-library-folder" value=${newFolderName} onInput=${(event) => setNewFolderName(event.target.value)} /></div>
        <div class="actions"><button class="button" type="button" onClick=${() => { setAddingFolder(false); setNewFolderName(''); }}>${t('editor-cancel')}</button>
          <button class="button" type="button" disabled=${action.busy || !newFolderName.trim()} onClick=${makeFolder}>${t('editor-create-folder')}</button></div>
      </div>`}
      ${!desktopApp && html`<section class="page-section"><h2>${parent ? t('editor-in-folder', { folder: parent }) : t('editor-in-the-library-folder')}</h2>
        <div class="group rows folder-browser">
          ${parent && html`<button class="link-row" type="button" onClick=${() => setParent(parent.split('/').slice(0, -1).join('/'))}>
            <span class="go" aria-hidden="true">‹</span><span class="text"><span class="label">${t('editor-up-one-level')}</span></span></button>`}
          ${folders.map((folder) => {
            const child = parent ? `${parent}/${folder}` : folder;
            return html`<button class="link-row" key=${child} type="button" onClick=${() => { setTarget(child); setParent(child); }}>
              <span class="text"><span class="label address-text" data-fit-allow-break>${folder}</span></span><span class="go" aria-hidden="true">›</span></button>`;
          })}
          ${!parent && folders.length === 0 && html`<p class="hint">${t('editor-the-library-folder-has-no')}</p>`}
        </div></section>`}
      <${ErrorNotice} error=${action.error} action=${t('editor-studio-could-not-set-up')} onRetry=${action.retry} />
    </div>
    <footer><button class="button" type="button" disabled=${held} onClick=${() => ref.current.close()}>${t('editor-cancel')}</button>
      <button class="button primary" type="button" disabled=${action.busy || !target.trim()} onClick=${move}>${t('editor-move-the-folder')}</button></footer>
  </dialog>`;
}

// The Files page: the host of the release, each of its library files with
// their copies, and each other host file of its release folder (ADR 0036
// items 4, 7, 9 and 11; task 021g, task 022b). `onOpsChanged` tells the
// shell that the host operations of the draft changed, so that it loads
// the draft again (ADR 0036 item 14). `reloadKey` changes after a write,
// after a discard of the draft and after an "Undo" in the review sheet, so
// the page loads the files route again (review of milestone 7a, visual
// check of task 022).
function FilesPage({ feed, connectors, onOpsChanged, reloadKey, differences, onRescan }) {
  const source = isPodcast(feed) ? 'podcast' : 'release';
  const [data, setData] = useState(null);
  const [error, setError] = useState(null);
  const [libraryFolderOpen, setLibraryFolderOpen] = useState(false);
  const { busy, error: opError, run } = useAction();
  const scan = useAction();
  // The moves that wait (ADR 0148 item 8), and the sheet of a release move.
  const [moves, setMoves] = useState([]);
  const [movesError, setMovesError] = useState(null);
  const [moving, setMoving] = useState(null);
  const loadMoves = () => api(`/feeds/${feed.id}/moves`).then((r) => { setMoves(r.moves); setMovesError(null); }, (e) => { setMoves([]); setMovesError(e); });
  useEffect(() => { loadMoves(); }, [feed.id, reloadKey]);
  // The row "Music Index" of a move reads again until the index follows
  // the new address.
  const indexReads = useRef(0);
  useEffect(() => { indexReads.current = 0; }, [feed.id, reloadKey]);
  const readIndexAgain = indexNeedsRead(moves, indexReads.current);
  useEffect(() => {
    if (!readIndexAgain) return undefined;
    const timer = setInterval(() => {
      indexReads.current += 1;
      loadMoves();
    }, INDEX_READ_AGAIN_MS);
    return () => clearInterval(timer);
  }, [readIndexAgain, feed.id]);
  // The downloads of this feed, from the downloads route.
  const [downloads, setDownloads] = useState([]);
  const lastActive = useRef(new Set());

  const load = async () => {
    try {
      setData(await api(`/feeds/${feed.id}/files`));
      setError(null);
    } catch (e) {
      setError(e);
    }
  };
  // A different feed clears the list. A reload of the same feed keeps the
  // list, so that the open entry stays open.
  const shownFeed = useRef(null);
  useEffect(() => {
    if (shownFeed.current !== feed.id) setData(null);
    shownFeed.current = feed.id;
    load();
  }, [feed.id, reloadKey]);

  // Read the downloads. A file that was queued or running before, and is
  // not in the list now, is complete or stopped. The page then loads the
  // files route again. A failed download stays in the list.
  const loadDownloads = async () => {
    // A server that holds no assets has no downloads (ADR 0105 item 14).
    if (!assetMode().holdAssets) return;
    try {
      const list = (await api(`/feeds/${feed.id}/downloads`)).downloads;
      const active = new Set(list.filter((d) => d.state !== 'failed').map((d) => d.file_id));
      const finished = [...lastActive.current].some((id) => !list.some((d) => d.file_id === id));
      lastActive.current = active;
      setDownloads(list);
      if (finished) await load();
    } catch (_) { /* The next pass tries again. */ }
  };
  useEffect(() => {
    lastActive.current = new Set();
    setDownloads([]);
    loadDownloads();
  }, [feed.id]);
  const activeCount = downloads.filter((d) => d.state !== 'failed').length;
  // While a download is queued or running, read the list each second.
  useEffect(() => {
    if (activeCount === 0) return undefined;
    const timer = setInterval(loadDownloads, 1000);
    return () => clearInterval(timer);
  }, [feed.id, activeCount]);

  const startDownloads = (body) => run(async () => {
    await api(`/feeds/${feed.id}/downloads`, { method: 'POST', body });
    await loadDownloads();
  });
  const stopDownload = (fileId) => run(async () => {
    await api(`/feeds/${feed.id}/downloads/${fileId}`, { method: 'DELETE' });
    await loadDownloads();
    await load();
  });
  const stopAll = () => run(async () => {
    for (const d of downloads.filter((x) => x.state !== 'failed')) {
      await api(`/feeds/${feed.id}/downloads/${d.file_id}`, { method: 'DELETE' });
    }
    await loadDownloads();
    await load();
  });

  // Each host that holds something of this release: its own host, the
  // default host of its files, and each host of a copy or an other file.
  const releaseHosts = () => {
    if (!data) return [];
    const ids = new Set();
    if (feed.connector_id) ids.add(feed.connector_id);
    if (data.files_connector_id) ids.add(data.files_connector_id);
    for (const file of data.files) {
      if (file.connector_id) ids.add(file.connector_id);
      for (const copy of file.copies) ids.add(copy.connector_id);
    }
    for (const extra of data.other_host_files) ids.add(extra.connector_id);
    return [...ids];
  };

  const runScan = () => scan.run(async () => {
    for (const id of releaseHosts()) {
      await api(`/hosts/${id}/scan`, { method: 'POST' });
    }
    await load();
  });

  const runLibraryScan = () => scan.run(async () => { await onRescan(); await load(); });

  // "Add the File Again": the upload routes take the path of the removed
  // file in `replace` (ADR 0105 item 10). The core checks the name and the
  // bytes. The shell loads the draft again, since the row has its bytes now.
  const addAgain = async (file, picked, onProgress) => {
    await sendInParts(feed.id, picked, { replace: file.path, onProgress });
    await load();
    onOpsChanged();
  };

  // "Download to This Device": get a ticket for the file, and save it
  // with `saveTicket` (ADR 0105 item 15).
  const saveToDevice = (fileId) => run(async () => {
    const { ticket } = await api('/media/tickets', { method: 'POST', body: { file: fileId } });
    saveTicket(ticket);
  });

  // Send the decision of the user for one difference. Then scan again and
  // load the files again. A new file replaces the bytes of the feed, so
  // the shell loads the draft again. A download starts for "Download
  // again" and "Restore".
  const changeLibrary = async (body) => {
    await api(`/feeds/${feed.id}/library-changes`, { method: 'POST', body });
    await onRescan();
    await load();
    if (body.action === 'use_new') onOpsChanged();
    if (body.action === 'download' || body.action === 'restore') await loadDownloads();
  };

  // The pending move with its method and its two addresses, from the last
  // route answer. The files route gives only the host and the path, so a
  // page load asks the diff route.
  const [moveInfo, setMoveInfo] = useState(null);
  const moveMethod = moveInfo ? moveInfo.method : 'pointer';
  const pendingMove = data && data.feed_move;
  useEffect(() => {
    if (!pendingMove) return;
    api(`/feeds/${feed.id}/diff`).then(
      (d) => { if (d.feed_move) setMoveInfo(d.feed_move); },
      () => { /* The hint keeps the pointer text with no addresses. */ });
  }, [feed.id, pendingMove && pendingMove.connector_id, reloadKey]);

  // "Review the Deletion" puts a deletion of each old copy in the draft, and
  // Review shows them (ADR 0148 items 10 and 12).
  const deleteOldFiles = (move) => run(async () => {
    await api(`/feeds/${feed.id}/moves/delete`, { method: 'POST', body: { records: move.records } });
    onOpsChanged();
    await load();
    window.dispatchEvent(new CustomEvent(OPEN_REVIEW, { detail: { feedId: feed.id } }));
  });
  const deleteOldFilesNow = async (move) => {
    const host = connectorName(connectors, move.connector_id);
    if (await askConfirm(CONFIRMS.deleteOldFilesNow(move.records.length, host))) deleteOldFiles(move);
  };
  const keepOldFiles = (move) => run(async () => {
    await api(`/feeds/${feed.id}/moves/keep`, { method: 'POST', body: { records: move.records } });
    await loadMoves();
  });
  const afterReleaseMove = async () => {
    onOpsChanged();
    await load();
    await loadDownloads();
  };

  const setFileHost = (path, body) => run(async () => {
    await api(path, { method: 'PUT', body });
    await load();
  });

  // Each operation reloads the files route, so that the page shows the
  // mark of each pending copy and each pending deletion at once (review
  // of milestone 7a).
  const addOperation = (body) => run(async () => {
    await api(`/feeds/${feed.id}/operations`, { method: 'POST', body });
    onOpsChanged();
    await load();
    // The route of a remote file queued its download.
    await loadDownloads();
  });

  // Take a pending operation out of the draft, such as a copy or a
  // deletion that the user no longer wants (task 022b).
  const undoOperation = (operationId) => run(async () => {
    await api(`/feeds/${feed.id}/operations/${operationId}`, { method: 'DELETE' });
    onOpsChanged();
    await load();
  });

  if (error) return html`<section class="page-section"><${ErrorNotice} error=${error} /></section>`;
  if (!data) return html`<section class="page-section"><p class="hint" role="status">${t('editor-loading-the-files')}</p></section>`;

  const defaultHost = data.files_connector_id ?? feed.connector_id;
  const mode = assetMode();
  const missing = mode.holdAssets ? 0 : missingCount(data.files);
  const newAddress = newFeedAddressLine(data);
  const hostRows = fileHostRows(feed, data, connectors);
  const libraryRow = libraryFolderRow(data);
  const moveLibraryFolder = async (path) => {
    await api(`/feeds/${feed.id}/library-folder`, { method: 'PUT', body: { path } });
    await load();
  };

  const partMove = data.feed_move && data.files_stay > 0
    ? partMoveNotice(data.files_stay, data.feed_move.connector_id, feed.connector_id, connectors) : null;

  return html`${!mode.holdAssets && html`<div class="notice" role="status"><strong>${SERVER_NOTICE.strong}</strong> ${SERVER_NOTICE.text}</div>`}
    ${partMove && html`<div class="notice download-notice" role="status">
      <span><strong>${partMove.strong}</strong> ${partMove.text}</span>
      <div class="actions"><button class="button action" type="button" disabled=${busy}
        onClick=${() => setMoving({ start: data.feed_move.connector_id })}>${t('editor-move-the-files-too')}</button></div>
    </div>`}
    ${missing > 0 && html`<div class="notice error" role="alert"><strong>${missingNotice(missing).strong}</strong> ${missingNotice(missing).text}</div>`}
    ${differences.length > 0 && html`<section class="page-section"><h2>${t('editor-changes-in-the-library-folder')}</h2>
      <div class="group">
        ${differences.map((difference) => html`<${ChangeRow}
          key=${`${difference.kind}-${difference.file ?? difference.path}`} difference=${difference}
          file=${data.files.find((f) => f.id === difference.file)} busy=${busy} onAct=${changeLibrary} />`)}
      </div>
    </section>`}

    <section class="page-section"><h2>${t('editor-file-hosts')}</h2>
      <div class="group">
        ${hostRows.map((row) => html`<div class="link-row static" key=${row.label}><span class="text">
          <span class="label">${row.label}</span><span class="summary">${row.host}</span>
          ${row.address && html`<span class="summary mono" data-fit-allow-break>${row.address}</span>`}</span></div>`)}
      </div>
      ${data.feed_move && html`<p class="hint">${tNodes('editor-the-feed-moves-to', {
        url: (words) => html`<span class="mono" data-fit-allow-break>${words}</span>`,
        from: (words) => html`<span class="mono" data-fit-allow-break>${words}</span>`,
      }, {
        host: connectorName(connectors, data.feed_move.connector_id),
        at: moveInfo && moveInfo.url ? 'url' : 'none',
        url: (moveInfo && moveInfo.url) || '',
        before: moveInfo && moveInfo.from_url ? 'url' : 'none',
        from: (moveInfo && moveInfo.from_url) || '',
        method: moveMethod === 'redirect' ? 'redirect' : 'pointer',
      })}</p>`}
      ${newAddress && html`<p class="hint">${tNodes('editor-the-feed-file-names', { address: (words) => html`<span class="mono" data-fit-allow-break>${words}</span>` }, { url: newAddress })}</p>`}
      <div class="actions">
        ${connectors.length > 1 && html`<button class="button action" type="button" disabled=${busy}
          onClick=${() => setMoving({ start: null })}>${t('editor-move-this-release', { source })}</button>`}
        <button class="button action" type="button" disabled=${scan.busy} onClick=${runScan}>
          ${scan.busy ? t('editor-scanning') : t('editor-scan-the-file-hosts')}</button>
      </div>
      <${ErrorNotice} error=${scan.error} />
      <${ErrorNotice} error=${opError} />
    </section>

    ${libraryRow && html`<section class="page-section"><h2>${t('editor-on-this-computer')}</h2>
      <div class="group">
        <div class="link-row static"><span class="text"><span class="label">${t('editor-release-folder', { source })}</span>
          <span class="summary mono" data-fit-allow-break>${libraryRow.path}</span></span>
          <div class="actions">
            <button class="button" type="button" disabled=${busy} onClick=${() => setLibraryFolderOpen(true)}>${t('editor-change-2')}</button>
          </div>
        </div>
      </div>
      <div class="actions"><button class="button action" type="button" disabled=${scan.busy} onClick=${runLibraryScan}>
        ${t('editor-scan-the-library-folder')}</button></div>
    </section>`}

    ${movesError && html`<${LoadErrorNotice} list="moves" onRetry=${loadMoves} />`}
    ${moves.length > 0 && html`<section class="page-section"><h2>${t('editor-old-files-to-delete')}</h2>
      ${moves.map((move) => html`<${WaitingMoveEntry} key=${move.records[0]} move=${move} connectors=${connectors} busy=${busy}
        onDelete=${deleteOldFiles} onDeleteNow=${deleteOldFilesNow} onKeep=${keepOldFiles} />`)}
    </section>`}

    <${MoveReleaseSheet} open=${moving !== null} feed=${feed} connectors=${connectors} start=${moving && moving.start}
      onDone=${afterReleaseMove} onClose=${() => setMoving(null)} />
    <${LibraryFolderSheet} open=${libraryFolderOpen} path=${data.library_folder_path} defaultPath=${data.default_library_folder_path} onMove=${moveLibraryFolder}
      onClose=${() => setLibraryFolderOpen(false)} />

    <section class="page-section"><h2>${t('editor-library-files')}</h2>
      ${mode.holdAssets && data.remote_count > 0 && html`<div class="notice download-notice">
        <span>${activeCount > 0
          ? t('editor-downloading-files', { count: activeCount })
          : t('editor-files-not-in-the-library', { count: data.remote_count, size: sizeText(data.remote_bytes) })}</span>
        <div class="actions">
          ${activeCount > 0
            ? html`<button class="button" type="button" disabled=${busy} onClick=${stopAll}>${t('editor-stop-all')}</button>`
            : html`<button class="button action" type="button" disabled=${busy} onClick=${() => startDownloads({ all: true })}>${t('editor-download-all')}</button>`}
        </div>
      </div>`}
      ${data.files.length === 0 && html`<p class="hint">${t('editor-no-files-yet')}</p>`}
      ${data.files.length > 0 && html`<div class="group">
        ${byName(data.files, (file) => file.path).map((file) => html`<${FileEntry} key=${file.id} file=${file} defaultHost=${defaultHost}
          connectors=${connectors} busy=${busy} onOperation=${addOperation} onUndo=${undoOperation}
          download=${downloads.find((d) => d.file_id === file.id)}
          onDownload=${(fileId) => startDownloads({ files: [fileId] })} onStop=${stopDownload}
          onAgain=${addAgain} onSave=${saveToDevice}
          onChanged=${(path, body) => setFileHost(path, body)} />`)}
      </div>`}
    </section>

    ${data.other_host_files.length > 0 && html`<section class="page-section"><h2>${t('editor-other-files-on-the-file')}</h2>
      <div class="group">
        ${byName(data.other_host_files, (extra) => extra.path).map((extra) => html`<${OtherFileRow}
          key=${`${extra.connector_id}-${extra.path}`} file=${extra} connectors=${connectors} busy=${busy}
          onDelete=${(connectorId, path) => addOperation({ op: 'delete', connector_id: connectorId, path })}
          onUndo=${undoOperation} />`)}
      </div>
    </section>`}`;
}

// Read the duration of one audio file in the browser, from its metadata
// only. Gives whole seconds, or null when the file does not load in 20
// seconds or gives no finite duration (ADR 0290 items 2, 4 and 5).
function readAudioDuration(address) {
  return new Promise((resolve) => {
    const audio = new Audio();
    let done = false;
    const finish = (seconds) => {
      if (done) return;
      done = true;
      clearTimeout(timer);
      audio.removeEventListener('loadedmetadata', loaded);
      audio.removeEventListener('error', failed);
      audio.src = '';
      resolve(seconds);
    };
    const loaded = () => finish(Number.isFinite(audio.duration) ? Math.floor(audio.duration) : null);
    const failed = () => finish(null);
    const timer = setTimeout(failed, 20000);
    audio.preload = 'metadata';
    audio.addEventListener('loadedmetadata', loaded, { once: true });
    audio.addEventListener('error', failed, { once: true });
    audio.src = address;
    audio.load();
  });
}

// Read at most three file durations at a time. Use addresses without the OP3 prefix (ADR 0076 item 3).
async function readDurations(model, entries) {
  const queue = durationItems(model, entries);
  const seconds = new Map();
  let failed = 0;
  const worker = async () => {
    while (queue.length) {
      const item = queue.shift();
      const address = item?.enclosure?.url ? plainAddress(item.enclosure.url) : null;
      const value = address ? await readAudioDuration(address) : null;
      if (value == null) failed += 1;
      else seconds.set(String(item._cid), value);
    }
  };
  await Promise.all(Array.from({ length: Math.min(3, queue.length) }, worker));
  return { seconds, result: { read: seconds.size, failed } };
}

// The sheet "Feed Check" (ADR 0302 items 21 and 72 to 77). The rows come from the
// core. The reads run one time at page open and at **Check Again** (ADR 0388
// item 18). The
// duration read runs only after its button (ADR 0290 item 6). **Show What to
// Do** and **Show the Ways** open their sheet in place of this one, with
// **‹ Feed Check**.
function FeedCheckSheet({ feed, model, update, check, release, open, onPress, onClose, actionBusy, actionError }) {
  const [nested, setNested] = useState(null);
  const [copied, setCopied] = useState(false);
  const [durationResult, setDurationResult] = useState(null);
  const [readingDurations, setReadingDurations] = useState(false);
  const sheetRef = useRef(null);
  const [held, hold] = useHold(sheetRef);
  useEffect(() => {
    if (open && !sheetRef.current?.open) sheetRef.current?.showModal();
  }, [open, nested]);
  const [grants, setGrants] = useState(null);
  useEffect(() => {
    if (!open) return;
    api(`/feeds/${feed.id}/grants`).then(setGrants, () => {});
  }, [feed.id, open]);
  const answer = check.check;
  const grant = hasFeedGrant(grants);
  const texts = checkTexts(answer, { grant, release });
  const kind = isPodcast(feed) ? 'episode' : 'track';
  const rows = checkRows(answer, { release, kind });
  const duration = durationRow(answer, durationResult, feed);
  const pubDate = pubDateRow(answer, kind);
  const unreadable = unreadableRows(answer);
  const busy = check.reading || check.repairing !== null;
  const closeSheet = () => { setNested(null); onClose(); };
  const showNested = (row) => { setCopied(false); setNested(row); };
  // The sheet stays open during a repair and during the duration read, so that
  // the user sees the result.
  const press = (row) => (row.action === 'repair' ? hold(() => onPress(row, showNested)) : onPress(row, showNested));
  const startDurationRead = () => hold(async () => {
    if (readingDurations || !duration) return;
    setReadingDurations(true);
    try {
      const read = await readDurations(model, duration.entries);
      // One edit, so one Undo removes each duration (ADR 0290 item 3).
      if (read.seconds.size > 0) update((current) => withDurations(current, read.seconds, model));
      setDurationResult(read.result);
    } finally {
      setReadingDurations(false);
    }
  });
  const copyReport = (report) => {
    if (navigator.clipboard) navigator.clipboard.writeText(report).then(() => setCopied(true), () => {});
  };
  if (!open) return null;
  if (nested && nested.action === 'show-copy') return html`<dialog ref=${sheetRef} key=${nested.key} class="sheet small index-sheet" aria-labelledby="copy-other-title" onClose=${closeSheet}>
    <header><h2 id="copy-other-title">${COPY_SHEET_TEXT.title}</h2><button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} onClick=${closeSheet}>✕</button></header>
    <div class="body"><p>${COPY_SHEET_TEXT.paragraphs[0]}</p><p>${COPY_SHEET_TEXT.paragraphs[1]}</p><pre class="report mono">${nested.report.split('\n').map((line, index) => {
      const guid = /^Feed GUID: (\S+)$/.exec(line);
      return html`${index > 0 ? '\n' : ''}${guid ? breakableValues(line, guid[1]) : breakableText(line)}`;
    })}</pre></div>
    <footer><button class="button" type="button" onClick=${() => setNested(null)}>${t('editor-feed-check')}</button><button class="button" type="button" onClick=${closeSheet}>${t('editor-close')}</button><button class="button primary" type="button" onClick=${() => copyReport(nested.report)}>${copied ? t('editor-copied') : t('editor-copy-the-report')}</button></footer>
  </dialog>`;
  if (nested && nested.action === 'show-ways') return html`<dialog ref=${sheetRef} key=${nested.key} class="sheet small index-sheet" aria-labelledby="index-ways-title" onClose=${closeSheet}>
    <header><h2 id="index-ways-title">${WAYS_SHEET_TEXT.title}</h2><button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} onClick=${closeSheet}>✕</button></header>
    <div class="body"><p>${tNodes('editor-music-index-reads-this-feed', { address: (words) => html`<code class="mono" data-fit-allow-break>${words}</code>` }, { url: nested.indexAddress ?? '' })}</p>
      <div class="group rows"><div class="way"><span class="way-title">${WAYS_SHEET_TEXT.ways[0].title}</span><span class="way-text">${tNodes('editor-ask-the-old-host-for', { address: (words) => html`<span data-fit-allow-break>${words}</span>` }, { url: feed.public_url ?? '' })}</span></div>
        <div class="way"><span class="way-title">${WAYS_SHEET_TEXT.ways[1].title}</span><span class="way-text">${WAYS_SHEET_TEXT.ways[1].text}</span></div></div></div>
    <footer><button class="button" type="button" onClick=${() => setNested(null)}>${t('editor-feed-check')}</button><button class="button" type="button" onClick=${closeSheet}>${t('editor-close')}</button></footer>
  </dialog>`;
  return html`<dialog ref=${sheetRef} class="sheet" aria-labelledby="feed-check-title" onClose=${closeSheet}>
    <header><h2 id="feed-check-title">${t('editor-feed-check-of', { title: feed.title || t('editor-untitled-feed') })}</h2><button class="button quiet icon-button" type="button" aria-label=${t('editor-close')} disabled=${held} onClick=${closeSheet}>✕</button></header>
    <div class="body">
      ${texts.readOnly && html`<p class="hint">${texts.readOnly}</p>`}
      ${texts.grant && html`<div class="notice" role="status">${texts.grant}</div>`}
      <${ErrorNotice} error=${actionError} action=${t('editor-studio-could-not-add-the-release')} />
      <${ErrorNotice} error=${check.error} />
      ${texts.reading && (!check.error || check.reading) && html`<p class="hint" role="status">${texts.reading}</p>`}
      ${texts.none && !check.failed && html`<p class="hint">${texts.none}</p>`}
      ${(duration || pubDate) && html`<div class="group rows host-ops">
        ${duration && html`<div class="host-op-row">
          <span class="text"><span class="title">${duration.title}</span>${duration.text && html`<span class="sub" role="status">${duration.text}</span>`}</span>
          ${duration.button && html`<button class="button" type="button" disabled=${busy || actionBusy || readingDurations}
            onClick=${startDurationRead}>${readingDurations ? t('editor-reading') : duration.button}</button>`}
        </div>`}
        ${pubDate && html`<div class="host-op-row">
          <span class="text"><span class="title">${pubDate.title}</span></span>
          ${pubDate.button && html`<button class="button" type="button" disabled=${busy || actionBusy}
            onClick=${() => press({ ...pubDate, key: 'no_pub_date|release-date' })}>${pubDate.button}</button>`}
        </div>`}
      </div>`}
      ${!duration && durationResult && html`<p class="hint" role="status">${durationReadText(durationResult)}</p>`}
      ${(rows.length > 0 || unreadable.length > 0) && html`<div class="group rows host-ops">
        ${rows.map((row) => html`<div class="host-op-row" key=${row.key}>
          <span class=${`kind${row.warning ? ' warning' : ''}${row.stop ? ' stop' : ''}`}>${row.level}</span>
          <span class="text">
            <span class="title">${row.title}</span>
            ${row.reason && html`<span class="sub">${breakableText(row.reason)}</span>`}
            ${check.refused && check.refused.key === row.key && html`<span class="sub field-error" role="alert">${check.refused.message}</span>`}
          </span>
          ${row.button && html`<button class="button" type="button" disabled=${busy || actionBusy}
            onClick=${() => press(row)}>${check.repairing === row.key ? t('editor-working') : row.button}</button>`}
          ${row.secondButton && html`<button class="button" type="button" disabled=${busy || actionBusy}
            onClick=${() => press({ ...row, button: row.secondButton, action: row.secondAction, body: row.secondBody })}>${row.secondButton}</button>`}
        </div>`)}
        ${unreadable.map((row) => html`<div class="host-op-row" key=${row.key}>
          <span class="kind">${row.level}</span><span class="text"><span class="title mono" data-fit-allow-break>${row.title}</span><span class="sub">${row.reason}</span></span>
        </div>`)}
      </div>`}
      ${answer?.index_line && html`<p class="hint index-line">${answer.index_line}</p>`}
    </div>
    <footer><button class="button" type="button" disabled=${held} onClick=${closeSheet}>${t('editor-close')}</button><button class="button" type="button" disabled=${busy}
      onClick=${() => check.readAgain()}>${check.reading ? t('editor-checking') : t('editor-check-again')}</button></footer>
  </dialog>`;
}

// A draft that cannot open shows no save status above its notice.
const draftStatusText = (draft) => (cannotOpen(draft) ? null : STATUS[draft.status]);

function DraftErrorNotice({ feedId, draft, feed }) {
  if (draft.error?.code === 'folder_copy_not_uploaded') return html`<${FolderCopyNotice} feedId=${feedId} draft=${draft} source=${isPodcast(feed || {}) ? 'podcast' : 'release'} />`;
  if (cannotOpen(draft)) {
    return html`<${ErrorNotice} error=${draft.error} action=${draftOpenFailureTitle(draft, isMusic(feed || {}))} alwaysRetry=${draft.error?.code === 'feed_file_missing'} onRetry=${() => draft.load(true)} />`;
  }
  return html`<${ErrorNotice} error=${draft.error} action=${draft.error?.code === 'put_back_failed' ? undefined : t('editor-studio-could-not-save-the-change')}
    onRetry=${draft.error?.code === 'put_back_failed' ? () => draft.load(true) : () => draft.flush()} />`;
}

function FolderCopyNotice({ feedId, draft, source }) {
  const choice = useAction();
  const choose = (value) => choice.run(async () => {
    draft.show(await api(`/feeds/${feedId}/draft/folder-copy`, { method: 'POST', body: value }));
  });
  return html`<div class="notice warning" role="alert">
    <div class="change-row">
      <span class="title">${t('editor-your-release-folder-has-a', { source })}</span>
      <div class="actions">
        <button class="button action" type="button" disabled=${choice.busy} onClick=${() => choose('keep_my_copy')}>${t('editor-keep-my-copy')}</button>
        <button class="button primary" type="button" disabled=${choice.busy} onClick=${() => choose('use_hosted_file')}>${t('editor-use-the-hosted-file')}</button>
      </div>
    </div>
    <${ErrorNotice} error=${choice.error} />
  </div>`;
}

// The album editor shows one page of the typed model of the draft: the
// album, the credits, the recipients or one track (task 014c step 3). The
// shell loads the draft and shows its toolbar. This component does not call
// useDraft (ADR 0029 item 4).
export function AlbumEditor({ feed, feeds, draft, view, go, adding, onAdding, importing, onImporting, onRemoved, connectors, onOpsChanged, filesReloadKey, differences, onRescan, onListChanged, artwork, onArtwork, check, addRecipient, onAddRecipientOpened, checkOpen, onCloseCheck, onPressFinding, findingActionBusy, findingActionError, release }) {
  const { model, update } = draft;
  // **Use** and **Use All** change the draft in one Undo step (ADR 0280
  // items 4 and 5). **Use All** also adds the proposals with no field.
  const people = currentPeopleProposals(draft.proposals, model);
  const useProposal = (selected) => update((m) => applyProposals(m, [selected], withCids), null);
  const useAll = (personId) => {
    const person = draft.proposals?.find((entry) => entry.person_id === personId);
    if (person) update((m) => applyProposals(m, person.proposals, withCids), null);
  };
  const page = view.page || 'album';
  const itemTarget = view.itemField && itemFieldTarget(model, view.itemField, view.itemGuid);
  const track = itemTarget?.track || view.track;
  const trackIndex = model && page === 'track' ? trackIndexOf(model.items, track) : -1;
  const liveIndex = model && page === 'live' ? (model.live_items || []).findIndex((live) => isLiveItem(live, track)) : -1;
  const addLive = useAction();
  const [feedMove, setFeedMove] = useState(null);
  useEffect(() => {
    // The detail is the feed ID, or the feed ID with the file host that the
    // sheet starts with (ADR 0211 item 17).
    const openMove = (event) => {
      const detail = event.detail;
      if (detail === feed.id) setFeedMove({ start: null });
      else if (detail && detail.id === feed.id) setFeedMove({ start: detail.start ?? null });
    };
    const openDeleteReview = async () => {
      await draft.reload();
      window.dispatchEvent(new CustomEvent(OPEN_REVIEW, { detail: { feedId: feed.id } }));
    };
    window.addEventListener(OPEN_FEED_MOVE, openMove);
    window.addEventListener(OPEN_DELETE_REVIEW, openDeleteReview);
    return () => {
      window.removeEventListener(OPEN_FEED_MOVE, openMove);
      window.removeEventListener(OPEN_DELETE_REVIEW, openDeleteReview);
    };
  }, [feed.id, draft.load]);
  // When the track got its GUID, put the new key in the view, so that the
  // tree shows the current track.
  const currentKey = trackIndex === -1 ? null : trackKeys(model.items)[trackIndex];
  useEffect(() => {
    if (view.itemField && model) {
      const { itemField, itemGuid, ...target } = view;
      go(itemTarget ? { ...target, track: itemTarget.track } : { name: 'feed', id: feed.id }, { replace: true });
    } else if (currentKey && currentKey !== view.track) {
      go({ ...view, track: currentKey }, { replace: true });
    }
  }, [currentKey, view.track, view.itemField, model]);
  // A live show that the model does not have gives the tab Live Shows, so
  // that the bar, the tabs and the body agree.
  const liveGone = view.itemField ? null : viewAfterLiveGone(view, model);
  useEffect(() => { if (liveGone) go(liveGone, { replace: true }); }, [Boolean(liveGone), view.track]);
  // The track of an open track sheet. A key that no track has closes the
  // sheet (ADR 0070).
  const artworkTrack = model && artwork && artwork.kind === 'track'
    ? trackIndexOf(model.items, artwork.key) : -1;
  const staleArtwork = Boolean(model && artwork && artwork.kind === 'track' && artworkTrack === -1);
  useEffect(() => { if (staleArtwork) onArtwork(null); }, [staleArtwork]);
  if (!model) {
    return html`<div class="page">${draftStatusText(draft) && html`<p class="hint" role="status">${draftStatusText(draft)}</p>`}
      <${DraftErrorNotice} feedId=${feed.id} draft=${draft} feed=${feed} /></div>`;
  }
  // A publisher feed has the publisher page and the Files page only (ADR
  // 0041 item 3).
  const publisher = isPublisher(feed);
  const playlist = isPlaylist(feed);
  const podcast = isPodcast(feed);
  let body;
  // When the track key of the view is not in the model, for example after a
  // write that gave each item a new client ID, the editor shows the album
  // page (task 014c, Architecture).
  if (page === 'settings') {
    body = html`<${SettingsPage} model=${model} update=${update} album=${!publisher && !playlist && !podcast} feedId=${feed.id} bad=${draft.bad}
      op3Tracks=${draft.op3Tracks} feed=${feed} draft=${draft} onRemoved=${onRemoved} onListChanged=${onListChanged} />`;
  } else if (publisher && page !== 'files' && page !== 'credits' && page !== 'recipients') {
    body = html`<${PublisherPage} feed=${feed} feeds=${feeds} model=${model} update=${update} bad=${draft.bad}
      draft=${draft} go=${go} from=${pageLevel(feed.id, view.from)} view=${view}
      onListChanged=${onListChanged} onArtwork=${onArtwork} onRemoved=${onRemoved} connectors=${connectors} />`;
  } else if (playlist && page === 'tracks') {
    body = html`<${PlaylistTracksPage} feed=${feed} model=${model} update=${update} />`;
  } else if (playlist && page !== 'recipients' && page !== 'files') {
    body = html`<${PlaylistPage} feed=${feed} feeds=${feeds} draft=${draft} model=${model} update=${update} bad=${draft.bad} go=${go} onRemoved=${onRemoved} onListChanged=${onListChanged} onArtwork=${onArtwork} />`;
  } else if (page === 'track' && trackIndex !== -1) {
    // A key for each entry, so that one track or show does not keep the
    // state of the one before it, for example an open "Properties".
    body = html`<${TrackPage} key=${model.items[trackIndex]._cid} feed=${feed} model=${model} update=${update} bad=${draft.bad} trackIndex=${trackIndex} go=${go} onArtwork=${onArtwork} view=${view} />`;
  } else if (page === 'live' && liveIndex !== -1 && !publisher && !playlist) {
    body = html`<${LivePage} key=${model.live_items[liveIndex]._cid} feed=${feed} model=${model} update=${update} bad=${draft.bad} liveIndex=${liveIndex} draft=${draft} go=${go} onAdding=${onAdding} />`;
  } else if (page === 'lives' && !publisher && !playlist) {
    body = html`<${LiveShowsPage} feed=${feed} model=${model} go=${go} onAdding=${onAdding} connectors=${connectors} draft=${draft} />`;
  } else if (page === 'credits' && !podcast) {
    body = html`<${CreditsPage} model=${model} update=${update} bad=${draft.bad} />`;
  } else if (page === 'recipients') {
    body = html`<${RecipientsPage} kind=${podcast ? 'episode' : 'track'} model=${model} update=${update} bad=${draft.bad} openAdd=${addRecipient} onAddOpened=${onAddRecipientOpened} wrongAddresses=${wrongAddressSet(check.check)} />`;
  } else if (page === 'files') {
    body = html`<${FilesPage} feed=${feed} connectors=${connectors} onOpsChanged=${onOpsChanged} reloadKey=${filesReloadKey}
      differences=${differences} onRescan=${onRescan} />`;
  } else if (podcast) {
    body = html`<${PodcastPage} feed=${feed} model=${model} update=${update} bad=${draft.bad} draft=${draft}
      onArtwork=${onArtwork} go=${go} onImporting=${onImporting} />`;
  } else {
    // The release fields apply to each feed with the medium `music` (ADR 0256).
    body = html`<${AlbumPage} feed=${feed} feeds=${feeds} model=${model} update=${update} bad=${draft.bad} draft=${draft} go=${go}
      onAdding=${onAdding} onImporting=${onImporting} onRemoved=${onRemoved} onListChanged=${onListChanged} onArtwork=${onArtwork}
      release=${isMusic(feed)} />`;
  }
  const insertItems = (items, added) => podcast && episodeInsertPosition(items) === 0
    ? [...added.toReversed(), ...items]
    : [...items, ...added];
  const onAdd = (item) => {
    const [added] = withCids([item]);
    update((m) => set(m, 'items', insertItems(m.items, [added])));
    onAdding(false);
    go({ name: 'feed', id: feed.id, page: 'track', track: trackKeys([added])[0] });
  };
  // The route adds the live item to the draft. Then the page shows the
  // draft of the response and opens the page of the new show.
  const repeated = model ? showToRepeat(adding, model) : null;
  const onAddLive = ({ title, start }) => addLive.run(async () => {
    await draft.saveFirst();
    const response = await api(`/feeds/${feed.id}/live-items`, { method: 'POST', body: { title, start, next_after: repeated ? repeated.item.guid : undefined } });
    draft.show(response);
    onAdding(false);
    const added = response.model.live_items[response.model.live_items.length - 1];
    go({ name: 'feed', id: feed.id, page: 'live', track: liveKey(added) });
  });
  // The import sheet already sent each file to the draft of this feed. Add
  // the tracks that it built, and the image that it chose for the album, to
  // the model (task architecture).
  const onImport = (tracks, albumImageUrl) => {
    const added = withCids(tracks);
    update((m) => {
      const withImage = albumImageUrl ? { ...m, image: albumImageUrl } : m;
      return set(withImage, 'items', insertItems(withImage.items, added));
    });
    onImporting(false);
    const episode = podcast && added.at(-1);
    go(episode ? { name: 'feed', id: feed.id, page: 'track', track: trackKeys([episode])[0] }
      : { name: 'feed', id: feed.id });
  };
  const proposalView = proposalsPanelView({ people });
  return html`<${PickerContext.Provider} value=${{ feedId: feed.id, connectors, draft, onOpsChanged, model, check, onPressFinding, findingActionBusy, podcast }}><${ChangeContext.Provider} value=${{ draft, changedPlaces: draft.changedPlaces || { fields: [], new_entries: [], removed_from: [] } }}><${ProposalContext.Provider} value=${{ proposals: flatProposals(people), useProposal }}><div class="page">
    ${draft.grantBlocked && (() => {
      const n = draftBlockedNotice(draft.grantBlocked);
      return html`<div class="notice" role="status"><strong>${n.title}</strong> ${n.text}</div>`;
    })()}
    ${proposalView && html`<section class="page-section"><h2>${proposalView.title}</h2><div class="group">
      ${proposalView.groups.map((group) => html`<div class="link-row static" key=${group.personId}><span class="text">
        <span class="label">${group.name}</span><span class="summary">${group.summary}</span></span>
        <button class="button action" type="button" onClick=${() => useAll(group.personId)}>${group.button}</button></div>`)}</div></section>`}
    ${podcast && draft.error && html`<${DraftErrorNotice} feedId=${feed.id} draft=${draft} feed=${feed} />`}
    ${body}
    <${FeedCheckSheet} feed=${feed} model=${model} update=${update} check=${check} release=${release} open=${checkOpen}
      onPress=${onPressFinding} onClose=${onCloseCheck} actionBusy=${findingActionBusy} actionError=${findingActionError} />
    ${artwork && !staleArtwork && html`<${ArtworkSheet} feed=${feed} model=${model} update=${update} bad=${draft.bad} artwork=${artwork}
      trackIndex=${artworkTrack} onClose=${() => onArtwork(null)} />`}
    ${!publisher && !playlist && html`<${AddTrackSheet} kind=${podcast ? 'episode' : 'track'} open=${adding === true} onClose=${() => onAdding(false)} onAdd=${onAdd}
      onFiles=${() => { onAdding(false); onImporting(true); }} />`}
    ${!publisher && !playlist && html`<${AddLiveSheet} open=${adding === 'live' || repeated !== null} ended=${repeated} onOpen=${addLive.clear} onClose=${() => onAdding(false)}
      onAdd=${onAddLive} busy=${addLive.busy} error=${addLive.error} />`}
    ${!publisher && !playlist && html`<${ImportSheet} kind=${podcast ? 'episode' : 'track'} feedId=${feed.id} open=${importing} trackCount=${model.items.length} hasAlbumImage=${Boolean(coverOf(model))}
      onClose=${() => onImporting(false)} onAdd=${onImport}
      onAddress=${() => { onImporting(false); onAdding(true); }} />`}
    <${MoveReleaseSheet} open=${feedMove !== null} feed=${feed} connectors=${connectors} start=${feedMove && feedMove.start}
      onDone=${async () => { await draft.reload(); }} onClose=${() => setFeedMove(null)} />
  </div><//><//><//>`;
}
