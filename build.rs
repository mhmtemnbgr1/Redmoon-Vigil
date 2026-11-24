//! Windows'ta exe dosyasına oyun simgesini ve ürün bilgisini gömer.

fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icon.ico");
        res.set("ProductName", "Redmoon Vigil");
        res.set("FileDescription", "Redmoon Vigil");
        if let Err(e) = res.compile() {
            // Simge eklenemezse derleme yine de devam etsin
            println!("cargo:warning=Exe simgesi eklenemedi: {e}");
        }
    }
}
