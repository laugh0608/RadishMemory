//! Optional second pass for browsing sources. Only score verified FTS hits
//! from the exact pass's eligibility table, before applying the result limit.
use super::{
    Catalog, LocalSearchHit, LocalSearchRequest, SourceMatchKind, derived_mismatch, matching_keys,
};
use crate::{
    RecallProfile, SqliteError, literal_query_terms, partial_query_terms, recall_codec::han_tokens,
};
use rusqlite::Connection;
use std::{
    cmp::Reverse,
    collections::{BTreeSet, VecDeque},
};

const MIN_PAIRS: usize = 4;
const MAX_PAIRS: usize = 64;
const WINDOW: usize = 96;

// A higher distinct-pair count wins. Prefer the tighter span for ties.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct Score(usize, Reverse<usize>);

// Only a whole Han term is unambiguous enough to exclude a candidate.
// "每周一次" and "周一鸣" must not impose a Monday filter. A repeated
// weekday is fine, but do not infer a choice or a range from different days.
fn single_weekday(text: &str) -> Option<char> {
    let mut days = literal_query_terms(text).filter_map(|term| {
        let day = term
            .strip_prefix('周')
            .or_else(|| term.strip_prefix("星期"))?;
        match day {
            "一" | "二" | "三" | "四" | "五" | "六" | "日" => day.chars().next(),
            "天" => Some('日'),
            _ => None,
        }
    });
    let first = days.next()?;
    days.all(|day| day == first).then_some(first)
}

fn sentence_end(ch: char) -> bool {
    matches!(
        ch,
        '。' | '！' | '？' | '；' | '.' | '!' | '?' | ';' | '\r' | '\n'
    )
}

fn best_window(text: &str, pairs: &[&str], weekday: Option<char>) -> Option<(Score, usize, usize)> {
    let minimum = MIN_PAIRS.max((pairs.len() * 2).div_ceil(3));
    let mut best = None;
    let mut recent = VecDeque::new();
    let mut last_seen = [0; MAX_PAIRS];
    let mut distinct = 0;
    let mut previous = 0;
    let mut sentence_start = 0;
    let mut sentence_compatible = None;
    for (position, (offset, ch)) in text.char_indices().enumerate() {
        if sentence_end(ch) {
            sentence_start = offset + ch.len_utf8();
            sentence_compatible = None;
            recent.clear();
            distinct = 0;
            last_seen.fill(0);
        }
        let start = previous;
        previous = offset;
        let end = offset + ch.len_utf8();
        let Ok(index) = pairs.binary_search(&&text[start..end]) else {
            continue;
        };
        // Position is the zero-based index of the second character, so zero
        // is a safe sentinel. Only the latest occurrence contributes a vote.
        if last_seen[index] == 0 {
            distinct += 1;
        }
        last_seen[index] = position;
        recent.push_back((position, start, index));
        while let Some(&(at, byte, key)) = recent.front() {
            if last_seen[key] != at {
                recent.pop_front();
                continue;
            }
            let width = position - at + 2;
            if width > WINDOW {
                last_seen[key] = 0;
                distinct -= 1;
                recent.pop_front();
                continue;
            }
            let score = Score(distinct, Reverse(width));
            if distinct >= minimum && best.is_none_or(|(old, _, _)| score > old) {
                // Scan only a competing sentence, once. A conflicting day
                // can follow the match or sit outside the 96-character window.
                let allowed = sentence_compatible.get_or_insert_with(|| {
                    weekday.is_none_or(|wanted| {
                        let tail = &text[sentence_start..];
                        let sentence = tail.split_once(sentence_end).map_or(tail, |(s, _)| s);
                        single_weekday(sentence).is_none_or(|day| day == wanted)
                    })
                });
                if *allowed {
                    best = Some((score, byte, end));
                }
            }
            break;
        }
    }
    best
}

pub(super) fn search(
    connection: &Connection,
    request: &LocalSearchRequest,
    catalog: &Catalog,
    profile: RecallProfile,
) -> Result<Vec<(LocalSearchHit, SourceMatchKind)>, SqliteError> {
    let pairs = partial_query_terms(request.query().as_str());
    if !(MIN_PAIRS..=MAX_PAIRS).contains(&pairs.len()) {
        return Ok(Vec::new());
    }
    let weekday = single_weekday(request.query().as_str());
    let columns = if profile == RecallProfile::HanPhraseV2 {
        "{han_terms title_han_terms}"
    } else {
        "han_terms"
    };
    let alternatives = pairs
        .iter()
        .map(|pair| format!("\"{}\"", han_tokens(pair)))
        .collect::<Vec<_>>()
        .join(" OR ");
    let expression = format!("{columns} : ({alternatives})");
    let mut ranked = Vec::new();
    for key in matching_keys(connection, &expression)? {
        let candidate = catalog.candidates.get(&key).ok_or_else(derived_mismatch)?;
        let LocalSearchHit::SourceFragment(fragment) = &candidate.hit else {
            return Err(derived_mismatch());
        };
        let body = best_window(fragment.params().content.as_str(), &pairs, weekday)
            .map(|(score, start, end)| (score, SourceMatchKind::PartialBody { start, end }));
        let title = candidate
            .title
            .as_ref()
            .and_then(|title| best_window(title.as_str(), &pairs, weekday))
            .map(|(score, _, _)| (score, SourceMatchKind::PartialTitle));
        // On equal scores prefer an actionable body hit.
        if let Some((score, kind)) = title.into_iter().chain(body).max_by_key(|hit| hit.0) {
            ranked.push((score, &fragment.params().source_id, &candidate.hit, kind));
        }
    }
    // Stable sort retains BM25 and the deterministic object ID tie-break.
    ranked.sort_by_key(|hit| Reverse(hit.0));
    let mut seen = BTreeSet::new();
    Ok(ranked
        .into_iter()
        .filter(|(_, id, _, _)| seen.insert(*id))
        .take(request.top_k())
        .map(|(_, _, hit, kind)| (hit.clone(), kind))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekday_constraints_require_one_distinct_whole_term() {
        for day in "一二三四五六日".chars() {
            assert_eq!(
                single_weekday(&format!("周{day}，**星期{day}**")),
                Some(day)
            );
        }
        assert_eq!(single_weekday("周日　星期天 周天"), Some('日'));
        for text in [
            "每周一次",
            "周一鸣",
            "活动周日程",
            "周 六",
            "星期",
            "周末",
            "周五、星期六",
        ] {
            assert_eq!(single_weekday(text), None, "{text}");
        }
    }

    #[test]
    fn conflicting_sentences_cannot_hide_a_lower_scoring_valid_window() {
        let query = "周六 山茶组 蓝染围裙 领取处";
        let pairs = partial_query_terms(query);
        let weekday = single_weekday(query);
        let wrong = "山茶组的蓝染围裙领取处，星期天";
        let right = "周六，山茶组的蓝染围裙";
        assert!(best_window(wrong, &pairs, None).is_some());
        assert!(best_window(wrong, &pairs, weekday).is_none());
        let late = format!("山茶组的蓝染围裙领取处{}，周日。", "🌱".repeat(WINDOW));
        assert!(best_window(&late, &pairs, weekday).is_none());
        for separator in ["。", "；", "\r\n", "!"] {
            let text = format!("🌱{wrong}{separator}{right}。周日培训。");
            let (_, start, end) = best_window(&text, &pairs, weekday).unwrap();
            assert_eq!(&text[start..end], right);
        }
        // A missing or ambiguous weekday remains eligible for literal matching.
        for prefix in ["", "周一鸣，", "周五、周日，", "星期六，"] {
            let text = format!("{prefix}山茶组的蓝染围裙领取处");
            assert!(best_window(&text, &pairs, weekday).is_some(), "{text}");
        }
    }

    #[test]
    fn partial_pairs_respect_boundaries_and_repetitions_do_not_buy_coverage() {
        let pairs = partial_query_terms("银杏组，**拼花板**");
        assert_eq!(pairs.len(), 4);
        assert!(!pairs.contains(&"组拼"));
        for text in ["银杏组。拼花板", "银杏组\r\n拼花板", "银杏组银杏组银杏组"]
        {
            assert!(best_window(text, &pairs, None).is_none());
        }
        let far = format!("银杏组{}拼花板", "🌱".repeat(WINDOW - 5));
        assert!(best_window(&far, &pairs, None).is_none());
        let edge = format!("银杏组{}拼花板", "🌱".repeat(WINDOW - 6));
        let text = format!("银杏组{edge}");
        let (_, start, end) = best_window(&text, &pairs, None).unwrap();
        assert_eq!(&text[start..end], edge);
    }
}
