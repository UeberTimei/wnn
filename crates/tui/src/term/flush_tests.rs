use super::flush::encode;
use super::frame::Frame;
use super::style::Style;

fn frame_with(first: &str, second: &str) -> Frame {
    let mut frame = Frame::new(6, 2);
    frame.put(0, 0, first, Style::PLAIN);
    frame.put(0, 1, second, Style::PLAIN);
    frame
}

#[test]
fn first_paint_sends_every_row() {
    let text = encode(&frame_with("alpha", "beta"), None);
    assert!(text.contains("alpha") && text.contains("beta"));
}

#[test]
fn identical_frames_send_no_rows() {
    let frame = frame_with("alpha", "beta");
    let text = encode(&frame, Some(&frame_with("alpha", "beta")));
    assert!(!text.contains("alpha") && !text.contains("beta"));
}

#[test]
fn only_changed_rows_are_sent() {
    let text = encode(
        &frame_with("alpha", "gamma"),
        Some(&frame_with("alpha", "beta")),
    );
    assert!(!text.contains("alpha"));
    assert!(text.contains("gamma"));
}

#[test]
fn resized_frames_are_repainted_in_full() {
    let previous = Frame::new(4, 2);
    let text = encode(&frame_with("alpha", "beta"), Some(&previous));
    assert!(text.contains("alpha") && text.contains("beta"));
}
