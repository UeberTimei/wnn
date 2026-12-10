use wnn_fileops::OpError;
use wnn_text::decimal;

pub fn summarize(verb: &str, results: &[Result<(), OpError>]) -> String {
    let succeeded = results.iter().filter(|result| result.is_ok()).count();
    let tally = [verb, " ", &count(succeeded), "/", &count(results.len())].concat();
    match results.iter().find_map(|result| result.as_ref().err()) {
        None => tally,
        Some(error) => [&tally, ": ", &error.message()].concat(),
    }
}

fn count(value: usize) -> String {
    decimal(value as u64)
}
