use std::collections::HashSet;

use napi_derive::napi;

use crate::search::format_search;

#[napi(object)]
#[derive(Clone, Debug)]
pub struct OnlineLyricCandidate {
    pub source: String,
    pub key: String,
    pub artist: String,
    pub title: String,
    pub original_query: String,
}

fn source_priority(source: &str) -> u32 {
    match source {
        "LRCLIB" => 28,
        "Genius" => 24,
        "Letras" => 20,
        "Hymnary" => 18,
        "Ultimate Guitar" => 14,
        _ => 10,
    }
}

fn score_candidate(query_title: &str, query_artist: &str, item: &OnlineLyricCandidate) -> u32 {
    let qt = format_search(query_title, false);
    let qa = format_search(query_artist, false);
    let ct = format_search(&item.title, false);
    let ca = format_search(&item.artist, false);

    let mut score = source_priority(&item.source);

    if !qt.is_empty() && !ct.is_empty() {
        if ct == qt {
            score += 120;
        } else if ct.starts_with(&qt) {
            score += 90;
        } else if ct.contains(&qt) {
            score += 70;
        } else {
            let q_words: Vec<&str> = qt.split_whitespace().collect();
            let matched = q_words.iter().filter(|w| ct.contains(*w)).count();
            if !q_words.is_empty() {
                score += ((matched * 55) / q_words.len()) as u32;
            }
        }
    }

    if !qa.is_empty() && !ca.is_empty() {
        if ca == qa {
            score += 65;
        } else if ca.contains(&qa) || qa.contains(&ca) {
            score += 45;
        }
    }

    // Penalize remix/instrumental/live clutter unless explicitly queried
    let raw_lower = item.title.to_lowercase();
    let q_lower = query_title.to_lowercase();
    for noise in ["instrumental", "karaoke", "remix", "sped up", "slowed"] {
        if raw_lower.contains(noise) && !q_lower.contains(noise) {
            score = score.saturating_sub(25);
        }
    }

    score
}

#[napi]
pub fn rank_and_dedupe_lyrics(
    query_title: String,
    query_artist: String,
    candidates: Vec<OnlineLyricCandidate>,
    limit: Option<u32>,
) -> Vec<OnlineLyricCandidate> {
    let max_items = limit.unwrap_or(15).clamp(1, 50) as usize;
    let mut scored: Vec<(u32, usize, OnlineLyricCandidate)> = candidates
        .into_iter()
        .enumerate()
        .filter(|(_, c)| !c.title.trim().is_empty() && !c.key.trim().is_empty())
        .map(|(idx, c)| (score_candidate(&query_title, &query_artist, &c), idx, c))
        .collect();

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

    let mut seen_pair: HashSet<String> = HashSet::new();
    let mut seen_source_key: HashSet<String> = HashSet::new();
    let mut out = Vec::with_capacity(scored.len().min(max_items));

    for (_, _, item) in scored {
        let sk = format!("{}::{}", item.source, item.key);
        if !seen_source_key.insert(sk) {
            continue;
        }

        let norm_title = format_search(&item.title, true);
        let norm_artist = format_search(&item.artist, true);
        let pair_key = format!("{norm_title}|{norm_artist}");
        if !norm_title.is_empty() && !seen_pair.insert(pair_key) {
            continue;
        }

        out.push(item);
        if out.len() >= max_items {
            break;
        }
    }

    out
}

fn decode_html_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'&' {
            if let Some(rel_semi) = input[i..].find(';') {
                if rel_semi > 1 && rel_semi <= 12 {
                    let entity = &input[i + 1..i + rel_semi];
                    let decoded = decode_single_entity(entity);
                    if let Some(rep) = decoded {
                        out.push_str(&rep);
                        i += rel_semi + 1;
                        continue;
                    }
                }
            }
        }
        if let Some(ch) = input[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    out
}

fn decode_single_entity(entity: &str) -> Option<String> {
    if let Some(rest) = entity.strip_prefix('#') {
        let code = if let Some(hex) = rest.strip_prefix('x').or_else(|| rest.strip_prefix('X')) {
            u32::from_str_radix(hex, 16).ok()?
        } else {
            rest.parse::<u32>().ok()?
        };
        return char::from_u32(code).map(|c| c.to_string());
    }

    let mapped = match entity.to_ascii_lowercase().as_str() {
        "amp" => "&",
        "apos" => "'",
        "nbsp" => " ",
        "quot" => "\"",
        "lt" => "<",
        "gt" => ">",
        "lsquo" | "rsquo" => "'",
        "ldquo" | "rdquo" => "\"",
        "hellip" => "...",
        "ndash" | "mdash" => "-",
        _ => return None,
    };
    Some(mapped.to_string())
}

fn strip_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '<' {
            let mut tag = String::new();
            for tc in chars.by_ref() {
                if tc == '>' {
                    break;
                }
                tag.push(tc);
            }
            let lower = tag.trim().to_ascii_lowercase();
            if lower.starts_with("br") {
                out.push('\n');
            } else if lower.starts_with("/p") || lower.starts_with("/div") {
                out.push_str("\n\n");
            }
        } else {
            out.push(ch);
        }
    }

    out
}

fn strip_balanced_excluded_divs(html: &str, marker: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let marker_lower = marker.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len());
    let mut pos = 0;

    while pos < html.len() {
        let Some(rel_attr) = lower[pos..].find(&marker_lower) else {
            out.push_str(&html[pos..]);
            break;
        };
        let attr_idx = pos + rel_attr;
        // Find opening "<div" before the marker
        let Some(open_idx) = lower[pos..attr_idx].rfind("<div") else {
            out.push_str(&html[pos..attr_idx + marker_lower.len()]);
            pos = attr_idx + marker_lower.len();
            continue;
        };
        let div_start = pos + open_idx;
        out.push_str(&html[pos..div_start]);

        // Advance past opening tag '>'
        let Some(rel_gt) = html[div_start..].find('>') else {
            break;
        };
        let mut scan = div_start + rel_gt + 1;
        let mut depth = 1i32;

        while scan < html.len() && depth > 0 {
            let next_open = lower[scan..].find("<div");
            let next_close = lower[scan..].find("</div");
            match (next_open, next_close) {
                (Some(o), Some(c)) if o < c => {
                    depth += 1;
                    scan += o + 4;
                }
                (_, Some(c)) => {
                    depth -= 1;
                    let after = scan + c + 5;
                    if let Some(gt) = html[after..].find('>') {
                        scan = after + gt + 1;
                    } else {
                        scan = html.len();
                    }
                }
                _ => {
                    scan = html.len();
                }
            }
        }

        pos = scan;
    }

    out
}

#[napi]
pub fn clean_lyric_html(raw: String, source: String) -> String {
    let cleaned = match source.as_str() {
        "Ultimate Guitar" => {
            let stripped = raw
                .replace("[ch]", "")
                .replace("[/ch]", "")
                .replace("[CH]", "")
                .replace("[/CH]", "")
                .replace("[tab]", "")
                .replace("[/tab]", "")
                .replace("[TAB]", "")
                .replace("[/TAB]", "");
            decode_html_entities(&stripped)
        }
        "LRCLIB" => raw.replace("\r\n", "\n"),
        "Genius" => {
            let without_excluded = strip_balanced_excluded_divs(&raw, "data-exclude-from-selection=\"true\"");
            let text = decode_html_entities(&strip_html_tags(&without_excluded));
            // Trim Genius contributor header if present at start
            let lower = text.to_ascii_lowercase();
            if let Some(idx) = lower.find("lyrics\n") {
                if idx < 220 {
                    text[idx + 7..].to_string()
                } else {
                    text
                }
            } else {
                text
            }
        }
        _ => decode_html_entities(&strip_html_tags(&raw)),
    };

    // Normalize line endings, trim trailing spaces, collapse 3+ blank lines into 2
    let mut result_lines: Vec<String> = Vec::new();
    let mut consecutive_empty = 0u8;

    for raw_line in cleaned.replace("\r\n", "\n").replace('\r', "\n").lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            if !result_lines.is_empty() && consecutive_empty < 1 {
                result_lines.push(String::new());
                consecutive_empty += 1;
            }
        } else {
            consecutive_empty = 0;
            result_lines.push(trimmed.to_string());
        }
    }

    while result_lines.last().is_some_and(|l| l.is_empty()) {
        result_lines.pop();
    }

    result_lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_and_dedupes_candidates_favoring_exact_match_and_clean_sources() {
        let items = vec![
            OnlineLyricCandidate {
                source: "Ultimate Guitar".to_string(),
                key: "ug-1".to_string(),
                artist: "JPCC Worship".to_string(),
                title: "Sampai Akhir Hidupku (Instrumental)".to_string(),
                original_query: "Sampai Akhir Hidupku".to_string(),
            },
            OnlineLyricCandidate {
                source: "Genius".to_string(),
                key: "g-1".to_string(),
                artist: "JPCC Worship".to_string(),
                title: "Sampai Akhir Hidupku".to_string(),
                original_query: "Sampai Akhir Hidupku".to_string(),
            },
            OnlineLyricCandidate {
                source: "LRCLIB".to_string(),
                key: "lrc-1".to_string(),
                artist: "JPCC Worship".to_string(),
                title: "Sampai Akhir Hidupku".to_string(),
                original_query: "Sampai Akhir Hidupku".to_string(),
            },
        ];

        let ranked = rank_and_dedupe_lyrics("Sampai Akhir Hidupku".to_string(), "JPCC Worship".to_string(), items, Some(10));
        assert_eq!(ranked.len(), 2);
        assert_eq!(ranked[0].source, "LRCLIB");
        assert_eq!(ranked[0].key, "lrc-1");
    }

    #[test]
    fn cleans_genius_excluded_divs_and_entities() {
        let html = r#"<div data-exclude-from-selection="true"><span>12 Contributors</span></div>Bapa Engkau &amp; baik<br/>Selamanya&#39;ku bersyukur"#;
        let cleaned = clean_lyric_html(html.to_string(), "Genius".to_string());
        assert_eq!(cleaned, "Bapa Engkau & baik\nSelamanya'ku bersyukur");
    }
}
