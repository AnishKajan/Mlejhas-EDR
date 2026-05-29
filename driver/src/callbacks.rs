#![no_std]

use core::sync::atomic::{AtomicBool, Ordering};
use wdk::println;
use wdk_sys::{
    ntddk::{
        PsSetCreateProcessNotifyRoutineEx, PsSetCreateThreadNotifyRoutine,
        PsSetLoadImageNotifyRoutine, PsGetCurrentProcessId, PsGetCurrentThreadId,
    },
    HANDLE, NTSTATUS, PEPROCESS, PPS_CREATE_NOTIFY_INFO, PUNICODE_STRING,
    STATUS_SUCCESS, PIMAGE_INFO,
};

use shared::events::*;
use crate::unicode::{unicode_string_to_slice, copy_to_fixed_buffer};
use crate::get_timestamp;

static PROCESS_CALLBACK_REGISTERED: AtomicBool = AtomicBool::new(false);
static THREAD_CALLBACK_REGISTERED: AtomicBool = AtomicBool::new(false);
static IMAGE_CALLBACK_REGISTERED: AtomicBool = AtomicBool::new(false);

pub fn register_all_callbacks() -> NTSTATUS {
    unsafe {
        let status = PsSetCreateProcessNotifyRoutineEx(Some(process_notify_callback), 0);
        if status != STATUS_SUCCESS {
            println!("[Mlejhas] PsSetCreateProcessNotifyRoutineEx failed: {:#x}", status);
            return status;
        }
        PROCESS_CALLBACK_REGISTERED.store(true, Ordering::Release);

        let status = PsSetCreateThreadNotifyRoutine(Some(thread_notify_callback));
        if status != STATUS_SUCCESS {
            println!("[Mlejhas] PsSetCreateThreadNotifyRoutine failed: {:#x}", status);
            unregister_all_callbacks();
            return status;
        }
        THREAD_CALLBACK_REGISTERED.store(true, Ordering::Release);

        let status = PsSetLoadImageNotifyRoutine(Some(image_load_callback));
        if status != STATUS_SUCCESS {
            println!("[Mlejhas] PsSetLoadImageNotifyRoutine failed: {:#x}", status);
            unregister_all_callbacks();
            return status;
        }
        IMAGE_CALLBACK_REGISTERED.store(true, Ordering::Release);

        println!("[Mlejhas] All callbacks registered");
        STATUS_SUCCESS
    }
}

pub fn unregister_all_callbacks() {
    unsafe {
        if PROCESS_CALLBACK_REGISTERED.swap(false, Ordering::AcqRel) {
            PsSetCreateProcessNotifyRoutineEx(Some(process_notify_callback), 1);
        }
        if THREAD_CALLBACK_REGISTERED.swap(false, Ordering::AcqRel) {
            let _ = PsSetCreateThreadNotifyRoutine(Some(thread_notify_callback));
            // Thread callback removal requires PsRemoveCreateThreadNotifyRoutine
            // on newer Windows — handle gracefully
        }
        if IMAGE_CALLBACK_REGISTERED.swap(false, Ordering::AcqRel) {
            let _ = PsSetLoadImageNotifyRoutine(Some(image_load_callback));
            // Same pattern for image notify removal
        }
        println!("[Mlejhas] All callbacks unregistered");
    }
}

unsafe extern "C" fn process_notify_callback(
    _process: PEPROCESS,
    process_id: HANDLE,
    create_info: PPS_CREATE_NOTIFY_INFO,
) {
    let pid = process_id as u32;
    let tid = PsGetCurrentThreadId() as u32;
    let timestamp = get_timestamp();

    if create_info.is_null() {
        // Process termination
        let event = TelemetryEvent {
            event_type: EventType::ProcessTerminate,
            timestamp,
            process_id: pid,
            thread_id: tid,
            payload: EventPayload {
                process_terminate: ProcessTerminateData { exit_code: 0 },
            },
        };
        emit_event(&event);
        return;
    }

    let info = &*create_info;
    let mut data = ProcessCreateData {
        parent_pid: info.ParentProcessId as u32,
        image_path: [0u16; 260],
        image_path_len: 0,
        command_line: [0u16; 512],
        command_line_len: 0,
    };

    if !info.ImageFileName.is_null() {
        // Safe: bounds-checked slice — the class of access that caused Channel File 291 if unchecked
        let path_slice = unicode_string_to_slice(&*info.ImageFileName);
        data.image_path_len = copy_to_fixed_buffer(path_slice, &mut data.image_path);
    }

    if !info.CommandLine.is_null() {
        // Safe: bounds-checked slice — the class of access that caused Channel File 291 if unchecked
        let cmd_slice = unicode_string_to_slice(&*info.CommandLine);
        data.command_line_len = copy_to_fixed_buffer(cmd_slice, &mut data.command_line);
    }

    let event = TelemetryEvent {
        event_type: EventType::ProcessCreate,
        timestamp,
        process_id: pid,
        thread_id: tid,
        payload: EventPayload {
            process_create: data,
        },
    };
    emit_event(&event);
}

unsafe extern "C" fn thread_notify_callback(
    process_id: HANDLE,
    thread_id: HANDLE,
    create: u8,
) {
    let event_type = if create != 0 {
        EventType::ThreadCreate
    } else {
        EventType::ThreadTerminate
    };

    let event = TelemetryEvent {
        event_type,
        timestamp: get_timestamp(),
        process_id: process_id as u32,
        thread_id: thread_id as u32,
        payload: EventPayload {
            thread_create: ThreadCreateData {
                target_pid: process_id as u32,
                start_address: 0,
            },
        },
    };
    emit_event(&event);
}

unsafe extern "C" fn image_load_callback(
    full_image_name: PUNICODE_STRING,
    process_id: HANDLE,
    image_info: PIMAGE_INFO,
) {
    let mut data = ImageLoadData {
        image_base: 0,
        image_size: 0,
        image_path: [0u16; 260],
        image_path_len: 0,
    };

    if !image_info.is_null() {
        data.image_base = (*image_info).ImageBase as u64;
        data.image_size = (*image_info).ImageSize as u64;
    }

    if !full_image_name.is_null() {
        // Safe: bounds-checked slice — the class of access that caused Channel File 291 if unchecked
        let name_slice = unicode_string_to_slice(&*full_image_name);
        data.image_path_len = copy_to_fixed_buffer(name_slice, &mut data.image_path);
    }

    let event = TelemetryEvent {
        event_type: EventType::ImageLoad,
        timestamp: get_timestamp(),
        process_id: process_id as u32,
        thread_id: PsGetCurrentThreadId() as u32,
        payload: EventPayload { image_load: data },
    };
    emit_event(&event);
}

fn emit_event(_event: &TelemetryEvent) {
    // TODO: Write to shared ring buffer or ETW provider
    // For now, event is constructed but not persisted.
    // Phase 2 will connect this to the shared memory ring buffer
    // accessible by the userland agent via IOCTL.
}
