fn main() {
    println!("cargo:rerun-if-changed=../../assets/icon.ico");
    let mut resource = winres::WindowsResource::new();
    resource.set_icon("../../assets/icon.ico");
    resource.set("ProductName", "MSI Mode Manager");
    resource.set("FileDescription", "MSI Mode Manager");
    resource.set("CompanyName", "Coraaa");
    resource.set("LegalCopyright", "Copyright (c) 2026 Coraaa");
    resource.set("OriginalFilename", "msi-mode-manager.exe");
    resource.set("FileVersion", env!("CARGO_PKG_VERSION"));
    resource.set("ProductVersion", env!("CARGO_PKG_VERSION"));
    resource.set_manifest(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="1.0.0.0" processorArchitecture="*" name="MSI.Mode.Manager" type="win32"/>
  <description>MSI Mode Manager</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#,
    );
    resource
        .compile()
        .expect("failed to compile Windows resources");
}
