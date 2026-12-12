fn main() {
    println!("cargo:rerun-if-changed=../desktop/src-tauri/icons/icon.ico");
    println!("cargo:rerun-if-env-changed=PROFILE");
    let exec_level = if std::env::var("PROFILE").as_deref() == Ok("release") {
        "requireAdministrator"
    } else {
        "asInvoker"
    };
    let mut res = tauri_winres::WindowsResource::new();
    res.set_icon("../desktop/src-tauri/icons/icon.ico");
    res.set("ProductName", "X-Pliot Crossbow 安装程序");
    res.set("FileDescription", "X-Pliot Crossbow 安装程序");
    res.set("LegalCopyright", "X-Pliot Crossbow");
    res.set_manifest(&format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="{exec_level}" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>
"#
    ));
    res.compile().expect("compile Windows resources");
}
