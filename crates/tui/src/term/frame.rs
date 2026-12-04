use super::style::Style;

#[derive(Debug, Clone, Copy)]
pub struct Cell {
    pub symbol: char,
    pub style: Style,
}

const BLANK: Cell = Cell {
    symbol: ' ',
    style: Style::PLAIN,
};

/// A grid of styled cells that views draw into before it is sent to the console.
pub struct Frame {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
}

impl Frame {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![BLANK; width * height],
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Writes `text` from column `x` of row `y`, clipped to the frame; returns the next free column.
    pub fn put(&mut self, x: usize, y: usize, text: &str, style: Style) -> usize {
        if y >= self.height {
            return x;
        }
        let row = y * self.width;
        let mut column = x;
        for symbol in text.chars().take(self.width.saturating_sub(x)) {
            self.cells[row + column] = Cell { symbol, style };
            column += 1;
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
