fn main() {
    println!("cargo:rerun-if-changed=../../target/desktop/web");
    println!("cargo:rerun-if-changed=../../target/desktop/icon.png");
    println!("cargo:rerun-if-changed=../../target/desktop/icon.ico");
    tauri_build::build();
}
