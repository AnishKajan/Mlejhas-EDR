#![no_std]
#![allow(non_snake_case)]

extern crate alloc;

mod callbacks;
mod device;
mod unicode;

use wdk::println;
use wdk_macros::call_unsafe_wdf_function_binding;
use wdk_sys::{
    ntddk::KeQuerySystemTimePrecise,
    DRIVER_OBJECT, NTSTATUS, PCUNICODE_STRING, STATUS_SUCCESS,
    WDFDRIVER,
};

static mut DRIVER_HANDLE: Option<WDFDRIVER> = None;

#[export_name = "DriverEntry"]
pub unsafe extern "system" fn driver_entry(
    driver_object: &mut DRIVER_OBJECT,
    registry_path: PCUNICODE_STRING,
) -> NTSTATUS {
    println!("[Mlejhas] DriverEntry called");

    let mut driver_handle: WDFDRIVER = core::ptr::null_mut();
    let mut driver_config = wdk_sys::WDF_DRIVER_CONFIG {
        Size: core::mem::size_of::<wdk_sys::WDF_DRIVER_CONFIG>() as u32,
        EvtDriverDeviceAdd: Some(device::evt_device_add),
        EvtDriverUnload: Some(evt_driver_unload),
        DriverInitFlags: 0,
        DriverPoolTag: 0,
    };

    let status = call_unsafe_wdf_function_binding!(
        WdfDriverCreate,
        driver_object as *mut DRIVER_OBJECT,
        registry_path,
        core::ptr::null_mut(), // object attributes
        &mut driver_config,
        &mut driver_handle
    );

    if status != STATUS_SUCCESS {
        println!("[Mlejhas] WdfDriverCreate failed: {:#x}", status);
        return status;
    }

    DRIVER_HANDLE = Some(driver_handle);

    let cb_status = callbacks::register_all_callbacks();
    if cb_status != STATUS_SUCCESS {
        println!("[Mlejhas] Callback registration failed: {:#x}", cb_status);
        return cb_status;
    }

    println!("[Mlejhas] Driver loaded successfully");
    STATUS_SUCCESS
}

unsafe extern "C" fn evt_driver_unload(_driver: WDFDRIVER) {
    println!("[Mlejhas] Driver unloading");
    callbacks::unregister_all_callbacks();
    println!("[Mlejhas] Driver unloaded");
}

/// Get current system timestamp as 100-nanosecond intervals since 1601.
pub fn get_timestamp() -> u64 {
    unsafe { KeQuerySystemTimePrecise() as u64 }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn __CxxFrameHandler3() -> i32 {
    0
}
