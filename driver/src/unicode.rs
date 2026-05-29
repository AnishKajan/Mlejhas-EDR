#![no_std]

use wdk_sys::UNICODE_STRING;

/// Convert a UNICODE_STRING to a bounded u16 slice.
///
/// # Safety
/// Caller must ensure `us` points to a valid UNICODE_STRING with a valid Buffer.
pub unsafe fn unicode_string_to_slice(us: &UNICODE_STRING) -> &[u16] {
    if us.Buffer.is_null() || us.Length == 0 {
        return &[];
    }

    // Safe: bounds-checked slice — the class of access that caused Channel File 291 if unchecked
    let len_chars = (us.Length as usize) / core::mem::size_of::<u16>();
    let max_chars = (us.MaximumLength as usize) / core::mem::size_of::<u16>();
    let actual_len = len_chars.min(max_chars);

    core::slice::from_raw_parts(us.Buffer, actual_len)
}

/// Copy a u16 slice into a fixed-size buffer, returning number of chars copied.
pub fn copy_to_fixed_buffer(src: &[u16], dst: &mut [u16]) -> u16 {
    let copy_len = src.len().min(dst.len());
    dst[..copy_len].copy_from_slice(&src[..copy_len]);
    copy_len as u16
}
