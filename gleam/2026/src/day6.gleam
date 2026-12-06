import advent_common
import gleam/bool
import gleam/dict.{type Dict}
import gleam/int
import gleam/io
import gleam/list
import gleam/pair
import gleam/result
import gleam/string
import snag

pub type Graph =
  Dict(Int, List(Int))

pub type Distances =
  Dict(Int, Int)

pub type Point {
  Point(x: Int, y: Int)
}

pub type Anchor {
  Anchor(node: Int, point: Point)
}

pub type Grid {
  Grid(first: Distances, second: Distances, length: Int)
}

pub fn main() -> Nil {
  use data <- advent_common.run
  use graph <- result.try(parse_input(data))
  use grid <- result.try(
    grid_from_graph(graph)
    |> snag.replace_error("failed to build grid"),
  )

  use part1 <- result.try(
    part1(grid)
    |> snag.replace_error("failed to compute part 1"),
  )
  use part2 <- result.try(
    part2(grid)
    |> snag.replace_error("failed to compute part 2"),
  )

  io.println("Part 1: " <> int.to_string(part1))
  io.println("Part 2: " <> part2)
  Ok(Nil)
}

pub fn parse_input(input: String) -> snag.Result(Graph) {
  input
  |> string.trim
  |> string.replace(each: "\r", with: "")
  |> string.split(on: "\n")
  |> list.filter(keeping: fn(line) { !string.is_empty(line) })
  |> list.try_map(with: parse_line)
  |> result.map(build_graph)
}

fn parse_line(line: String) -> snag.Result(List(#(Int, Int))) {
  use #(raw_node, raw_edges) <- result.try(
    string.split_once(line, on: "-")
    |> snag.replace_error("invalid line format: " <> line),
  )
  use node <- result.try(parse_node(raw_node, label: "node"))

  parse_edges(raw_edges, from: node)
}

fn parse_edges(
  raw_edges: String,
  from node: Int,
) -> snag.Result(List(#(Int, Int))) {
  raw_edges
  |> string.split(on: ",")
  |> list.try_map(with: parse_node(_, label: "edge"))
  |> result.map(list.flat_map(_, fn(edge) { [#(node, edge), #(edge, node)] }))
}

fn parse_node(raw: String, label label: String) -> snag.Result(Int) {
  raw
  |> string.trim
  |> int.parse
  |> snag.replace_error("invalid " <> label <> ": " <> raw)
}

fn build_graph(pairs: List(List(#(Int, Int)))) -> Graph {
  pairs
  |> list.flatten
  |> list.group(by: pair.first)
  |> dict.map_values(with: fn(_, edges) { list.map(edges, pair.second) })
}

fn bfs(from start: Int, in graph: Graph) -> Distances {
  let initial = dict.from_list([#(start, 0)])
  bfs_loop([start], distance: 0, distances: initial, graph:)
}

fn bfs_loop(
  current: List(Int),
  distance distance: Int,
  distances distances: Distances,
  graph graph: Graph,
) -> Distances {
  use <- bool.guard(when: list.is_empty(current), return: distances)

  let next_distance = distance + 1
  let #(next_distances, next) =
    list.fold(over: current, from: #(distances, []), with: fn(state, node) {
      expand_node(state, node:, next_distance:, graph:)
    })

  bfs_loop(next, distance: next_distance, distances: next_distances, graph:)
}

fn expand_node(
  state: #(Distances, List(Int)),
  node node: Int,
  next_distance next_distance: Int,
  graph graph: Graph,
) -> #(Distances, List(Int)) {
  let neighbors =
    dict.get(graph, node)
    |> result.unwrap([])

  list.fold(over: neighbors, from: state, with: fn(acc, neighbor) {
    let #(distances, next) = acc
    case dict.has_key(distances, neighbor) {
      True -> acc
      False -> #(dict.insert(distances, neighbor, next_distance), [
        neighbor,
        ..next
      ])
    }
  })
}

pub fn grid_from_graph(graph: Graph) -> Result(Grid, Nil) {
  let corners =
    graph
    |> dict.filter(keeping: fn(_, edges) { list.length(edges) == 2 })
    |> dict.keys

  use first_corner <- result.try(list.first(corners))
  let first = bfs(from: first_corner, in: graph)
  use first_opposite <- result.try(farthest_node(from: first))
  use second_corner <- result.try(
    list.find(corners, fn(corner) {
      corner != first_corner && corner != first_opposite
    }),
  )
  let second = bfs(from: second_corner, in: graph)

  dict.get(first, second_corner)
  |> result.map(fn(side_length) { Grid(first:, second:, length: side_length) })
}

fn farthest_node(from distances: Distances) -> Result(Int, Nil) {
  distances
  |> dict.to_list
  |> list.max(with: fn(left, right) { int.compare(left.1, right.1) })
  |> result.map(pair.first)
}

fn local_point(grid: Grid, for node: Int) -> Result(Point, Nil) {
  use first_distance <- result.try(dict.get(grid.first, node))
  result.map(dict.get(grid.second, node), fn(second_distance) {
    Point(
      x: { first_distance + grid.length - second_distance } / 2,
      y: { first_distance + second_distance - grid.length } / 2,
    )
  })
}

fn translate(point: Point, by delta: Point) -> Point {
  Point(x: point.x + delta.x, y: point.y + delta.y)
}

fn symmetries() -> List(fn(Point) -> Point) {
  [
    fn(point: Point) { Point(x: point.x, y: point.y) },
    fn(point: Point) { Point(x: -point.x, y: point.y) },
    fn(point: Point) { Point(x: point.x, y: -point.y) },
    fn(point: Point) { Point(x: -point.x, y: -point.y) },
    fn(point: Point) { Point(x: point.y, y: point.x) },
    fn(point: Point) { Point(x: -point.y, y: point.x) },
    fn(point: Point) { Point(x: point.y, y: -point.x) },
    fn(point: Point) { Point(x: -point.y, y: -point.x) },
  ]
}

fn align(
  anchors: List(#(Point, Point)),
  target target: Point,
  with transform: fn(Point) -> Point,
) -> Result(Point, Nil) {
  case anchors {
    [] -> Error(Nil)
    [#(first_source, first_destination), ..rest] -> {
      let origin = transform(first_source)
      let delta =
        Point(
          x: first_destination.x - origin.x,
          y: first_destination.y - origin.y,
        )
      let matches =
        list.all(rest, fn(pair) {
          let #(source, destination) = pair
          source |> transform |> translate(by: delta) == destination
        })
      case matches {
        True -> Ok(target |> transform |> translate(by: delta))
        False -> Error(Nil)
      }
    }
  }
}

fn map_anchors(
  anchors: List(Anchor),
  in grid: Grid,
) -> Result(List(#(Point, Point)), Nil) {
  list.try_map(anchors, with: fn(anchor) {
    local_point(grid, for: anchor.node)
    |> result.map(fn(local) { #(local, anchor.point) })
  })
}

pub fn locate(
  in grid: Grid,
  anchors anchors: List(Anchor),
  target target: Int,
) -> Result(Point, Nil) {
  use mapped_anchors <- result.try(map_anchors(anchors, in: grid))
  use target_local <- result.try(local_point(grid, for: target))

  symmetries()
  |> list.find_map(with: align(mapped_anchors, target: target_local, with: _))
}

pub fn part1(grid: Grid) -> Result(Int, Nil) {
  grid.first
  |> dict.to_list
  |> list.find(one_that: fn(entry) {
    let #(node, distance) = entry
    distance == grid.length && dict.get(grid.second, node) == Ok(grid.length)
  })
  |> result.map(pair.first)
}

pub fn part2(grid: Grid) -> Result(String, Nil) {
  locate(
    in: grid,
    anchors: [
      Anchor(node: 1, point: Point(x: 47, y: 30)),
      Anchor(node: 2, point: Point(x: 29, y: 59)),
      Anchor(node: 3, point: Point(x: 56, y: 35)),
    ],
    target: 2026,
  )
  |> result.map(fn(point) {
    int.to_string(point.x) <> "," <> int.to_string(point.y)
  })
}
