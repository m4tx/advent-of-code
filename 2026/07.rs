use advent::prelude::*;
use std::fmt::{Display, Formatter};
use std::ops::{Add, Neg};
use z3::SatResult;
use z3::ast::Real;

type Input = Vec<(String, PointState)>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum PointState {
    Fixed(Pos),
    Relative(String, Pos),
    InBetween(String, String),
}

fn parse_input(input: &str) -> Input {
    input
        .lines()
        .map(|line| {
            let mut words = line.split_whitespace();
            let point = words.next().unwrap();
            assert_eq!(words.next().unwrap(), "is");

            let state = match words.next().unwrap() {
                "at" => {
                    let coords = parse_coords(words.next().unwrap());
                    PointState::Fixed(coords)
                }
                "between" => {
                    let a = words.next().unwrap();
                    assert_eq!(words.next().unwrap(), "and");
                    let b = words.next().unwrap();
                    PointState::InBetween(a.to_owned(), b.to_owned())
                }
                coords => {
                    let coords = parse_coords(coords);
                    assert_eq!(words.next().unwrap(), "from");
                    let ref_point = words.next().unwrap();
                    PointState::Relative(ref_point.to_owned(), coords)
                }
            };

            (point.to_owned(), state)
        })
        .collect()
}

fn parse_coords(coords: &str) -> Pos {
    let (x, y) = coords.split_once(",").unwrap();
    let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
    Pos(x, y)
}

fn default_input() -> Input {
    #[cfg(feature = "default-inputs")]
    return parse_input(include_input!(2026 / 07));
    #[cfg(not(feature = "default-inputs"))]
    panic!("default-inputs feature not enabled");
}

fn part1(mut input: Input) -> Pos {
    get_pos(&mut HashMap::from_iter(input.into_iter()), "SHOVEL")
}

fn get_pos(input: &mut HashMap<String, PointState>, point: &str) -> Pos {
    let state = input.get(point).unwrap();

    match state {
        PointState::Fixed(pos) => *pos,
        PointState::Relative(rel_point, diff) => {
            let diff = *diff;
            let pos_other = get_pos(input, &rel_point.to_owned());
            let pos = Pos(pos_other.0 + diff.0, pos_other.1 + diff.1);
            *input.get_mut(point).unwrap() = PointState::Fixed(pos);
            pos
        }
        PointState::InBetween(a, b) => {
            let b = b.clone();
            let a = get_pos(input, &a.clone());
            let b = get_pos(input, &b);
            let pos = Pos((a.0 + b.0) / 2, (a.1 + b.1) / 2);
            *input.get_mut(point).unwrap() = PointState::Fixed(pos);
            pos
        }
    }
}

fn part2(input: Input) -> Pos {
    let s = z3::Solver::new();
    for (k, v) in input.into_iter() {
        match v {
            PointState::Fixed(pos) => {
                let reals = z3_point(&k);
                s.assert(reals[0].eq(Real::from_rational(pos.0, 1)));
                s.assert(reals[1].eq(Real::from_rational(pos.1, 1)));
            }
            PointState::Relative(other, diff) => {
                let k_r = z3_point(&k);
                let o_r = z3_point(&other);

                s.assert(k_r[0].eq((&o_r[0]).add(Real::from_rational(diff.0, 1))));
                s.assert(k_r[1].eq((&o_r[1]).add(Real::from_rational(diff.1, 1))));
            }
            PointState::InBetween(a, b) => {
                let k_r = z3_point(&k);
                let a_r = z3_point(&a);
                let b_r = z3_point(&b);

                s.assert((&k_r[0] * Real::from_rational(2, 1)).eq(&a_r[0] + &b_r[0]));
                s.assert((&k_r[1] * Real::from_rational(2, 1)).eq(&a_r[1] + &b_r[1]));
            }
        }
    }

    assert_eq!(s.check(), SatResult::Sat);
    let model = s.get_model().unwrap();

    let p = z3_point("X");
    let x_x = model.eval(&p[0], true).unwrap().as_rational().unwrap().0;
    let x_y = model.eval(&p[1], true).unwrap().as_rational().unwrap().0;

    Pos(x_x, x_y)
}

fn z3_point(name: &str) -> [Real; 2] {
    [
        Real::new_const(format!("{name}_x")),
        Real::new_const(format!("{name}_y")),
    ]
}

fn main() {
    let solution = advent::new(default_input).part(part1).part(part2).build();
    solution.cli()
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Pos(i64, i64);

impl Display for Pos {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

impl Neg for Pos {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self(-self.0, -self.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[ignore]
    #[test]
    fn default() {
        let input = default_input();
        assert_eq!(part1(input.clone()), Pos(10976, 14391));
        assert_eq!(part2(input), Pos(14912, 13324));
    }

    #[test]
    fn examples() {
        let input = parse_input(
            "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B",
        );
        assert_eq!(part1(input.clone()), Pos(10185, 13797));
    }
}
