import argv
import gleam/io
import gleam/result
import gleam/string
import simplifile
import snag

pub fn read_input() -> snag.Result(String) {
  case argv.load().arguments {
    [path, ..] ->
      simplifile.read(path)
      |> result.map(string.trim_end)
      |> result.map_error(fn(err) {
        err
        |> simplifile.describe_error
        |> snag.new
        |> snag.layer("reading input file " <> path)
      })
    [] -> snag.error("missing input file path")
  }
}

pub fn run(solution: fn(String) -> snag.Result(Nil)) -> Nil {
  let outcome = {
    use data <- result.try(read_input())
    solution(data)
  }

  case outcome {
    Ok(Nil) -> Nil
    Error(err) -> {
      io.println_error(snag.pretty_print(err))
      halt(1)
    }
  }
}

@external(erlang, "erlang", "halt")
fn halt(status: Int) -> Nil
