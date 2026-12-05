import advent_common
import gleam/bool
import gleam/int
import gleam/io
import gleam/list
import gleam/result
import gleam/set.{type Set}
import gleam/string
import snag

const max_value = 9999

pub type Button {
  Append(String)
  Multiply(Int)
  Divide(Int)
  Replace(from: String, to: String)
  Octal
  Backspace
}

type SearchLimit {
  MaxSteps(Int)
  Unlimited
}

pub fn main() -> Nil {
  use data <- advent_common.run
  use buttons <- result.try(parse_input(data))

  io.println("Part 1: " <> int.to_string(part1(buttons)))
  io.println("Part 2: " <> int.to_string(part2(buttons)))
  Ok(Nil)
}

pub fn parse_input(input: String) -> snag.Result(List(Button)) {
  input
  |> string.trim
  |> string.replace(each: "\r", with: " ")
  |> string.replace(each: "\n", with: " ")
  |> string.replace(each: "\t", with: " ")
  |> string.split(on: " ")
  |> list.filter(keeping: fn(token) { !string.is_empty(token) })
  |> list.try_map(with: parse_button)
}

fn parse_button(token: String) -> snag.Result(Button) {
  case token {
    "[" <> rest ->
      case string.ends_with(rest, "]") {
        True ->
          rest
          |> string.drop_end(up_to: 1)
          |> parse_button_body
          |> snag.replace_error("invalid button: " <> token)
        False -> snag.error("invalid button: " <> token)
      }
    _ -> snag.error("invalid button: " <> token)
  }
}

fn parse_button_body(body: String) -> Result(Button, Nil) {
  case body {
    "oct" -> Ok(Octal)
    "bksp" -> Ok(Backspace)
    "*" <> digits -> int.parse(digits) |> result.map(Multiply)
    "/" <> digits -> int.parse(digits) |> result.map(Divide)
    _ ->
      case string.split_once(body, on: "->") {
        Ok(#(from, to)) ->
          case int.parse(from), int.parse(to) {
            Ok(_), Ok(_) -> Ok(Replace(from:, to:))
            _, _ -> Error(Nil)
          }
        Error(Nil) -> int.parse(body) |> result.replace(Append(body))
      }
  }
}

fn apply(button: Button, to value: Int) -> Int {
  let candidate = case button {
    Append(digits) -> int.parse(int.to_string(value) <> digits)
    Multiply(factor) -> Ok(value * factor)
    Divide(divisor) -> Ok(value / divisor)
    Replace(from:, to:) ->
      value
      |> int.to_string
      |> string.replace(each: from, with: to)
      |> int.parse
    Octal ->
      value
      |> int.to_base8
      |> int.parse
    Backspace -> Ok(value / 10)
  }

  case candidate {
    Ok(next) if next <= max_value -> next
    _ -> value
  }
}

fn step(states: Set(Int), with buttons: List(Button)) -> Set(Int) {
  set.fold(over: states, from: set.new(), with: fn(acc, state) {
    list.fold(over: buttons, from: acc, with: fn(acc, button) {
      set.insert(into: acc, this: apply(button, to: state))
    })
  })
}

fn reachable(
  from start: Int,
  with buttons: List(Button),
  limit limit: SearchLimit,
) -> Set(Int) {
  let initial = set.from_list([start])
  reachable_loop(initial, visited: initial, limit:, buttons:)
}

fn reachable_loop(
  current: Set(Int),
  visited visited: Set(Int),
  limit limit: SearchLimit,
  buttons buttons: List(Button),
) -> Set(Int) {
  use <- bool.guard(when: set.is_empty(current), return: visited)
  use <- bool.guard(when: limit == MaxSteps(0), return: visited)

  let next =
    current
    |> step(with: buttons)
    |> set.difference(minus: visited)

  let next_visited = set.union(visited, next)

  let next_limit = case limit {
    MaxSteps(remaining) -> MaxSteps(remaining - 1)
    Unlimited -> Unlimited
  }

  reachable_loop(next, visited: next_visited, limit: next_limit, buttons:)
}

pub fn part1(buttons: List(Button)) -> Int {
  reachable(from: 0, with: buttons, limit: MaxSteps(3))
  |> set.to_list
  |> int.sum
}

pub fn part2(buttons: List(Button)) -> Int {
  reachable(from: 0, with: buttons, limit: Unlimited)
  |> set.to_list
  |> int.sum
}
