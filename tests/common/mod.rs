#![allow(dead_code)] // Each test file uses a part of this.


use serde_json::Value;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

pub struct Run {
    pub code: i32,
    pub out: String,
    pub err: String,
}

pub fn project(files: &[(&str, &str)]) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in files {
        let path = dir.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    dir
}

pub fn run(cwd: &Path, args: &[&str]) -> Run {
    let o = Command::new(env!("CARGO_BIN_EXE_apple-design-lint")).current_dir(cwd).args(args).output().unwrap();
    Run {
        code: o.status.code().unwrap(),
        out: String::from_utf8(o.stdout).unwrap(),
        err: String::from_utf8(o.stderr).unwrap(),
    }
}

pub fn json(cwd: &Path, args: &[&str]) -> Value {
    let r = run(cwd, &[&["--format", "json"], args].concat());
    serde_json::from_str(&r.out).unwrap_or_else(|e| panic!("not JSON ({e}): {}{}", r.out, r.err))
}
