//! Vloží do Windows `.exe` ikonu aplikace a informace o verzi.
//!
//! Na ostatních systémech nedělá nic. Rozhoduje cílový systém
//! (`CARGO_CFG_TARGET_OS`), ne hostitel, takže funguje i cross-kompilace.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico")
        .set("ProductName", "Lepík")
        .set("FileDescription", "Lepík – Sticky Notes")
        .set("CompanyName", "Lepík")
        .set("LegalCopyright", "Lepík")
        .set("OriginalFilename", "lepik.exe")
        .set_language(0x0405); // čeština

    if let Err(err) = res.compile() {
        // Chybějící resource compiler (rc.exe / windres) nesmí shodit build —
        // aplikace bude fungovat, jen bez ikony v Průzkumníku.
        println!("cargo:warning=Nepodařilo se vložit ikonu do .exe: {err}");
    }
}
