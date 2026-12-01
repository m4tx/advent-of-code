use advent::prelude::*;

type Input = Vec<i64>;

fn parse_input(input: &str) -> Input {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

fn default_input() -> Input {
    #[cfg(feature = "default-inputs")]
    return parse_input(include_input!(2026 / 01));
    #[cfg(not(feature = "default-inputs"))]
    panic!("default-inputs feature not enabled");
}

fn part1(input: Input) -> i64 {
    get_sorted_items(input)
        .last_chunk::<3>()
        .unwrap()
        .into_iter()
        .map(|(key, _count)| *key)
        .product()
}

fn part2(input: Input) -> i64 {
    get_sorted_items(input)
        .first_chunk::<3>()
        .unwrap()
        .into_iter()
        .map(|(key, _count)| *key)
        .product()
}

fn get_sorted_items(input: Input) -> Vec<(i64, i64)> {
    let mut map: HashMap<i64, i64> = HashMap::new();
    for i in input {
        *map.entry(i).or_default() += 1;
    }

    let mut x: Vec<(i64, i64)> = map.iter().map(|(key, count)| (*key, *count)).collect();
    x.sort_by_key(|(_key, count)| *count);
    x
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[ignore]
    #[test]
    fn default() {
        let input = default_input();
        assert_eq!(part1(input.clone()), 11420235);
        assert_eq!(part2(input), 54025476);
    }

    #[test]
    fn examples() {
        let input = parse_input(
            "57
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
76",
        );
        assert_eq!(part1(input.clone()), 186276);
        assert_eq!(part2(input), 193050);
    }
}
