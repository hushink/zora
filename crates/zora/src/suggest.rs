//! Suggestion helpers for unknown commands and flags.

/// Returns the best suggestion for `input` among `(candidate, suggestion)`
/// pairs.
pub(crate) fn best(
    input: &str,
    candidates: &[(String, String)],
    enabled: bool,
    min_distance: usize,
) -> Option<String> {
    if !enabled {
        return None;
    }

    let input = input.to_lowercase();
    let mut best: Option<(usize, String)> = None;

    for (candidate, suggestion) in candidates {
        let candidate = candidate.to_lowercase();
        let distance = levenshtein(&input, &candidate);
        let close = distance <= min_distance
            || candidate.starts_with(&input)
            || input.starts_with(&candidate);
        if !close {
            continue;
        }

        let entry = (distance, suggestion.clone());
        match &best {
            Some((best_distance, best_suggestion)) => {
                if entry.0 < *best_distance
                    || (entry.0 == *best_distance && entry.1 < *best_suggestion)
                {
                    best = Some(entry);
                }
            }
            None => best = Some(entry),
        }
    }

    best.map(|(_, suggestion)| suggestion)
}

fn levenshtein(left: &str, right: &str) -> usize {
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();

    let mut previous: Vec<usize> = (0..=right.len()).collect();
    let mut current = vec![0; right.len() + 1];

    for i in 1..=left.len() {
        current[0] = i;
        for j in 1..=right.len() {
            let cost = usize::from(left[i - 1] != right[j - 1]);
            current[j] = (previous[j] + 1)
                .min(current[j - 1] + 1)
                .min(previous[j - 1] + cost);
        }
        std::mem::swap(&mut previous, &mut current);
    }

    previous[right.len()]
}
