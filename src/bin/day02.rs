const N: usize = 6;

const STEP: [[usize; N]; N] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

const GREEDY_ORDER: [(u8, usize); N] = [
    (b'r', 0),
    (b'v', 5),
    (b'b', 4),
    (b'g', 3),
    (b'y', 2),
    (b'o', 1),
];

fn main() {
    let input = include_str!("../../inputs/day02.txt");
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> usize {
    distance(waypoints(input))
}

fn part2(input: &str) -> usize {
    let program = input.trim();

    let mut histogram = [0usize; 256];
    for byte in program.bytes() {
        histogram[byte as usize] += 1;
    }

    let mut current = 0;
    let mut total = 0;
    let mut counted = 0;
    for (color, target) in GREEDY_ORDER {
        let count = histogram[color as usize];
        if count > 0 {
            total += STEP[current][target] + N * (count - 1);
            current = target;
            counted += count;
        }
    }

    assert_eq!(counted, program.len(), "unknown color in program");
    total
}

fn waypoints(input: &str) -> impl Iterator<Item = usize> {
    input.trim().chars().map(index)
}

fn index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unknown color {c:?}"),
    }
}

fn distance(targets: impl IntoIterator<Item = usize>) -> usize {
    let mut current = 0;
    let mut total = 0;
    for target in targets {
        total += STEP[current][target];
        current = target;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
