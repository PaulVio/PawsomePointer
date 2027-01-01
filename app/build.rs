//! What only the window with the settings needs of Windows is loaded when it is used, so that the pet stays as light as it was.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    for dll in ["winhttp.dll", "bcrypt.dll"] { println!("cargo:rustc-link-arg-bins=/DELAYLOAD:{dll}"); }
    println!("cargo:rustc-link-arg-bins=delayimp.lib");
}
