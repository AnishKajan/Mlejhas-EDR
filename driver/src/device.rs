#![no_std]

use wdk::println;
use wdk_macros::call_unsafe_wdf_function_binding;
use wdk_sys::{
    NTSTATUS, STATUS_SUCCESS,
    PWDFDEVICE_INIT, WDFDEVICE, WDFDRIVER,
};

pub unsafe extern "C" fn evt_device_add(
    _driver: WDFDRIVER,
    device_init: PWDFDEVICE_INIT,
) -> NTSTATUS {
    println!("[Mlejhas] EvtDeviceAdd called");

    let mut device: WDFDEVICE = core::ptr::null_mut();

    let status = call_unsafe_wdf_function_binding!(
        WdfDeviceCreate,
        &mut (device_init as *mut _) as *mut *mut _,
        core::ptr::null_mut(), // object attributes
        &mut device
    );

    if status != STATUS_SUCCESS {
        println!("[Mlejhas] WdfDeviceCreate failed: {:#x}", status);
        return status;
    }

    println!("[Mlejhas] Device created successfully");
    STATUS_SUCCESS
}
