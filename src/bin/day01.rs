use adventofcode2026::parse_lines;
use std::cmp::Ordering;
use std::collections::HashMap;

const K: usize = 3;

fn main() {
    let input = include_str!("../../inputs/day01.txt");
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> usize {
    product_of_k(frequencies(input), |a, b| b.cmp(a))
}

fn part2(input: &str) -> usize {
    product_of_k(frequencies(input), usize::cmp)
}

fn frequencies(input: &str) -> Vec<(usize, usize)> {
    let mut frequencies: HashMap<usize, usize> = HashMap::new();
    for line in parse_lines(input) {
        *frequencies.entry(line.parse().unwrap()).or_default() += 1;
    }
    frequencies.into_iter().collect()
}

fn product_of_k(mut pairs: Vec<(usize, usize)>, cmp: impl Fn(&usize, &usize) -> Ordering) -> usize {
    if K < pairs.len() {
        pairs.select_nth_unstable_by(K - 1, |a, b| cmp(&a.1, &b.1));
    }
    pairs.iter().take(K).map(|(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
}
