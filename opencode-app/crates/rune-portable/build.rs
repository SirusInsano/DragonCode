fn main() {
    println!("cargo:rerun-if-env-changed=RUNE_PORTABLE_PAYLOAD");
    println!("cargo:rerun-if-env-changed=RUNE_PORTABLE_VERSION");
    #[cfg(windows)]
    {
        let icon = "../../rune/apps/desktop/assets/icon.ico";
        println!("cargo:rerun-if-changed={icon}");
        let mut res = winresource::WindowsResource::new();
        res.set_icon(icon).set("ProductName", "DragonCode").set("FileDescription", "DragonCode");
        if let Err(e) = res.compile() {
            panic!("could not embed the icon: {e}");
        }
    }
}
