fn main() {
    println!("cargo:rerun-if-changed=../../target/desktop/web");
    println!("cargo:rerun-if-changed=../../target/desktop/icon.png");
    println!("cargo:rerun-if-changed=../../target/desktop/icon.ico");
    println!("cargo:rerun-if-changed=../../target/desktop/gtk-messages.json");
    tauri_build::build();
}
