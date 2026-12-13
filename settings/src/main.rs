//! otium-settings: common phone settings in one call, for phone sudo. `otium-settings <name> <value>`; see readme.md.

mod plan;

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
    for step in steps {
        // Reason: argv straight to execve (no shell), and an empty env so the caller can't steer cmd (LD_PRELOAD etc.)
        match Command::new(plan::CMD).args(&step).env_clear().status() {
            Ok(status) if status.success() => {}
            outcome => {
                eprintln!(
                    "otium-settings: {} {} failed: {outcome:?}",
                    plan::CMD,
                    step.join(" ")
                );
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
