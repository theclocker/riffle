//! Typo-tolerant search over a library's document titles and folder names.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::document::Document;
use crate::natural;
use crate::scan::list_folder;

/// Folders deeper than this below a root are not searched (guards against
/// symlink loops and accidental searches of whole drives).
const MAX_DEPTH: usize = 16;

/// One search result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    /// The matching document.
    pub document: Document,
    /// The folder containing it.
    pub folder: PathBuf,
    /// Relevance; higher is better.
    pub score: u32,
}

/// Scores `candidate` against `query` as a case-insensitive subsequence match.
///
/// Contiguous runs score highest, then matches at word starts, and a
/// literal substring earns a bonus, so "hb" finds "Hell's Bells" while
/// "bells" ranks the real word above letters scattered across words.
/// Returns `None` when not every query character appears in order.
#[must_use]
pub fn fuzzy_score(query: &str, candidate: &str) -> Option<u32> {
    let query: Vec<char> = query
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    if query.is_empty() {
        return Some(0);
    }
    let mut remaining = query.iter().peekable();
    let mut score = 0_u32;
    let mut previous_matched = false;
    let mut previous_char = ' ';
    for ch in candidate.chars() {
        let lower = ch.to_lowercase().next().unwrap_or(ch);
        let word_start = !previous_char.is_alphanumeric();
        if remaining.next_if(|&&wanted| wanted == lower).is_some() {
            score = score
                .saturating_add(1)
                .saturating_add(if previous_matched { 10 } else { 0 })
                .saturating_add(if word_start { 6 } else { 0 });
            previous_matched = true;
        } else {
            previous_matched = false;
        }
        previous_char = ch;
    }
    if remaining.peek().is_some() {
        return None;
    }
    let literal: String = query.iter().collect();
    let substring_bonus = if candidate.to_lowercase().contains(&literal) {
        50
    } else {
        0
    };
    Some(score.saturating_add(substring_bonus))
}

/// Searches every folder under `roots` for matching documents.
///
/// A document matches by its title or by its folder path relative to its
/// root. Stops early when
/// `cancel` is set (a newer query superseded this one) and returns at most
/// `limit` hits, best first.
#[must_use]
pub fn search(roots: &[PathBuf], query: &str, limit: usize, cancel: &AtomicBool) -> Vec<SearchHit> {
    let mut hits = Vec::new();
    for root in roots {
        let mut stack = vec![(root.clone(), 0_usize)];
        while let Some((folder, depth)) = stack.pop() {
            if cancel.load(Ordering::Relaxed) {
                return Vec::new();
            }
            let Ok(listing) = list_folder(&folder) else {
                continue;
            };
            if depth < MAX_DEPTH {
                stack.extend(
                    listing
                        .folders
                        .iter()
                        .map(|entry| (entry.path.clone(), depth.saturating_add(1))),
                );
            }
            let context = relative_label(root, &folder);
            for document in listing.documents {
                let title_score =
                    fuzzy_score(query, &document.title).map(|score| score.saturating_mul(2));
                let path_score = fuzzy_score(query, &format!("{context} {}", document.title));
                if let Some(score) = title_score.max(path_score) {
                    hits.push(SearchHit {
                        document,
                        folder: folder.clone(),
                        score,
                    });
                }
            }
        }
    }
    hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| natural::compare(&a.document.title, &b.document.title))
    });
    hits.truncate(limit);
    hits
}

fn relative_label(root: &Path, folder: &Path) -> String {
    let root_name = root
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let relative = folder
        .strip_prefix(root)
        .unwrap_or(folder)
        .to_string_lossy()
        .into_owned();
    format!("{root_name} {relative}")
}

#[cfg(test)]
mod tests {
    use super::{fuzzy_score, search};
    use std::fs;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn subsequences_match_and_word_starts_rank_higher() {
        assert!(fuzzy_score("hb", "Hell's Bells").is_some());
        assert!(fuzzy_score("xyz", "Hell's Bells").is_none());
        let word = fuzzy_score("bells", "Hell's Bells").unwrap();
        let scattered = fuzzy_score("bells", "Bad elvis lullaby songs").unwrap();
        assert!(word > scattered, "{word} vs {scattered}");
        assert_eq!(fuzzy_score("  ", "anything"), Some(0));
    }

    #[test]
    fn finds_documents_recursively_by_title_or_folder() {
        let root = tempfile::tempdir().unwrap();
        let issue = root.path().join("Guitar Techniques").join("March 2000");
        fs::create_dir_all(&issue).unwrap();
        fs::write(issue.join("hells bells.001"), b"x").unwrap();
        fs::write(issue.join("tears.001"), b"x").unwrap();
        let roots = vec![root.path().to_path_buf()];
        let cancel = AtomicBool::new(false);

        let by_title = search(&roots, "hellbel", 10, &cancel);
        assert_eq!(by_title.len(), 1);
        assert_eq!(by_title[0].document.title, "hells bells");

        let by_folder = search(&roots, "march", 10, &cancel);
        assert_eq!(by_folder.len(), 2);

        let cancelled = AtomicBool::new(true);
        assert_eq!(search(&roots, "march", 10, &cancelled), []);
    }
}
