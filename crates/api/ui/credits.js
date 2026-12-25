// The credits of a track (ADR 0318 item 23). A track with no persons uses the
// album credits. This module has no Preact and no browser state.

import { fromPeopleSummary } from './people.js';
import { t } from './text.js';

// The credit head uses the saved picture and the People proposal mark (ADR 0312 items 8 to 10).
export function creditSummary(person, roleLine, hasProposal) {
  return { title: person.name || t('credits-new-person'), line: fromPeopleSummary(roleLine, hasProposal), img: person.img || null };
}

// Does the track use the album credits? It does when it has no persons.
export function usesAlbumCredits(item) {
  return item.persons.length === 0;
}

// The item with its own credits. They start as a copy of the album persons.
// Each copy has no `_cid` and no `key`, so that the editor gives it a new
// client ID and the core takes it as a new entry (ADR 0022). A copy with the
// key of an album person names an item person that does not exist.
export function withTrackCredits(item, albumPersons) {
  const persons = albumPersons.map(({ _cid, key, ...person }) => ({ ...person }));
  return { ...item, persons };
}

// The item that uses the album credits again.
export function withAlbumCredits(item) {
  return { ...item, persons: [] };
}

export function usesAlbumFundings(item) {
  return !item.fundings || item.fundings.length === 0;
}

export function withTrackFundings(item, albumFundings) {
  const fundings = albumFundings.map(({ _cid, key, ...funding }) => ({ ...funding }));
  if (fundings.length === 0) fundings.push({ label: '', url: '' });
  return { ...item, fundings };
}

export function withAlbumFundings(item) {
  return { ...item, fundings: [] };
}

// A change of the name of an open credit (ADR 0185 item 1). An empty name
// gives the error, and the credit keeps its name from before.
export function creditNameChange(person, name) {
  if (name.trim() === '') return { person, error: t('credits-a-credit-needs-a-name') };
  return { person: { ...person, name }, error: null };
}
