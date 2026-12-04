use adventofcode2026::parse_lines;

fn main() {
    let input = include_str!("../../inputs/day04.txt");
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> usize {
    parse_lines(input).map(min_instructions).sum()
}

fn part2(input: &str) -> usize {
    let barcode: String = input.lines().collect();
    min_instructions(&barcode)
}

fn min_instructions(input: &str) -> usize {
    let barcode = parse_barcode(input);

    (1..=barcode.len())
        .find(|&period| period_fits(&barcode, period))
        .expect("the full length always works")
}

fn period_fits(barcode: &[Option<char>], period: usize) -> bool {
    (0..period).all(|offset| slot_is_consistent(barcode, offset, period))
}

fn slot_is_consistent(barcode: &[Option<char>], offset: usize, period: usize) -> bool {
    let mut known = barcode.iter().skip(offset).step_by(period).flatten();
    let first = known.next();
    known.all(|color| Some(color) == first)
}

fn parse_barcode(input: &str) -> Vec<Option<char>> {
    input.chars().map(|c| (c != '?').then_some(c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";
        assert_eq!(part1(input), 16);
    }

    #[test]
    fn test_part2() {
        let input = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";
        assert_eq!(part2(input), 16);
    }

    #[test]
    fn test_min_instructions() {
        for (input, expectation) in EXAMPLES {
            assert_eq!(min_instructions(input), expectation);
        }
    }

    const EXAMPLES: [(&str, usize); 6] = [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];
}
