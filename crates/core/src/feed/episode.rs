//! Match episodes across versions of a podcast.

use serde_json::{Map, Value};

pub(crate) fn guid(item: &Map<String, Value>) -> Option<&str> {
    item.get("guid")?
        .as_str()
        .filter(|guid| !guid.trim().is_empty())
}

fn address(item: &Map<String, Value>) -> Option<std::borrow::Cow<'_, str>> {
    let url = item.get("enclosure")?.get("url")?.as_str()?;
    (!url.trim().is_empty()).then(|| crate::media::plain_address(url))
}

/// Find a source index for each episode. Each index can occur once.
pub(crate) fn match_episodes(
    source: &[&Map<String, Value>],
    items: &[&Map<String, Value>],
) -> Vec<Option<usize>> {
    let mut matches = vec![None; items.len()];
    let mut used = vec![false; source.len()];
    let mut assign = |matches: &mut [Option<usize>], test: &dyn Fn(usize, usize) -> bool| {
        for (new, slot) in matches.iter_mut().enumerate() {
            if slot.is_some() {
                continue;
            }
            let mut candidates = (0..source.len()).filter(|&old| test(old, new));
            if let Some(old) = candidates.next()
                && candidates.next().is_none()
                && !used[old]
                && (0..items.len()).filter(|&index| test(old, index)).count() == 1
            {
                *slot = Some(old);
                used[old] = true;
            }
        }
    };
    assign(&mut matches, &|old, new| {
        guid(source[old]).is_some() && guid(source[old]) == guid(items[new])
    });

    let old_urls: Vec<_> = source.iter().map(|item| address(item)).collect();
    let new_urls: Vec<_> = items.iter().map(|item| address(item)).collect();
    assign(&mut matches, &|old, new| {
        old_urls[old].is_some()
            && old_urls[old] == new_urls[new]
            && guid(source[old]) == guid(items[new])
    });

    if matches.iter().all(Option::is_some) {
        return matches;
    }
    let fields = |item: &&Map<String, Value>| {
        let mut value = Value::Object((*item).clone());
        crate::review::strip_keys(&mut value);
        value
    };
    let old_fields: Vec<_> = source.iter().map(fields).collect();
    let new_fields: Vec<_> = items.iter().map(fields).collect();
    assign(&mut matches, &|old, new| old_fields[old] == new_fields[new]);
    matches
}
