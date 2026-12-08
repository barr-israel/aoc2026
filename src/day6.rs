use std::{
    collections::{HashMap, HashSet, VecDeque},
    mem::swap,
};

use aoc_runner_derive::aoc;

use crate::util::fast_parse;

type AdjList = HashMap<i32, Vec<i32>>;

fn parse_input(input: &[u8]) -> AdjList {
    let mut adjacency_list = AdjList::new();
    // parse input into adjecent list graph
    for line in input.split(|&c| c == b'\n') {
        let (from, mut rem): (i32, &[u8]) = fast_parse(line);
        while !rem.is_empty() && rem[0] != b'\n' {
            let (to, r): (i32, &[u8]) = fast_parse(&rem[1..]);
            rem = r;
            adjacency_list.entry(from).or_default().push(to);
            adjacency_list.entry(to).or_default().push(from);
        }
    }
    adjacency_list
}

fn find_corner(list: &AdjList) -> i32 {
    *list
        .iter()
        .find(|(_, v)| v.len() == 2)
        .expect("a square grid must have a corner")
        .0
}

fn analyze_graph(list: &AdjList) -> (i32, i32, i32) {
    let first_corner = find_corner(list);
    // travel along a side to the next corner
    let mut previous_vertex = first_corner;
    // pick random direction, any works
    let mut current_vertex = *list.get(&first_corner).unwrap().first().unwrap();
    let mut neighbours = list.get(&current_vertex).unwrap();
    let mut side_length = 1i32;
    while neighbours.len() != 2 {
        // travel until the next corner
        let next_vertex = *neighbours
            .iter()
            .find(|&&neigh| neigh != previous_vertex && list.get(&neigh).unwrap().len() <= 3)
            .unwrap();
        previous_vertex = current_vertex;
        current_vertex = next_vertex;
        neighbours = list.get(&current_vertex).unwrap();
        side_length += 1;
    }
    let second_corner = current_vertex;
    (first_corner, second_corner, side_length)
}

fn find_distance(list: &AdjList, from: i32, to: i32) -> i32 {
    let mut visited = HashSet::<i32>::new();
    visited.insert(from);
    let mut bfs_queue = list.get(&from).unwrap().clone();
    let mut next_distance = Vec::<i32>::new();
    for distance in 1i32.. {
        for vertex in bfs_queue.iter() {
            if *vertex == to {
                return distance;
            }
            for neighbour in list.get(vertex).unwrap() {
                if visited.insert(*neighbour) {
                    next_distance.push(*neighbour);
                }
            }
        }
        swap(&mut bfs_queue, &mut next_distance);
        next_distance.clear();
        assert!(!bfs_queue.is_empty());
    }
    unreachable!("infinite loop above");
}

fn find_all_at_distance(list: &AdjList, from: i32, target_distance: i32) -> Vec<i32> {
    let mut visited = HashSet::<i32>::new();
    visited.insert(from);
    let mut bfs_queue = list.get(&from).unwrap().clone();
    let mut next_distance = Vec::<i32>::new();
    for _ in 1..target_distance {
        // println!("at distance {distance}: {bfs_queue:?}");
        for vertex in bfs_queue.iter() {
            for neighbour in list.get(vertex).unwrap() {
                if visited.insert(*neighbour) {
                    next_distance.push(*neighbour);
                }
            }
        }
        swap(&mut bfs_queue, &mut next_distance);
        next_distance.clear();
    }
    // println!("at distance {target_distance}: {bfs_queue:?}");
    // println!("visited: {visited:?}");
    bfs_queue
}

#[aoc(day6, part1)]
pub fn part1(input: &[u8]) -> i32 {
    let adjacency_list = parse_input(input);
    let (corner1, corner2, side_length) = analyze_graph(&adjacency_list);
    // println!("{corner1},{corner2},{side_length}");
    let potential_centers1 = find_all_at_distance(&adjacency_list, corner1, side_length);
    let potential_centers2 = find_all_at_distance(&adjacency_list, corner2, side_length);
    let potential_centers_set: HashSet<i32> = potential_centers1.into_iter().collect();
    *potential_centers2
        .iter()
        .find(|c| potential_centers_set.contains(c))
        .unwrap()
}

#[aoc(day6, part2)]
pub fn part2(input: &[u8]) -> String {
    let (x, y) = part2_inner(input, (47, 30), (29, 59), (56, 35), 2026);
    format!("{x},{y}")
}

struct Grid {
    buffer: Vec<i32>,
    width: i32,
}

impl Grid {
    fn new(vertex_count: usize) -> Self {
        Self {
            buffer: vec![0; vertex_count],
            width: vertex_count.isqrt() as i32,
        }
    }

    fn get(&self, x: i32, y: i32) -> i32 {
        self.buffer[(y * self.width + x) as usize]
    }

    fn set(&mut self, x: i32, y: i32, val: i32) {
        self.buffer[(y * self.width + x) as usize] = val;
    }

    fn print(&self) {
        for row in self.buffer.chunks_exact(self.width as usize) {
            for num in row {
                print!("{num:5}");
            }
            println!();
        }
        println!();
    }

    fn find(&self, id: i32) -> (i32, i32) {
        let vec_position = self.buffer.iter().position(|&i| i == id).unwrap() as i32;
        (vec_position % self.width, vec_position / self.width)
    }
}

struct Cursor<'a> {
    current_vertex: i32,
    previous_vertex: i32,
    neighbours: &'a Vec<i32>,
    list: &'a AdjList,
    visited: HashSet<i32>,
}

impl<'a> Cursor<'a> {
    fn new(first: i32, second: i32, list: &'a AdjList) -> Self {
        let mut visited = HashSet::<i32>::new();
        visited.insert(first);
        visited.insert(second);
        Self {
            current_vertex: second,
            previous_vertex: first,
            neighbours: list.get(&second).unwrap(),
            list,
            visited,
        }
    }

    fn advance(&mut self, f: impl Fn(i32) -> bool) -> i32 {
        let next = *self
            .neighbours
            .iter()
            .find(|&&n| n != self.previous_vertex && !self.visited.contains(&n) && f(n))
            .unwrap();
        self.visited.insert(next);
        self.previous_vertex = self.current_vertex;
        self.current_vertex = next;
        self.neighbours = self.list.get(&next).unwrap();
        next
    }

    fn advance_len(&mut self, f: impl Fn(usize) -> bool) -> i32 {
        self.advance(|n| f(self.list.get(&n).unwrap().len()))
    }
    fn advance_along_row(&mut self) -> i32 {
        let next = *self
            .neighbours
            .iter()
            .find(|&&n| {
                n != self.previous_vertex
                    && !self.visited.contains(&n)
                    && self
                        .list
                        .get(&n)
                        .unwrap()
                        .iter()
                        .filter(|n| self.visited.contains(n))
                        .count()
                        == 2
            })
            .unwrap();
        self.visited.insert(next);
        self.previous_vertex = self.current_vertex;
        self.current_vertex = next;
        self.neighbours = self.list.get(&next).unwrap();
        next
    }
}

fn fill_grid(list: &AdjList) -> Grid {
    let mut grid = Grid::new(list.len());
    let first_corner = find_corner(list);
    grid.set(0, 0, first_corner);
    // fill first row
    let second = *list.get(&first_corner).unwrap().first().unwrap();
    let mut cursor = Cursor::new(first_corner, second, list);
    grid.set(1, 0, second);
    let mut x = 1i32;
    while cursor.neighbours.len() != 2 {
        // travel until the next corner
        x += 1;
        let new_id = cursor.advance_len(|l| l <= 3);
        grid.set(x, 0, new_id);
    }
    // go to the next row
    let new_id = cursor.advance(|_| true);
    let mut y = 1i32;
    let mut x_direction = -1;
    grid.set(x, y, new_id);
    // now go row by row until the last row
    while cursor.neighbours.len() != 2 {
        // advance into the row
        let new_id = cursor.advance_along_row();
        x += x_direction;
        grid.set(x, y, new_id);
        // continue in the row until the next edge
        while cursor.neighbours.len() == 4 {
            let new_id = cursor.advance_along_row();
            x += x_direction;
            grid.set(x, y, new_id);
        }
        // we are on the edge, advance to next row
        y += 1;
        let new_id = cursor.advance(|_| true);
        grid.set(x, y, new_id);
        x_direction *= -1
    }

    // last row
    let new_id = cursor.advance_along_row();
    x += x_direction;
    grid.set(x, y, new_id);
    // continue in the row until the next edge
    while cursor.neighbours.len() == 3 {
        let new_id = cursor.advance_along_row();
        x += x_direction;
        grid.set(x, y, new_id);
    }
    grid
}

pub fn part2_inner(
    input: &[u8],
    p1: (i32, i32),
    p2: (i32, i32),
    p3: (i32, i32),
    target: i32,
) -> (i32, i32) {
    let adjacency_list = parse_input(input);
    let grid = fill_grid(&adjacency_list);
    let mut rel_p1 = grid.find(1);
    let rel_p2 = grid.find(2);
    let rel_p3 = grid.find(3);
    let mut rel_t = grid.find(target);
    let d21 = (p2.0 - p1.0, p2.1 - p1.1);
    let mut rel_d21 = (rel_p2.0 - rel_p1.0, rel_p2.1 - rel_p1.1);
    let d31 = (p3.0 - p1.0, p3.1 - p1.1);
    let mut rel_d31 = (rel_p3.0 - rel_p1.0, rel_p3.1 - rel_p1.1);

    let needs_rotation = d21.0.abs() != rel_d21.0.abs() || d31.0.abs() != rel_d31.0.abs();
    if needs_rotation {
        rel_p1 = (rel_p1.1, rel_p1.0);
        rel_d21 = (rel_d21.1, rel_d21.0);
        rel_d31 = (rel_d31.1, rel_d31.0);
        rel_t = (rel_t.1, rel_t.0);
    }

    let mut x_orientation = (d21.0 * rel_d21.0).signum();
    let mut y_orientation = (d21.1 * rel_d21.1).signum();

    let x2_orientation = (d31.0 * rel_d31.0).signum();
    let y2_orientation = (d31.1 * rel_d31.1).signum();
    // println!("{needs_rotation}\n{rel_d21:?},{d21:?}\n{rel_d31:?},{d31:?}");
    assert!(x_orientation == 0 || x2_orientation == 0 || x_orientation == x2_orientation);
    assert!(y_orientation == 0 || y2_orientation == 0 || y_orientation == y2_orientation);

    if x_orientation == 0 {
        x_orientation = x2_orientation;
    }
    if y_orientation == 0 {
        y_orientation = y2_orientation;
    }

    let rel_dt1 = (rel_t.0 - rel_p1.0, rel_t.1 - rel_p1.1);
    (
        p1.0 + rel_dt1.0 * x_orientation,
        p1.1 + rel_dt1.1 * y_orientation,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_ANSWER: i32 = 1365;
    const PART2_ANSWER: &str = "35,51";

    #[test]
    fn test_part1_input() {
        let input = include_bytes!("../input/2026/day6.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part1(input), PART1_ANSWER);
    }
    #[test]
    fn test_part2_input() {
        let input = include_bytes!("../input/2026/day6.txt");
        let input = &input[..input.len() - 1];
        assert_eq!(part2(input), PART2_ANSWER);
    }

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(
                b"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
            ),
            6
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2_inner(
                b"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3",
                (11, 20),
                (10, 22),
                (12, 20),
                7
            ),
            (12, 22)
        );
    }
}
