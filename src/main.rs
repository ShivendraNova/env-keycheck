#![forbid(unsafe_code)]
use std::{env, io::Read, path::Path, process::ExitCode};
fn read(path: &Path) -> Result<String, String> {
    let mut s = String::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(4194305).read_to_string(&mut s))
        .map_err(|_| "Cannot read UTF-8 file")?;
    if s.len() > 4194304 {
        return Err("File exceeds 4 MiB".into());
    }
    Ok(s)
}
fn main() -> ExitCode {
    match run() {
        Ok(true) => {
            println!("Check passed");
            ExitCode::SUCCESS
        }
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

use std::collections::BTreeSet;
fn keys(s: &str) -> Result<BTreeSet<&str>, String> {
    let mut out = BTreeSet::new();
    for (i, line) in s.lines().enumerate() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let key = l
            .strip_prefix("export ")
            .unwrap_or(l)
            .split_once('=')
            .map_or("", |p| p.0.trim());
        if key.is_empty()
            || !key
                .bytes()
                .enumerate()
                .all(|(j, b)| b == b'_' || b.is_ascii_alphabetic() || j > 0 && b.is_ascii_digit())
            || !out.insert(key)
        {
            return Err(format!("Invalid or duplicate key on line {}", i + 1));
        }
    }
    Ok(out)
}
fn run() -> Result<bool, String> {
    let a: Vec<_> = env::args_os().collect();
    let [_, template, local] = a.as_slice() else {
        return Err("Usage: env-keycheck TEMPLATE LOCAL".into());
    };
    let x = read(Path::new(template))?;
    let y = read(Path::new(local))?;
    let expected = keys(&x).map_err(|e| format!("Template: {e}"))?;
    let actual = keys(&y).map_err(|e| format!("Local: {e}"))?;
    for k in expected.difference(&actual) {
        println!("Missing {k}")
    }
    for k in actual.difference(&expected) {
        println!("Extra {k}")
    }
    Ok(expected == actual)
}
#[test]
fn values() {
    assert_eq!(keys("export A=x=y\n# hi"), keys("A="))
}
#[test]
fn duplicates() {
    assert!(keys("A=1\nA=2").is_err())
}
#[test]
fn malformed() {
    assert!(keys("1X=y").is_err())
}
