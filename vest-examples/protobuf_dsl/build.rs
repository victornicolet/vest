use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    // Generate Vest parser from .vest file
    println!("cargo:rerun-if-changed=src/protobuf_expr.vest");

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR environment variable not set");
    let out_path = PathBuf::from(&out_dir).join("protobuf_expr.rs");

    let status = Command::new("vest")
        .arg("src/protobuf_expr.vest")
        .arg("--output")
        .arg(&out_path)
        .status()
        .expect("Failed to execute vest command");

    if !status.success() {
        panic!("vest command failed with status: {}", status);
    }

    let content = fs::read_to_string(&out_path).expect("Failed to read generated file");
    let modified_content = content
        .replace("#![allow(warnings)]", "#[allow(warnings)]")
        .replace("#![allow(unused)]", "#[allow(unused)]");
    fs::write(&out_path, modified_content).expect("Failed to write modified file");

    // Generate prost types from .proto file
    println!("cargo:rerun-if-changed=src/expr.proto");
    prost_build::compile_protos(&["src/expr.proto"], &["src/"]).unwrap();
}
