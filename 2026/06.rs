use advent::prelude::*;
use std::fmt::{Display, Formatter};
use std::ops::{Index, IndexMut};

type Input = HashMap<i64, HashSet<i64>>;

fn parse_input(input: &str) -> Input {
    let mut edges: HashMap<i64, HashSet<i64>> = HashMap::new();

    for line in input.lines() {
        let (src, dsts) = line.split_once("-").unwrap();
        let src = src.parse::<i64>().unwrap();
        let dsts = dsts.split(",");

        for dst in dsts {
            let dst = dst.parse::<i64>().unwrap();
            edges.entry(src).or_default().insert(dst);
            edges.entry(dst).or_default().insert(src);
        }
    }

    edges
}

fn default_input() -> Input {
    #[cfg(feature = "default-inputs")]
    return parse_input(include_input!(2026 / 06));
    #[cfg(not(feature = "default-inputs"))]
    panic!("default-inputs feature not enabled");
}

fn part1(mut input: Input) -> i64 {
    let grid = construct_grid(&mut input);

    let size = square_size(&input);
    grid[((size / 2) as i64, (size / 2) as i64)]
}

fn part2(input: Input) -> Pos {
    for nth_first in 0..4 {
        for flip in [false, true] {
            let mut input = input.clone();
            let grid = construct_grid_with_options(&mut input, nth_first, flip);

            let (x, y) = grid.pos_of(1);
            let (diffx, diffy) = (47 - x, 30 - y);

            let (x, y) = grid.pos_of(2);
            if (x + diffx, y + diffy) != (29, 59) {
                continue;
            }

            let (x, y) = grid.pos_of(3);
            if (x + diffx, y + diffy) != (56, 35) {
                continue;
            }

            let (x, y) = grid.pos_of(2026);
            return Pos(x, y);
        }
    }

    panic!()
}

fn construct_grid(input: &mut Input) -> Grid {
    construct_grid_with_options(input, 0, false)
}

fn construct_grid_with_options(input: &mut Input, nth_first: usize, flip: bool) -> Grid {
    let mut grid: Grid = Grid::new();

    let (&k, v) = input
        .iter()
        .filter(|(_k, v)| v.len() == 2)
        .nth(nth_first)
        .unwrap();
    grid[(0, 0)] = k;
    let mut first = *v.iter().nth(0).unwrap();
    let mut second = *v.iter().nth(1).unwrap();
    if flip {
        mem::swap(&mut first, &mut second);
    }

    grid[(1, 0)] = first;
    grid[(0, 1)] = second;
    remove_connection(input, k, first);
    remove_connection(input, k, second);

    let size = square_size(input);
    for i in 1..size - 1 {
        let (x, y) = index_for(i, 0);
        let edge_neighbour = find_neighbour_at_edge(input, &grid, x, y);
        grid[(x, y + 1)] = edge_neighbour;
        remove_connection(input, grid[(x, y)], edge_neighbour);

        let (x, y) = index_for(i, i);
        let edge_neighbour = find_neighbour_at_edge(input, &grid, x, y);
        grid[(x + 1, y)] = edge_neighbour;
        remove_connection(input, grid[(x, y)], edge_neighbour);

        for j in 0..i {
            let el1 = index_for(i, j);
            let el2 = index_for(i, j + 1);

            let intersecting = find_intersection(input, &grid, el1, el2);
            grid[(el1.0 + 1, el1.1)] = intersecting;
            remove_connection(input, grid[el1], intersecting);
        }
    }
    for i in (1..size).rev() {
        for j in 0..i {
            let el1 = index_for_2(i, j, size);
            let el2 = index_for_2(i, j + 1, size);

            let intersecting = find_intersection(input, &grid, el1, el2);
            grid[(el1.0 + 1, el1.1)] = intersecting;
            remove_connection(input, grid[el1], intersecting);
        }
    }

    grid
}

fn square_size(input: &Input) -> usize {
    input.len().isqrt()
}

fn index_for(i: usize, j: usize) -> (i64, i64) {
    let x = j;
    let y = i - j;

    (x as i64, y as i64)
}

fn index_for_2(i: usize, j: usize, size: usize) -> (i64, i64) {
    let x = size - i - 1 + j;
    let y = size - j - 1;

    (x as i64, y as i64)
}

fn find_neighbour_at_edge(input: &Input, grid: &Grid, x: i64, y: i64) -> i64 {
    for neighbour in input.get(&grid[(x, y)]).unwrap() {
        let v = input.get(neighbour).unwrap();

        if v.len() < 4 {
            return *neighbour;
        }
    }

    panic!()
}

fn find_intersection(input: &Input, grid: &Grid, el1: (i64, i64), el2: (i64, i64)) -> i64 {
    let mut iter = input
        .get(&grid[el1])
        .unwrap()
        .intersection(input.get(&grid[el2]).unwrap());
    let result = *iter.next().unwrap();
    assert!(iter.next().is_none());
    result
}

fn remove_connection(input: &mut Input, first: i64, second: i64) {
    assert!(
        input.get_mut(&first).unwrap().remove(&second),
        "could not remove connection: {first}-{second}"
    );
    assert!(
        input.get_mut(&second).unwrap().remove(&first),
        "could not remove connection: {second}-{first}"
    );
}

#[derive(Debug)]
struct Grid(HashMap<(i64, i64), i64>);

impl Grid {
    fn new() -> Self {
        Self(HashMap::new())
    }

    fn pos_of(&self, id: i64) -> (i64, i64) {
        *self
            .0
            .iter()
            .find(|(_pos, cur_id)| id == **cur_id)
            .unwrap()
            .0
    }
}

impl Index<(i64, i64)> for Grid {
    type Output = i64;

    fn index(&self, index: (i64, i64)) -> &Self::Output {
        self.0.get(&index).unwrap()
    }
}

impl IndexMut<(i64, i64)> for Grid {
    fn index_mut(&mut self, index: (i64, i64)) -> &mut Self::Output {
        self.0.entry(index).or_default()
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Pos(i64, i64);

impl Display for Pos {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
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
        assert_eq!(part1(input.clone()), 1360);
        assert_eq!(part2(input), Pos(26, 11));
    }

    #[test]
    fn examples() {
        let input = parse_input(
            "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
        );
        assert_eq!(part1(input.clone()), 6);
        // assert_eq!(part2(input), 2);
    }
}
