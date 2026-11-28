use std::collections::HashSet;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{null_mut, read_unaligned};

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    ALLOC_LOG_CONF, BOOT_LOG_CONF, CM_Free_Log_Conf_Handle, CM_Free_Res_Des_Handle,
    CM_Get_DevNode_Status, CM_Get_First_Log_Conf, CM_Get_Next_Res_Des, CM_Get_Res_Des_Data,
    CM_Get_Res_Des_Data_Size, CR_SUCCESS, DN_HAS_PROBLEM, FORCED_LOG_CONF, HDEVINFO, IRQ_DES_32,
    IRQ_DES_64, ResType_IRQ, SP_DEVINFO_DATA, SetupDiCreateDeviceInfoList,
    SetupDiDestroyDeviceInfoList, SetupDiGetDevicePropertyW, SetupDiOpenDeviceInfoW,
};
use windows_sys::Win32::Devices::Properties::{
    DEVPROP_TYPE_STRING, DEVPROP_TYPE_UINT32, DEVPROPTYPE,
};
use windows_sys::Win32::Foundation::{DEVPROPKEY, HWND};
use winreg::RegKey;
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY};

use crate::model::{Device, DeviceInfo, ScanResult};
use crate::props;
use crate::registry;
use crate::{Error, Result};

struct DeviceInfoSet(HDEVINFO);

impl Drop for DeviceInfoSet {
    fn drop(&mut self) {
        unsafe {
            SetupDiDestroyDeviceInfoList(self.0);
        }
    }
}

pub fn scan_devices() -> Result<ScanResult> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let pci = hklm.open_subkey_with_flags(
        format!("{}\\PCI", registry::ENUM_ROOT),
        KEY_READ | KEY_WOW64_64KEY,
    )?;

    let raw_set = unsafe { SetupDiCreateDeviceInfoList(std::ptr::null(), null_mut()) };
    if raw_set == -1 {
        return Err(Error::SetupApi(
            "SetupDiCreateDeviceInfoList failed".to_string(),
        ));
    }
    let set = DeviceInfoSet(raw_set);

    let mut result = ScanResult::default();
    let mut warnings = Vec::new();
    let mut seen = HashSet::new();

    for hardware_id in pci.enum_keys().flatten() {
        let Ok(hardware_key) = pci.open_subkey(&hardware_id) else {
            continue;
        };

        for instance in hardware_key.enum_keys().flatten() {
            let Ok(device_key) = hardware_key.open_subkey(&instance) else {
                continue;
            };
            let Ok(device_parameters) = device_key.open_subkey("Device Parameters") else {
                result.skipped_no_interrupt_key += 1;
                continue;
            };
            let Ok(interrupt_management) = device_parameters.open_subkey("Interrupt Management")
            else {
                result.skipped_no_interrupt_key += 1;
                continue;
            };

            let instance_id = format!("PCI\\{hardware_id}\\{instance}");
            if !seen.insert(instance_id.clone()) {
                continue;
            }

            match read_device(
                set.0,
                &instance_id,
                &device_key,
                &interrupt_management,
                &mut warnings,
            ) {
                Ok(Some(device)) => result.devices.push(device),
                Ok(None) => result.skipped_problem += 1,
                Err(error) => {
                    if warnings.len() < 20 {
                        warnings.push(format!("{instance_id}: {error}"));
                    }
                }
            }
        }
    }

    result
        .devices
        .sort_by_key(|device| device.info.name.to_ascii_lowercase());
    if warnings.len() > 20 {
        warnings.truncate(20);
        warnings.push("Additional scan warnings omitted.".into());
    }
    result.warnings = warnings;
    Ok(result)
}

fn read_device(
    set: HDEVINFO,
    instance_id: &str,
    device_key: &RegKey,
    interrupt_management: &RegKey,
    warnings: &mut Vec<String>,
) -> Result<Option<Device>> {
    let wide = to_wide(instance_id);
    let mut devinfo = SP_DEVINFO_DATA {
        cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
        ..Default::default()
    };

    let opened = unsafe {
        SetupDiOpenDeviceInfoW(
            set,
            wide.as_ptr(),
            null_mut::<c_void>() as HWND,
            0,
            &mut devinfo,
        )
    };
    if opened == 0 {
        warnings.push(format!(
            "{instance_id}: SetupDiOpenDeviceInfoW failed ({})",
            std::io::Error::last_os_error()
        ));
        return Ok(None);
    }

    let mut status = 0u32;
    let mut problem = 0u32;
    let status_result =
        unsafe { CM_Get_DevNode_Status(&mut status, &mut problem, devinfo.DevInst, 0) };
    if status_result != CR_SUCCESS {
        warnings.push(format!(
            "{instance_id}: CM_Get_DevNode_Status failed (0x{status_result:X})"
        ));
        return Ok(None);
    }
    if status & DN_HAS_PROBLEM != 0 {
        return Ok(None);
    }

    let snapshot = registry::snapshot_from_interrupt_key(interrupt_management)?;
    let fallback_name = device_key
        .get_value::<String, _>("DeviceDesc")
        .ok()
        .filter(|value| !value.trim().is_empty());
    let mut device_class = device_key.get_value::<String, _>("Class").ok();

    let mut pnp_properties = Vec::new();
    let mut pci_properties = Vec::new();

    let setup_name = get_string(set, &devinfo, &props::DEVPKEY_NAME);
    let name = setup_name
        .clone()
        .or(fallback_name)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| instance_id.to_string());

    pnp_properties.push(("Display name".into(), name.clone()));
    if device_class.is_none() {
        device_class = get_string(set, &devinfo, &props::DEVPKEY_DEVICE_CLASS);
    }
    if let Some(class) = device_class.as_ref().filter(|value| !value.is_empty()) {
        pnp_properties.push(("Device class".into(), class.clone()));
    }
    add_string_prop(
        set,
        &devinfo,
        &props::DEVPKEY_DEVICE_MANUFACTURER,
        "Manufacturer",
        &mut pnp_properties,
    );
    add_string_prop(
        set,
        &devinfo,
        &props::DEVPKEY_DEVICE_LOCATION_INFO,
        "Location",
        &mut pnp_properties,
    );
    add_string_prop(
        set,
        &devinfo,
        &props::DEVPKEY_DEVICE_INSTANCE_ID,
        "Instance ID",
        &mut pnp_properties,
    );
    add_string_prop(
        set,
        &devinfo,
        &props::DEVPKEY_DEVICE_PDO_NAME,
        "PDO name",
        &mut pnp_properties,
    );
    add_string_prop(
        set,
        &devinfo,
        &props::DEVPKEY_DEVICE_DRIVER_VERSION,
        "Driver version",
        &mut pnp_properties,
    );
    add_string_prop(
        set,
        &devinfo,
        &props::DEVPKEY_DEVICE_DRIVER_INF_PATH,
        "Driver INF path",
        &mut pnp_properties,
    );
    add_string_prop(
        set,
        &devinfo,
        &props::DEVPKEY_DEVICE_DRIVER_PROVIDER,
        "Driver provider",
        &mut pnp_properties,
    );
    if let Some(rank) = get_u32(set, &devinfo, &props::DEVPKEY_DEVICE_DRIVER_RANK) {
        pnp_properties.push(("Driver rank".into(), rank.to_string()));
    }
    if let Some(device_type) = get_u32(set, &devinfo, &props::DEVPKEY_PCI_DEVICE_TYPE) {
        pci_properties.push((
            "PCI device type".into(),
            props::format_pci_type(device_type),
        ));
    }
    if let Some(speed) = get_u32(set, &devinfo, &props::DEVPKEY_PCI_MAX_SPEED) {
        pci_properties.push(("PCIe max speed".into(), props::format_link_speed(speed)));
    }
    if let Some(lanes) = get_u32(set, &devinfo, &props::DEVPKEY_PCI_MAX_LANES) {
        pci_properties.push(("PCIe max lanes".into(), lanes.to_string()));
    }

    let supported_modes = get_u32(set, &devinfo, &props::DEVPKEY_PCI_INTERRUPT_MODES).unwrap_or(0);
    pci_properties.push((
        "Interrupt modes".into(),
        props::format_interrupt_modes(supported_modes),
    ));

    let max_limit = get_u32(set, &devinfo, &props::DEVPKEY_PCI_MAX_MSI_LIMIT);
    if let Some(max_limit) = max_limit {
        pci_properties.push(("Max MSI limit".into(), max_limit.to_string()));
    }

    let irq = collect_irqs(devinfo.DevInst);

    Ok(Some(Device {
        info: DeviceInfo {
            instance_id: instance_id.to_string(),
            registry_path: registry::registry_path(instance_id),
            name,
            irq_text: props::format_irq(&irq),
            irq,
            supported_modes,
            max_limit,
            device_class,
            pnp_properties,
            pci_properties,
        },
        original: snapshot.settings(),
        current: snapshot.settings(),
        snapshot,
    }))
}

fn add_string_prop(
    set: HDEVINFO,
    devinfo: &SP_DEVINFO_DATA,
    key: &DEVPROPKEY,
    label: &str,
    target: &mut Vec<(String, String)>,
) {
    if let Some(value) = get_string(set, devinfo, key)
        && !value.trim().is_empty()
    {
        target.push((label.to_string(), value));
    }
}

fn get_string(set: HDEVINFO, devinfo: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> Option<String> {
    let (property_type, buffer) = get_property(set, devinfo, key)?;
    if property_type != DEVPROP_TYPE_STRING || buffer.len() < 2 {
        return None;
    }

    let mut words = Vec::with_capacity(buffer.len() / 2);
    for chunk in buffer.as_chunks::<2>().0 {
        words.push(u16::from_ne_bytes(*chunk));
    }
    let end = words
        .iter()
        .position(|value| *value == 0)
        .unwrap_or(words.len());
    Some(String::from_utf16_lossy(&words[..end]))
}

fn get_u32(set: HDEVINFO, devinfo: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> Option<u32> {
    let (property_type, buffer) = get_property(set, devinfo, key)?;
    if property_type != DEVPROP_TYPE_UINT32 || buffer.len() < 4 {
        return None;
    }
    Some(u32::from_ne_bytes([
        buffer[0], buffer[1], buffer[2], buffer[3],
    ]))
}

fn get_property(
    set: HDEVINFO,
    devinfo: &SP_DEVINFO_DATA,
    key: &DEVPROPKEY,
) -> Option<(DEVPROPTYPE, Vec<u8>)> {
    unsafe {
        let mut property_type: DEVPROPTYPE = 0;
        let mut required = 0u32;
        let _ = SetupDiGetDevicePropertyW(
            set,
            devinfo,
            key,
            &mut property_type,
            null_mut(),
            0,
            &mut required,
            0,
        );
        if required == 0 {
            return None;
        }

        let mut buffer = vec![0u8; required as usize];
        let ok = SetupDiGetDevicePropertyW(
            set,
            devinfo,
            key,
            &mut property_type,
            buffer.as_mut_ptr(),
            required,
            &mut required,
            0,
        );
        if ok == 0 {
            return None;
        }

        buffer.truncate(required as usize);
        Some((property_type, buffer))
    }
}

fn collect_irqs(dev_inst: u32) -> Vec<i32> {
    let mut log_conf = 0usize;
    let mut found = false;
    for flag in [ALLOC_LOG_CONF, FORCED_LOG_CONF, BOOT_LOG_CONF] {
        if unsafe { CM_Get_First_Log_Conf(&mut log_conf, dev_inst, flag) } == CR_SUCCESS {
            found = true;
            break;
        }
    }
    if !found {
        return Vec::new();
    }

    let mut irqs = Vec::new();
    let mut current = log_conf;
    let mut have_resource = false;

    loop {
        let mut next = 0usize;
        let result = unsafe { CM_Get_Next_Res_Des(&mut next, current, ResType_IRQ, null_mut(), 0) };
        if result != CR_SUCCESS {
            break;
        }

        if have_resource {
            unsafe {
                CM_Free_Res_Des_Handle(current);
            }
        }
        current = next;
        have_resource = true;

        let mut size = 0u32;
        if unsafe { CM_Get_Res_Des_Data_Size(&mut size, current, 0) } != CR_SUCCESS || size == 0 {
            continue;
        }

        let mut buffer = vec![0u8; size as usize];
        let result =
            unsafe { CM_Get_Res_Des_Data(current, buffer.as_mut_ptr() as *mut c_void, size, 0) };
        if result != CR_SUCCESS {
            continue;
        }

        let allocated = unsafe {
            if cfg!(target_pointer_width = "64") {
                if buffer.len() < size_of::<IRQ_DES_64>() {
                    continue;
                }
                read_unaligned(buffer.as_ptr() as *const IRQ_DES_64).IRQD_Alloc_Num as i32
            } else {
                if buffer.len() < size_of::<IRQ_DES_32>() {
                    continue;
                }
                read_unaligned(buffer.as_ptr() as *const IRQ_DES_32).IRQD_Alloc_Num as i32
            }
        };
        irqs.push(allocated);
    }

    if have_resource {
        unsafe {
            CM_Free_Res_Des_Handle(current);
        }
    }
    unsafe {
        CM_Free_Log_Conf_Handle(log_conf);
    }

    irqs
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
