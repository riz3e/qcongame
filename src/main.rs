use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{self, ClearType},
};
use std::io::{stdout, Write};

fn main() {
    let mut stdout = stdout_setup();
    let width = 53;
    let height = 213;

    for _ in 0..width * height {
        print!("@");
    }
    stdout.flush().unwrap();

       
    ctrl_c_loop();   

}

fn ctrl_c_loop() {
    loop {
        if event::poll(std::time::Duration::from_millis(100)).unwrap() && let Event::Key(key) = event::read().unwrap() && key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            break;
        }
    }
    terminal::disable_raw_mode().unwrap();
    println!("\r\nBye!");
}

fn stdout_setup() -> std::io::Stdout {
    std::panic::set_hook(Box::new(|info| {
        terminal::disable_raw_mode().unwrap();
        eprintln!("{info}"); 
    }   
    )
    );

    terminal::enable_raw_mode().unwrap();

    let mut stdout = stdout();
    execute!(
        stdout,
        terminal::Clear(ClearType::All),
        cursor::MoveTo(0, 0)
    )
    .unwrap();
    
    stdout
}
