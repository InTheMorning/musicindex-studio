//! Bring the hosted file into a draft (ADR 0129).
//!
//! The merge compares three models: the base of the draft, the draft and the
//! hosted file. It works on the serialized model, so that each field has one
//! rule. Tracks match by GUID. Episodes can also match by address or by fields.
//! Each other list is one value.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::feed::Feed;

/// The side that the user selects for a field that both sides changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// The edit in the draft.
    Mine,
    /// The value in the hosted file.
    Hosted,
}

/// One field that differs between the draft and the hosted file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MergeField {
    /// The ID that a choice names.
    pub id: String,
    /// The title of the track, for a field of a track.
    pub track: Option<String>,
    /// The key of the model. An empty key is a whole track.
    pub key: String,
    /// The value in the draft.
    pub mine: Option<Value>,
    /// The value in the hosted file.
    pub hosted: Option<Value>,
}

/// What a merge does.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct MergePlan {
    /// The edits of the draft that the new draft keeps.
    pub kept: Vec<MergeField>,
    /// The changes of the hosted file that the new draft gets.
    pub incoming: Vec<MergeField>,
    /// The fields that both sides changed.
    pub conflicts: Vec<MergeField>,
}

/// The result of a merge: the plan and the merged model. The entries that come
/// from the hosted file keep their keys, so the writer keeps their bytes.
#[derive(Debug)]
pub struct Merged {
    /// What the merge does.
    pub plan: MergePlan,
    /// The merged model. A conflict with no choice keeps the hosted value.
    pub model: Value,
    /// The source index in the draft for each output episode that has no hosted source.
    pub(crate) mine_origins: BTreeMap<usize, usize>,
}

fn stripped(value: &Value) -> Value {
    let mut value = value.clone();
    crate::review::strip_keys(&mut value);
    value
}

/// The value of a key, with no entry key. A null is the same as no value.
fn plain(map: &Map<String, Value>, key: &str) -> Option<Value> {
    map.get(key).filter(|v| !v.is_null()).map(stripped)
}

/// A value of the draft for the merged model. An entry of a list that is the
/// same in the hosted file keeps its key.
fn from_mine(mine: &Value, hosted: Option<&Value>) -> Value {
    let (Value::Array(entries), Some(Value::Array(others))) = (mine, hosted) else {
        return stripped(mine);
    };
    let mut free: Vec<&Value> = others.iter().collect();
    Value::Array(
        entries
            .iter()
            .map(|entry| {
                let plain_entry = stripped(entry);
                match free.iter().position(|o| stripped(o) == plain_entry) {
                    Some(index) => free.remove(index).clone(),
                    None => plain_entry,
                }
            })
            .collect(),
    )
}

// A category with the same unique name keeps its hosted element when its subcategory changes.
fn category_keys(merged: &mut Value, hosted: &Value) {
    let (Some(entries), Some(source)) = (merged.as_array_mut(), hosted.as_array()) else {
        return;
    };
    let mut used: BTreeSet<_> = entries
        .iter()
        .filter_map(|entry| entry["key"].as_u64())
        .collect();
    for entry in entries {
        if let (None, Some(name)) = (entry["key"].as_u64(), entry["text"].as_str()) {
            let mut matches = source.iter().filter(|other| other["text"] == name);
            if let Some(other) = matches.next()
                && matches.next().is_none()
                && let Some(key) = other["key"].as_u64()
                && used.insert(key)
            {
                entry["key"] = Value::from(key);
            }
        }
    }
}

// Keep the hosted episode sequence and add the episodes from the draft.
fn episode_order(mine: Vec<String>, hosted: Vec<String>) -> Vec<String> {
    let hosted_guids: BTreeSet<_> = hosted.iter().collect();
    let mut before = BTreeMap::<_, Vec<_>>::new();
    let mut first = Vec::new();
    let mut seen_hosted = false;
    let mut extras = Vec::new();
    for guid in &mine {
        if hosted_guids.contains(guid) {
            if seen_hosted {
                before.insert(guid, std::mem::take(&mut extras));
            } else {
                first.append(&mut extras);
            }
            seen_hosted = true;
        } else {
            extras.push(guid.clone());
        }
    }
    if !seen_hosted {
        return mine.into_iter().chain(hosted).collect();
    }
    for guid in &hosted {
        first.extend(before.remove(guid).into_iter().flatten());
        first.push(guid.clone());
    }
    first.extend(extras);
    first
}

struct Merger<'c> {
    choices: &'c BTreeMap<String, Side>,
    plan: MergePlan,
    mine_origins: BTreeMap<usize, usize>,
}

impl Merger<'_> {
    fn take_mine(&mut self, base: Option<&Value>, field: MergeField) -> bool {
        if field.mine == field.hosted {
            false
        } else if field.mine.as_ref() == base {
            self.plan.incoming.push(field);
            false
        } else if field.hosted.as_ref() == base {
            self.plan.kept.push(field);
            true
        } else {
            let side = self.choices.get(&field.id).copied();
            self.plan.conflicts.push(field);
            side == Some(Side::Mine)
        }
    }

    /// Merge the fields of one object. `prefix` starts the ID of a field.
    fn fields(
        &mut self,
        base: &Map<String, Value>,
        mine: &Map<String, Value>,
        hosted: &Map<String, Value>,
        prefix: &str,
        track: Option<&str>,
        skip: &[&str],
    ) -> Map<String, Value> {
        let mut out = hosted.clone();
        let keys: BTreeSet<&String> = base
            .keys()
            .chain(mine.keys())
            .chain(hosted.keys())
            .collect();
        for key in keys {
            if key == "key" || skip.contains(&key.as_str()) {
                continue;
            }
            let (b, m, h) = (plain(base, key), plain(mine, key), plain(hosted, key));
            if m == h {
                continue;
            }
            let field = MergeField {
                id: format!("{prefix}{key}"),
                track: track.map(str::to_owned),
                key: key.clone(),
                mine: m.clone(),
                hosted: h.clone(),
            };
            if self.take_mine(b.as_ref(), field) {
                match mine.get(key) {
                    Some(value) => {
                        let mut merged = from_mine(value, hosted.get(key));
                        if key == "categories"
                            && prefix.is_empty()
                            && let Some(source) = hosted.get(key)
                        {
                            category_keys(&mut merged, source);
                        }
                        out.insert(key.clone(), merged);
                    }
                    None => {
                        out.remove(key);
                    }
                }
            }
        }
        out
    }

    /// One track that one side has with no match, or a track with a changed
    /// whole value. Gives the entry of the merged model, or none.
    fn whole_track(
        &mut self,
        guid: &str,
        base: Option<&Value>,
        mine: Option<&Value>,
        hosted: Option<&Value>,
    ) -> Option<Value> {
        let plain_of = |v: Option<&Value>| v.map(stripped);
        let (b, m, h) = (plain_of(base), plain_of(mine), plain_of(hosted));
        let title = mine.or(hosted).or(base).and_then(|v| v["title"].as_str());
        let field = MergeField {
            id: format!("items/{guid}"),
            track: title.map(str::to_owned),
            key: String::new(),
            mine: m.clone(),
            hosted: h.clone(),
        };
        if self.take_mine(b.as_ref(), field) {
            m
        } else {
            hosted.cloned()
        }
    }

    fn episode_fields(
        &mut self,
        [base, mine, hosted]: [&Map<String, Value>; 3],
        prefix: &str,
        title: Option<&str>,
    ) -> Map<String, Value> {
        let name_only = |item: &Map<String, Value>| {
            let mut item = item.clone();
            let name = item
                .get("season")
                .and_then(|season| season.get("name"))
                .filter(|name| !name.is_null());
            item.insert(
                "season".into(),
                name.map_or(Value::Null, |name| serde_json::json!({ "name": name })),
            );
            item
        };
        let mut out = self.fields(
            &name_only(base),
            &name_only(mine),
            &name_only(hosted),
            prefix,
            title,
            &["episode", "itunes_episode", "itunes_season"],
        );
        let pair =
            |item: &Map<String, Value>| [plain(item, "episode"), plain(item, "itunes_episode")];
        let [podcast, itunes] = self.merge_number(
            "episode_number_edit",
            [base, mine, hosted].map(pair),
            prefix,
            title,
        );
        out.insert("episode".into(), podcast.unwrap_or(Value::Null));
        out.insert("itunes_episode".into(), itunes.unwrap_or(Value::Null));

        let season_pair = |item: &Map<String, Value>| {
            [
                item.get("season")
                    .and_then(|season| season.get("value"))
                    .filter(|value| !value.is_null())
                    .cloned(),
                plain(item, "itunes_season"),
            ]
        };
        let [podcast, itunes] = self.merge_number(
            "season_number_edit",
            [base, mine, hosted].map(season_pair),
            prefix,
            title,
        );
        let name = out["season"].get("name").cloned();
        let season = if podcast.is_some() || name.is_some() {
            serde_json::json!({ "value": podcast.unwrap_or_else(|| Value::String(String::new())), "name": name })
        } else {
            Value::Null
        };
        out.insert("season".into(), season);
        out.insert("itunes_season".into(), itunes.unwrap_or(Value::Null));
        out
    }

    fn merge_number(
        &mut self,
        key: &str,
        [base, mine, hosted]: [[Option<Value>; 2]; 3],
        prefix: &str,
        title: Option<&str>,
    ) -> [Option<Value>; 2] {
        if mine == hosted {
            return hosted;
        }
        let number = |pair: &[Option<Value>; 2]| {
            let index = usize::from(pair[0] == base[0] && pair[1] != base[1]);
            pair[index]
                .as_ref()
                .filter(|value| value.as_str() != Some(""))
                .or_else(|| {
                    pair[1 - index]
                        .as_ref()
                        .filter(|value| value.as_str() != Some(""))
                })
                .cloned()
        };
        let mine_number = number(&mine);
        let hosted_number = number(&hosted);
        let field = MergeField {
            id: format!("{prefix}{key}"),
            track: title.map(str::to_owned),
            key: key.to_owned(),
            mine: mine_number.clone(),
            hosted: hosted_number.clone(),
        };
        let take_mine = self.take_mine(number(&base).as_ref(), field);
        let value = if take_mine {
            mine_number
        } else {
            hosted_number
        };
        let [base_elements, mine_elements, hosted_elements] =
            [base, mine, hosted].map(|pair| pair.map(|value| value.is_some()));
        let elements =
            if mine_elements != base_elements && (hosted_elements == base_elements || take_mine) {
                mine_elements
            } else {
                hosted_elements
            };
        elements.map(|exists| value.clone().filter(|_| exists))
    }

    fn tracks(
        &mut self,
        [base, mine, hosted]: [&[Value]; 3],
        [base_ids, mine_ids, hosted_ids]: [Vec<String>; 3],
        podcast: bool,
    ) -> Vec<Value> {
        let find = |list: &[String], id: &str| list.iter().position(|candidate| candidate == id);
        // The sequence of the draft, when the user changed it. Else the
        // sequence of the hosted file. The tracks of the other side follow.
        let mut order = if podcast {
            episode_order(mine_ids.clone(), hosted_ids.clone())
        } else if mine_ids == base_ids {
            hosted_ids.clone()
        } else {
            mine_ids.clone()
        };
        for guid in hosted_ids.iter().chain(&mine_ids).chain(&base_ids) {
            if !order.contains(guid) {
                order.push(guid.clone());
            }
        }
        let mut out = Vec::new();
        for guid in order {
            let mine_index = find(&mine_ids, &guid);
            let b = find(&base_ids, &guid).map(|i| &base[i]);
            let m = mine_index.map(|i| &mine[i]);
            let h = find(&hosted_ids, &guid).map(|i| &hosted[i]);
            let entry = match (b, m, h) {
                (Some(Value::Object(b)), Some(Value::Object(m)), Some(Value::Object(h))) => {
                    let title = h.get("title").and_then(Value::as_str).map(str::to_owned);
                    let prefix = format!("items/{guid}/");
                    Some(Value::Object(if podcast {
                        self.episode_fields([b, m, h], &prefix, title.as_deref())
                    } else {
                        self.fields(b, m, h, &prefix, title.as_deref(), &[])
                    }))
                }
                _ => self.whole_track(&guid, b, m, h),
            };
            if podcast
                && let Some(index) = mine_index
                && entry
                    .as_ref()
                    .is_some_and(|value| value.get("key").is_none())
            {
                self.mine_origins.insert(out.len(), index);
            }
            out.extend(entry);
        }
        out
    }
}

/// Use a separate merge ID when the items do not have a unique GUID.
fn episode_merge_ids([base, mine, hosted]: [&[Value]; 3]) -> Option<[Vec<String>; 3]> {
    use crate::feed::episode::{guid, match_episodes};

    let maps = [base, mine, hosted]
        .map(|list| list.iter().filter_map(Value::as_object).collect::<Vec<_>>());
    let [base, mine, hosted] = &maps;
    let guids: BTreeSet<_> = maps
        .iter()
        .flatten()
        .filter_map(|item| guid(item))
        .collect();
    let mut prefix = "episode/".to_owned();
    while guids.iter().any(|guid| guid.starts_with(&prefix)) {
        prefix.push('/');
    }
    let base_matches = [match_episodes(base, mine), match_episodes(base, hosted)];
    let ambiguous = |items: &[&Map<String, Value>], matches: &[Option<usize>]| {
        let used: BTreeSet<_> = matches.iter().flatten().copied().collect();
        items.iter().zip(matches).any(|(item, matched)| {
            matched.is_none()
                && base
                    .iter()
                    .enumerate()
                    .any(|(index, source)| !used.contains(&index) && guid(source) == guid(item))
        })
    };
    if ambiguous(mine, &base_matches[0]) || ambiguous(hosted, &base_matches[1]) {
        return None;
    }

    let base_ids: Vec<_> = base
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let unique = guid(item)
                .filter(|id| base.iter().filter(|other| guid(other) == Some(id)).count() == 1);
            unique.map_or_else(|| format!("{prefix}base/{index}"), str::to_owned)
        })
        .collect();
    let mut side_ids = [Vec::new(), Vec::new()];
    for (side, items) in [mine, hosted].into_iter().enumerate() {
        for (index, (item, matched)) in items.iter().zip(&base_matches[side]).enumerate() {
            let id = if let Some(base) = matched {
                base_ids[*base].clone()
            } else {
                let unique = guid(item).filter(|id| {
                    !base_ids.iter().any(|base| base == id)
                        && [mine, hosted].iter().all(|list| {
                            list.iter().filter(|other| guid(other) == Some(id)).count() <= 1
                        })
                });
                unique.map_or_else(|| format!("{prefix}{side}/{index}"), str::to_owned)
            };
            side_ids[side].push(id);
        }
    }
    let [mine, hosted] = side_ids;
    Some([base_ids, mine, hosted])
}

/// True when each track of the list has a GUID, with no second use of it.
fn has_track_identity(list: &[Value]) -> bool {
    let mut seen = BTreeSet::new();
    list.iter()
        .all(|v| v["guid"].as_str().is_some_and(|guid| seen.insert(guid)))
}

/// Merge the draft `mine` and the hosted file `hosted` from their base.
///
/// # Errors
///
/// Gives a text when a model does not serialize as an object.
pub fn merge(
    base: &Feed,
    mine: &Feed,
    hosted: &Feed,
    choices: &BTreeMap<String, Side>,
) -> Result<Merged, String> {
    let object = |feed: &Feed| match serde_json::to_value(feed) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err("the model is not an object".to_owned()),
        Err(error) => Err(error.to_string()),
    };
    let (b, m, h) = (object(base)?, object(mine)?, object(hosted)?);
    let list = |map: &Map<String, Value>| map["items"].as_array().cloned().unwrap_or_default();
    let (bi, mi, hi) = (list(&b), list(&m), list(&h));
    let lists = [bi.as_slice(), mi.as_slice(), hi.as_slice()];
    let podcast = crate::medium_problem::is_podcast(hosted.medium.as_deref());
    let ids = if podcast {
        episode_merge_ids(lists)
    } else if lists.into_iter().all(has_track_identity) {
        Some(lists.map(|list| {
            list.iter()
                .map(|value| value["guid"].as_str().unwrap_or_default().to_owned())
                .collect()
        }))
    } else {
        None
    };
    let mut merger = Merger {
        choices,
        plan: MergePlan::default(),
        mine_origins: BTreeMap::new(),
    };
    // Studio sets the build date at each write (ADR 0127). The next diff
    // sets the generator (ADR 0265 item 13).
    let skip: &[&str] = if podcast || ids.is_some() {
        &["last_build_date", "generator", "items"]
    } else {
        &["last_build_date", "generator"]
    };
    let mut model = merger.fields(&b, &m, &h, "", None, skip);
    if let Some(ids) = ids {
        model.insert(
            "items".to_owned(),
            Value::Array(merger.tracks(lists, ids, podcast)),
        );
    } else if podcast {
        let draft_changed = base.items.len() != mine.items.len()
            || base
                .items
                .iter()
                .zip(&mine.items)
                .any(|(base, mine)| !base.same_content(mine));
        if draft_changed {
            let field = MergeField {
                id: "items".to_owned(),
                track: None,
                key: "items".to_owned(),
                mine: m.get("items").map(stripped),
                hosted: h.get("items").map(stripped),
            };
            if choices.get(&field.id) == Some(&Side::Mine) {
                model.insert("items".into(), stripped(&m["items"]));
                merger
                    .mine_origins
                    .extend((0..mi.len()).map(|index| (index, index)));
            }
            merger.plan.conflicts.push(field);
        }
    }
    Ok(Merged {
        plan: merger.plan,
        model: Value::Object(model),
        mine_origins: merger.mine_origins,
    })
}

/// Take one change of a draft out of the draft as it is now (ADR 0383 item 99).
///
/// `before` and `after` are the models from before and after the change. A
/// value that only the change set goes back to `before`. A value that the user
/// set after the change stays. A list takes this rule for each entry, and an
/// object for each field. The result keeps the entry keys of `now`. It has the
/// page links of `now`, because `publisher::undo_link_change` owns them.
///
/// # Errors
///
/// Gives a text when a model does not serialize.
pub(crate) fn without_change(before: &Feed, after: &Feed, now: &Feed) -> Result<Value, String> {
    let value = |feed: &Feed| serde_json::to_value(feed).map_err(|error| error.to_string());
    let now = value(now)?;
    let with_links_of_now = |feed: &Feed| -> Result<Value, String> {
        let mut model = value(feed)?;
        for key in ["publisher", "remote_items"] {
            model[key] = now[key].clone();
        }
        Ok(model)
    };
    Ok(value_without_change(
        &with_links_of_now(before)?,
        &with_links_of_now(after)?,
        &now,
    ))
}

fn value_without_change(before: &Value, after: &Value, now: &Value) -> Value {
    let (plain_before, plain_after, plain_now) = (stripped(before), stripped(after), stripped(now));
    if plain_after == plain_before || plain_now == plain_before {
        return now.clone();
    }
    match (before, after, now) {
        (Value::Array(b), Value::Array(a), Value::Array(n)) => {
            Value::Array(entries_without_change(b, a, n))
        }
        (Value::Object(b), Value::Object(a), Value::Object(n)) => {
            Value::Object(fields_without_change(b, a, n))
        }
        _ if plain_now == plain_after => plain_before,
        _ => now.clone(),
    }
}

fn fields_without_change(
    before: &Map<String, Value>,
    after: &Map<String, Value>,
    now: &Map<String, Value>,
) -> Map<String, Value> {
    let mut out = now.clone();
    let keys: BTreeSet<&String> = before
        .keys()
        .chain(after.keys())
        .chain(now.keys())
        .collect();
    for key in keys.into_iter().filter(|key| *key != "key") {
        let of = |map: &Map<String, Value>| map.get(key).cloned().unwrap_or_default();
        let value = value_without_change(&of(before), &of(after), &of(now));
        if !value.is_null() || now.contains_key(key) {
            out.insert(key.clone(), value);
        }
    }
    out
}

/// The identity of an entry: the GUID of a track or a live show, else the full
/// value.
fn entry_identity(entry: &Value) -> String {
    entry["guid"]
        .as_str()
        .or_else(|| entry["item"]["guid"].as_str())
        .map_or_else(|| stripped(entry).to_string(), str::to_owned)
}

fn entries_without_change(before: &[Value], after: &[Value], now: &[Value]) -> Vec<Value> {
    list_without_change(
        [before, after, now],
        entry_identity,
        |before, after, now| match (before, after) {
            (Some(before), Some(after)) => Some(value_without_change(before, after, now)),
            // The change added the entry, and the user did not change it.
            (None, Some(after)) if stripped(now) == stripped(after) => None,
            _ => Some(now.clone()),
        },
        stripped,
    )
}

/// Take one change out of a list. `lists` has the list from before the change,
/// from after the change and as it is now.
///
/// `identity` tells which entries are the same. `entry` gives the value of an
/// entry of `now` without the change, or none when the entry goes out. It gets
/// the same entry from before and from after the change. `put_back` makes the
/// entry that comes back for an entry that the change removed.
pub(crate) fn list_without_change<T>(
    lists: [&[T]; 3],
    identity: impl Fn(&T) -> String,
    entry: impl Fn(Option<&T>, Option<&T>, &T) -> Option<T>,
    put_back: impl Fn(&T) -> T,
) -> Vec<T> {
    // The number separates entries with the same identity.
    let [before_ids, after_ids, now_ids] = lists.map(|list| {
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        list.iter()
            .map(|value| {
                let id = identity(value);
                let count = seen.entry(id.clone()).or_default();
                *count += 1;
                (id, *count)
            })
            .collect::<Vec<_>>()
    });
    let places = |ids: &[(String, usize)]| -> BTreeMap<(String, usize), usize> {
        ids.iter().cloned().zip(0..).collect()
    };
    let (before_places, after_places, now_places) =
        (places(&before_ids), places(&after_ids), places(&now_ids));
    let [before, after, now] = lists;
    let mut out: Vec<(Option<usize>, T)> = Vec::new();
    for (id, value) in now_ids.iter().zip(now) {
        let earlier = before_places.get(id).copied();
        let later = after_places.get(id).map(|&at| &after[at]);
        if let Some(value) = entry(earlier.map(|at| &before[at]), later, value) {
            out.push((earlier, value));
        }
    }
    // The change set the sequence, and the user did not change it.
    let shared = |ids: &[(String, usize)], other: &BTreeMap<(String, usize), usize>| {
        ids.iter()
            .filter(|id| other.contains_key(*id))
            .cloned()
            .collect::<Vec<_>>()
    };
    if shared(&now_ids, &after_places) == shared(&after_ids, &now_places) {
        // A new entry that stays keeps its place.
        let is_new: Vec<bool> = out.iter().map(|(earlier, _)| earlier.is_none()).collect();
        let (new, mut old): (Vec<_>, Vec<_>) =
            out.into_iter().partition(|(earlier, _)| earlier.is_none());
        old.sort_by_key(|(earlier, _)| *earlier);
        let (mut new, mut old) = (new.into_iter(), old.into_iter());
        out = is_new
            .into_iter()
            .filter_map(|is_new| if is_new { new.next() } else { old.next() })
            .collect();
    }
    // The entries that the change removed go after their earlier neighbors,
    // else before their later neighbors.
    for (index, (id, value)) in before_ids.iter().zip(before).enumerate() {
        if !after_places.contains_key(id) && !now_places.contains_key(id) {
            let places = || {
                out.iter()
                    .enumerate()
                    .filter_map(|(at, (earlier, _))| Some(((*earlier)?, at)))
            };
            let at = places()
                .filter(|(earlier, _)| *earlier < index)
                .max()
                .map(|(_, at)| at + 1)
                .or_else(|| places().min().map(|(_, at)| at))
                .unwrap_or(out.len());
            out.insert(at, (Some(index), put_back(value)));
        }
    }
    out.into_iter().map(|(_, value)| value).collect()
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::*;
    use crate::xml::Document;

    fn feed(title: &str, description: &str, tracks: &[(&str, &str)]) -> Feed {
        let mut items = String::new();
        for (guid, title) in tracks {
            write!(
                items,
                "<item><title>{title}</title><guid>{guid}</guid></item>"
            )
            .unwrap();
        }
        let xml = format!(
            "<rss version=\"2.0\"><channel><title>{title}</title><description>{description}</description>{items}</channel></rss>"
        );
        Feed::read(&Document::parse(&xml).unwrap()).unwrap()
    }

    fn ids(fields: &[MergeField]) -> Vec<&str> {
        fields.iter().map(|f| f.id.as_str()).collect()
    }

    #[test]
    fn an_edit_of_a_different_field_stays_and_the_hosted_change_comes_in() {
        let base = feed("T", "D", &[("a", "One")]);
        let mine = feed("Mine", "D", &[("a", "One")]);
        let hosted = feed("T", "Outside", &[("a", "One")]);
        let merged = merge(&base, &mine, &hosted, &BTreeMap::new()).unwrap();
        assert_eq!(ids(&merged.plan.kept), ["title"]);
        assert_eq!(ids(&merged.plan.incoming), ["description"]);
        assert_eq!(ids(&merged.plan.conflicts), [""; 0]);
        assert_eq!(merged.model["title"], "Mine");
        assert_eq!(merged.model["description"], "Outside");
    }

    #[test]
    fn a_field_that_both_sides_changed_takes_the_selected_side() {
        let base = feed("T", "D", &[]);
        let mine = feed("Mine", "D", &[]);
        let hosted = feed("Theirs", "D", &[]);
        let none = merge(&base, &mine, &hosted, &BTreeMap::new()).unwrap();
        assert_eq!(ids(&none.plan.conflicts), ["title"]);
        for (side, title) in [(Side::Mine, "Mine"), (Side::Hosted, "Theirs")] {
            let choices = BTreeMap::from([("title".to_owned(), side)]);
            let merged = merge(&base, &mine, &hosted, &choices).unwrap();
            assert_eq!(merged.model["title"], title);
        }
    }

    #[test]
    fn the_merge_ignores_the_generator() {
        let base = feed("T", "D", &[]);
        let mut mine = feed("T", "D", &[]);
        mine.generator = Some(crate::feed::GENERATOR.to_owned());
        let mut hosted = feed("T", "D", &[]);
        hosted.generator = Some("Other tool".to_owned());
        let merged = merge(&base, &mine, &hosted, &BTreeMap::new()).unwrap();
        assert_eq!(
            merged.plan,
            MergePlan::default(),
            "ADR 0265 item 13: the merge must ignore the generator. Put `generator` in the skip list of merge::merge."
        );
    }

    #[test]
    fn the_same_change_on_both_sides_is_no_conflict() {
        let base = feed("T", "D", &[]);
        let same = feed("New", "D", &[]);
        let merged = merge(&base, &same, &same, &BTreeMap::new()).unwrap();
        assert_eq!(merged.plan, MergePlan::default());
    }

    #[test]
    fn tracks_merge_by_guid_for_each_field_and_each_side_can_add_or_remove() {
        let base = feed("T", "D", &[("a", "One"), ("b", "Two"), ("c", "Three")]);
        // The draft edits a, removes b and adds d. The hosted file adds e.
        let mine = feed("T", "D", &[("a", "Mine"), ("c", "Three"), ("d", "New")]);
        let hosted = feed(
            "T",
            "D",
            &[("a", "One"), ("b", "Two"), ("c", "Three"), ("e", "Theirs")],
        );
        let merged = merge(&base, &mine, &hosted, &BTreeMap::new()).unwrap();
        assert_eq!(ids(&merged.plan.conflicts), [""; 0]);
        let titles: Vec<&str> = merged.model["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["title"].as_str().unwrap())
            .collect();
        assert_eq!(titles, ["Mine", "Three", "New", "Theirs"]);
    }

    /// Take the change from `before` to `after` out of `now`.
    fn without(before: &Feed, after: &Feed, now: &Feed) -> Feed {
        serde_json::from_value(without_change(before, after, now).unwrap()).unwrap()
    }

    fn titles(feed: &Feed) -> Vec<&str> {
        feed.items
            .iter()
            .filter_map(|item| item.value.title.as_deref())
            .collect()
    }

    #[test]
    fn a_change_goes_out_and_a_later_edit_stays() {
        let before = feed("T", "D", &[("a", "One")]);
        let after = feed("Changed", "D", &[("a", "One")]);
        let now = feed("Changed", "Later", &[("a", "Later one")]);
        let result = without(&before, &after, &now);
        assert_eq!(result.title.as_deref(), Some("T"));
        assert_eq!(result.description.as_deref(), Some("Later"));
        assert_eq!(titles(&result), ["Later one"]);
    }

    #[test]
    fn a_later_edit_of_the_changed_value_stays() {
        let before = feed("T", "D", &[]);
        let after = feed("Changed", "D", &[]);
        let now = feed("Later", "D", &[]);
        assert_eq!(
            without(&before, &after, &now).title.as_deref(),
            Some("Later")
        );
    }

    #[test]
    fn the_entries_of_a_change_go_out_and_the_later_entries_stay() {
        let before = feed("T", "D", &[("a", "One"), ("b", "Two"), ("c", "Three")]);
        // The change removes b and adds d. The user then adds e and edits a.
        let after = feed("T", "D", &[("a", "One"), ("c", "Three"), ("d", "Added")]);
        let now = feed(
            "T",
            "D",
            &[
                ("a", "Later one"),
                ("c", "Three"),
                ("d", "Added"),
                ("e", "Later"),
            ],
        );
        assert_eq!(
            titles(&without(&before, &after, &now)),
            ["Later one", "Two", "Three", "Later"]
        );
    }

    #[test]
    fn the_earlier_sequence_comes_back_only_when_the_user_kept_the_new_one() {
        let before = feed("T", "D", &[("a", "One"), ("b", "Two"), ("c", "Three")]);
        let after = feed("T", "D", &[("c", "Three"), ("b", "Two"), ("a", "One")]);
        let edited = feed("T", "D", &[("c", "Later"), ("b", "Two"), ("a", "One")]);
        assert_eq!(
            titles(&without(&before, &after, &edited)),
            ["One", "Two", "Later"]
        );
        let sorted = feed("T", "D", &[("b", "Two"), ("a", "One"), ("c", "Three")]);
        assert_eq!(
            titles(&without(&before, &after, &sorted)),
            ["Two", "One", "Three"]
        );
    }

    #[test]
    fn a_new_entry_that_the_user_changed_keeps_its_place() {
        let before = feed("T", "D", &[("a", "One"), ("b", "Two")]);
        let after = feed("T", "D", &[("c", "New"), ("b", "Two"), ("a", "One")]);
        let now = feed("T", "D", &[("c", "Later"), ("b", "Two"), ("a", "One")]);
        assert_eq!(
            titles(&without(&before, &after, &now)),
            ["Later", "One", "Two"]
        );
        // The step also removed an entry, or the user added one.
        let before = feed("T", "D", &[("a", "One"), ("b", "Two"), ("c", "Three")]);
        let after = feed("T", "D", &[("x", "New"), ("c", "Three"), ("b", "Two")]);
        let now = feed("T", "D", &[("x", "Later"), ("c", "Three"), ("b", "Two")]);
        assert_eq!(
            titles(&without(&before, &after, &now)),
            ["Later", "One", "Two", "Three"]
        );
        let before = feed("T", "D", &[("a", "One"), ("b", "Two")]);
        let after = feed("T", "D", &[("b", "Two"), ("a", "One")]);
        let now = feed("T", "D", &[("b", "Two"), ("a", "One"), ("c", "Later")]);
        assert_eq!(
            titles(&without(&before, &after, &now)),
            ["One", "Two", "Later"]
        );
    }

    #[test]
    fn a_track_that_one_side_removed_and_the_other_changed_is_a_conflict() {
        let base = feed("T", "D", &[("a", "One")]);
        let mine = feed("T", "D", &[]);
        let hosted = feed("T", "D", &[("a", "Changed")]);
        let merged = merge(&base, &mine, &hosted, &BTreeMap::new()).unwrap();
        assert_eq!(ids(&merged.plan.conflicts), ["items/a"]);
        assert_eq!(merged.model["items"].as_array().unwrap().len(), 1);
        let choices = BTreeMap::from([("items/a".to_owned(), Side::Mine)]);
        let merged = merge(&base, &mine, &hosted, &choices).unwrap();
        assert_eq!(merged.model["items"].as_array().unwrap().len(), 0);
    }
}
