pub fn parse_lines(input: &str) -> impl Iterator<Item = &str> {
    input.lines().filter(|l| !l.is_empty())
}
