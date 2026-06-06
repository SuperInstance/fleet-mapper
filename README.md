# fleet-mapper

Scan, fingerprint, categorize, and deduplicate a fleet of git repos.

## What It Does

Given a directory full of git repositories, fleet-mapper:

1. **Discovers** all git repos (immediate children with `.git/`)
2. **Fingerprints** each repo — language breakdown, file count, dependencies, test count, README keywords
3. **Tags** repos automatically based on name patterns, dependencies, and README content
4. **Computes similarity** between all repo pairs using cosine similarity on feature vectors
5. **Detects duplicates** (repos solving the same problem in the same language, similarity > threshold)
6. **Detects complementary pairs** (repos solving similar problems in different languages)

Outputs a JSON fleet map with everything linked together.

## Real Results

Scanned against a fleet of **599 repos** in **22 seconds**:

| Metric | Count |
|--------|-------|
| Total repos | 599 |
| Duplicate pairs | 266 |
| Complementary pairs | 174 |

### Language Breakdown

| Language | Repos |
|----------|-------|
| Rust | 498 |
| Python | 42 |
| C | 18 |
| TypeScript | 9 |
| JavaScript | 7 |
| Go | 3 |
| Shell | 5 |
| C++ | 2 |
| Unknown | 13 |
| Elixir | 1 |
| Zig | 1 |

### Top Tags

`rust` `has-tests` `graph` `cli` `compiler` `agent` `python` `ide` `engine` `serialization` `c` `ai` `parser` `network` `log` `async` `protocol` `typescript` `api` `shell`

### Notable Duplicate Clusters

- **Equipment set**: `Equipment-CellLogic-Distiller`, `Equipment-NLP-Explainer`, `SuperInstance-Starter-Agent`, `edge-conservation-worker`, `Spreadsheet-moment` — all JavaScript with sim > 0.95
- **Infrastructure set**: `hermit-zed`, `lapce`, `open-parallel`, `tokio` — sim = 1.000 (identical fingerprints)
- **Agent set**: `git-agent`, `lever-runner`, `open-minded`, `oracle1-workspace`, `zeroclaw-arena` — sim > 0.95
- **Ternary suite**: 50+ repos with `ternary-*` prefix showing moderate-to-high similarity

### Notable Complementary Pairs (cross-language equivalents)

- `Equipment-CellLogic-Distiller` (JS) ↔ `deno` (TS) — sim 0.889
- `Equipment-NLP-Explainer` (JS) ↔ `deno` (TS) — sim 0.905  
- `Polln` (TS) ↔ `superinstance` (Python) — sim 0.739
- `Spreadsheet-moment` (JS) ↔ `deno` (TS) — sim 0.752

## Installation

```bash
cd ~/repos/fleet-mapper
cargo build --release
```

## Usage

### Scan a fleet

```bash
fleet-mapper scan --dir ~/repos/ --output fleet-map.json
```

Options:
- `--dup-threshold` — similarity threshold for duplicates (default: 0.95)
- `--complement-threshold` — minimum similarity for cross-language complements (default: 0.3)
- `--limit` — max repos to process (0 = all)

### View summary

```bash
fleet-mapper summary --input fleet-map.json
```

## Architecture

```
src/
├── main.rs          # CLI entry point (clap)
├── types.rs         # FleetMap, RepoEntry, DuplicatePair, ComplementaryPair
├── fingerprint.rs   # Repo discovery, language detection, dep extraction, README parsing
├── similarity.rs    # Cosine similarity on sparse feature vectors
└── tags.rs          # Auto-tagging from names, deps, README keywords
```

### Feature Vector

Each repo is represented as a sparse vector with weighted features:
- **Language signals** (file counts per language, primary language boost)
- **Dependency names** (Cargo.toml, package.json, go.mod, requirements.txt, pyproject.toml)
- **README keyword frequencies** (top 20 words appearing ≥2 times)
- **Name parts** (split on hyphens/underscores, length > 2)

### Supported Languages

Rust, Go, Python, JavaScript, TypeScript, Java, Kotlin, Scala, C, C++, C#, Ruby, PHP, Swift, Zig, Nim, Lua, R, Julia, Elixir, Erlang, Haskell, OCaml, Clojure, Dart, Shell, Vue, Svelte

## Tests

32 tests covering:
- Repo discovery (sorted, empty dirs, non-repo dirs)
- Language detection from extensions
- Fingerprinting (Rust, Python, Go, JS repos; empty repos; polyglot repos)
- Dependency extraction (Cargo.toml, package.json, go.mod, requirements.txt)
- README keyword extraction
- Feature vector construction
- Cosine similarity (identity, orthogonality, symmetry, partial overlap, edge cases)
- Tag generation (language, name, deps, README, dedup, sorting)

```bash
cargo test
```

## License

MIT
