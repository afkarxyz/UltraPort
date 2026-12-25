fn main() {
    println!("cargo:rerun-if-changed=../assets/ultraport.ico");
    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("../assets/ultraport.ico")
            .set("ProductName", "UltraPort")
            .set("FileDescription", "UltraPort");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=Could not embed the UltraPort icon: {error}");
        }
    }
}
