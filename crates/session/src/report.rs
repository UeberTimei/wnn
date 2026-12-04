use wnn_fileops::OpError;

pub fn summarize<T>(verb: &str, results: &[Result<T, OpError>]) -> String {
    let total = results.len();
    let first_error = results.iter().find_map(|result| result.as_ref().err());
    let failed = results.iter().filter(|result| result.is_err()).count();
    match first_error {
        None => format!("{verb} {total} {}", noun(total)),
        Some(error) => format!("{verb} {}/{total}: {error}", total - failed),
    }
}

fn noun(count: usize) -> &'static str {
    if count == 1 {
        "item"
    } else {
        "items"
    }
}
