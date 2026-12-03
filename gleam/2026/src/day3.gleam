import advent_common
import gleam/int
import gleam/io
import gleam/list
import gleam/set.{type Set}
import gleam/string

pub type Point {
  Point(x: Int, y: Int)
}

pub fn main() -> Nil {
  use data <- advent_common.run
  let points = parse_input(data)

  io.println("Part 1: " <> int.to_string(part1(points)))
  io.println("Part 2: " <> int.to_string(part2(points)))
  Ok(Nil)
}

pub fn parse_input(input: String) -> Set(Point) {
  input
  |> string.trim
  |> string.split("\n")
  |> list.index_fold(from: set.new(), with: parse_row)
}

fn parse_row(points: Set(Point), line: String, y: Int) -> Set(Point) {
  line
  |> string.to_graphemes
  |> list.index_fold(from: points, with: fn(points, char, x) {
    case char {
      "#" -> set.insert(points, Point(x: x, y: y))
      "." -> points
      _ -> panic as { "Unexpected character: " <> char }
    }
  })
}

fn count_squares(
  points: Set(Point),
  with predicate: fn(Int, Int) -> Bool,
) -> Int {
  let point_list = set.to_list(points)

  list.map(point_list, with: fn(a) {
    list.count(point_list, where: fn(b) {
      completes_square(points, a:, b:, with: predicate)
    })
  })
  |> int.sum
}

fn completes_square(
  points: Set(Point),
  a a: Point,
  b b: Point,
  with predicate: fn(Int, Int) -> Bool,
) -> Bool {
  let dx = b.x - a.x
  let dy = b.y - a.y
  predicate(dx, dy)
  && set.contains(points, Point(x: a.x - dy, y: a.y + dx))
  && set.contains(points, Point(x: b.x - dy, y: b.y + dx))
}

pub fn part1(points: Set(Point)) -> Int {
  count_squares(points, with: fn(dx, dy) { dx > 0 && dy == 0 })
}

pub fn part2(points: Set(Point)) -> Int {
  count_squares(points, with: fn(dx, dy) { dx > 0 && dy >= 0 })
}
