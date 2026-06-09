use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{self, ClearType},
};
use std::io::{stdout, Write};
use consolegame::draw_circle;

fn main() -> std::io::Result<()> {
    let mut stdout = stdout_setup();
    let (width, height) = terminal::size()?;
    let (width, height) = (width as i32, height as i32);

    loop {
        for _i in 0..120 {
            draw_circle(&mut stdout, width, height)?;

        }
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
