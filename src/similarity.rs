use std::collections::HashMap;

/// Cosine similarity between two sparse feature vectors.
pub fn cosine_similarity(a: &HashMap<String, f64>, b: &HashMap<String, f64>) -> f64 {
    let dot: f64 = a
        .iter()
        .map(|(k, v)| v * b.get(k).unwrap_or(&0.0))
        .sum();

    let norm_a: f64 = a.values().map(|v| v * v).sum::<f64>().sqrt();
    let norm_b: f64 = b.values().map(|v| v * v).sum::<f64>().sqrt();

    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }

    dot / (norm_a * norm_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identical_vectors() {
        let a = HashMap::from([
            ("x".to_string(), 1.0),
            ("y".to_string(), 2.0),
            ("z".to_string(), 3.0),
        ]);
        assert!((cosine_similarity(&a, &a) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_orthogonal_vectors() {
        let a = HashMap::from([("x".to_string(), 1.0)]);
        let b = HashMap::from([("y".to_string(), 1.0)]);
        assert!((cosine_similarity(&a, &b)).abs() < 1e-9);
    }

    #[test]
    fn test_partial_overlap() {
        let a = HashMap::from([
            ("x".to_string(), 1.0),
            ("y".to_string(), 1.0),
        ]);
        let b = HashMap::from([
            ("x".to_string(), 1.0),
            ("y".to_string(), 1.0),
            ("z".to_string(), 1.0),
        ]);
        let sim = cosine_similarity(&a, &b);
        assert!(sim > 0.7 && sim < 1.0);
    }

    #[test]
    fn test_empty_vectors() {
        let a: HashMap<String, f64> = HashMap::new();
        let b: HashMap<String, f64> = HashMap::new();
        assert!((cosine_similarity(&a, &b)).abs() < 1e-9);
    }

    #[test]
    fn test_one_empty() {
        let a = HashMap::from([("x".to_string(), 1.0)]);
        let b: HashMap<String, f64> = HashMap::new();
        assert!((cosine_similarity(&a, &b)).abs() < 1e-9);
    }

    #[test]
    fn test_symmetry() {
        let a = HashMap::from([("x".to_string(), 3.0), ("y".to_string(), 4.0)]);
        let b = HashMap::from([("x".to_string(), 1.0), ("z".to_string(), 2.0)]);
        assert!((cosine_similarity(&a, &b) - cosine_similarity(&b, &a)).abs() < 1e-9);
    }

    #[test]
    fn test_same_direction_different_magnitude() {
        let a = HashMap::from([("x".to_string(), 1.0), ("y".to_string(), 1.0)]);
        let b = HashMap::from([("x".to_string(), 5.0), ("y".to_string(), 5.0)]);
        assert!((cosine_similarity(&a, &b) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_high_similarity_realistic() {
        // Two repos with similar deps and language
        let a = HashMap::from([
            ("lang:rust".into(), 10.0),
            ("primary:rust".into(), 3.0),
            ("dep:serde".into(), 1.0),
            ("dep:clap".into(), 1.0),
            ("name:graph".into(), 2.0),
        ]);
        let b = HashMap::from([
            ("lang:rust".into(), 8.0),
            ("primary:rust".into(), 3.0),
            ("dep:serde".into(), 1.0),
            ("dep:tokio".into(), 1.0),
            ("name:graph".into(), 2.0),
        ]);
        let sim = cosine_similarity(&a, &b);
        assert!(sim > 0.9, "expected > 0.9, got {}", sim);
    }

    #[test]
    fn test_different_language_low_similarity() {
        let a = HashMap::from([
            ("lang:rust".into(), 10.0),
            ("primary:rust".into(), 3.0),
            ("name:graph".into(), 2.0),
        ]);
        let b = HashMap::from([
            ("lang:python".into(), 10.0),
            ("primary:python".into(), 3.0),
            ("name:graph".into(), 2.0),
        ]);
        let sim = cosine_similarity(&a, &b);
        // Should be low-moderate - shared name keyword but different languages
        assert!(sim > 0.0 && sim < 0.5, "expected low-moderate sim, got {}", sim);
    }
}
