use std::io::stdin;
use windows::Win32::System::Power::{ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState};

fn set_running(is_runing: &mut bool) {
    if !*is_runing {
        *is_runing = true;
        unsafe { SetThreadExecutionState(ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED | ES_CONTINUOUS); }
    }
}

fn clear_running(is_runing: &mut bool) {
    if *is_runing {
        *is_runing = false;
        unsafe { SetThreadExecutionState(ES_CONTINUOUS); }
    }
}

fn main() {
    let mut is_prog_running: bool = false;
    let mut user_input: String = String::new();

    set_running(&mut is_prog_running);
    
    loop {
        let _ = stdin().read_line(&mut user_input);
        
        match user_input.trim() {
            "r" => {
                println!("resume");
                set_running(&mut is_prog_running);
            },
            "p" => {
                println!("pause");
                clear_running(&mut is_prog_running);
            },
            "q" => {
                println!("quit");
                clear_running(&mut is_prog_running);
                break;
            },
            _ => ()
        }
        
        user_input.clear();
    }
}