//! CLI handling — `ttfx <effect> [text] [--frames N]`.

use crate::effect::Effect;
use crate::frame::TermSize;
use crate::{find_effect, TtfxError};

/// Parsed CLI arguments.
#[derive(Debug, Clone)]
pub struct Args {
    /// Effect name.
    pub effect: String,
    /// Text to animate.
    pub text: String,
    /// Optional frame limit.
    pub max_frames: Option<usize>,
    /// Terminal size.
    pub size: TermSize,
}

/// Parse CLI args: `ttfx <effect> [text...] [--frames N] [--cols C --rows R]`.
pub fn parse_args(args: &[String]) -> Result<Args, TtfxError> {
    if args.is_empty() {
        return Err(TtfxError::InvalidArgs("usage: ttfx <effect> [text]".into()));
    }
    let effect = args[0].clone();
    let mut text_parts = Vec::new();
    let mut max_frames = None;
    let mut size = TermSize::default();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--frames" => {
                i += 1;
                max_frames = args.get(i).and_then(|s| s.parse().ok());
            }
            "--cols" => {
                i += 1;
                if let Some(n) = args.get(i).and_then(|s| s.parse().ok()) {
                    size.cols = n;
                }
            }
            "--rows" => {
                i += 1;
                if let Some(n) = args.get(i).and_then(|s| s.parse().ok()) {
                    size.rows = n;
                }
            }
            s => text_parts.push(s.to_string()),
        }
        i += 1;
    }
    Ok(Args {
        effect,
        text: text_parts.join(" "),
        max_frames,
        size,
    })
}

/// Render all frames for an effect invocation (testable without a TTY).
pub fn render_all(effect: &dyn Effect, args: &Args) -> Vec<crate::frame::Frame> {
    let text = if args.text.is_empty() {
        "Hello"
    } else {
        &args.text
    };
    let total = effect.frame_count(text, args.size);
    let n = args.max_frames.unwrap_or(total).min(total);
    (0..n).map(|i| effect.render(text, args.size, i)).collect()
}

/// List all available effects.
pub fn list_effects() -> String {
    let mut out = String::new();
    for e in crate::all_effects() {
        out.push_str(&format!("{:<12} {}\n", e.name(), e.description()));
    }
    out
}

/// Run the CLI: find effect, render frames to stdout.
pub fn run(args: &[String]) -> Result<String, TtfxError> {
    if args.first().map(|s| s.as_str()) == Some("--list") || args.is_empty() {
        return Ok(list_effects());
    }
    let parsed = parse_args(args)?;
    let effect = find_effect(&parsed.effect)?;
    let frames = render_all(effect.as_ref(), &parsed);
    let mut out = String::new();
    for f in &frames {
        for row in &f.rows {
            out.push_str(row);
            out.push('\n');
        }
        out.push_str("\x1b[2J\x1b[H"); // clear screen between frames
    }
    Ok(out)
}
