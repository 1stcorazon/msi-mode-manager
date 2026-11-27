## Summary

Describe the change and why it is needed.

## Type of change

- [ ] Bug fix
- [ ] New feature
- [ ] Documentation
- [ ] Refactor
- [ ] Build/CI

## Checklist

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace --locked`
- [ ] Tested on Windows 10 or 11 x64
- [ ] No new network, telemetry, installer, service, or persistent AppData behavior
- [ ] Registry writes still go through the validated core and create a backup first
- [ ] Documentation updated if behavior changed
- [ ] Screenshot included for UI changes

## Registry safety

If this changes anything under `HKLM\SYSTEM\CurrentControlSet\Enum`, describe:

- what key/value is touched
- how the device instance is validated
- how backup/restore behaves
- how it was tested without risking a boot-critical device
