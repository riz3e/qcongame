use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{self, ClearType},
};
use std::io::{stdout, Write};

fn main() -> std::io::Result<()> {
    let mut stdout = stdout_setup();
    let (width, height) = terminal::size()?;
    let (width, height) = (width as i32, height as i32);

    loop {
        draw_circle(&mut stdout, width, height)?;
        stdout.flush()?;

        if event::poll(std::time::Duration::from_millis(16))? && let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    break;
                }
                if key.code == KeyCode::Esc {
                    break;
                }
            }
        }
    

    terminal::disable_raw_mode()?;
    execute!(stdout, cursor::Show)?;
    println!("\r\nBye!");
    Ok(())
}

fn draw_circle(stdout: &mut std::io::Stdout, width: i32, height: i32) -> std::io::Result<()> {
    let cx = width as f64 / 2.0;
    let cy = height as f64 / 2.0;
    let r = width.min(height) as f64 * 0.80;

    // ASCII gradient from dense to sparse
    let gradient = ['@', '%', '#', '*', '+', '=', '-', ':', '.', ' '];

    execute!(stdout, cursor::MoveTo(0, 0))?;

    for y in 0..height {
        for x in 0..width {
            let dx = x as f64 - cx;
            let dy = (y as f64 - cy) * 2.2;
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

fn stdout_setup() -> std::io::Stdout {
    std::panic::set_hook(Box::new(|info| {
        let _ = terminal::disable_raw_mode();
        eprintln!("{info}");
    }));

    if let Err(e) = terminal::enable_raw_mode() {
        eprintln!("Error: Failed to enable raw mode: {e}");
        eprintln!("This program requires a terminal to run.");
        std::process::exit(1);
    }
    let mut stdout = stdout();
    execute!(
        stdout,
        terminal::Clear(ClearType::All),
        cursor::MoveTo(0, 0),
        cursor::Hide
    )
    .unwrap();
    stdout
}
