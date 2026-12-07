//! Integration tests for sigmaos-tools-ttfx.

use sigmaos_tools_ttfx::cli::{list_effects, parse_args, render_all};
use sigmaos_tools_ttfx::{find_effect, Frame, TermSize};

#[test]
fn test_list_effects() {
    let l = list_effects();
    assert!(l.contains("matrix"));
    assert!(l.contains("beams"));
}

#[test]
fn test_render_typewriter() {
    let e = find_effect("typewriter").unwrap();
    let args = parse_args(&["typewriter".into(), "hi".into()]).unwrap();
    let frames = render_all(e.as_ref(), &args);
    assert_eq!(frames.len(), 3); // "hi" = 2 chars + 1
    assert_eq!(frames[1].rows[0], "h");
    assert_eq!(frames[2].rows[0], "hi");
}

#[test]
fn test_matrix_frames() {
    let e = find_effect("matrix").unwrap();
    let args = parse_args(&[
        "matrix".into(),
        "test".into(),
        "--frames".into(),
        "5".into(),
    ])
    .unwrap();
    let frames = render_all(e.as_ref(), &args);
    assert_eq!(frames.len(), 5);
    assert!(frames.iter().all(|f| f.rows.len() == args.size.rows));
}

#[test]
fn test_frame_set_get() {
    let mut f = Frame::blank(TermSize { cols: 10, rows: 3 });
    f.set(2, 1, 'x');
    assert_eq!(f.get(2, 1), Some('x'));
    assert_eq!(f.get(0, 0), Some(' '));
}

#[test]
fn test_unknown_effect() {
    assert!(find_effect("bogus").is_err());
}
