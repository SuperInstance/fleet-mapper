mod fingerprint;
mod similarity;
mod tags;
mod types;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "fleet-mapper")]
#[command(about = "Scan, fingerprint, categorize, and deduplicate a fleet of git repos")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan a directory of git repos and produce a fleet map
    Scan {
        /// Directory containing git repos
        #[arg(short, long)]
        dir: PathBuf,
        /// Output JSON file path
        #[arg(short, long, default_value = "fleet-map.json")]
        output: PathBuf,
        /// Similarity threshold for duplicates (0.0-1.0)
        #[arg(long, default_value_t = 0.95)]
        dup_threshold: f64,
        /// Minimum similarity for "complementary" detection
        #[arg(long, default_value_t = 0.3)]
        complement_threshold: f64,
        /// Maximum number of repos to process (0 = all)
        #[arg(long, default_value_t = 0)]
        limit: usize,
    },
    /// Show summary of a fleet map JSON
    Summary {
        /// Fleet map JSON file
        #[arg(short, long, default_value = "fleet-map.json")]
        input: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Scan {
            dir,
            output,
            dup_threshold,
            complement_threshold,
            limit,
        } => {
            if !dir.exists() {
                eprintln!("Error: directory {:?} does not exist", dir);
                std::process::exit(1);
            }

            let fleet = types::FleetMap::build(
                &dir,
                dup_threshold,
                complement_threshold,
                if limit == 0 { None } else { Some(limit) },
            );

            let json = serde_json::to_string_pretty(&fleet).unwrap();
            std::fs::write(&output, &json).unwrap();
            println!(
                "Fleet map written to {:?}: {} repos, {} duplicate pairs, {} complementary pairs",
                output,
                fleet.repos.len(),
                fleet.duplicate_pairs.len(),
                fleet.complementary_pairs.len(),
            );
        }
        Commands::Summary { input } => {
            let json = std::fs::read_to_string(&input).unwrap_or_else(|e| {
                eprintln!("Error reading {:?}: {}", input, e);
                std::process::exit(1);
            });
            let fleet: types::FleetMap = serde_json::from_str(&json).unwrap_or_else(|e| {
                eprintln!("Error parsing JSON: {}", e);
                std::process::exit(1);
            });

            println!("=== Fleet Map Summary ===");
            println!("Total repos: {}", fleet.repos.len());

            // Language breakdown
            let mut langs: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
            for r in &fleet.repos {
                *langs.entry(r.primary_language.clone()).or_insert(0) += 1;
            }
            println!("\nLanguages:");
            let mut lv: Vec<_> = langs.iter().collect();
            lv.sort_by(|a, b| b.1.cmp(a.1));
            for (lang, count) in lv {
                println!("  {}: {}", lang, count);
            }

            // Tag cloud (top 20)
            let mut tag_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
            for r in &fleet.repos {
                for t in &r.tags {
                    *tag_counts.entry(t.clone()).or_insert(0) += 1;
                }
            }
            let mut tv: Vec<_> = tag_counts.iter().collect();
            tv.sort_by(|a, b| b.1.cmp(a.1));
            println!("\nTop tags:");
            for (tag, count) in tv.iter().take(20) {
                println!("  {}: {}", tag, count);
            }

            println!("\nDuplicate pairs: {}", fleet.duplicate_pairs.len());
            for dp in &fleet.duplicate_pairs {
                println!("  {} <-> {} (sim={:.3})", dp.repo_a, dp.repo_b, dp.similarity);
            }

            println!("\nComplementary pairs: {}", fleet.complementary_pairs.len());
            for cp in fleet.complementary_pairs.iter().take(30) {
                println!(
                    "  {} ({}) <-> {} ({}) (sim={:.3})",
                    cp.repo_a, cp.lang_a, cp.repo_b, cp.lang_b, cp.similarity
                );
            }
        }
    }
}
