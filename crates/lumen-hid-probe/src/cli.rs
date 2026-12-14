use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CliArgs {
    pub output: Option<PathBuf>,
    pub json_only: bool,
    pub verbose: bool,
    pub version: bool,
    pub help: bool,
    pub no_pause: bool,
}

pub fn parse_args<I>(args: I) -> Result<CliArgs, String>
where
    I: IntoIterator<Item = String>,
{
    let mut parsed = CliArgs::default();
    let mut iter = args.into_iter().skip(1);

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-o" | "--output" => {
                let path = iter
                    .next()
                    .ok_or_else(|| "Missing path after --output".to_string())?;
                parsed.output = Some(PathBuf::from(path));
            }
            "--json" => {
                parsed.json_only = true;
                parsed.no_pause = true;
            }
            "-v" | "--verbose" => parsed.verbose = true,
            "-V" | "--version" => parsed.version = true,
            "-h" | "--help" => parsed.help = true,
            "--no-pause" => parsed.no_pause = true,
            other => return Err(format!("Unknown argument: {other}")),
        }
    }

    Ok(parsed)
}

pub fn help_text() -> &'static str {
    "lumen-hid-probe — Passive Windows HID Hardware Discovery Tool\n\n\
     USAGE:\n    lumen-hid-probe.exe [OPTIONS]\n\n\
     OPTIONS:\n    -o, --output <path>   Write JSON report to a custom file path\n    \
     --json                Print JSON report to stdout (implies --no-pause)\n    \
     -v, --verbose         Show all HID devices and capability details\n    \
     --no-pause            Exit immediately without waiting for Enter\n    \
     -V, --version         Print version information\n    \
     -h, --help            Print this help message\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_flags() {
        let args = parse_args([
            "lumen-hid-probe.exe".into(),
            "--output".into(),
            "out.json".into(),
            "--verbose".into(),
            "--no-pause".into(),
        ])
        .unwrap();
        assert_eq!(args.output, Some(PathBuf::from("out.json")));
        assert!(args.verbose);
        assert!(args.no_pause);
        assert!(!args.json_only);
    }

    #[test]
    fn rejects_missing_output_path() {
        assert!(parse_args(["lumen-hid-probe.exe".into(), "--output".into()]).is_err());
    }
}
