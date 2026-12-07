//! Effect trait + built-in effect implementations.
//!
//! Each effect renders `text` into a sequence of [`Frame`]s given a
//! [`TermSize`]. Implementations are deterministic (seeded), matching
//! upstream's approach of generating frames then playing them back.

use crate::frame::{Frame, TermSize};

/// A text effect: name + frame generator.
pub trait Effect: Send + Sync {
    /// Effect name (CLI argument).
    fn name(&self) -> &'static str;

    /// One-line description.
    fn description(&self) -> &'static str;

    /// Number of frames this effect produces for `text`.
    fn frame_count(&self, text: &str, size: TermSize) -> usize;

    /// Render frame `i` of the animation.
    fn render(&self, text: &str, size: TermSize, frame: usize) -> Frame;
}

/// Convenience: a closure-backed effect.
pub struct FnEffect<F>
where
    F: Fn(&str, TermSize, usize) -> Frame + Send + Sync,
{
    name: &'static str,
    desc: &'static str,
    frames: usize,
    render_fn: F,
}

impl<F> FnEffect<F>
where
    F: Fn(&str, TermSize, usize) -> Frame + Send + Sync,
{
    /// New fn-backed effect with fixed frame count.
    pub fn new(name: &'static str, desc: &'static str, frames: usize, render_fn: F) -> Self {
        Self {
            name,
            desc,
            frames,
            render_fn,
        }
    }
}

impl<F> Effect for FnEffect<F>
where
    F: Fn(&str, TermSize, usize) -> Frame + Send + Sync,
{
    fn name(&self) -> &'static str {
        self.name
    }
    fn description(&self) -> &'static str {
        self.desc
    }
    fn frame_count(&self, _text: &str, _size: TermSize) -> usize {
        self.frames
    }
    fn render(&self, text: &str, size: TermSize, frame: usize) -> Frame {
        (self.render_fn)(text, size, frame)
    }
}

/// Typewriter effect: text appears character-by-character.
pub struct Typewriter;
impl Effect for Typewriter {
    fn name(&self) -> &'static str {
        "typewriter"
    }
    fn description(&self) -> &'static str {
        "Type text character by character"
    }
    fn frame_count(&self, text: &str, _size: TermSize) -> usize {
        text.chars().count() + 1
    }
    fn render(&self, text: &str, _size: TermSize, frame: usize) -> Frame {
        let shown: String = text.chars().take(frame).collect();
        Frame { rows: vec![shown] }
    }
}

/// Fade-in effect: characters brighten progressively (ASCII ramp).
pub struct FadeIn;
impl Effect for FadeIn {
    fn name(&self) -> &'static str {
        "fadein"
    }
    fn description(&self) -> &'static str {
        "Fade text in"
    }
    fn frame_count(&self, _text: &str, _size: TermSize) -> usize {
        10
    }
    fn render(&self, text: &str, size: TermSize, frame: usize) -> Frame {
        let ramp = [' ', '.', ':', '-', '=', '+', '*', '#', '@', '█'];
        let ch = ramp[(frame * ramp.len() / 10).min(ramp.len() - 1)];
        let mut f = Frame::blank(size);
        for (i, c) in text.chars().enumerate() {
            if i < size.cols && !c.is_whitespace() {
                f.set(i, 0, if frame >= 9 { c } else { ch });
            }
        }
        f
    }
}

/// Matrix rain effect: falling characters in columns.
pub struct MatrixRain;
impl Effect for MatrixRain {
    fn name(&self) -> &'static str {
        "matrix"
    }
    fn description(&self) -> &'static str {
        "Matrix-style falling characters"
    }
    fn frame_count(&self, _text: &str, _size: TermSize) -> usize {
        60
    }
    fn render(&self, text: &str, size: TermSize, frame: usize) -> Frame {
        const GLYPHS: &[char] = &['0', '1', 'x', 'X', '<', '>', '=', '+', '*', '#', '@', ' '];
        let mut f = Frame::blank(size);
        // Seeded pseudo-random per column.
        for x in 0..size.cols {
            let speed = 1 + (x * 7 + frame) % 3;
            let head = (frame * speed + x * 13) % (size.rows + 10);
            for y in 0..size.rows {
                let d = if head >= y { head - y } else { usize::MAX };
                if d < 8 {
                    let idx = (x * 31 + y * 17 + frame * 13) % GLYPHS.len();
                    let ch = if d == 0 {
                        GLYPHS[idx % (GLYPHS.len() - 1)]
                    } else {
                        GLYPHS[idx]
                    };
                    f.set(x, y, ch);
                }
            }
        }
        // Overlay input text at top.
        for (i, c) in text.chars().take(size.cols).enumerate() {
            f.set(i, 0, c);
        }
        f
    }
}

/// Beams effect: horizontal light beams sweep across.
pub struct Beams;
impl Effect for Beams {
    fn name(&self) -> &'static str {
        "beams"
    }
    fn description(&self) -> &'static str {
        "Sweeping light beams"
    }
    fn frame_count(&self, _text: &str, size: TermSize) -> usize {
        size.cols * 2 + 20
    }
    fn render(&self, text: &str, size: TermSize, frame: usize) -> Frame {
        let mut f = Frame::blank(size);
        let period = size.cols + 20;
        let pos = frame % period;
        for x in 0..size.cols {
            let d = (pos as isize - x as isize).unsigned_abs() as usize;
            if d < 3 {
                let ch = if d == 0 {
                    '#'
                } else if d == 1 {
                    '+'
                } else {
                    '.'
                };
                for y in 0..size.rows.min(3) {
                    f.set(x, y, ch);
                }
            }
        }
        for (i, c) in text.chars().take(size.cols).enumerate() {
            f.set(i, size.rows.saturating_sub(2), c);
        }
        f
    }
}

/// Binary-path effect: text revealed through random binary noise.
pub struct BinaryPath;
impl Effect for BinaryPath {
    fn name(&self) -> &'static str {
        "binarypath"
    }
    fn description(&self) -> &'static str {
        "Text revealed through binary noise"
    }
    fn frame_count(&self, text: &str, _size: TermSize) -> usize {
        text.len() * 3 + 10
    }
    fn render(&self, text: &str, size: TermSize, frame: usize) -> Frame {
        let mut f = Frame::blank(size);
        let chars: Vec<char> = text.chars().collect();
        // Reveal rate: ~1 char per 3 frames.
        let revealed = frame / 3;
        for (i, &c) in chars.iter().take(size.cols).enumerate() {
            if i < revealed {
                f.set(i, 0, c);
            } else {
                // Noise around the reveal frontier.
                let noise = if (i * 31 + frame * 17) % 4 == 0 {
                    '1'
                } else {
                    '0'
                };
                f.set(i, 0, noise);
            }
        }
        f
    }
}

/// Snow effect: falling snowflake characters.
pub struct Snow;
impl Effect for Snow {
    fn name(&self) -> &'static str {
        "snow"
    }
    fn description(&self) -> &'static str {
        "Falling snow"
    }
    fn frame_count(&self, _text: &str, _size: TermSize) -> usize {
        80
    }
    fn render(&self, text: &str, size: TermSize, frame: usize) -> Frame {
        const FLAKES: &[char] = &['*', '+', '.', '❄'];
        let mut f = Frame::blank(size);
        for x in 0..size.cols {
            let speed = 1 + (x * 11) % 3;
            let y = (frame * speed + x * 7) % size.rows;
            let sway = ((frame + x) % 5) as isize - 2;
            let fx = (x as isize + sway).max(0) as usize;
            if fx < size.cols {
                let idx = (x * 13 + frame) % FLAKES.len();
                f.set(fx, y, FLAKES[idx]);
            }
        }
        for (i, c) in text.chars().take(size.cols).enumerate() {
            f.set(i, size.rows / 2, c);
        }
        f
    }
}

/// All built-in effects.
pub fn builtin_effects() -> Vec<Box<dyn Effect>> {
    vec![
        Box::new(Typewriter),
        Box::new(FadeIn),
        Box::new(MatrixRain),
        Box::new(Beams),
        Box::new(BinaryPath),
        Box::new(Snow),
    ]
}
