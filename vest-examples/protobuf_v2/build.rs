use std::env;

fn main() {
    println!("cargo:rerun-if-changed=src/expr.proto");
    prost_build::compile_protos(&["src/expr.proto"], &["src/"]).unwrap();
}
