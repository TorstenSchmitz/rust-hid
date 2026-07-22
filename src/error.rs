use libc::c_int;
use std::ffi::CStr;
use std::fmt::Display;
use sys::*;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Error {
    Initialized,
    NotFound,
    General(i32),
    Write,
    Read,
    String(String),
}

pub type Result<T> = ::std::result::Result<T, Error>;

impl From<c_int> for Error {
    fn from(value: c_int) -> Error {
        Error::General(value)
    }
}

impl From<&mut hid_device> for Error {
    fn from(value: &mut hid_device) -> Error {
        unsafe {
            Error::String(
                CStr::from_ptr(hid_error(value) as *const _)
                    .to_str()
                    .unwrap()
                    .to_owned(),
            )
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match *self {
            Error::Initialized => "Already initialized.",

            Error::NotFound => "Device not found.",

            Error::General(_) => "General error.",

            Error::Write => "Write error.",

            Error::Read => "Read error.",

            Error::String(ref err) => err,
        })
    }
}
