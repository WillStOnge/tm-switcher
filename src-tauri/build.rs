fn main() {
    let _ = dotenvy::dotenv();
    for key in [
        "TM_SWITCHER_VEX_TM_CLIENT_ID",
        "TM_SWITCHER_VEX_TM_CLIENT_SECRET",
        "TM_SWITCHER_VEX_TM_EXPIRATION_DATE",
    ] {
        println!("cargo:rerun-if-env-changed={key}");
        if let Ok(v) = std::env::var(key) {
            println!("cargo:rustc-env={key}={v}");
        }
    }
    println!("cargo:rerun-if-changed=.env");

    tauri_build::build()
}
