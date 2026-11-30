#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "support/pl2303_usbfs_artifact.rs"]
mod pl2303_usbfs_artifact;

use std::{env, error::Error, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    match run(env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("LCE PL2303GT artifact inspection failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: impl IntoIterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let input = parse_args(arguments)?;
    let artifact = pl2303_usbfs_artifact::read_and_verify_artifact_file(&input)?;
    println!("{}", artifact.format_inspection_report());
    Ok(())
}

fn parse_args(arguments: impl IntoIterator<Item = String>) -> Result<PathBuf, Box<dyn Error>> {
    let mut input = None;
    let mut it = arguments.into_iter();
    while let Some(argument) = it.next() {
        match argument.as_str() {
            "--input" => {
                if input.is_some() {
                    return Err("duplicate argument \"--input\"".into());
                }
                let value = it.next().ok_or("missing value for --input")?;
                if value.is_empty() {
                    return Err("--input must not be empty".into());
                }
                input = Some(PathBuf::from(value));
            }
            _ => return Err(format!("unsupported argument {argument:?}").into()),
        }
    }
    input.ok_or_else(|| "missing --input <artifact-path>".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspector_cli_requires_single_non_empty_input() {
        assert_eq!(
            parse_args(["--input".into(), "/tmp/artifact.json".into()]).unwrap(),
            PathBuf::from("/tmp/artifact.json")
        );
        assert!(parse_args(Vec::<String>::new()).is_err());
        assert!(parse_args(["--input".into()]).is_err());
        assert!(parse_args(["--input".into(), String::new()]).is_err());
        assert!(
            parse_args([
                "--input".into(),
                "/tmp/a.json".into(),
                "--input".into(),
                "/tmp/b.json".into(),
            ])
            .is_err()
        );
        assert!(parse_args(["--usb-node".into(), "/dev/bus/usb/001/002".into()]).is_err());
    }
}
