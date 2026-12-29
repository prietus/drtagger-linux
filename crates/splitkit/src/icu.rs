//! ICU transliteration through the system library (the Mac app uses
//! Foundation's `applyingTransform`, which is ICU too). build.rs links it
//! and names the functions with the installed version's suffix.

#![allow(non_snake_case)]

#[repr(C)]
pub struct Transliterator {
    _private: [u8; 0],
}

/// ICU's UParseError (U_PARSE_CONTEXT_LEN = 16).
#[repr(C)]
pub struct ParseError {
    line: i32,
    offset: i32,
    pre_context: [u16; 16],
    post_context: [u16; 16],
}

include!(concat!(env!("OUT_DIR"), "/icu_functions.rs"));

const UTRANS_FORWARD: i32 = 0;
const U_BUFFER_OVERFLOW_ERROR: i32 = 15;

/// `s` through the transliterator `id` ("Any-Latin", …), or None when ICU
/// does not know the id or fails.
pub fn transliterate(id: &str, s: &str) -> Option<String> {
    let id16: Vec<u16> = id.encode_utf16().collect();
    let mut status = 0;
    let mut parse = ParseError { line: 0, offset: 0, pre_context: [0; 16], post_context: [0; 16] };
    // SAFETY: the pointers and lengths describe live buffers; the
    // transliterator is closed below on every path.
    let trans = unsafe {
        utrans_openU(id16.as_ptr(), id16.len() as i32, UTRANS_FORWARD, std::ptr::null(), 0, &mut parse, &mut status)
    };
    if trans.is_null() || status > 0 {
        if !trans.is_null() {
            unsafe { utrans_close(trans) };
        }
        return None;
    }
    let source: Vec<u16> = s.encode_utf16().collect();
    let mut capacity = (source.len() * 4).max(64);
    let result = loop {
        let mut buffer = source.clone();
        buffer.resize(capacity, 0);
        let mut length = source.len() as i32;
        let mut limit = length;
        let mut status = 0;
        // SAFETY: `buffer` holds `capacity` units, the first `length` the text.
        unsafe {
            utrans_transUChars(trans, buffer.as_mut_ptr(), &mut length, capacity as i32, 0, &mut limit, &mut status)
        };
        if status == U_BUFFER_OVERFLOW_ERROR && length as usize > capacity {
            capacity = length as usize + 16;
            continue;
        }
        if status > 0 {
            break None;
        }
        buffer.truncate(length as usize);
        break Some(String::from_utf16_lossy(&buffer));
    };
    unsafe { utrans_close(trans) };
    result
}

#[cfg(test)]
mod tests {
    #[test]
    fn transliterates_and_grows_the_buffer() {
        assert_eq!(super::transliterate("Any-Latin", "Кино").as_deref(), Some("Kino"));
        let long = "日本".repeat(200);
        let out = super::transliterate("Any-Latin", &long).unwrap();
        assert!(out.len() > long.chars().count() * 2, "{out}");
        assert_eq!(super::transliterate("No-Such-Transform", "x"), None);
    }
}
