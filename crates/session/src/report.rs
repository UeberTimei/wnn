use wnn_fileops::OpError;
use wnn_text::decimal;

pub fn summarize<T>(verb: &str, results: &[Result<T, OpError>]) -> String {
    let total = results.len();
    let first_error = results.iter().find_map(|result| result.as_ref().err());
    let failed = results.iter().filter(|result| result.is_err()).count();
    match first_error {
        None => [verb, " ", &count(total), " ", noun(total)].concat(),
        Some(error) => [
            verb,
            " ",
            &count(total - failed),
            "/",
            &count(total),
            ": ",
            &error.message(),
        ]
        .concat(),
    }
}

fn count(value: usize) -> String {
    decimal(value as u64)
}

fn noun(count: usize) -> &'static str {
    if count == 1 {
        "item"
    } else {
        "items"
    }
}
