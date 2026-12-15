//! otium-settings: control phone settings for phone sudo. See readme.md.

mod plan;

use std::io::Write;
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let steps = match plan::plan(&args) {
        Ok(steps) => steps,
        Err(refusal) => {
            eprintln!("otium-settings: {refusal}");
            return ExitCode::from(2);
        }
    };
    let mut stdout = std::io::stdout();
    for step in steps {
        // Reason: argv straight to execve (no shell), and an empty env so the caller can't steer cmd (LD_PRELOAD etc.)
        match Command::new(plan::CMD)
            .args(&step.args)
            .env_clear()
            .output()
        {
            Ok(output) if output.status.success() => {
                if step.show
                    && (stdout.write_all(&output.stdout).is_err() || stdout.flush().is_err())
                {
                    eprintln!("otium-settings: could not write output");
                    return ExitCode::FAILURE;
                }
            }
            Ok(output) => {
                eprintln!(
                    "otium-settings: {} {} failed: {}",
                    plan::CMD,
                    step.args.join(" "),
                    output.status
                );
                let stderr = String::from_utf8_lossy(&output.stderr);
                if !stderr.is_empty() {
                    eprint!("{stderr}");
                }
                return ExitCode::FAILURE;
            }
            Err(error) => {
                eprintln!(
                    "otium-settings: {} {} failed: {error}",
                    plan::CMD,
                    step.args.join(" ")
                );
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
