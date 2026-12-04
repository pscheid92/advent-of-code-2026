use adventofcode2026::parse_lines;

fn main() {
    let input = include_str!("../../inputs/day03.txt");
    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> usize {
    count_squares(&parse_grid(input), false)
}

fn part2(input: &str) -> usize {
    count_squares(&parse_grid(input), true)
}

fn parse_grid(input: &str) -> Vec<Vec<char>> {
    let grid = parse_lines(input)
        .map(|l| l.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let n = grid[0].len();
    let m = grid.len();
    assert_eq!(n, m);

    grid
}

fn count_squares(grid: &[Vec<char>], rotated: bool) -> usize {
    let n = grid.len();
    let mut counter = 0;

    for a in 1..n {
        let max_b = if rotated { n - a } else { 1 };
        for b in 0..max_b {
            for row in 0..n - a - b {
                for col in b..n - a {
                    if check_square(grid, row, col, a, b) {
                        counter += 1;
                    }
                }
            }
        }
    }

    counter
}

fn check_square(grid: &[Vec<char>], row: usize, col: usize, a: usize, b: usize) -> bool {
    let first = grid[row][col];
    let second = grid[row + b][col + a];
    let third = grid[row + a + b][col + a - b];
    let fourth = grid[row + a][col - b];
    first == '#' && second == '#' && third == '#' && fourth == '#'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        for (input, expected) in EXAMPLES_PART_1 {
            assert_eq!(part1(input), expected, "grid:\n{input}");
        }
    }

    #[test]
    fn test_part2() {
        for (input, expected) in EXAMPLES_PART_2 {
            assert_eq!(part2(input), expected, "grid:\n{input}");
        }
    }

    // region Examples 1
    const EXAMPLES_PART_1: [(&str, usize); 10] = [
        (
            "\
#...#
.....
.....
.....
#...#",
            1,
        ),
        (
            "\
.#..#
.....
.....
.#..#
.....
",
            1,
        ),
        (
            "\
.....
.....
.##..
.##..
.....
",
            1,
        ),
        (
            "\
#.###
.##.#
##.##
.#.#.
.##.#
",
            1,
        ),
        (
            "\
#..#
.##.
.##.
#..#
",
            2,
        ),
        (
            "\
#...#
.....
..#.#
.....
#.#.#
",
            2,
        ),
        (
            "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
            2,
        ),
        (
            "\
.##..
.##.#
.....
#.##.
..##.
",
            2,
        ),
        (
            "\
#.#.#
.....
#.#.#
.....
#.#.#
",
            5,
        ),
        (
            "\
#####
#####
#####
#####
#####
",
            30,
        ),
    ];
    // endregion

    // region Examples 2
    const EXAMPLES_PART_2: [(&str, usize); 8] = [
        (
            "\
#...#
.....
.....
.....
#...#
",
            1,
        ),
        (
            "\
.#...
....#
.....
#....
...#.
",
            1,
        ),
        (
            "\
..#..
.....
#...#
.....
..#..
",
            1,
        ),
        (
            "\
....#..
.......
#......
.......
......#
.......
..#....
",
            1,
        ),
        (
            "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
            6,
        ),
        (
            "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
            6,
        ),
        (
            "\
#.###
.##.#
##.##
.#.#.
.##.#
",
            5,
        ),
        (
            "\
#######
#######
#######
#######
#######
#######
#######
",
            196,
        ),
    ];
    // endregion
}
