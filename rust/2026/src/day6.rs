use std::collections::{HashMap, VecDeque, hash_map::Entry};

use anyhow::Context;
use itertools::Itertools;

type Graph = HashMap<u16, Vec<u16>>;
type Distances = HashMap<u16, usize>;
type Point = (i64, i64);

const SYMMETRIES: [fn(Point) -> Point; 8] = [
    |(x, y)| (x, y),
    |(x, y)| (-x, y),
    |(x, y)| (x, -y),
    |(x, y)| (-x, -y),
    |(x, y)| (y, x),
    |(x, y)| (-y, x),
    |(x, y)| (y, -x),
    |(x, y)| (-y, -x),
];

struct Grid {
    first: Distances,
    second: Distances,
    side_len: usize,
}

impl Grid {
    fn from_graph(graph: &Graph) -> Option<Self> {
        let corners = graph
            .iter()
            .filter(|(_, edges)| edges.len() == 2)
            .map(|(&node, _)| node)
            .collect_vec();
        let first_corner = *corners.first()?;
        let first = bfs(graph, first_corner);
        let (&first_opposite, _) = first.iter().max_by_key(|&(_, distance)| distance)?;
        let second_corner = corners
            .iter()
            .copied()
            .find(|&corner| corner != first_corner && corner != first_opposite)?;
        let second = bfs(graph, second_corner);
        let side_len = *first.get(&second_corner)?;

        Some(Self {
            first,
            second,
            side_len,
        })
    }

    fn local_point(&self, node: u16) -> Option<Point> {
        let w = self.side_len as i64;
        let d1 = *self.first.get(&node)? as i64;
        let d2 = *self.second.get(&node)? as i64;
        Some(((d1 + w - d2) / 2, (d1 + d2 - w) / 2))
    }
}

fn generator(input: &str) -> anyhow::Result<Graph> {
    input
        .lines()
        .map(|line| {
            let (node, edges) = line.split_once('-').context("invalid line format")?;
            let node = node.parse::<u16>().context("invalid node")?;
            let edges = edges
                .split(',')
                .map(|s| s.parse::<u16>().context("invalid edge"))
                .collect::<anyhow::Result<Vec<_>>>()?;
            Ok((node, edges))
        })
        .process_results(|iter| {
            iter.flat_map(|(node, edges)| {
                edges
                    .into_iter()
                    .flat_map(move |edge| [(node, edge), (edge, node)])
            })
            .into_group_map()
        })
}

fn bfs(graph: &Graph, start: u16) -> Distances {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(node) = queue.pop_front() {
        let dist = distances[&node];
        if let Some(neighbors) = graph.get(&node) {
            for &neighbor in neighbors {
                if let Entry::Vacant(entry) = distances.entry(neighbor) {
                    entry.insert(dist + 1);
                    queue.push_back(neighbor);
                }
            }
        }
    }

    distances
}

fn part1(input: &Graph) -> Option<u16> {
    let grid = Grid::from_graph(input)?;
    grid.first.iter().find_map(|(&node, &dist)| {
        (dist == grid.side_len && grid.second.get(&node) == Some(&grid.side_len)).then_some(node)
    })
}

fn locate(input: &Graph, anchors: [(u16, Point); 3], target: u16) -> Option<Point> {
    let grid = Grid::from_graph(input)?;
    let anchors = anchors
        .into_iter()
        .map(|(id, dst)| Some((grid.local_point(id)?, dst)))
        .collect::<Option<Vec<_>>>()?;
    let target = grid.local_point(target)?;
    let (first_src, first_dst) = anchors[0];

    SYMMETRIES.into_iter().find_map(|transform| {
        let (x, y) = transform(first_src);
        let (dx, dy) = (first_dst.0 - x, first_dst.1 - y);
        anchors
            .iter()
            .all(|&(src, dst)| {
                let (x, y) = transform(src);
                (x + dx, y + dy) == dst
            })
            .then(|| {
                let (x, y) = transform(target);
                (x + dx, y + dy)
            })
    })
}

fn part2(input: &Graph) -> Option<String> {
    let (x, y) = locate(input, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)?;
    Some(format!("{x},{y}"))
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input)?;
    let p1 = part1(&data).context("failed to compute part 1")?;
    let p2 = part2(&data).context("failed to compute part 2")?;
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_bfs() {
        let graph = generator(SAMPLE).unwrap();
        let distances = bfs(&graph, 4);
        assert_eq!(
            distances,
            HashMap::from([
                (1, 1),
                (2, 2),
                (3, 2),
                (4, 0),
                (5, 3),
                (6, 2),
                (7, 4),
                (8, 3),
                (9, 1),
            ])
        );
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(SAMPLE).unwrap()).unwrap(), 6);
    }

    #[test]
    fn test_part2() {
        let graph = generator(SAMPLE).unwrap();
        assert_eq!(
            locate(&graph, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7),
            Some((12, 22))
        );
    }
}
