//! Frame model — one rendered screen of an effect.

/// Terminal size in character cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TermSize {
    /// Columns.
    pub cols: usize,
    /// Rows.
    pub rows: usize,
}

impl Default for TermSize {
    fn default() -> Self {
        Self { cols: 80, rows: 24 }
    }
}

/// A single animation frame: rows of characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Row strings (each `cols` wide after padding).
    pub rows: Vec<String>,
}

impl Frame {
    /// Blank frame of given size.
    pub fn blank(size: TermSize) -> Self {
        Self {
            rows: vec![" ".repeat(size.cols); size.rows],
        }
    }

    /// Set a cell (bounds-checked).
    pub fn set(&mut self, x: usize, y: usize, ch: char) {
        if y < self.rows.len() {
            let row = &mut self.rows[y];
            if x < row.len() {
                // Safe: char boundaries preserved since we only write ASCII.
                let mut chars: Vec<char> = row.chars().collect();
                if x < chars.len() {
                    chars[x] = ch;
                    *row = chars.into_iter().collect();
                }
            }
        }
    }

    /// Get a cell.
    pub fn get(&self, x: usize, y: usize) -> Option<char> {
        self.rows.get(y)?.chars().nth(x)
    }

    /// Whether frame is entirely blank.
    pub fn is_blank(&self) -> bool {
        self.rows.iter().all(|r| r.trim().is_empty())
    }
}
