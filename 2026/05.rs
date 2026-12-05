use advent::prelude::*;

type Input = Vec<Op>;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Op {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Oct,
    Bksp,
}

impl Op {
    fn apply(self, mut x: i64) -> i64 {
        match self {
            Op::Append(val) => x * 10 + val,
            Op::Multiply(y) => x * y,
            Op::Divide(y) => x / y,
            Op::Replace(a, b) => {
                let mut new_x = 0;
                let mut mult = 1;
                while x > 0 || mult == 1 {
                    let digit = x % 10;
                    if digit == a {
                        new_x += b * mult;
                    } else {
                        new_x += digit * mult;
                    }

                    x /= 10;
                    mult *= 10;
                }
                new_x
            }
            Op::Oct => {
                let mut new_x = 0;
                let mut mult = 1;

                while x > 0 {
                    new_x += x % 8 * mult;

                    x /= 8;
                    mult *= 10;
                }

                new_x
            }
            Op::Bksp => x / 10,
        }
    }
}

fn parse_input(input: &str) -> Input {
    input
        .split_whitespace()
        .map(|word| to_op(word.strip_prefix("[").unwrap().strip_suffix("]").unwrap()))
        .collect()
}

fn to_op(word: &str) -> Op {
    if word == "oct" {
        Op::Oct
    } else if word == "bksp" {
        Op::Bksp
    } else if word.starts_with("*") {
        Op::Multiply(word[1..].parse().unwrap())
    } else if word.starts_with("/") {
        Op::Divide(word[1..].parse().unwrap())
    } else if word.contains("->") {
        Op::Replace(
            (word.as_bytes()[0] - b'0') as i64,
            (word.as_bytes()[3] - b'0') as i64,
        )
    } else {
        Op::Append(word.parse().unwrap())
    }
}

fn default_input() -> Input {
    #[cfg(feature = "default-inputs")]
    return parse_input(include_input!(2026 / 05));
    #[cfg(not(feature = "default-inputs"))]
    panic!("default-inputs feature not enabled");
}

fn part1(input: Input) -> i64 {
    let mut s = HashSet::new();

    for op1 in &input {
        let x = op1.apply(0);
        s.insert(x);

        for op2 in &input {
            let x = op2.apply(x);
            s.insert(x);

            for op3 in &input {
                let x = op3.apply(x);
                s.insert(x);
            }
        }
    }

    s.into_iter().sum()
}

fn part2(input: Input) -> i64 {
    let mut s = HashSet::new();

    let mut last_vals = vec![0];
    while !last_vals.is_empty() {
        for x in mem::take(&mut last_vals) {
            for op in &input {
                let x = op.apply(x);
                if !s.contains(&x) && x < 10000 {
                    s.insert(x);
                    last_vals.push(x);
                }
            }
        }
    }

    s.into_iter().sum()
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
        assert_eq!(part1(input.clone()), 24395);
        assert_eq!(part2(input), 41656435);
    }

    #[test]
    fn examples() {
        let input = parse_input("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(part1(input.clone()), 4268);
        assert_eq!(part2(input), 35332647);
    }

    #[test]
    fn replace_op() {
        for i in 0..10 {
            for j in 0..10 {
                let op = Op::Replace(i, j);

                for x in 0..100 {
                    let new_x = op.apply(x);
                    let y: i64 = x
                        .to_string()
                        .replace(&i.to_string(), &j.to_string())
                        .parse()
                        .unwrap();

                    assert_eq!(new_x, y, "failed for {x} and {op:?}");
                }
            }
        }
    }
}
