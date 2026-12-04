import advent_common
import gleam/int
import gleam/io
import gleam/list
import gleam/option.{type Option}
import gleam/result
import gleam/string
import snag

pub type Color {
  Red
  Green
  Blue
  Yellow
  Orange
  Violet
}

pub type Barcode =
  List(Option(Color))

pub fn main() -> Nil {
  use data <- advent_common.run
  use barcodes <- result.try(parse_input(data))

  io.println("Part 1: " <> int.to_string(part1(barcodes)))
  io.println("Part 2: " <> int.to_string(part2(barcodes)))
  Ok(Nil)
}

pub fn parse_input(input: String) -> snag.Result(List(Barcode)) {
  input
  |> string.trim
  |> string.split("\n")
  |> list.try_map(with: parse_barcode)
}

fn parse_barcode(line: String) -> snag.Result(Barcode) {
  line
  |> string.to_graphemes
  |> list.try_map(with: parse_cell)
}

fn parse_cell(char: String) -> snag.Result(Option(Color)) {
  case char {
    "?" -> Ok(option.None)
    "r" -> Ok(option.Some(Red))
    "g" -> Ok(option.Some(Green))
    "b" -> Ok(option.Some(Blue))
    "y" -> Ok(option.Some(Yellow))
    "o" -> Ok(option.Some(Orange))
    "v" -> Ok(option.Some(Violet))
    _ -> snag.error("invalid color character: " <> char)
  }
}

fn merge_colors(
  a: Option(Color),
  b: Option(Color),
) -> Result(Option(Color), Nil) {
  case a, b {
    option.None, other | other, option.None -> Ok(other)
    option.Some(c1), option.Some(c2) if c1 == c2 -> Ok(option.Some(c1))
    option.Some(_), option.Some(_) -> Error(Nil)
  }
}

fn fits_period(barcode: Barcode, period: Int) -> Bool {
  let #(pattern, rest) = list.split(barcode, at: period)
  matches_pattern(pattern, rest, [])
}

fn matches_pattern(pattern: Barcode, rest: Barcode, merged: Barcode) -> Bool {
  case pattern, rest {
    _, [] -> True
    [], _ -> matches_pattern(list.reverse(merged), rest, [])
    [expected, ..xs], [actual, ..ys] ->
      case merge_colors(expected, actual) {
        Ok(cell) -> matches_pattern(xs, ys, [cell, ..merged])
        Error(Nil) -> False
      }
  }
}

fn min_instructions(barcode: Barcode) -> Int {
  case barcode {
    [] -> 0
    _ -> find_period(barcode, 1)
  }
}

fn find_period(barcode: Barcode, period: Int) -> Int {
  case fits_period(barcode, period) {
    True -> period
    False -> find_period(barcode, period + 1)
  }
}

pub fn part1(barcodes: List(Barcode)) -> Int {
  barcodes
  |> list.map(with: min_instructions)
  |> int.sum
}

pub fn part2(barcodes: List(Barcode)) -> Int {
  barcodes
  |> list.flatten
  |> min_instructions
}
