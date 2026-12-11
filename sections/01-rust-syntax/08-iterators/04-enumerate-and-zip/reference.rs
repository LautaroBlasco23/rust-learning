fn numbered(items: &[&str]) -> Vec<String> {
    items
        .iter()
        .enumerate()
        .map(|(i, item)| format!("{}: {}", i + 1, item))
        .collect()
}

fn pair_names_scores(names: &[&str], scores: &[i32]) -> Vec<(String, i32)> {
    names
        .iter()
        .zip(scores.iter())
        .map(|(name, score)| (name.to_string(), *score))
        .collect()
}
