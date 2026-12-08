use wnn_text::char_width;

use super::style::Style;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub symbol: char,
    pub style: Style,
}

pub const CONTINUATION: char = '\0';

const BLANK: Cell = Cell {
    symbol: ' ',
    style: Style::PLAIN,
};

/// A grid of styled cells that views draw into before it is sent to the console.
pub struct Frame {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    cursor: Option<(usize, usize)>,
}

impl Frame {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![BLANK; width * height],
            cursor: None,
        }
    }

    pub fn cursor(&self) -> Option<(usize, usize)> {
        self.cursor
    }

    pub fn show_cursor_at(&mut self, x: usize, y: usize) {
        self.cursor = Some((x, y));
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn same_size(&self, other: &Frame) -> bool {
        self.width == other.width && self.height == other.height
    }

    /// Writes `text` from column `x` of row `y`, clipped to the frame; returns the next free column.
    pub fn put(&mut self, x: usize, y: usize, text: &str, style: Style) -> usize {
        if y >= self.height {
            return x;
        }
        let row = y * self.width;
        let mut column = x;
        for symbol in text.chars().filter(|&symbol| char_width(symbol) > 0) {
            let span = char_width(symbol);
            if column + span > self.width {
                break;
            }
            self.cells[row + column] = Cell { symbol, style };
            (1..span).for_each(|offset| {
                self.cells[row + column + offset] = Cell {
                    symbol: CONTINUATION,
                    style,
                };
            });
            column += span;
        }
        column
    }

    pub fn clear(&mut self, x: usize, y: usize, width: usize, height: usize) {
        let blank = " ".repeat(width);
        (y..y + height).for_each(|row| {
            self.put(x, row, &blank, Style::PLAIN);
        });
    }

    pub fn rows(&self) -> impl Iterator<Item = &[Cell]> {
        self.cells.chunks(self.width.max(1))
    }
}
