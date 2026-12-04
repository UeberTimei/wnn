#[derive(Default)]
struct Splitter {
    words: Vec<String>,
    current: String,
    quoted: bool,
    started: bool,
}

impl Splitter {
    fn feed(mut self, symbol: char) -> Self {
        match symbol {
            '"' => {
                self.quoted = !self.quoted;
                self.started = true;
            }
            space if space.is_whitespace() && !self.quoted => self.finish_word(),
            other => {
                self.current.push(other);
                self.started = true;
            }
        }
        self
    }

    fn finish_word(&mut self) {
        if self.started {
            self.words.push(std::mem::take(&mut self.current));
            self.started = false;
        }
    }

    fn into_words(mut self) -> Vec<String> {
        self.finish_word();
        self.words
    }
}

/// Splits a command line on whitespace, honouring double quotes.
pub fn split_command(line: &str) -> Option<(String, Vec<String>)> {
    let mut words = line
        .chars()
        .fold(Splitter::default(), Splitter::feed)
        .into_words()
        .into_iter();
    let program = words.next()?;
    Some((program, words.collect()))
}
