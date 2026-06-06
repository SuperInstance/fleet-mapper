use crate::fingerprint::RepoFingerprint;

/// Generate topic tags from repo fingerprint.
pub fn generate_tags(fp: &RepoFingerprint) -> Vec<String> {
    let mut tags = std::collections::HashSet::new();

    // Language tag
    if fp.primary_language != "Unknown" {
        tags.insert(fp.primary_language.clone().to_lowercase());
    }

    // Name-based tags
    let name_lower = fp.name_hint.to_lowercase();
    let topic_words = [
        "graph", "web", "api", "cli", "server", "client", "db", "database",
        "ml", "ai", "data", "pipeline", "compiler", "parser", "config",
        "auth", "crypto", "blockchain", "game", "engine", "ui", "gui",
        "test", "bench", "monitor", "log", "cache", "queue", "search",
        "index", "math", "network", "proxy", "gateway", "router",
        "template", "render", "image", "video", "audio", "pdf", "text",
        "nlp", "llm", "model", "training", "inference", "embedding",
        "vector", "tensor", "neural", "deep", "learning", "machine",
        "rust", "python", "golang", "javascript", "typescript", "java",
        "react", "vue", "svelte", "next", "nuxt", "deno", "node",
        "docker", "kubernetes", "k8s", "aws", "gcp", "azure", "cloud",
        "terraform", "ansible", "deploy", "devops",
        "http", "grpc", "websocket", "rpc", "rest", "graphql",
        "sql", "nosql", "redis", "postgres", "mysql", "mongo",
        "simd", "parallel", "async", "concurrent",
        "wasm", "webassembly", "embedded", "hardware", "firmware",
        "protocol", "serial", "usb", "bluetooth",
        "tui", "terminal", "shell",
        "algorithm", "datastructure", "sort", "tree", "hash",
        "security", "validation", "encode", "decode",
        "serialization", "json", "yaml", "toml", "xml",
        "library", "framework", "sdk", "binding", "wrapper", "ffi",
        "plugin", "extension",
        "visual", "chart", "plot", "dashboard", "analytics",
        "scheduling", "cron", "job", "task", "worker",
        "iot", "sensor", "device", "automation",
        "simulation", "physics", "particle",
        "editor", "ide", "lsp", "language-server",
        "macro", "proc-macro", "derive", "codegen", "generator",
        "fuzzer", "testing", "property", "snapshot",
        "benchmark", "performance", "profiling", "optimization",
        "mcp", "agent", "tool", "rag", "retrieval",
    ];

    for word in &topic_words {
        if name_lower.contains(word) {
            tags.insert(word.to_string());
        }
    }

    // Dependency-based tags
    let dep_tags: [(&str, &str); 42] = [
        ("tokio", "async"), ("actix", "web"), ("axum", "web"),
        ("rocket", "web"), ("warp", "web"), ("reqwest", "http"),
        ("hyper", "http"), ("serde", "serialization"), ("clap", "cli"),
        ("structopt", "cli"), ("indicatif", "cli"), ("rayon", "parallel"),
        ("diesel", "database"), ("sqlx", "database"), ("sea-orm", "database"),
        ("rusqlite", "database"), ("redis", "cache"), ("tracing", "logging"),
        ("log", "logging"), ("env_logger", "logging"),
        ("criterion", "benchmark"), ("proptest", "testing"),
        ("tempfile", "testing"), ("regex", "parser"), ("nom", "parser"),
        ("pest", "parser"), ("tree-sitter", "parser"), ("lalrpop", "parser"),
        ("neon", "node"), ("napi", "node"), ("pyo3", "python"),
        ("wasm-bindgen", "wasm"), ("wgpu", "gpu"), ("vulkano", "gpu"),
        ("bevy", "game-engine"), ("egui", "gui"), ("iced", "gui"),
        ("gtk", "gui"), ("ratatui", "tui"), ("crossterm", "tui"),
        ("image", "image-processing"), ("openssl", "crypto"),
    ];

    for dep in &fp.dependencies {
        let dep_lower = dep.to_lowercase();
        for (dep_name, tag) in &dep_tags {
            if dep_lower.contains(dep_name) {
                tags.insert(tag.to_string());
            }
        }
    }

    // README keyword-based tags
    let readme_topic_words = [
        "graph", "network", "web", "api", "cli", "database", "ml",
        "machine-learning", "nlp", "compiler", "parser", "crypto",
        "blockchain", "game", "engine", "render", "simulation",
        "embedded", "wasm", "docker", "kubernetes", "cloud",
        "monitoring", "logging", "tracing", "benchmark", "testing",
        "serialization", "protocol", "algorithm", "datastructure",
    ];

    for kw in &fp.readme_keywords {
        let kw_lower = kw.to_lowercase();
        for topic in &readme_topic_words {
            if kw_lower.contains(topic) {
                tags.insert(topic.to_string());
            }
        }
    }

    // Test presence
    if fp.test_count > 0 {
        tags.insert("has-tests".to_string());
    }

    let mut result: Vec<String> = tags.into_iter().collect();
    result.sort();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn make_fp(name: &str, lang: &str, deps: &[&str], keywords: &[&str]) -> RepoFingerprint {
        RepoFingerprint {
            primary_language: lang.to_string(),
            languages: {
                let mut m = HashMap::new();
                m.insert(lang.to_string(), 10);
                m
            },
            file_count: 10,
            dependencies: deps.iter().map(|s| s.to_string()).collect(),
            test_count: 0,
            readme_keywords: keywords.iter().map(|s| s.to_string()).collect(),
            name_hint: name.to_string(),
        }
    }

    #[test]
    fn test_tags_from_language() {
        let fp = make_fp("my-project", "Rust", &[], &[]);
        let tags = generate_tags(&fp);
        assert!(tags.contains(&"rust".to_string()));
    }

    #[test]
    fn test_tags_from_name() {
        let fp = make_fp("graph-engine", "Rust", &[], &[]);
        let tags = generate_tags(&fp);
        assert!(tags.contains(&"graph".to_string()));
        assert!(tags.contains(&"engine".to_string()));
    }

    #[test]
    fn test_tags_from_dependencies() {
        let fp = make_fp("my-app", "Rust", &["tokio", "serde", "clap"], &[]);
        let tags = generate_tags(&fp);
        assert!(tags.contains(&"async".to_string()));
        assert!(tags.contains(&"serialization".to_string()));
        assert!(tags.contains(&"cli".to_string()));
    }

    #[test]
    fn test_tags_from_readme() {
        let fp = make_fp("my-proj", "Python", &[], &["compiler", "parser"]);
        let tags = generate_tags(&fp);
        assert!(tags.contains(&"compiler".to_string()));
        assert!(tags.contains(&"parser".to_string()));
    }

    #[test]
    fn test_tags_no_duplicates() {
        let fp = make_fp("web-server", "Rust", &["actix"], &[]);
        let tags = generate_tags(&fp);
        // "web" appears from both name and actix dep tag
        let web_count = tags.iter().filter(|t| *t == "web").count();
        assert_eq!(web_count, 1);
    }

    #[test]
    fn test_tags_sorted() {
        let fp = make_fp("cli-api-engine", "Rust", &[], &[]);
        let tags = generate_tags(&fp);
        let mut sorted = tags.clone();
        sorted.sort();
        assert_eq!(tags, sorted);
    }

    #[test]
    fn test_tags_unknown_language() {
        let fp = make_fp("my-project", "Unknown", &[], &[]);
        let tags = generate_tags(&fp);
        assert!(!tags.contains(&"unknown".to_string()));
    }

    #[test]
    fn test_tags_test_presence() {
        let mut fp = make_fp("my-project", "Rust", &[], &[]);
        fp.test_count = 5;
        let tags = generate_tags(&fp);
        assert!(tags.contains(&"has-tests".to_string()));
    }
}
