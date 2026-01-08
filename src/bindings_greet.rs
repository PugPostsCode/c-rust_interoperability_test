/*
	Bindings to the c code.
*/
use std::ffi::{CString, CStr};

// c function
unsafe extern "C" {
	fn c_greet(name: *const i8) -> bool;
}

// more rust friendly way to call the c function
pub unsafe fn greet(name: &str) -> Result<bool, ()> {
	// convert to CStr through CString
	let cstring_name_result = match CString::new(name) {
		Ok(t) => t,
		Err(_) => return Err(())
	};

	let cstr_ptr_name = <&CStr>::from(&cstring_name_result).as_ptr();

	// call c function
	unsafe {
		return Ok(
			c_greet(cstr_ptr_name)
		);
	}
}