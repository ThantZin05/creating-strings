use std::io::{self, Read};
use std::time::{Duration, Instant};

// ------------------------------------------------------------
// Recursive solution: backtracking with duplicate avoidance
// ------------------------------------------------------------

fn permute_recursive(input: &str) -> Vec<String> {
    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_unstable();

    let mut used = vec![false; chars.len()];
    let mut current = String::with_capacity(chars.len());
    let mut results = Vec::new();

    backtrack(&chars, &mut used, &mut current, &mut results);
    results
}

fn backtrack(
    chars: &[char],
    used: &mut [bool],
    current: &mut String,
    results: &mut Vec<String>,
) {
    // All characters have been chosen: save one complete permutation.
    if current.len() == chars.len() {
        results.push(current.clone());
        return;
    }

    for i in 0..chars.len() {
        if used[i] {
            continue;
        }

        // If the previous equal character is still unused, choose it first.
        // This prevents generating the same permutation more than once.
        if i > 0 && chars[i] == chars[i - 1] && !used[i - 1] {
            continue;
        }

        used[i] = true;
        current.push(chars[i]);

        backtrack(chars, used, current, results);

        // Undo the choice so the next character can be tried.
        current.pop();
        used[i] = false;
    }
}

// ------------------------------------------------------------
// Iterative solution: generate the next lexicographic permutation
// Used for comparison in the benchmark.
// ------------------------------------------------------------

fn permute_iterative(input: &str) -> Vec<String> {
    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_unstable();

    let mut results = Vec::new();

    loop {
        results.push(chars.iter().collect());

        if !next_permutation(&mut chars) {
            break;
        }
    }

    results
}

fn next_permutation(chars: &mut [char]) -> bool {
    if chars.len() < 2 {
        return false;
    }

    // Find the rightmost position where the order increases.
    let mut i = chars.len() - 1;
    while i > 0 && chars[i - 1] >= chars[i] {
        i -= 1;
    }

    // No increasing pair means this is the last permutation.
    if i == 0 {
        return false;
    }

    // Find the rightmost character larger than the pivot.
    let mut j = chars.len() - 1;
    while chars[j] <= chars[i - 1] {
        j -= 1;
    }

    chars.swap(i - 1, j);
    chars[i..].reverse();
    true
}

// ------------------------------------------------------------
// Benchmark: run with `cargo run --release -- --benchmark`
// ------------------------------------------------------------

fn median_time<F>(mut algorithm: F, repetitions: usize) -> Duration
where
    F: FnMut() -> Vec<String>,
{
    // One warm-up run is not included in the measurements.
    std::hint::black_box(algorithm());

    let mut measurements = Vec::with_capacity(repetitions);

    for _ in 0..repetitions {
        let start = Instant::now();
        let result = algorithm();
        std::hint::black_box(result);
        measurements.push(start.elapsed());
    }

    measurements.sort_unstable();
    measurements[measurements.len() / 2]
}


fn run_benchmark() {
    let repetitions = 7;

    println!("Creating Strings benchmark");
    println!("Measurements per algorithm: {}", repetitions);
    println!("Reported measurement: median of {} runs", repetitions);
    println!();

    for test_number in 1..=6 {
        let filename = format!("tests/inout/{}.in", test_number);

        let input = match std::fs::read_to_string(&filename) {
            Ok(content) => content.trim().to_string(),
            Err(error) => {
                eprintln!("Could not read {}: {}", filename, error);
                continue;
            }
        };

        // Verify that both algorithms produce identical results.
        let recursive_result = permute_recursive(&input);
        let iterative_result = permute_iterative(&input);

        assert_eq!(
            recursive_result,
            iterative_result,
            "Algorithms disagree on test case {}",
            test_number
        );

        let permutation_count = recursive_result.len();

        drop(recursive_result);
        drop(iterative_result);

        // Benchmark both algorithms on the same input.
        let recursive_time =
            median_time(|| permute_recursive(&input), repetitions);

        let iterative_time =
            median_time(|| permute_iterative(&input), repetitions);

        let recursive_ms = recursive_time.as_secs_f64() * 1_000.0;
        let iterative_ms = iterative_time.as_secs_f64() * 1_000.0;

        println!("Test case: {}", test_number);
        println!("Input: {}", input);
        println!("Input length: {}", input.chars().count());
        println!("Distinct permutations: {}", permutation_count);
        println!("Recursive backtracking: {:.3} ms", recursive_ms);
        println!("Iterative next permutation: {:.3} ms", iterative_ms);
        println!();
    }
}


// ------------------------------------------------------------
// Main: normal CSES execution, or benchmark mode
// ------------------------------------------------------------

fn main() {
    if std::env::args().any(|arg| arg == "--benchmark") {
        run_benchmark();
        return;
    }

    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let input = input.trim();

    let permutations = permute_recursive(input);

    println!("{}", permutations.len());
    for permutation in permutations {
        println!("{}", permutation);
    }
}

// ------------------------------------------------------------
// Unit tests for the two algorithms
// ------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::{permute_iterative, permute_recursive};

    #[test]
    fn aab_has_three_expected_permutations() {
        let expected = vec![
            "aab".to_string(),
            "aba".to_string(),
            "baa".to_string(),
        ];

        assert_eq!(permute_recursive("aab"), expected);
        assert_eq!(permute_iterative("aab"), expected);
    }

    #[test]
    fn both_algorithms_agree() {
        for &input in &["a", "ab", "abc", "aab", "aabb", "aabc", "abcd"] {
            assert_eq!(
                permute_recursive(input),
                permute_iterative(input),
                "the algorithms disagree for input {}",
                input
            );
        }
    }

    #[test]
    fn repeated_letters_do_not_create_duplicate_results() {
        let results = permute_recursive("aaaa");
        assert_eq!(results, vec!["aaaa".to_string()]);
    }

    #[test]
    fn results_are_in_lexicographical_order() {
        let results = permute_recursive("bca");
        assert_eq!(
            results,
            vec![
                "abc".to_string(),
                "acb".to_string(),
                "bac".to_string(),
                "bca".to_string(),
                "cab".to_string(),
                "cba".to_string(),
            ]
        );
    }
}

