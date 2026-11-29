use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=data/routing.ron");
    println!("cargo:rerun-if-changed=data/tools.ron");
    println!("cargo:rerun-if-changed=data/routing.bin");
    println!("cargo:rerun-if-changed=data/tools.bin");
    println!("cargo:rerun-if-changed=scripts/data/generate-data.sh");

    let status = Command::new("bash")
        .arg("scripts/data/generate-data.sh")
        .status()
        .expect("failed to execute the data generation script");

    assert!(status.success(), "data generation failed: {status}");
}
