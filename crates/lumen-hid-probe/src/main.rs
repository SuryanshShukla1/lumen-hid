mod cli;
mod output;
mod report;

use std::process::ExitCode;

use lumen_hid_core::to_pretty_json;

fn main() -> ExitCode {
    let args = match cli::parse_args(std::env::args()) {
        Ok(a) => a,
        Err(err) => {
            eprintln!("Error: {err}\n");
            eprint!("{}", cli::help_text());
            return ExitCode::from(2);
        }
    };

    if args.help {
        print!("{}", cli::help_text());
        return ExitCode::SUCCESS;
    }

    if args.version {
        println!("lumen-hid-probe {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let diag = report::collect_probe_report();

    if args.json_only {
        if let Some(out_path) = args.output {
            if let Err(err) = report::save_probe_report(Some(out_path), &diag) {
                eprintln!("{err}");
                return ExitCode::FAILURE;
            }
        }
        match to_pretty_json(&diag) {
            Ok(json) => println!("{json}"),
            Err(err) => {
                eprintln!("Failed to serialize report: {err}");
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }

    let saved_path = match report::save_probe_report(args.output, &diag) {
        Ok(p) => Some(p),
        Err(err) => {
            eprintln!("Warning: {err}");
            None
        }
    };

    output::print_summary(&diag, args.verbose, saved_path.as_deref());

    if !args.no_pause {
        output::wait_for_enter();
    }

    ExitCode::SUCCESS
}
