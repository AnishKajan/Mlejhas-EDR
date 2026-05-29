#![cfg_attr(feature = "kernel", no_std)]

#[repr(C)]
#[derive(Clone, Copy)]
pub enum EventType {
    ProcessCreate = 1,
    ProcessTerminate = 2,
    ThreadCreate = 3,
    ThreadTerminate = 4,
    ImageLoad = 5,
    RegistrySetValue = 6,
    RegistryDeleteValue = 7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TelemetryEvent {
    pub event_type: EventType,
    pub timestamp: u64,
    pub process_id: u32,
    pub thread_id: u32,
    pub payload: EventPayload,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union EventPayload {
    pub process_create: ProcessCreateData,
    pub process_terminate: ProcessTerminateData,
    pub thread_create: ThreadCreateData,
    pub image_load: ImageLoadData,
    pub registry_op: RegistryOpData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessCreateData {
    pub parent_pid: u32,
    pub image_path: [u16; 260],
    pub image_path_len: u16,
    pub command_line: [u16; 512],
    pub command_line_len: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessTerminateData {
    pub exit_code: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadCreateData {
    pub target_pid: u32,
    pub start_address: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImageLoadData {
    pub image_base: u64,
    pub image_size: u64,
    pub image_path: [u16; 260],
    pub image_path_len: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistryOpData {
    pub key_path: [u16; 260],
    pub key_path_len: u16,
    pub value_name: [u16; 128],
    pub value_name_len: u16,
}
