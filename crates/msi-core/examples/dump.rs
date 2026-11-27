fn main() -> msi_core::Result<()> {
    let scan = msi_core::scan_devices()?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "version": msi_core::version(),
            "elevated": msi_core::platform::is_elevated(),
            "windows": msi_core::platform::windows_description(),
            "skipped_no_interrupt_key": scan.skipped_no_interrupt_key,
            "skipped_problem": scan.skipped_problem,
            "warnings": scan.warnings,
            "devices": scan.devices,
        }))
        .expect("serialize scan")
    );
    Ok(())
}
