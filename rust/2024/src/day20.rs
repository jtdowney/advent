use std::collections::{HashMap, VecDeque};

type Position = (usize, usize);

#[derive(Debug, Clone)]
struct RaceTrack {
    grid: Vec<Vec<char>>,
    start: Position,
    end: Position,
    width: usize,
    height: usize,
}

fn generator(input: &str) -> RaceTrack {
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let height = grid.len();
    let width = grid[0].len();

    let positions = grid
        .iter()
        .enumerate()
        .flat_map(|(row, line)| {
            line.iter()
                .enumerate()
                .filter_map(move |(col, &ch)| match ch {
                    'S' => Some(('S', (row, col))),
                    'E' => Some(('E', (row, col))),
                    _ => None,
                })
        })
        .collect::<HashMap<_, _>>();

    let start = positions[&'S'];
    let end = positions[&'E'];

    RaceTrack {
        grid,
        start,
        end,
        width,
        height,
    }
}

impl RaceTrack {
    fn is_valid_position(&self, pos: Position) -> bool {
        let (row, col) = pos;
        row < self.height && col < self.width
    }

    fn is_track(&self, pos: Position) -> bool {
        if !self.is_valid_position(pos) {
            return false;
        }
        let (row, col) = pos;
        matches!(self.grid[row][col], '.' | 'S' | 'E')
    }

    fn get_neighbors(&self, (row, col): Position) -> impl Iterator<Item = Position> + '_ {
        [(0, 1), (1, 0), (0, -1), (-1, 0)].into_iter().filter_map(
            move |(dr, dc): (isize, isize)| {
                let new_row = row.checked_add_signed(dr)?;
                let new_col = col.checked_add_signed(dc)?;
                let new_pos = (new_row, new_col);
                self.is_valid_position(new_pos).then_some(new_pos)
            },
        )
    }

    fn find_path(&self) -> HashMap<Position, usize> {
        let mut distances = HashMap::new();
        let mut queue = VecDeque::new();

        queue.push_back((self.start, 0));
        distances.insert(self.start, 0);

        while let Some((pos, dist)) = queue.pop_front() {
            if pos == self.end {
                break;
            }

            for neighbor in self.get_neighbors(pos) {
                if self.is_track(neighbor) && !distances.contains_key(&neighbor) {
                    distances.insert(neighbor, dist + 1);
                    queue.push_back((neighbor, dist + 1));
                }
            }
        }

        distances
    }

    #[cfg(test)]
    fn find_cheats(&self, min_savings: usize, max_cheat_duration: usize) -> usize {
        count_cheats_for_durations(self, min_savings, max_cheat_duration, max_cheat_duration).0
    }
}

fn manhattan_distance((a_row, a_col): Position, (b_row, b_col): Position) -> usize {
    a_row.abs_diff(b_row) + a_col.abs_diff(b_col)
}

fn count_cheats_for_durations(
    track: &RaceTrack,
    min_saving: usize,
    d1: usize,
    d2: usize,
) -> (usize, usize) {
    let mut path: Vec<(Position, usize)> = track.find_path().into_iter().collect();
    path.sort_unstable_by_key(|&(_, time)| time);

    let mut c1 = 0;
    let mut c2 = 0;

    for (i, &(start_pos, start_time)) in path.iter().enumerate() {
        for &(end_pos, end_time) in &path[i + 1..] {
            let saved_gross = end_time - start_time;
            if saved_gross < min_saving {
                continue;
            }

            let dist = manhattan_distance(start_pos, end_pos);
            if dist <= d2 && saved_gross >= dist + min_saving {
                c2 += 1;
                if dist <= d1 {
                    c1 += 1;
                }
            }
        }
    }

    (c1, c2)
}

fn solve(track: &RaceTrack) -> (usize, usize) {
    count_cheats_for_durations(track, 100, 2, 20)
}

fn main() -> anyhow::Result<()> {
    let input = advent_common::read_input()?;
    let data = generator(&input);
    let (p1, p2) = solve(&data);
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");
    Ok(())
}

#[cfg(test)]
#[allow(clippy::similar_names)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = "###############
#...#...#.....#
#.#.#.#.#.###.#
#S#...#.#.#...#
#######.#.#.###
#######.#.#...#
#######.#.###.#
###..E#...#...#
###.#######.###
#...###...#...#
#.#####.#.###.#
#.#...#.#.#...#
#.#.#.#.#.#.###
#...#...#...###
###############";

    #[test]
    fn test_generator() {
        let track = generator(EXAMPLE_INPUT);
        assert_eq!(track.start, (3, 1));
        assert_eq!(track.end, (7, 5));
        assert_eq!(track.height, 15);
        assert_eq!(track.width, 15);
    }

    #[test]
    fn test_find_path() {
        let track = generator(EXAMPLE_INPUT);
        let distances = track.find_path();

        assert_eq!(distances[&track.end], 84);
        assert_eq!(distances[&track.start], 0);
    }

    #[test]
    fn test_manhattan_distance() {
        assert_eq!(manhattan_distance((0, 0), (2, 1)), 3);
        assert_eq!(manhattan_distance((3, 1), (3, 3)), 2);
        assert_eq!(manhattan_distance((5, 5), (5, 5)), 0);
    }

    #[test]
    fn test_find_cheats_small_savings() {
        let track = generator(EXAMPLE_INPUT);

        let cheats_2_or_more = track.find_cheats(2, 2);
        let cheats_4_or_more = track.find_cheats(4, 2);
        let cheats_6_or_more = track.find_cheats(6, 2);

        assert!(cheats_2_or_more > cheats_4_or_more);
        assert!(cheats_4_or_more > cheats_6_or_more);
    }

    #[test]
    fn test_part1_with_low_threshold() {
        let track = generator(EXAMPLE_INPUT);

        let cheats_saving_at_least_12 = track.find_cheats(12, 2);

        assert!(cheats_saving_at_least_12 > 0);
    }

    #[test]
    fn test_specific_cheat_counts() {
        let track = generator(EXAMPLE_INPUT);

        let cheats_2 = track.find_cheats(2, 2);
        let cheats_4 = track.find_cheats(4, 2);
        let cheats_6 = track.find_cheats(6, 2);
        let cheats_8 = track.find_cheats(8, 2);
        let cheats_10 = track.find_cheats(10, 2);
        let cheats_12 = track.find_cheats(12, 2);
        let cheats_20_savings = track.find_cheats(20, 2);
        let cheats_36 = track.find_cheats(36, 2);
        let cheats_38 = track.find_cheats(38, 2);
        let cheats_40 = track.find_cheats(40, 2);
        let cheats_64 = track.find_cheats(64, 2);

        assert_eq!(cheats_2 - cheats_4, 14);
        assert_eq!(cheats_4 - cheats_6, 14);
        assert_eq!(cheats_6 - cheats_8, 2);
        assert_eq!(cheats_8 - cheats_10, 4);
        assert_eq!(cheats_10 - cheats_12, 2);
        assert_eq!(cheats_12 - cheats_20_savings, 3);
        assert_eq!(cheats_20_savings - cheats_36, 1);
        assert_eq!(cheats_36 - cheats_38, 1);
        assert_eq!(cheats_38 - cheats_40, 1);
        assert_eq!(cheats_40 - cheats_64, 1);
        assert_eq!(cheats_64, 1);
    }

    #[test]
    fn test_part2_example_counts() {
        let track = generator(EXAMPLE_INPUT);

        let cheats_gte_50 = track.find_cheats(50, 20);
        let cheats_gte_52 = track.find_cheats(52, 20);
        let cheats_gte_54 = track.find_cheats(54, 20);
        let cheats_gte_56 = track.find_cheats(56, 20);
        let cheats_gte_58 = track.find_cheats(58, 20);
        let cheats_gte_60 = track.find_cheats(60, 20);
        let cheats_gte_62 = track.find_cheats(62, 20);
        let cheats_gte_64 = track.find_cheats(64, 20);
        let cheats_gte_66 = track.find_cheats(66, 20);
        let cheats_gte_68 = track.find_cheats(68, 20);
        let cheats_gte_70 = track.find_cheats(70, 20);
        let cheats_gte_72 = track.find_cheats(72, 20);
        let cheats_gte_74 = track.find_cheats(74, 20);
        let cheats_gte_76 = track.find_cheats(76, 20);
        let cheats_gte_78 = track.find_cheats(78, 20);

        assert_eq!(cheats_gte_50 - cheats_gte_52, 32);
        assert_eq!(cheats_gte_52 - cheats_gte_54, 31);
        assert_eq!(cheats_gte_54 - cheats_gte_56, 29);
        assert_eq!(cheats_gte_56 - cheats_gte_58, 39);
        assert_eq!(cheats_gte_58 - cheats_gte_60, 25);
        assert_eq!(cheats_gte_60 - cheats_gte_62, 23);
        assert_eq!(cheats_gte_62 - cheats_gte_64, 20);
        assert_eq!(cheats_gte_64 - cheats_gte_66, 19);
        assert_eq!(cheats_gte_66 - cheats_gte_68, 12);
        assert_eq!(cheats_gte_68 - cheats_gte_70, 14);
        assert_eq!(cheats_gte_70 - cheats_gte_72, 12);
        assert_eq!(cheats_gte_72 - cheats_gte_74, 22);
        assert_eq!(cheats_gte_74 - cheats_gte_76, 4);
        assert_eq!(cheats_gte_76 - cheats_gte_78, 3);
    }
}
