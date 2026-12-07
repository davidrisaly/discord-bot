use std::{error::Error, process::Command};

fn main() -> Result<(), Box<dyn Error>> {
    let res = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()?
        .stdout;
    println!("cargo::rustc-env=COMMIT={}", String::from_utf8(res)?.trim());

    Ok(())
}
