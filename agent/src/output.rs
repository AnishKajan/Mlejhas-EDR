use shared::events::{TelemetryEvent, EventType};
use tracing::info;

pub struct JsonOutput;

impl JsonOutput {
    pub fn new() -> Self {
        Self
    }

    pub fn emit(&mut self, event: &TelemetryEvent) {
        let event_name = match event.event_type {
            EventType::ProcessCreate => "process_create",
            EventType::ProcessTerminate => "process_terminate",
            EventType::ThreadCreate => "thread_create",
            EventType::ThreadTerminate => "thread_terminate",
            EventType::ImageLoad => "image_load",
            EventType::RegistrySetValue => "registry_set_value",
            EventType::RegistryDeleteValue => "registry_delete_value",
        };

        info!(
            event = event_name,
            pid = event.process_id,
            tid = event.thread_id,
            timestamp = event.timestamp,
            "telemetry"
        );
    }
}
