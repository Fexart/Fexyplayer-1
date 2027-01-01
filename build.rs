fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/app_icon.ico");
        res.set("ProductName", "Fex Music Player");
        res.set("FileDescription", "Minimal Native Rust Music Player");
        res.set("CompanyName", "Fex");
        res.set("OriginalFilename", "Fex Music Player.exe");
        if let Err(err) = res.compile() {
            println!("cargo:warning=Could not embed Windows icon resource: {err}");
        }
    }
}
