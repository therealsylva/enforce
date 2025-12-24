use clap::Parser;
use chrono::{Local, NaiveTime, Timelike};
use sysinfo::{System, Signal};
use std::process;
use std::thread;
use std::time::Duration as StdDuration;
use std::env;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(long, short)]
    exe: String,

    #[arg(long, short)]
    start: String,

    #[arg(long, short)]
    end: String,

    #[arg(long)]
    non_sensitive: bool,

    #[arg(long, hide = true)]
    daemon: bool,
}

fn main() {
    let args = Args::parse();

    if !args.daemon {
        match spawn_daemon() {
            Ok(_) => {
                println!("✅ Task started. The enforcement is now running in the background.");
            }
            Err(e) => {
                eprintln!("❌ Error: Failed to start background process.");
                eprintln!("   Reason: {}", e);
                process::exit(1);
            }
        }
    } else {
        run_enforcer(args);
    }
}

fn spawn_daemon() -> Result<(), String> {
    let current_exe = env::current_exe().map_err(|e| format!("Could not find executable path: {}", e))?;
    let mut args: Vec<String> = env::args().collect();
    args.push("--daemon".to_string());

    #[cfg(unix)]
    {
        let mut cmd = process::Command::new(&current_exe);
        cmd.args(&args[1..])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());

        match cmd.spawn() {
            Ok(_) => Ok(()),
            Err(e) => Err(format!("Failed to spawn unix process: {}", e)),
        }
    }

    #[cfg(windows)]
    {
        use winapi::um::winbase::{CREATE_NO_WINDOW, DETACHED_PROCESS};
        use std::os::windows::process::CommandExt;

        let mut cmd = process::Command::new(&current_exe);
        cmd.args(&args[1..]);
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW);

        match cmd.spawn() {
            Ok(_) => Ok(()),
            Err(e) => Err(format!("Failed to spawn Windows process: {}", e)),
        }
    }
}

fn run_enforcer(args: Args) {
    let start_time = NaiveTime::parse_from_str(&args.start, "%H:%M")
        .expect("Invalid start time format. Use HH:MM.");
    let end_time = NaiveTime::parse_from_str(&args.end, "%H:%M")
        .expect("Invalid end time format. Use HH:MM.");

    let target_exe = if args.non_sensitive {
        args.exe.to_lowercase()
    } else {
        args.exe.clone()
    };

    let mut sys = System::new();

    loop {
        let now = Local::now().time();

        let time_window_is_over = if start_time <= end_time {
            now > end_time
        } else {
            now > end_time && now.hour() < start_time.hour()
        };

        if time_window_is_over {
            break;
        }

        let is_in_window = if start_time <= end_time {
            now >= start_time && now < end_time
        } else {
            now >= start_time || now < end_time
        };

        if is_in_window {
            sys.refresh_processes();

            for (pid, process) in sys.processes() {
                let process_name = if args.non_sensitive {
                    process.name().to_lowercase()
                } else {
                    process.name().to_string()
                };

                if process_name.contains(&target_exe) {
                    println!("[{}] Found target process '{}' (PID: {}). Terminating.", now.format("%H:%M:%S"), process.name(), pid.as_u32());
                    if process.kill_with(Signal::Kill).unwrap_or(false) {
                        println!("[{}] Successfully terminated.", now.format("%H:%M:%S"));
                    } else {
                        eprintln!("[{}] Failed to terminate process {}.", now.format("%H:%M:%S"), pid.as_u32());
                    }
                }
            }
        }

        thread::sleep(StdDuration::from_secs(10));
    }
}