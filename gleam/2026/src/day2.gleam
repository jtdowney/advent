import advent_common
import gleam/dict.{type Dict}
import gleam/function
import gleam/int
import gleam/io
import gleam/list
import gleam/result
import gleam/string
import snag

pub type Waypoint {
  Red
  Orange
  Yellow
  Green
  Blue
  Violet
}

pub fn main() -> Nil {
  use data <- advent_common.run
  use input <- result.try(parse_input(data))

  io.println("Part 1: " <> int.to_string(part1(input)))
  io.println("Part 2: " <> int.to_string(part2(input)))
  Ok(Nil)
}

pub fn parse_input(input: String) -> snag.Result(List(Waypoint)) {
  input
  |> string.trim
  |> string.to_graphemes
  |> list.try_map(with: parse_waypoint)
}

fn parse_waypoint(char: String) -> snag.Result(Waypoint) {
  case char {
    "r" -> Ok(Red)
    "o" -> Ok(Orange)
    "y" -> Ok(Yellow)
    "g" -> Ok(Green)
    "b" -> Ok(Blue)
    "v" -> Ok(Violet)
    _ -> snag.error("invalid waypoint: " <> char)
  }
}

fn index(waypoint: Waypoint) -> Int {
  case waypoint {
    Red -> 0
    Orange -> 1
    Yellow -> 2
    Green -> 3
    Blue -> 4
    Violet -> 5
  }
}

fn distance(from: Waypoint, to: Waypoint) -> Int {
  case index(to) - index(from) {
    d if d > 0 -> d
    d -> d + 6
  }
}

fn route_distance(waypoints: List(Waypoint)) -> Int {
  [Red, ..waypoints]
  |> list.window_by_2
  |> list.map(fn(step) { distance(step.0, step.1) })
  |> int.sum
}

fn counts(input: List(Waypoint)) -> Dict(Waypoint, Int) {
  input
  |> list.group(by: function.identity)
  |> dict.map_values(with: fn(_, items) { list.length(items) })
}

fn farthest(
  pos: Waypoint,
  remaining: Dict(Waypoint, Int),
) -> Result(Waypoint, Nil) {
  remaining
  |> dict.keys
  |> list.max(with: fn(a, b) { int.compare(distance(pos, a), distance(pos, b)) })
}

fn consume(
  remaining: Dict(Waypoint, Int),
  waypoint: Waypoint,
) -> Dict(Waypoint, Int) {
  case dict.get(remaining, waypoint) {
    Ok(n) if n > 1 -> dict.insert(remaining, waypoint, n - 1)
    _ -> dict.delete(remaining, waypoint)
  }
}

fn greedy_route(
  remaining: Dict(Waypoint, Int),
  from pos: Waypoint,
  visited acc: List(Waypoint),
) -> List(Waypoint) {
  case farthest(pos, remaining) {
    Error(Nil) -> list.reverse(acc)
    Ok(next) ->
      consume(remaining, next)
      |> greedy_route(from: next, visited: [next, ..acc])
  }
}

pub fn part1(input: List(Waypoint)) -> Int {
  route_distance(input)
}

pub fn part2(input: List(Waypoint)) -> Int {
  input
  |> counts
  |> greedy_route(from: Red, visited: [])
  |> route_distance
}
