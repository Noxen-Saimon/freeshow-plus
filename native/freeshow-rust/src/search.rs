use std::collections::{HashMap, HashSet};
use std::sync::{OnceLock, RwLock};

use napi::bindgen_prelude::*;
use napi_derive::napi;
use rayon::prelude::*;
use unicode_normalization::UnicodeNormalization;

#[napi(object)]
#[derive(Clone, Debug)]
pub struct ShowIndexEntry {
    pub id: String,
    pub name: String,
    pub category: Option<String>,
    pub number: Option<String>,
    pub ccli: Option<String>,
    pub lyrics: Option<String>,
}

#[napi(object)]
#[derive(Clone, Debug)]
pub struct ShowSearchHit {
    pub id: String,
    pub score: u32,
}

#[napi(object)]
#[derive(Clone, Debug)]
pub struct BibleVerseEntry {
    pub book: u32,
    pub book_name: String,
    pub chapter: u32,
    pub verse: u32,
    pub text: String,
}

#[napi(object)]
#[derive(Clone, Debug)]
pub struct BibleSearchHit {
    pub book: u32,
    pub chapter: u32,
    pub verse: u32,
    pub reference: String,
    pub reference_full: String,
    pub verse_text: String,
}

struct NormalizedShow {
    id: String,
    category: Option<String>,
    song_number: String,
    formatted_number: String,
    ccli: String,
    title_text: String,
    show_name_despaced: String,
    lyrics_text: String,
}

struct NormalizedVerse {
    book: u32,
    chapter: u32,
    verse: u32,
    reference: String,
    reference_full: String,
    raw_text: String,
    normalized_text: String,
}

static SHOW_INDEX: OnceLock<RwLock<Vec<NormalizedShow>>> = OnceLock::new();
static BIBLE_INDICES: OnceLock<RwLock<HashMap<String, Vec<NormalizedVerse>>>> = OnceLock::new();

fn show_store() -> &'static RwLock<Vec<NormalizedShow>> {
    SHOW_INDEX.get_or_init(|| RwLock::new(Vec::new()))
}

fn bible_store() -> &'static RwLock<HashMap<String, Vec<NormalizedVerse>>> {
    BIBLE_INDICES.get_or_init(|| RwLock::new(HashMap::new()))
}

fn is_stripped_punct(c: char) -> bool {
    matches!(
        c,
        '.' | ','
            | '/'
            | '#'
            | '!'
            | '?'
            | '$'
            | '%'
            | '^'
            | '&'
            | '*'
            | ';'
            | ':'
            | '{'
            | '}'
            | '='
            | '-'
            | '_'
            | '\''
            | '"'
            | '´'
            | '`'
            | '~'
            | '('
            | ')'
            | '['
            | ']'
    )
}

pub fn format_search(value: &str, remove_spaces: bool) -> String {
    let mut out = String::with_capacity(value.len());
    let mut prev_space = true;

    for raw_ch in value.chars() {
        if is_stripped_punct(raw_ch) {
            continue;
        }
        for lower_ch in raw_ch.to_lowercase() {
            for norm_ch in lower_ch.nfd() {
                // Skip Unicode combining diacritical marks (Mn range covers standard accents)
                if ('\u{0300}'..='\u{036F}').contains(&norm_ch) {
                    continue;
                }
                if norm_ch.is_whitespace() {
                    if !remove_spaces && !prev_space {
                        out.push(' ');
                        prev_space = true;
                    }
                } else {
                    out.push(norm_ch);
                    prev_space = false;
                }
            }
        }
    }

    if !remove_spaces && out.ends_with(' ') {
        out.pop();
    }
    out
}

fn find_word_boundary(haystack: &str, needle: &str, require_end_boundary: bool) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }

    let bytes = haystack.as_bytes();
    let mut start = 0;
    while let Some(rel_idx) = haystack[start..].find(needle) {
        let idx = start + rel_idx;
        let start_ok = idx == 0 || bytes[idx - 1] == b' ';
        let end = idx + needle.len();
        let end_ok = !require_end_boundary || end == bytes.len() || bytes[end] == b' ';
        if start_ok && end_ok {
            return Some(idx);
        }
        start = idx + 1;
        while start < haystack.len() && !haystack.is_char_boundary(start) {
            start += 1;
        }
    }
    None
}

fn levenshtein_similarity(a: &str, b: &str) -> f64 {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let max_len = a_chars.len().max(b_chars.len());
    if max_len == 0 {
        return 1.0;
    }
    if a_chars.len().abs_diff(b_chars.len()) * 3 > max_len * 2 {
        return 0.0;
    }

    let mut prev: Vec<usize> = (0..=b_chars.len()).collect();
    let mut curr: Vec<usize> = vec![0; b_chars.len() + 1];

    for (i, &ca) in a_chars.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b_chars.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }

    1.0 - (prev[b_chars.len()] as f64 / max_len as f64)
}

fn score_show(show: &NormalizedShow, raw_trimmed: &str, quoted: Option<&str>, tokens: &[&str], despaced: &str, full_phrase: &str) -> u32 {
    if let Some(q_phrase) = quoted {
        if q_phrase.is_empty() {
            return 0;
        }
        if find_word_boundary(&show.title_text, q_phrase, true).is_some() {
            return 100;
        }
        if !show.lyrics_text.is_empty() && find_word_boundary(&show.lyrics_text, q_phrase, true).is_some() {
            return 70;
        }
        return 0;
    }

    if !show.song_number.is_empty() && !despaced.is_empty() && show.formatted_number == despaced {
        return 100;
    }
    if !show.ccli.is_empty() && show.ccli == raw_trimmed {
        return 100;
    }
    if !despaced.is_empty() && (show.show_name_despaced == despaced || show.show_name_despaced.starts_with(despaced)) {
        return 100;
    }
    if tokens.is_empty() {
        return 0;
    }

    // Check title phrase or all tokens in title
    if !full_phrase.is_empty() && find_word_boundary(&show.title_text, full_phrase, false).is_some() {
        return 94;
    }

    let mut title_hits = 0usize;
    let mut lyrics_hits = 0usize;
    let mut all_matched = true;

    for &tok in tokens {
        let in_title = find_word_boundary(&show.title_text, tok, false).is_some();
        let in_lyrics = !show.lyrics_text.is_empty() && find_word_boundary(&show.lyrics_text, tok, false).is_some();
        if in_title {
            title_hits += 1;
        }
        if in_lyrics {
            lyrics_hits += 1;
        }
        if !in_title && !in_lyrics {
            all_matched = false;
            break;
        }
    }

    if all_matched {
        if title_hits == tokens.len() {
            return 88;
        }
        if title_hits > 0 {
            return 62 + ((title_hits * 16) / tokens.len()) as u32;
        }
        if !full_phrase.is_empty() && find_word_boundary(&show.lyrics_text, full_phrase, false).is_some() {
            return 58;
        }
        return 42 + ((lyrics_hits * 12) / tokens.len()).min(14) as u32;
    }

    // Fuzzy typo tolerance on title when despaced needle is at least 4 chars
    if despaced.len() >= 4 && show.show_name_despaced.len() >= 3 {
        let sim = levenshtein_similarity(despaced, &show.show_name_despaced);
        if sim >= 0.72 {
            return (65.0 + (sim - 0.72) * 70.0).round().clamp(65.0, 85.0) as u32;
        }
    }

    0
}

pub fn index_shows_sync(entries: Vec<ShowIndexEntry>) -> u32 {
    let normalized: Vec<NormalizedShow> = entries
        .into_par_iter()
        .filter(|e| !e.name.is_empty())
        .map(|e| {
            let number = e.number.unwrap_or_default();
            let ccli = e.ccli.unwrap_or_default();
            let combined_title = if number.is_empty() {
                e.name.clone()
            } else {
                format!("{number} {}", e.name)
            };
            NormalizedShow {
                id: e.id,
                category: e.category,
                formatted_number: format_search(&number, true),
                song_number: number,
                ccli: ccli.trim().to_string(),
                title_text: format_search(&combined_title, false),
                show_name_despaced: format_search(&e.name, true),
                lyrics_text: format_search(e.lyrics.as_deref().unwrap_or(""), false),
            }
        })
        .collect();

    let count = normalized.len() as u32;
    if let Ok(mut guard) = show_store().write() {
        *guard = normalized;
    }
    count
}

pub fn search_shows_sync(
    query: &str,
    archived_categories: &[String],
    active_sub_tab: Option<&str>,
    limit: usize,
) -> Vec<ShowSearchHit> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let quoted_owned = if trimmed.len() > 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        Some(format_search(&trimmed[1..trimmed.len() - 1], false))
    } else {
        None
    };

    let normalized_space = format_search(trimmed, false);
    let despaced = format_search(trimmed, true);
    let tokens: Vec<&str> = normalized_space.split_whitespace().collect();
    let full_phrase = tokens.join(" ");
    let archived_set: HashSet<&str> = archived_categories.iter().map(String::as_str).collect();

    let guard = match show_store().read() {
        Ok(g) => g,
        Err(_) => return Vec::new(),
    };

    let mut hits: Vec<ShowSearchHit> = guard
        .par_iter()
        .filter_map(|show| {
            if let Some(cat) = show.category.as_deref() {
                if archived_set.contains(cat) && active_sub_tab != Some(cat) {
                    return None;
                }
            }

            let score = score_show(show, trimmed, quoted_owned.as_deref(), &tokens, &despaced, &full_phrase);
            if score > 0 {
                Some(ShowSearchHit {
                    id: show.id.clone(),
                    score,
                })
            } else {
                None
            }
        })
        .collect();

    hits.par_sort_unstable_by(|a, b| b.score.cmp(&a.score).then_with(|| a.id.cmp(&b.id)));
    hits.truncate(limit);
    hits
}

pub fn index_bible_sync(bible_id: String, verses: Vec<BibleVerseEntry>) -> u32 {
    let normalized: Vec<NormalizedVerse> = verses
        .into_par_iter()
        .map(|v| {
            let reference = format!("{}.{}.{}", v.book, v.chapter, v.verse);
            let reference_full = format!("{} {}:{}", v.book_name, v.chapter, v.verse);
            let normalized_text = format_search(&v.text, false);
            NormalizedVerse {
                book: v.book,
                chapter: v.chapter,
                verse: v.verse,
                reference,
                reference_full,
                raw_text: v.text,
                normalized_text,
            }
        })
        .collect();

    let count = normalized.len() as u32;
    if let Ok(mut guard) = bible_store().write() {
        guard.insert(bible_id, normalized);
    }
    count
}

pub fn search_bible_sync(bible_id: &str, query: &str, book_filter: Option<u32>, limit: usize) -> Vec<BibleSearchHit> {
    let norm_query = format_search(query, false);
    if norm_query.len() < 2 {
        return Vec::new();
    }
    let tokens: Vec<&str> = norm_query.split_whitespace().collect();
    if tokens.is_empty() {
        return Vec::new();
    }

    let guard = match bible_store().read() {
        Ok(g) => g,
        Err(_) => return Vec::new(),
    };

    let Some(verses) = guard.get(bible_id) else {
        return Vec::new();
    };

    let mut hits: Vec<(bool, &NormalizedVerse)> = verses
        .par_iter()
        .filter(|v| book_filter.is_none_or(|b| v.book == b))
        .filter_map(|v| {
            let exact_phrase = v.normalized_text.contains(&norm_query);
            if exact_phrase || tokens.iter().all(|t| v.normalized_text.contains(t)) {
                Some((exact_phrase, v))
            } else {
                None
            }
        })
        .collect();

    hits.sort_unstable_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| a.1.book.cmp(&b.1.book))
            .then_with(|| a.1.chapter.cmp(&b.1.chapter))
            .then_with(|| a.1.verse.cmp(&b.1.verse))
    });

    hits.into_iter()
        .take(limit)
        .map(|(_, v)| BibleSearchHit {
            book: v.book,
            chapter: v.chapter,
            verse: v.verse,
            reference: v.reference.clone(),
            reference_full: v.reference_full.clone(),
            verse_text: v.raw_text.clone(),
        })
        .collect()
}

pub struct IndexShowsTask {
    entries: Vec<ShowIndexEntry>,
}

impl Task for IndexShowsTask {
    type Output = u32;
    type JsValue = u32;

    fn compute(&mut self) -> Result<Self::Output> {
        let entries = std::mem::take(&mut self.entries);
        Ok(index_shows_sync(entries))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }
}

pub struct SearchShowsTask {
    query: String,
    archived_categories: Vec<String>,
    active_sub_tab: Option<String>,
    limit: usize,
}

impl Task for SearchShowsTask {
    type Output = Vec<ShowSearchHit>;
    type JsValue = Vec<ShowSearchHit>;

    fn compute(&mut self) -> Result<Self::Output> {
        Ok(search_shows_sync(
            &self.query,
            &self.archived_categories,
            self.active_sub_tab.as_deref(),
            self.limit,
        ))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }
}

pub struct IndexBibleTask {
    bible_id: String,
    verses: Vec<BibleVerseEntry>,
}

impl Task for IndexBibleTask {
    type Output = u32;
    type JsValue = u32;

    fn compute(&mut self) -> Result<Self::Output> {
        let bible_id = std::mem::take(&mut self.bible_id);
        let verses = std::mem::take(&mut self.verses);
        Ok(index_bible_sync(bible_id, verses))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }
}

pub struct SearchBibleTask {
    bible_id: String,
    query: String,
    book_filter: Option<u32>,
    limit: usize,
}

impl Task for SearchBibleTask {
    type Output = Vec<BibleSearchHit>;
    type JsValue = Vec<BibleSearchHit>;

    fn compute(&mut self) -> Result<Self::Output> {
        Ok(search_bible_sync(&self.bible_id, &self.query, self.book_filter, self.limit))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(output)
    }
}

#[napi]
pub fn index_shows(entries: Vec<ShowIndexEntry>) -> AsyncTask<IndexShowsTask> {
    AsyncTask::new(IndexShowsTask { entries })
}

#[napi]
pub fn search_shows(
    query: String,
    archived_categories: Option<Vec<String>>,
    active_sub_tab: Option<String>,
    limit: Option<u32>,
) -> AsyncTask<SearchShowsTask> {
    AsyncTask::new(SearchShowsTask {
        query,
        archived_categories: archived_categories.unwrap_or_default(),
        active_sub_tab,
        limit: limit.unwrap_or(500).clamp(1, 2000) as usize,
    })
}

#[napi]
pub fn index_bible(bible_id: String, verses: Vec<BibleVerseEntry>) -> AsyncTask<IndexBibleTask> {
    AsyncTask::new(IndexBibleTask { bible_id, verses })
}

#[napi]
pub fn search_bible(
    bible_id: String,
    query: String,
    book_filter: Option<u32>,
    limit: Option<u32>,
) -> AsyncTask<SearchBibleTask> {
    AsyncTask::new(SearchBibleTask {
        bible_id,
        query,
        book_filter,
        limit: limit.unwrap_or(100).clamp(1, 500) as usize,
    })
}

pub fn indexed_counts() -> (u32, u32) {
    let shows = show_store().read().map(|g| g.len() as u32).unwrap_or(0);
    let bibles = bible_store().read().map(|g| g.len() as u32).unwrap_or(0);
    (shows, bibles)
}
