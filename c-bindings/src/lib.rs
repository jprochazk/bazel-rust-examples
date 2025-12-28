use std::ffi::{CStr, CString};
use std::os::raw::c_char;

#[unsafe(no_mangle)]
pub extern "C" fn evaluate(input: *const c_char, result: *mut f64, error: *mut *mut c_char) -> bool {
    let input_str = unsafe {
        if input.is_null() {
            return false;
        }
        match CStr::from_ptr(input).to_str() {
            Ok(s) => s,
            Err(_) => return false,
        }
    };

    match parse::parse(input_str) {
        Ok(expr) => {
            unsafe { *result = eval::eval(&expr) };
            true
        }
        Err(e) => {
            if !error.is_null() {
                if let Ok(c_error) = CString::new(e) {
                    unsafe { *error = c_error.into_raw() };
                }
            }
            false
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn free_error(error: *mut c_char) {
    if !error.is_null() {
        unsafe {
            let _ = CString::from_raw(error);
        }
    }
}
