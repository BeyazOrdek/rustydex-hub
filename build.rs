fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Rustydex Hub");
        res.set("FileDescription", "Launcher and updater for Rustydex apps");
        let _ = res.compile();
    }
}
