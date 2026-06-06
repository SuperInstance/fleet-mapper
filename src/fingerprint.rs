use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct RepoFingerprint {
    pub primary_language: String,
    pub languages: HashMap<String, usize>,
    pub file_count: usize,
    pub dependencies: Vec<String>,
    pub test_count: usize,
    pub readme_keywords: Vec<String>,
    pub name_hint: String,
}

impl RepoFingerprint {
    /// Build a sparse feature vector for similarity comparison.
    /// Keys are normalized feature names, values are weights.
    pub fn feature_vector(&self) -> HashMap<String, f64> {
        let mut vec = HashMap::new();

        // Language features (strong signal)
        for (lang, count) in &self.languages {
            vec.insert(format!("lang:{}", lang.to_lowercase()), *count as f64);
        }

        // Primary language (extra weight)
        vec.insert(format!("primary:{}", self.primary_language.to_lowercase()), 3.0);

        // Dependencies
        for dep in &self.dependencies {
            vec.insert(format!("dep:{}", dep.to_lowercase()), 1.0);
        }

        // README keywords
        for kw in &self.readme_keywords {
            vec.insert(format!("kw:{}", kw.to_lowercase()), 1.5);
        }

        // Test presence signal
        if self.test_count > 0 {
            vec.insert("has_tests".to_string(), 1.0);
        }

        // Name hints (split on hyphens/underscores)
        for part in self.name_hint.split(&['-', '_'][..]) {
            if part.len() > 2 {
                vec.insert(format!("name:{}", part.to_lowercase()), 2.0);
            }
        }

        vec
    }
}

/// Discover git repos in a directory (immediate children that contain .git)
pub fn discover_repos(root: &Path) -> Vec<PathBuf> {
    let mut repos = vec![];
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() && path.join(".git").exists() {
                repos.push(path);
            }
        }
    }
    repos.sort_by(|a, b| {
        a.file_name()
            .unwrap_or_default()
            .cmp(b.file_name().unwrap_or_default())
    });
    repos
}

/// Language detection based on file extensions
fn lang_from_ext(ext: &str) -> Option<&'static str> {
    match ext {
        "rs" => Some("Rust"),
        "go" => Some("Go"),
        "py" | "pyi" => Some("Python"),
        "js" | "mjs" | "cjs" => Some("JavaScript"),
        "ts" | "tsx" => Some("TypeScript"),
        "jsx" => Some("JavaScript"),
        "java" => Some("Java"),
        "kt" | "kts" => Some("Kotlin"),
        "scala" => Some("Scala"),
        "c" => Some("C"),
        "h" => Some("C"),
        "cpp" | "cc" | "cxx" => Some("C++"),
        "hpp" | "hh" | "hxx" => Some("C++"),
        "cs" => Some("C#"),
        "rb" => Some("Ruby"),
        "php" => Some("PHP"),
        "swift" => Some("Swift"),
        "zig" => Some("Zig"),
        "nim" => Some("Nim"),
        "lua" => Some("Lua"),
        "r" => Some("R"),
        "jl" => Some("Julia"),
        "ex" | "exs" => Some("Elixir"),
        "erl" => Some("Erlang"),
        "hs" => Some("Haskell"),
        "ml" | "mli" => Some("OCaml"),
        "clj" | "cljs" => Some("Clojure"),
        "dart" => Some("Dart"),
        "sh" | "bash" => Some("Shell"),
        "vue" => Some("Vue"),
        "svelte" => Some("Svelte"),
        _ => None,
    }
}

pub fn fingerprint_repo(repo_path: &Path) -> RepoFingerprint {
    let name_hint = repo_path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let mut languages: HashMap<String, usize> = HashMap::new();
    let mut file_count = 0usize;
    let mut test_count = 0usize;

    // Walk the repo, respecting .gitignore
    let walker = ignore::WalkBuilder::new(repo_path)
        .hidden(false)
        .git_ignore(true)
        .git_global(false)
        .git_exclude(false)
        .build();

    for result in walker {
        match result {
            Ok(entry) => {
                if let Some(ft) = entry.file_type() {
                    if ft.is_file() {
                        file_count += 1;
                        let path = entry.path();

                        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                            if let Some(lang) = lang_from_ext(ext) {
                                *languages.entry(lang.to_string()).or_insert(0) += 1;
                            }
                        }

                        let path_str = path.to_string_lossy().to_string();
                        let path_lower = path_str.to_lowercase();
                        if path_lower.contains("test")
                            || path_lower.contains("spec")
                            || path_lower.contains("_test.")
                        {
                            test_count += 1;
                        }
                    }
                }
            }
            Err(_) => continue,
        }
    }

    let primary_language = languages
        .iter()
        .max_by_key(|(_, &v)| v)
        .map(|(k, _)| k.clone())
        .unwrap_or_else(|| "Unknown".to_string());

    let dependencies = extract_dependencies(repo_path);
    let readme_keywords = extract_readme_keywords(repo_path);

    RepoFingerprint {
        primary_language,
        languages,
        file_count,
        dependencies,
        test_count,
        readme_keywords,
        name_hint,
    }
}

fn extract_dependencies(repo_path: &Path) -> Vec<String> {
    let mut deps = vec![];

    // Cargo.toml
    if let Ok(content) = fs::read_to_string(repo_path.join("Cargo.toml")) {
        let re = Regex::new(r"^\s*([a-zA-Z0-9_-]+)\s*=").unwrap();
        let mut in_deps = false;
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('[') {
                in_deps = trimmed == "[dependencies]";
                continue;
            }
            if in_deps {
                if let Some(caps) = re.captures(line) {
                    let name = caps[1].to_string();
                    if !["version", "path", "git", "branch", "features", "default-features", "optional"].contains(&name.as_str()) {
                        deps.push(name);
                    }
                }
            }
        }
    }

    // package.json
    if let Ok(content) = fs::read_to_string(repo_path.join("package.json")) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(obj) = val.get("dependencies").and_then(|v| v.as_object()) {
                for key in obj.keys() {
                    deps.push(key.clone());
                }
            }
            if let Some(obj) = val.get("devDependencies").and_then(|v| v.as_object()) {
                for key in obj.keys() {
                    deps.push(key.clone());
                }
            }
        }
    }

    // go.mod
    if let Ok(content) = fs::read_to_string(repo_path.join("go.mod")) {
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("require (") || trimmed.starts_with("require(") {
                continue;
            }
            if trimmed == ")" {
                continue;
            }
            if trimmed.starts_with("require ") {
                // single require
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    deps.push(parts[1].to_string());
                }
            } else if line.starts_with('\t') && !trimmed.starts_with("//") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if !parts.is_empty() {
                    deps.push(parts[0].to_string());
                }
            }
        }
    }

    // requirements.txt / pyproject.toml (basic)
    if let Ok(content) = fs::read_to_string(repo_path.join("requirements.txt")) {
        for line in content.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with('-') {
                let name = trimmed.split(&['=', '<', '>', ';', '!'][..]).next().unwrap_or("").trim();
                if !name.is_empty() {
                    deps.push(name.to_string());
                }
            }
        }
    }

    // pyproject.toml (basic)
    if let Ok(content) = fs::read_to_string(repo_path.join("pyproject.toml")) {
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('[') {
                continue;
            }
            if trimmed.contains('=') && !trimmed.starts_with('#') {
                let name = trimmed.split('=').next().unwrap_or("").trim();
                if !name.is_empty() && !name.starts_with('[') && name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
                    deps.push(name.to_string());
                }
            }
        }
    }

    deps.sort();
    deps.dedup();
    deps
}

fn extract_readme_keywords(repo_path: &Path) -> Vec<String> {
    let readme_path = repo_path
        .read_dir()
        .ok()
        .and_then(|mut entries| {
            entries.find_map(|e| {
                let name = e.ok()?.file_name();
                let lower = name.to_string_lossy().to_lowercase();
                if lower.starts_with("readme") {
                    Some(repo_path.join(name))
                } else {
                    None
                }
            })
        });

    let Some(readme_path) = readme_path else {
        return vec![];
    };

    let Ok(content) = fs::read_to_string(&readme_path) else {
        return vec![];
    };

    // Extract meaningful words: skip very short ones, common stopwords
    let stopwords = [
        "the", "and", "for", "this", "that", "with", "from", "are", "was", "has", "have",
        "not", "but", "can", "will", "all", "you", "your", "use", "used", "using", "also",
        "how", "its", "just", "than", "more", "into", "some", "may", "when", "which",
    ];

    let re = Regex::new(r"[a-zA-Z]{3,}").unwrap();
    let mut word_counts: HashMap<String, usize> = HashMap::new();
    for cap in re.captures_iter(&content) {
        let word = cap[0].to_lowercase();
        if word.len() > 2 && !stopwords.contains(&word.as_str()) {
            *word_counts.entry(word).or_insert(0) += 1;
        }
    }

    let mut keywords: Vec<_> = word_counts.into_iter().filter(|(_, c)| *c >= 2).collect();
    keywords.sort_by(|a, b| b.1.cmp(&a.1));
    keywords.truncate(20);
    keywords.into_iter().map(|(w, _)| w).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn make_repo(tmp: &Path, name: &str, files: &[(&str, &str)]) -> PathBuf {
        let repo = tmp.join(name);
        fs::create_dir_all(&repo).unwrap();
        fs::create_dir_all(repo.join(".git")).unwrap();
        for (path, content) in files {
            let full = repo.join(path);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(full, content).unwrap();
        }
        repo
    }

    #[test]
    fn test_discover_repos() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join("repo1").join(".git")).unwrap();
        fs::create_dir_all(tmp.path().join("repo2").join(".git")).unwrap();
        fs::create_dir_all(tmp.path().join("not-a-repo")).unwrap();

        let repos = discover_repos(tmp.path());
        assert_eq!(repos.len(), 2);
        assert!(repos[0].ends_with("repo1"));
        assert!(repos[1].ends_with("repo2"));
    }

    #[test]
    fn test_discover_repos_empty() {
        let tmp = TempDir::new().unwrap();
        let repos = discover_repos(tmp.path());
        assert!(repos.is_empty());
    }

    #[test]
    fn test_discover_repos_sorted() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join("zebra").join(".git")).unwrap();
        fs::create_dir_all(tmp.path().join("alpha").join(".git")).unwrap();
        fs::create_dir_all(tmp.path().join("middle").join(".git")).unwrap();

        let repos = discover_repos(tmp.path());
        assert_eq!(repos.len(), 3);
        assert!(repos[0].ends_with("alpha"));
        assert!(repos[1].ends_with("middle"));
        assert!(repos[2].ends_with("zebra"));
    }

    #[test]
    fn test_lang_from_ext() {
        assert_eq!(lang_from_ext("rs"), Some("Rust"));
        assert_eq!(lang_from_ext("go"), Some("Go"));
        assert_eq!(lang_from_ext("py"), Some("Python"));
        assert_eq!(lang_from_ext("ts"), Some("TypeScript"));
        assert_eq!(lang_from_ext("js"), Some("JavaScript"));
        assert_eq!(lang_from_ext("java"), Some("Java"));
        assert_eq!(lang_from_ext("rb"), Some("Ruby"));
        assert_eq!(lang_from_ext("xyz"), None);
        assert_eq!(lang_from_ext(""), None);
    }

    #[test]
    fn test_fingerprint_rust_repo() {
        let tmp = TempDir::new().unwrap();
        let repo = make_repo(
            tmp.path(),
            "my-rust-project",
            &[
                ("src/main.rs", "fn main() {}"),
                ("src/lib.rs", "pub fn foo() {}"),
                ("tests/integration.rs", "#[test] fn test_it() {}"),
                (
                    "Cargo.toml",
                    "[package]\nname = \"foo\"\n[dependencies]\nserde = \"1\"\nclap = \"4\"",
                ),
                (
                    "README.md",
                    "# My Rust Project\nA cool CLI tool for data processing and analysis.",
                ),
            ],
        );

        let fp = fingerprint_repo(&repo);
        assert_eq!(fp.primary_language, "Rust");
        assert!(fp.languages.contains_key("Rust"));
        assert!(fp.file_count >= 5);
        assert!(fp.test_count >= 1);
        assert!(fp.dependencies.contains(&"serde".to_string()));
        assert!(fp.dependencies.contains(&"clap".to_string()));
        assert_eq!(fp.name_hint, "my-rust-project");
    }

    #[test]
    fn test_fingerprint_python_repo() {
        let tmp = TempDir::new().unwrap();
        let repo = make_repo(
            tmp.path(),
            "data-pipeline",
            &[
                ("main.py", "print('hello')"),
                ("utils/helpers.py", "def help(): pass"),
                ("tests/test_main.py", "def test_main(): pass"),
                (
                    "requirements.txt",
                    "numpy>=1.0\npandas==2.0\nrequests",
                ),
                (
                    "README.md",
                    "# Data Pipeline\nETL pipeline for processing large datasets with pandas.",
                ),
            ],
        );

        let fp = fingerprint_repo(&repo);
        assert_eq!(fp.primary_language, "Python");
        assert!(fp.dependencies.contains(&"numpy".to_string()));
        assert!(fp.dependencies.contains(&"pandas".to_string()));
        assert!(fp.test_count >= 1);
    }

    #[test]
    fn test_fingerprint_go_repo() {
        let tmp = TempDir::new().unwrap();
        let repo = make_repo(
            tmp.path(),
            "graph-service",
            &[
                ("main.go", "package main\nfunc main() {}"),
                ("graph/graph.go", "package graph"),
                (
                    "go.mod",
                    "module example.com/graph\n\ngo 1.21\n\nrequire (\n\tgithub.com/gin-gonic/gin v1.9\n)",
                ),
            ],
        );

        let fp = fingerprint_repo(&repo);
        assert_eq!(fp.primary_language, "Go");
        assert!(fp.dependencies.iter().any(|d| d.contains("gin")));
    }

    #[test]
    fn test_fingerprint_js_repo() {
        let tmp = TempDir::new().unwrap();
        let repo = make_repo(
            tmp.path(),
            "web-dashboard",
            &[
                ("index.js", "console.log('hi')"),
                ("app.js", "const app = () => {}"),
                (
                    "package.json",
                    r#"{"dependencies": {"react": "^18", "lodash": "^4"}}"#,
                ),
            ],
        );

        let fp = fingerprint_repo(&repo);
        assert_eq!(fp.primary_language, "JavaScript");
        assert!(fp.dependencies.contains(&"react".to_string()));
        assert!(fp.dependencies.contains(&"lodash".to_string()));
    }

    #[test]
    fn test_fingerprint_empty_repo() {
        let tmp = TempDir::new().unwrap();
        let repo = make_repo(tmp.path(), "empty-repo", &[]);

        let fp = fingerprint_repo(&repo);
        assert_eq!(fp.primary_language, "Unknown");
        assert_eq!(fp.file_count, 0);
        assert!(fp.dependencies.is_empty());
    }

    #[test]
    fn test_extract_dependencies_cargo() {
        let tmp = TempDir::new().unwrap();
        let repo = make_repo(
            tmp.path(),
            "cargo-test",
            &[
                (
                    "Cargo.toml",
                    "[package]\nname = \"foo\"\n[dependencies]\nserde = \"1\"\ntokio = \"1\"",
                ),
            ],
        );
        let deps = extract_dependencies(&repo);
        assert!(deps.contains(&"serde".to_string()));
        assert!(deps.contains(&"tokio".to_string()));
    }

    #[test]
    fn test_extract_dependencies_package_json() {
        let tmp = TempDir::new().unwrap();
        let repo = make_repo(
            tmp.path(),
            "npm-test",
            &[
                (
                    "package.json",
                    r#"{"dependencies": {"express": "^4"}, "devDependencies": {"jest": "^29"}}"#,
                ),
            ],
        );
        let deps = extract_dependencies(&repo);
        assert!(deps.contains(&"express".to_string()));
        assert!(deps.contains(&"jest".to_string()));
    }

    #[test]
    fn test_extract_readme_keywords() {
        let tmp = TempDir::new().unwrap();
        let repo = make_repo(
            tmp.path(),
            "keyword-test",
            &[
                (
                    "README.md",
                    "# Graph Library\n\nA graph library for building graphs. Graph algorithms included. Build your graph today.",
                ),
            ],
        );
        let kw = extract_readme_keywords(&repo);
        assert!(kw.contains(&"graph".to_string()));
        assert!(kw.contains(&"library".to_string()));
    }

    #[test]
    fn test_feature_vector_has_expected_keys() {
        let fp = RepoFingerprint {
            primary_language: "Rust".to_string(),
            languages: {
                let mut m = HashMap::new();
                m.insert("Rust".to_string(), 10);
                m.insert("Shell".to_string(), 2);
                m
            },
            file_count: 12,
            dependencies: vec!["serde".to_string()],
            test_count: 3,
            readme_keywords: vec!["graph".to_string()],
            name_hint: "my-graph-lib".to_string(),
        };

        let fv = fp.feature_vector();
        assert!(fv.contains_key("lang:rust"));
        assert!(fv.contains_key("lang:shell"));
        assert!(fv.contains_key("primary:rust"));
        assert!(fv.contains_key("dep:serde"));
        assert!(fv.contains_key("kw:graph"));
        assert!(fv.contains_key("has_tests"));
        assert!(fv.contains_key("name:graph"));
    }

    #[test]
    fn test_feature_vector_name_splitting() {
        let fp = RepoFingerprint {
            primary_language: "Go".to_string(),
            languages: HashMap::new(),
            file_count: 0,
            dependencies: vec![],
            test_count: 0,
            readme_keywords: vec![],
            name_hint: "data-pipeline-engine".to_string(),
        };

        let fv = fp.feature_vector();
        assert!(fv.contains_key("name:data"));
        assert!(fv.contains_key("name:pipeline"));
        assert!(fv.contains_key("name:engine"));
    }

    #[test]
    fn test_multiple_language_repo() {
        let tmp = TempDir::new().unwrap();
        let repo = make_repo(
            tmp.path(),
            "polyglot",
            &[
                ("src/main.rs", "fn main() {}"),
                ("src/lib.rs", "pub fn foo() {}"),
                ("scripts/build.py", "import os"),
                ("scripts/test.py", "def test(): pass"),
                ("web/index.js", "console.log(1)"),
            ],
        );

        let fp = fingerprint_repo(&repo);
        assert_eq!(fp.primary_language, "Rust"); // most files
        assert!(fp.languages.contains_key("Python"));
        assert!(fp.languages.contains_key("JavaScript"));
    }
}
