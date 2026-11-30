import advent_common
import gleam/dict.{type Dict}
import gleam/int
import gleam/io
import gleam/list
import gleam/option.{type Option}
import gleam/result
import gleam/string
import snag

pub fn main() -> Nil {
  use data <- advent_common.run
  let lines =
    data
    |> string.trim_end
    |> string.split("\n")

  use _ <- result.try(part1(lines))
  part2(lines)
}

fn apply(operator: String, values: List(Int)) -> snag.Result(Int) {
  case operator {
    "+" -> Ok(int.sum(values))
    "*" -> Ok(int.product(values))
    _ -> snag.error("unexpected operator: " <> operator)
  }
}

fn parse_int(token: String) -> snag.Result(Int) {
  int.parse(token)
  |> result.replace_error(snag.new("invalid integer: " <> token))
}

fn tokenize(line: String) -> List(String) {
  line
  |> string.split(" ")
  |> list.filter(keeping: fn(token) { token != "" })
}

fn evaluate_column(column: List(String)) -> snag.Result(Int) {
  case list.reverse(column) {
    [operator, ..numbers] -> {
      use values <- result.try(list.try_map(numbers, parse_int))
      apply(operator, values)
    }
    [] -> snag.error("empty column")
  }
}

fn part1(lines: List(String)) -> snag.Result(Nil) {
  use values <- result.try(
    lines
    |> list.map(with: tokenize)
    |> list.transpose
    |> list.try_map(with: evaluate_column),
  )

  io.println("Part 1: " <> int.to_string(int.sum(values)))
  Ok(Nil)
}

fn read_column_value(column: List(String)) -> Option(Int) {
  list.fold(over: column, from: option.None, with: fn(accumulator, grapheme) {
    case int.parse(grapheme) {
      Ok(digit) -> option.Some(option.unwrap(accumulator, 0) * 10 + digit)
      Error(_) -> accumulator
    }
  })
}

fn keep_some(pair: #(Int, Option(Int))) -> Result(#(Int, Int), Nil) {
  let #(index, value) = pair
  case value {
    option.Some(number) -> Ok(#(index, number))
    option.None -> Error(Nil)
  }
}

fn build_column_values(value_lines: List(String)) -> Dict(Int, Int) {
  value_lines
  |> list.map(with: string.to_graphemes)
  |> list.transpose
  |> list.index_map(with: fn(column, index) {
    #(index, read_column_value(column))
  })
  |> list.filter_map(with: keep_some)
  |> dict.from_list
}

fn find_operators(line: String) -> List(#(Int, String)) {
  line
  |> string.to_graphemes
  |> list.index_map(with: fn(grapheme, index) { #(index, grapheme) })
  |> list.filter(keeping: fn(pair) { pair.1 != " " })
}

fn evaluate_range(
  range: #(#(Int, String), Int),
  column_values: Dict(Int, Int),
) -> snag.Result(Int) {
  let #(#(start, operator), end) = range
  let operands =
    int.range(from: start, to: end, with: [], run: fn(operands, column) {
      case dict.get(column_values, column) {
        Ok(value) -> [value, ..operands]
        Error(_) -> operands
      }
    })

  apply(operator, operands)
}

fn part2(lines: List(String)) -> snag.Result(Nil) {
  use #(operator_line, reversed_value_lines) <- result.try(
    case list.reverse(lines) {
      [operator_line, ..reversed_value_lines] ->
        Ok(#(operator_line, reversed_value_lines))
      [] -> snag.error("empty input")
    },
  )
  let value_lines = list.reverse(reversed_value_lines)

  let max_length =
    lines
    |> list.map(with: string.length)
    |> list.fold(from: 0, with: int.max)

  let column_values = build_column_values(value_lines)
  let operators = find_operators(operator_line)
  let starts = list.map(operators, with: fn(operator) { operator.0 })
  let ends = list.append(list.drop(starts, 1), [max_length])

  use values <- result.try(
    list.zip(operators, ends)
    |> list.try_map(with: evaluate_range(_, column_values)),
  )

  io.println("Part 2: " <> int.to_string(int.sum(values)))
  Ok(Nil)
}
