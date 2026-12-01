import advent_common
import gleam/dict
import gleam/function
import gleam/int
import gleam/io
import gleam/list
import gleam/pair
import gleam/result
import gleam/string
import snag

pub fn main() -> Nil {
  use data <- advent_common.run
  use input <- result.try(parse_input(data))

  io.println("Part 1: " <> int.to_string(part1(input)))
  io.println("Part 2: " <> int.to_string(part2(input)))
  Ok(Nil)
}

pub fn parse_input(input: String) -> snag.Result(List(Int)) {
  input
  |> string.trim
  |> string.split("\n")
  |> list.map(with: int.parse)
  |> result.all
  |> snag.replace_error("invalid input")
}

fn counts(input: List(Int)) -> List(#(Int, Int)) {
  input
  |> list.group(by: function.identity)
  |> dict.map_values(with: fn(_, items) { list.length(items) })
  |> dict.to_list
}

pub fn part1(input: List(Int)) -> Int {
  input
  |> counts
  |> list.sort(by: fn(a, b) { int.compare(b.1, a.1) })
  |> list.take(3)
  |> list.map(pair.first)
  |> int.product
}

pub fn part2(input: List(Int)) -> Int {
  input
  |> counts
  |> list.sort(by: fn(a, b) { int.compare(a.1, b.1) })
  |> list.take(3)
  |> list.map(pair.first)
  |> int.product
}
