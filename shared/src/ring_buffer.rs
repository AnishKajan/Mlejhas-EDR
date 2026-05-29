#![cfg_attr(feature = "kernel", no_std)]

use core::sync::atomic::{AtomicU32, Ordering};

use crate::events::TelemetryEvent;

const RING_BUFFER_CAPACITY: usize = 4096;

#[repr(C)]
pub struct RingBuffer {
    write_index: AtomicU32,
    read_index: AtomicU32,
    entries: [RingEntry; RING_BUFFER_CAPACITY],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RingEntry {
    occupied: u32,
    event: TelemetryEvent,
}

impl RingBuffer {
    /// Push event into ring buffer. Returns false if buffer full (never panics).
    pub fn push(&self, event: &TelemetryEvent) -> bool {
        let write = self.write_index.load(Ordering::Acquire);
        let read = self.read_index.load(Ordering::Acquire);

        let next_write = write.saturating_add(1) % RING_BUFFER_CAPACITY as u32;
        if next_write == read {
            return false; // Buffer full — drop event rather than panic
        }

        // Safe: write_index always < RING_BUFFER_CAPACITY due to modulo above
        let slot = unsafe {
            &*(&self.entries[write as usize] as *const RingEntry as *mut RingEntry)
        };

        unsafe {
            let slot_mut = &mut *(slot as *const RingEntry as *mut RingEntry);
            slot_mut.event = *event;
            core::sync::atomic::fence(Ordering::Release);
            slot_mut.occupied = 1;
        }

        self.write_index.store(next_write, Ordering::Release);
        true
    }

    /// Pop event from ring buffer. Returns None if empty (never panics).
    pub fn pop(&self) -> Option<TelemetryEvent> {
        let read = self.read_index.load(Ordering::Acquire);
        let write = self.write_index.load(Ordering::Acquire);

        if read == write {
            return None; // Buffer empty
        }

        // Safe: read_index always < RING_BUFFER_CAPACITY due to modulo below
        let slot = unsafe {
            &*(&self.entries[read as usize] as *const RingEntry as *mut RingEntry)
        };

        if unsafe { (*slot).occupied } == 0 {
            return None;
        }

        let event = unsafe { (*slot).event };

        unsafe {
            let slot_mut = &mut *(slot as *const RingEntry as *mut RingEntry);
            slot_mut.occupied = 0;
        }

        let next_read = read.saturating_add(1) % RING_BUFFER_CAPACITY as u32;
        self.read_index.store(next_read, Ordering::Release);

        Some(event)
    }

    pub fn is_empty(&self) -> bool {
        self.read_index.load(Ordering::Acquire) == self.write_index.load(Ordering::Acquire)
    }

    pub fn len(&self) -> u32 {
        let write = self.write_index.load(Ordering::Acquire);
        let read = self.read_index.load(Ordering::Acquire);
        if write >= read {
            write.saturating_sub(read)
        } else {
            (RING_BUFFER_CAPACITY as u32).saturating_sub(read).saturating_add(write)
        }
    }
}
