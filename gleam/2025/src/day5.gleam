import advent_common
import gleam/int
import gleam/io
import gleam/list
import gleam/result
import gleam/string
import snag

type Range =
  #(Int, Int)

type Input {
  Input(ranges: List(Range), ids: List(Int))
}

pub fn main() -> Nil {
  use data <- advent_common.run
  use input <- result.try(parse_input(data))

  part1(input)
  part2(input)
  Ok(Nil)
}

fn parse_input(data: String) -> snag.Result(Input) {
  use #(ranges_str, ids_str) <- result.try(
    data
    |> string.trim
    |> string.split_once("\n\n")
    |> result.replace_error(snag.new(
      "missing blank line separating ranges and ids",
    )),
  )

  use ranges <- result.try(
    ranges_str
    |> string.split("\n")
    |> list.try_map(with: parse_range),
  )

  use ids <- result.try(
    ids_str
    |> string.split("\n")
    |> list.try_map(with: parse_id),
  )

  Ok(Input(ranges:, ids:))
}

fn parse_range(line: String) -> snag.Result(Range) {
  use #(start_str, end_str) <- result.try(
    string.split_once(line, "-")
    |> result.replace_error(snag.new("invalid range: " <> line)),
  )
  use start <- result.try(
    int.parse(start_str)
    |> result.replace_error(snag.new("invalid range start: " <> start_str)),
  )
  use end <- result.try(
    int.parse(end_str)
    |> result.replace_error(snag.new("invalid range end: " <> end_str)),
  )
  Ok(#(start, end))
}

fn parse_id(line: String) -> snag.Result(Int) {
  int.parse(line)
  |> result.replace_error(snag.new("invalid id: " <> line))
}

fn in_range(range: Range, id: Int) -> Bool {
  let #(start, end) = range
  id >= start && id <= end
}

fn merge_range(merged: List(Range), range: Range) -> List(Range) {
  let #(start, end) = range
  case merged {
    [#(last_start, last_end), ..rest] if last_end >= start -> [
      #(last_start, int.max(last_end, end)),
      ..rest
    ]
    _ -> [range, ..merged]
  }
}

fn range_length(range: Range) -> Int {
  let #(start, end) = range
  end - start + 1
}

fn part1(input: Input) -> Nil {
  let answer =
    input.ids
    |> list.count(where: fn(id) {
      list.any(input.ranges, satisfying: in_range(_, id))
    })

  io.println("Part 1: " <> int.to_string(answer))
}

fn part2(input: Input) -> Nil {
  let answer =
    input.ranges
    |> list.sort(by: fn(a, b) { int.compare(a.0, b.0) })
    |> list.fold(from: [], with: merge_range)
    |> list.map(with: range_length)
    |> int.sum

  io.println("Part 2: " <> int.to_string(answer))
}
