mod common;
use common::solve::solve;
use std::process::ExitCode;

fn main() -> ExitCode {
    // let expression = "((1 + 2) * 3) + 4 + 5 / 9 ^ 2 ^ (3 - 1)";
    // let expression = "(1 - 2) / 4";
    let expression = "0 * (1 + 1) / 0";
    match solve(expression) {
        Ok(n) => println!("{}", n),
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
