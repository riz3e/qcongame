use crossterm::{cursor, execute};

use std::io::Write;

pub fn draw_circle(stdout: &mut std::io::Stdout, width: i32, height: i32) -> std::io::Result<()> {
    let cx = width as f64 / 2.0;
    let cy = height as f64 / 2.0;
    let r = width.min(height) as f64 * 0.80;

    // ASCII gradient from dense to sparse
    let gradient = ['$', '#', '&', '=', '+', '-', ':', '.', ' '];

    execute!(stdout, cursor::MoveTo(0, 0))?;

    for y in 0..height {
        for x in 0..width {
            let dx = x as f64 - cx;
            let dy = (y as f64 - cy) * 2.2; // multipied to character size ratio
            let dist = (dx * dx + dy * dy).sqrt();

            let ch = if dist <= r {
                // Calculate normalized distance (0.0 at center, 1.0 at edge)
                let ratio = dist / r;
                // Map ratio to gradient index
                let index = (ratio * gradient.len() as f64).floor() as usize;
                // Clamp to valid range
                let index = index.min(gradient.len() - 1);
                gradient[index].to_string()
            } else {
                " ".to_string()
            };
            write!(stdout, "{}", ch)?;
        }
        if y < height - 1 {
            write!(stdout, "\r\n")?;
        }
    }
    Ok(())
}
