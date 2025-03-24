use std::ffi::CStr;
use std::os::raw::c_char;

#[link(name = "hello")]
extern "C" {
    fn hello() -> *const c_char;
}

pub fn hello1() {
    let result = unsafe {
        hello()
    };
    let c_str = unsafe { CStr::from_ptr(result) };
    let string = c_str.to_str().expect("Error translating SQIP from library");
    println!("{}", string);
}


fn main() {
    println!("Hello, world!");
    hello1();
}
