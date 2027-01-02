// The Welcome page of a new user and the first steps of an artist page or a
// label page (ADR 0260, task 083). The functions have no Preact and no browser
// state. `app.js` and `editor.js` show the rows and the sheets.
import { isPublisher, releaseStart } from './shell.js';
import { feedFileStart, freeFeedFile } from './addfeeds.js';
import { writablePages } from './movepages.js';
import { hostPickerGroups } from './hostpicker.js';
import { acceptsFile, wrongKindText, uploadOptions } from './picker.js';
import { t } from './text.js';
import { pageError } from './errors.js';

// The texts of the Welcome page (ADR 0260 items 2 and 3).
export const WELCOME = {
  get title() { return t('welcome-welcome-to-studio'); },
  get intro() { return t('welcome-studio-publishes-your-music-so'); },
  rows: {
    music: { icon: 'music', get title() { return t('welcome-i-make-music'); }, get line() { return t('welcome-start-with-your-artist-page'); } },
    label: { icon: 'tag', get title() { return t('welcome-i-run-a-label'); }, get line() { return t('welcome-start-with-your-label-page'); } },
    hosting: { icon: 'users', get title() { return t('welcome-i-publish-music-for-other'); }, get line() { return t('welcome-start-with-your-publisher-page'); } },
    podcast: { icon: 'play', get title() { return t('welcome-i-make-a-podcast'); }, get line() { return t('welcome-make-a-podcast-draft'); } },
    online: { icon: 'search', get title() { return t('welcome-my-music-is-online-already'); }, get line() { return t('welcome-find-your-artist-or-releases'); } },
  },
  get mspBefore() { return t('welcome-moving-from-msp-2-0'); },
  get mspButton() { return t('welcome-import-the-backups'); },
  get importBefore() { return t('welcome-moving-from-a-different-computer'); },
  get importButton() { return t('welcome-import-an-account'); },
};

// The texts of the file host step (ADR 0122 items 3, 6 and 10). The text of
// item 10 has no caller yet. Task 086c shows it on an expired feed.
export const HOST_STEP = {
  get manual() { return t('welcome-for-a-site-with-no'); },
  get temporary() { return t('welcome-kept-for-7-days-pick'); },
  get placeholderGuid() { return t('welcome-studio-cannot-make-the-guid'); },
  get expired() { return t('welcome-the-temporary-area-has-expired'); },
  get placeholderAddress() { return t('welcome-studio-cannot-make-the-address'); },
};

// The texts and the step names of each path (ADR 0260 items 4 to 6).
const PATHS = {
  music: {
    role: 'artist',
    get steps() { return [t('welcome-your-name'), t('welcome-where-it-lives')]; },
    get sheet() { return t('welcome-your-artist-page'); },
    get nameLabel() { return t('welcome-artist-name'); },
    get hint() { return t('welcome-a-band-is-one-artist'); },
    page: 'artist',
  },
  label: {
    role: 'label',
    get steps() { return [t('welcome-label-name'), t('welcome-where-it-lives'), t('welcome-your-first-artist')]; },
    get sheet() { return t('welcome-your-label-page'); },
    get nameLabel() { return t('welcome-label-name'); },
    hint: null,
    page: 'label',
  },
  // ADR 0240 item 3: the third path makes a hosting page.
  hosting: {
    role: 'hosting',
    get steps() { return [t('welcome-your-name'), t('welcome-where-it-lives'), t('welcome-your-first-artist-or-label')]; },
    get sheet() { return t('welcome-your-publisher-page'); },
    get nameLabel() { return t('welcome-your-name'); },
    hint: null,
    page: 'publisher',
  },
};

// The step names of a path, `music`, `label` or `hosting`.
export function welcomeSteps(path) {
  return PATHS[path].steps;
}

// The texts of the sheet of a path: its title, the label of the name, the
// hint of the name and the text of step 2.
export function pathTexts(path) {
  const { sheet, nameLabel, hint, page } = PATHS[path];
  return {
    sheet,
    nameLabel,
    hint,
    where: t('welcome-studio-does-not-keep-your', { page }),
  };
}

// Is the Welcome page shown? It is shown when the collection has no feed (ADR 0260 item 1).
export function showWelcome(feeds) {
  return (feeds || []).length === 0;
}

// The file host choices of step 2 (ADR 0338 items 7 to 10).
export function hostStepModel(connectors, serverMode, path = 'music') {
  const groups = hostPickerGroups('start', connectors || [], HOST_ROWS(serverMode));
  return { groups, value: groups[0].rows[0].id, primary: path === 'music' ? t('welcome-make-the-page') : t('welcome-next') };
}

export function HOST_ROWS(serverMode) {
  return [
    ...(serverMode ? [{ type: 'temporary', icon: 'circle-dashed', title: t('welcome-try-it-here-temporary'), line: HOST_STEP.temporary }] : []),
    { type: 'upload', icon: 'upload', title: t('welcome-upload-it-yourself'), line: serverMode ? t('welcome-for-sites-with-no-api') : t('welcome-a-local-folder-and-sites') },
    { type: 'nsite', icon: 'nostr', title: t('welcome-nostr-site-nsite'), line: t('welcome-a-site-on-nostr-its') },
    { type: 's3', icon: 'cloud', title: t('welcome-s3-or-cloudflare-r2'), line: t('welcome-a-storage-bucket-at-amazon') },
    { type: 'sftp', icon: 'hard-drive', title: t('welcome-sftp-server'), line: t('welcome-your-own-server-or-web') },
  ];
}

export function hostTypeOptions(serverMode, connectors) {
  const hasTemporary = (connectors || []).some((connector) => connector.kind === 'temporary');
  return HOST_ROWS(serverMode).filter((row) => !(hasTemporary && row.type === 'temporary')).map((row) => [row.type, row.title]);
}

export function suggestedHostAddress(answer, fieldValue) {
  const startValue = answer?.base_url ?? '';
  const value = fieldValue ?? startValue;
  return { startValue, value,
    line: startValue && value === startValue ? t('welcome-studio-found-this-address-from') : null };
}

// The form fields are display aids. The core sets the GUID and each address.
export function uploadHostModel(serverMode, keepsNames) {
  return {
    kind: keepsNames && !serverMode ? 'local' : 'manual',
    folder: !serverMode,
    publicAddress: keepsNames,
    keepsAddress: !keepsNames,
    intro: t('welcome-studio-writes-your-pages-you'),
    hint: keepsNames ? t('welcome-without-it-music-apps-cannot') : null,
  };
}

export function firstPageModel(path, name, role = 'artist', childName = '') {
  return {
    question: path === 'label' ? t('welcome-which-artist-releases-music-on', { name: String(name) }) : t('welcome-who-do-you-publish-first'),
    role: path === 'label' ? 'artist' : role,
    chooseRole: path === 'hosting',
    nameLabel: path === 'label' || role === 'artist' ? t('welcome-artist-name') : t('welcome-label-name'),
    hint: path === 'label' ? t('welcome-their-page-goes-on-the') : t('welcome-their-page-goes-on-the-same'),
    disabled: !childName.trim(),
  };
}

export function welcomeChildBody(path, name, connectorId, parentId, role = 'artist') {
  return { ...welcomeBody(path === 'label' || role === 'artist' ? 'music' : 'label', name, connectorId), below_id: parentId };
}

// A retry uses the first page that the sheet made.
export async function makeWelcomePages({ request, path, name, connectorId, childName, role, parent, onParent, feeds = [],
  picture, pictureDone = false, onPicture, upload, removeFile, readDraft, putDraft }) {
  const body = { ...welcomeBody(path, name, connectorId), path: freeFeedFile(name, feeds, connectorId) };
  const first = parent || await request(body);
  if (!parent) onParent(first);
  if (picture && !pictureDone) {
    const facts = await upload(first.id, picture, { ...uploadOptions('cover', {}), place: { kind: 'cover' } });
    if (!acceptsFile('cover', facts)) {
      await removeFile(first.id, facts.library_file_id);
      throw pageError(wrongKindText('cover'), 'wrong_kind');
    }
    const draft = await readDraft(first.id);
    await putDraft(first.id, { revision: draft.revision, model: { ...draft.model, image: facts.url } });
    onPicture();
  }
  if (childName !== null) {
    const reserved = [...feeds, { connector_id: connectorId, path: first.path || body.path }];
    await request({ ...welcomeChildBody(path, childName, connectorId, first.id, role),
      path: freeFeedFile(childName, reserved, connectorId) });
  }
  return first;
}

// The rows of a library setup result. An empty library has one explanatory line.
export function libraryResult(report) {
  const rows = [
    [t('welcome-release-folders'), report.release_folders],
    [t('welcome-feed-files'), report.feed_files],
    [t('welcome-files-moved'), report.moved_files],
  ].filter(([, count]) => count > 0).map(([label, count]) => ({ label, count }));
  return { rows, empty: rows.length === 0 };
}

// The body of `POST /feeds/new` for the first publisher feed of a path (ADR
// 0119 item 7). The name is the title and the author. `feedFileStart` gives
// the path (ADR 0212 item 10).
export function welcomeBody(path, name, connectorId) {
  return {
    connector_id: connectorId,
    path: feedFileStart(name),
    title: name,
    author: name,
    medium: 'publisher',
    role: PATHS[path].role,
  };
}

// The next step of the page of a publisher feed (ADR 0260 item 8, ADR 0240
// item 3). It is `album` for an artist with no release, `label` for a label
// with no release, `hosting` for a hosting page with no page below it, and
// `null` for any other feed. `release_ids` holds the releases
// of the feed, and `child_ids` the publisher feeds below it (ADR 0215).
export function nextStep(feed) {
  if (!feed || !isPublisher(feed)) return null;
  if ((feed.release_ids || []).length > 0 || (feed.child_ids || []).length > 0) return null;
  const role = (feed.publisher_roles || [])[0];
  if (role === 'artist') return 'album';
  if (role === 'label') return 'label';
  if (role === 'hosting') return 'hosting';
  return null;
}

// The add action of the releases of a publisher feed (ADR 0164 items 1, 2
// and 6, ADR 0256 item 4). A writable artist page gets the action. The page
// of the feed shows it only with no first-step row.
export function releaseAdd(feed, name) {
  const start = releaseStart(feed, name);
  return start && { label: t('welcome-add-a-release'), start };
}

// The artist pages that can receive a new release. A read-only page cannot
// receive the link of the new release.
export function releaseArtistChoices(feeds) {
  return writablePages(feeds, 'artist')
    .map((feed) => [String(feed.id), feed.title || feed.path || t('welcome-untitled-feed')]);
}

// The rows of the page of a new publisher feed (ADR 0260 item 8). `open` is
// the row of the Add feeds page that the row opens.
export const FIRST_STEPS = {
  album: {
    icon: 'disc',
    get title() { return t('welcome-add-your-first-release'); },
    get line() { return t('welcome-drop-the-songs-in-studio'); },
    get action() { return t('welcome-add-a-release'); },
    open: 'album',
  },
  label: [
    { icon: 'music', get title() { return t('welcome-add-an-artist'); }, get line() { return t('welcome-make-a-page-for-an'); }, open: 'publisher' },
    { icon: 'disc', get title() { return t('welcome-add-a-release-2'); }, get line() { return t('welcome-make-a-release-on-your'); }, open: 'album' },
  ],
  // ADR 0240 item 3: the rows of the page of a new hosting page. `role` is the
  // start role of the form that the row opens.
  hosting: [
    { icon: 'music', get title() { return t('welcome-add-an-artist'); }, get line() { return t('welcome-make-a-page-for-an-artist'); }, open: 'publisher', role: 'artist' },
    { icon: 'tag', get title() { return t('welcome-add-a-label'); }, get line() { return t('welcome-make-a-page-for-a'); }, open: 'publisher', role: 'label' },
  ],
};

// The start values of the form that a first-step row opens (ADR 0260 item
// 8). An album of an artist starts with the artist as its author. A new
// artist of a label starts with the role `artist`. A new page of a hosting
// page starts with the role of its row, below the hosting page (ADR 0240 item
// 3). These are edit aids, not feed rules (ADR 0065).
export function firstStart(first, open, model, publisherId, role) {
  if (first === 'album' && open === 'album') return { author: (model && model.title) || '', publisher_id: publisherId };
  if (first === 'label' && open === 'publisher') return { role: 'artist' };
  if (first === 'hosting' && open === 'publisher') return { role: role || 'artist', below_id: publisherId };
  return {};
}
