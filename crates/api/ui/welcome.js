// The Welcome page of a new user and the first steps of an artist page or a
// label page (ADR 0260, task 083). The functions have no Preact and no browser
// state. `app.js` and `editor.js` show the rows and the sheets.
import { isPublisher, releaseStart } from './shell.js';
import { feedFileStart, freeFeedFile } from './addfeeds.js';
import { writablePages } from './movepages.js';
import { hostPickerGroups } from './hostpicker.js';
import { acceptsFile, wrongKindText, uploadOptions } from './picker.js';

// The texts of the Welcome page (ADR 0260 items 2 and 3).
export const WELCOME = {
  title: 'Welcome to Studio',
  intro: 'Studio publishes your music so that every music app can play it. What do you want to start with?',
  rows: {
    music: { icon: 'music', title: 'I make music', line: 'Start with your artist page. Your releases go on it.' },
    label: { icon: 'tag', title: 'I run a label', line: 'Start with your label page. Your artists and releases go on it.' },
    hosting: { icon: 'users', title: 'I publish music for other artists', line: 'Start with your publisher page. The artists and labels that you publish go on it.' },
    online: { icon: 'search', title: 'My music is online already', line: 'Find your artist or releases, and bring them into Studio.' },
  },
  mspBefore: 'Moving from MSP 2.0?',
  mspButton: 'Import the Backups',
  importBefore: 'Moving from a different computer or server?',
  importButton: 'Import an Account',
};

// The texts of the file host step (ADR 0122 items 3, 6 and 10). The text of
// item 10 has no caller yet. Task 086c shows it on an expired feed.
export const HOST_STEP = {
  manual: 'For a site with no API, such as Bandzoogle. You upload each file, and Studio tells you which.',
  temporary: 'Kept for 7 days. Pick a real file host to keep your pages.',
  placeholderGuid: 'Studio cannot make the GUID yet. A GUID comes from the public address of the feed, and this file host has none. Studio sets the GUID when the feed gets a public address.',
  expired: 'The temporary area has expired. Move this feed to a real file host.',
  placeholderAddress: 'Studio cannot make the address of this file yet. The address comes from the public address of the feed, and this file host has none. Studio sets the address when the feed gets a public address.',
};

// The texts and the step names of each path (ADR 0260 items 4 to 6).
const PATHS = {
  music: {
    role: 'artist',
    steps: ['Your name', 'Where it lives'],
    sheet: 'Your artist page',
    nameLabel: 'Artist name',
    hint: 'A band is one artist. Add the members later, in People.',
    page: 'artist page',
  },
  label: {
    role: 'label',
    steps: ['Label name', 'Where it lives', 'Your first artist'],
    sheet: 'Your label page',
    nameLabel: 'Label name',
    hint: null,
    page: 'label page',
  },
  // ADR 0240 item 3: the third path makes a hosting page.
  hosting: {
    role: 'hosting',
    steps: ['Your name', 'Where it lives', 'Your first artist or label'],
    sheet: 'Your publisher page',
    nameLabel: 'Your name',
    hint: null,
    page: 'publisher page',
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
    where: `Studio does not keep your music. It puts your ${page} and your songs on a file host that you choose. You can move them later.`,
  };
}

// Is the Welcome page shown? It is shown when the collection has no feed (ADR 0260 item 1).
export function showWelcome(feeds) {
  return (feeds || []).length === 0;
}

// The file host choices of step 2 (ADR 0338 items 7 to 10).
export function hostStepModel(connectors, serverMode, path = 'music') {
  const groups = hostPickerGroups('start', connectors || [], HOST_ROWS(serverMode));
  return { groups, value: groups[0].rows[0].id, primary: path === 'music' ? 'Make the Page' : 'Next' };
}

export function HOST_ROWS(serverMode) {
  return [
    ...(serverMode ? [{ type: 'temporary', icon: 'circle-dashed', title: 'Try it here (temporary)', line: HOST_STEP.temporary }] : []),
    { type: 'upload', icon: 'upload', title: 'Upload it yourself', line: `${serverMode ? '' : 'A local folder on this computer. '}For Bandzoogle, Squarespace, a hosting file manager or any site with no API` },
    { type: 'nsite', icon: 'nostr', title: 'Nostr site (nsite)', line: 'A site on Nostr. Its pages and songs go to Blossom servers, signed with your Nostr key.' },
    { type: 's3', icon: 'cloud', title: 'S3 or Cloudflare R2', line: 'A storage bucket at Amazon S3, Cloudflare R2 or a similar provider.' },
    { type: 'sftp', icon: 'hard-drive', title: 'SFTP server', line: 'Your own server or web hosting account, which you reach with SFTP.' },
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
    line: startValue && value === startValue ? 'Studio found this address from your releases.' : null };
}

// The form fields are display aids. The core sets the GUID and each address.
export function uploadHostModel(serverMode, keepsNames) {
  return {
    kind: keepsNames && !serverMode ? 'local' : 'manual',
    folder: !serverMode,
    publicAddress: keepsNames,
    keepsAddress: !keepsNames,
    intro: 'Studio writes your pages. You upload them to your site.',
    hint: keepsNames ? 'Without it, music apps cannot find your songs, and Studio cannot check your upload.' : null,
  };
}

export function firstPageModel(path, name, role = 'artist', childName = '') {
  return {
    question: path === 'label' ? `Which artist releases music on ${name}?` : 'Who do you publish first?',
    role: path === 'label' ? 'artist' : role,
    chooseRole: path === 'hosting',
    nameLabel: path === 'label' || role === 'artist' ? 'Artist name' : 'Label name',
    hint: path === 'label' ? 'Their page goes on the same file host. Add more artists later.' : 'Their page goes on the same file host. Add more later.',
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
      throw Object.assign(new Error(wrongKindText('cover')), { code: 'wrong_kind' });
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
    ['Release folders', report.release_folders],
    ['Feed files', report.feed_files],
    ['Files moved', report.moved_files],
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
  return start && { label: 'Add a Release', start };
}

// The artist pages that can receive a new release. A read-only page cannot
// receive the link of the new release.
export function releaseArtistChoices(feeds) {
  return writablePages(feeds, 'artist')
    .map((feed) => [String(feed.id), feed.title || feed.path || 'Untitled feed']);
}

// The rows of the page of a new publisher feed (ADR 0260 item 8). `open` is
// the row of the Add feeds page that the row opens.
export const FIRST_STEPS = {
  album: {
    icon: 'disc',
    title: 'Add your first release',
    line: 'Drop the songs in. Studio reads their names and order, and makes the release page.',
    action: 'Add a Release',
    open: 'album',
  },
  label: [
    { icon: 'music', title: 'Add an artist', line: 'Make a page for an artist on your label. Their releases go on it.', open: 'publisher' },
    { icon: 'disc', title: 'Add a release', line: 'Make a release on your label. Drop the songs in.', open: 'album' },
  ],
  // ADR 0240 item 3: the rows of the page of a new hosting page. `role` is the
  // start role of the form that the row opens.
  hosting: [
    { icon: 'music', title: 'Add an artist', line: 'Make a page for an artist on your publisher page. Their releases go on it.', open: 'publisher', role: 'artist' },
    { icon: 'tag', title: 'Add a label', line: 'Make a page for a label on your publisher page. Its artists go on it.', open: 'publisher', role: 'label' },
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
