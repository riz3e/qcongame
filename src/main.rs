use crossterm::{
    cursor, execute,
    terminal::{self, ClearType},
};
use std::io::{stdout, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

fn main() {
    std::panic::set_hook(Box::new(|info| {
        terminal::disable_raw_mode().unwrap();
        eprintln!("{info}");
    }));

    terminal::enable_raw_mode().unwrap();

    let mut stdout = stdout();
    execute!(
        stdout,
        terminal::Clear(ClearType::All),
        cursor::MoveTo(0, 0)
    )
    .unwrap();

    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .unwrap();

    let width = 53;
    let height = 213;

    for _ in 0..width * height {
        print!("@");
    }
    stdout.flush().unwrap();

    while running.load(Ordering::SeqCst) {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    terminal::disable_raw_mode().unwrap();
    println!("\r\nBye!");
}
