use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

use crate::fingerprint;
use crate::similarity;
use crate::tags;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoEntry {
    pub name: String,
    pub path: String,
    pub primary_language: String,
    pub languages: HashMap<String, usize>,
    pub file_count: usize,
    pub dependencies: Vec<String>,
    pub test_count: usize,
    pub readme_keywords: Vec<String>,
    pub tags: Vec<String>,
    pub similar_repos: Vec<SimilarRepo>,
    pub complement_repos: Vec<SimilarRepo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarRepo {
    pub name: String,
    pub similarity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicatePair {
    pub repo_a: String,
    pub repo_b: String,
    pub similarity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplementaryPair {
    pub repo_a: String,
    pub repo_b: String,
    pub lang_a: String,
    pub lang_b: String,
    pub similarity: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FleetMap {
    pub repos: Vec<RepoEntry>,
    pub duplicate_pairs: Vec<DuplicatePair>,
    pub complementary_pairs: Vec<ComplementaryPair>,
}

impl FleetMap {
    pub fn build(
        root: &Path,
        dup_threshold: f64,
        complement_threshold: f64,
        limit: Option<usize>,
    ) -> Self {
        // 1. Discover repos
        let repo_dirs = fingerprint::discover_repos(root);
        let repo_dirs = if let Some(lim) = limit {
            repo_dirs.into_iter().take(lim).collect()
        } else {
            repo_dirs
        };

        eprintln!("Discovered {} repos", repo_dirs.len());

        // 2. Fingerprint each repo
        let entries: Vec<RepoEntry> = repo_dirs
            .iter()
            .enumerate()
            .map(|(i, dir)| {
                if i % 50 == 0 {
                    eprintln!("Fingerprinting {}/{}...", i + 1, repo_dirs.len());
                }
                let fp = fingerprint::fingerprint_repo(dir);
                let ts = tags::generate_tags(&fp);
                RepoEntry {
                    name: dir
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                    path: dir.to_string_lossy().to_string(),
                    primary_language: fp.primary_language.clone(),
                    languages: fp.languages.clone(),
                    file_count: fp.file_count,
                    dependencies: fp.dependencies.clone(),
                    test_count: fp.test_count,
                    readme_keywords: fp.readme_keywords.clone(),
                    tags: ts,
                    similar_repos: vec![],
                    complement_repos: vec![],
                }
            })
            .collect();

        eprintln!("Computing similarities...");

        // 3. Compute similarity matrix
        let fps: Vec<_> = repo_dirs.iter().map(|d| fingerprint::fingerprint_repo(d)).collect();
        let n = entries.len();
        let mut dup_pairs = vec![];
        let mut comp_pairs = vec![];

        for i in 0..n {
            for j in (i + 1)..n {
                let sim = similarity::cosine_similarity(&fps[i].feature_vector(), &fps[j].feature_vector());
                let same_lang = entries[i].primary_language == entries[j].primary_language;

                if sim >= dup_threshold {
                    dup_pairs.push(DuplicatePair {
                        repo_a: entries[i].name.clone(),
                        repo_b: entries[j].name.clone(),
                        similarity: sim,
                    });
                }

                // Complementary: different language, moderate similarity (solving similar problem)
                if !same_lang && sim >= complement_threshold {
                    comp_pairs.push(ComplementaryPair {
                        repo_a: entries[i].name.clone(),
                        repo_b: entries[j].name.clone(),
                        lang_a: entries[i].primary_language.clone(),
                        lang_b: entries[j].primary_language.clone(),
                        similarity: sim,
                    });
                }
            }
        }

        // 4. Build similar/complement refs for each repo
        let mut repos = entries;
        let sims = compute_all_sims(&fps, &repos, dup_threshold, complement_threshold);
        for (idx, entry) in repos.iter_mut().enumerate() {
            entry.similar_repos = sims[idx].0.clone();
            entry.complement_repos = sims[idx].1.clone();
        }

        FleetMap {
            repos,
            duplicate_pairs: dup_pairs,
            complementary_pairs: comp_pairs,
        }
    }
}

fn compute_all_sims(
    fps: &[fingerprint::RepoFingerprint],
    entries: &[RepoEntry],
    dup_threshold: f64,
    comp_threshold: f64,
) -> Vec<(Vec<SimilarRepo>, Vec<SimilarRepo>)> {
    let n = fps.len();
    let mut results = vec![(vec![], vec![]); n];

    for i in 0..n {
        for j in (i + 1)..n {
            let sim = similarity::cosine_similarity(&fps[i].feature_vector(), &fps[j].feature_vector());
            let same_lang = entries[i].primary_language == entries[j].primary_language;

            if sim >= dup_threshold * 0.8 {
                results[i].0.push(SimilarRepo {
                    name: entries[j].name.clone(),
                    similarity: sim,
                });
                results[j].0.push(SimilarRepo {
                    name: entries[i].name.clone(),
                    similarity: sim,
                });
            }

            if !same_lang && sim >= comp_threshold {
                results[i].1.push(SimilarRepo {
                    name: entries[j].name.clone(),
                    similarity: sim,
                });
                results[j].1.push(SimilarRepo {
                    name: entries[i].name.clone(),
                    similarity: sim,
                });
            }
        }
    }

    results
}
