//! Android `libbinder_ndk.so` FFI wrapper with `@VintfStability` support.

#![cfg(target_os = "android")]

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_uint, c_void};
use std::sync::OnceLock;

use crate::adapter::OplusChargerAdapter;
use crate::aidl::{ParcelReader, ParcelWriter, INTERFACE_DESCRIPTOR};
use crate::backend::XiaomiEmeraldBackend;
use crate::error::STATUS_OK;
use crate::log;
use crate::service;

#[repr(C)]
pub struct AIBinder {
    _private: [u8; 0],
}

#[repr(C)]
pub struct AParcel {
    _private: [u8; 0],
}

#[repr(C)]
pub struct AStatus {
    _private: [u8; 0],
}

#[repr(C)]
pub struct AIBinder_Class {
    _private: [u8; 0],
}

pub type OnTransact = unsafe extern "C" fn(
    binder: *mut AIBinder,
    code: u32,
    in_parcel: *const AParcel,
    reply: *mut AParcel,
) -> c_int;
pub type OnCreate = unsafe extern "C" fn(args: *mut c_void) -> *mut c_void;
pub type OnDestroy = unsafe extern "C" fn(context: *mut c_void);
pub type OnDump = unsafe extern "C" fn(
    binder: *mut AIBinder,
    fd: c_int,
    args: *mut *const c_char,
    num_args: u32,
) -> c_int;
pub type StringAllocator =
    unsafe extern "C" fn(string_data: *mut c_void, length: i32, buffer: *mut *mut c_char) -> bool;

#[link(name = "binder_ndk")]
extern "C" {
    fn AIBinder_Class_define(
        interface_descriptor: *const c_char,
        on_create: Option<OnCreate>,
        on_destroy: Option<OnDestroy>,
        on_transact: Option<OnTransact>,
    ) -> *mut AIBinder_Class;
    fn AIBinder_Class_setOnDump(class: *mut AIBinder_Class, on_dump: Option<OnDump>);
    fn AIBinder_new(class: *const AIBinder_Class, args: *mut c_void) -> *mut AIBinder;
    fn AIBinder_markVintfStability(binder: *mut AIBinder);
    fn AIBinder_decStrong(binder: *mut AIBinder);
    fn AServiceManager_addService(binder: *mut AIBinder, name: *const c_char) -> c_int;
    fn ABinderProcess_setThreadPoolMaxThreadCount(num_threads: c_uint) -> bool;
    fn ABinderProcess_joinThreadPool();

    fn AParcel_writeInt32(parcel: *mut AParcel, value: i32) -> c_int;
    fn AParcel_readInt32(parcel: *const AParcel, value: *mut i32) -> c_int;
    fn AParcel_readBool(parcel: *const AParcel, value: *mut bool) -> c_int;
    fn AParcel_writeString(parcel: *mut AParcel, string: *const c_char, length: i32) -> c_int;
    fn AParcel_readString(
        parcel: *const AParcel,
        string_data: *mut c_void,
        allocator: Option<StringAllocator>,
    ) -> c_int;
    fn AParcel_writeStatusHeader(parcel: *mut AParcel, status: *const AStatus) -> c_int;
    fn AParcel_getDataPosition(parcel: *const AParcel) -> c_int;
    fn AParcel_setDataPosition(parcel: *mut AParcel, position: c_int) -> c_int;
    fn AStatus_newOk() -> *mut AStatus;
    fn AStatus_delete(status: *mut AStatus);
}

static ADAPTER: OnceLock<&'static OplusChargerAdapter<XiaomiEmeraldBackend>> = OnceLock::new();

/// Borrowed driver-owned `AParcel` wrapper.
pub struct NdkParcel {
    ptr: *mut AParcel,
}

impl NdkParcel {
    /// # Safety
    /// `ptr` must remain valid for the duration of the `on_transact` callback.
    pub unsafe fn borrow(ptr: *const AParcel) -> Self {
        Self {
            ptr: ptr as *mut AParcel,
        }
    }
}

/// Allocator callback for `AParcel_readString`.
/// Returns `false` for `length < 0` (null wire string) without dereferencing `buffer`,
/// matching C++ `AParcel_stdStringAllocator` (`STATUS_UNEXPECTED_NULL`).
unsafe extern "C" fn alloc_vec(
    string_data: *mut c_void,
    length: i32,
    buffer: *mut *mut c_char,
) -> bool {
    if string_data.is_null() || length < 0 || buffer.is_null() {
        return false;
    }
    // SAFETY: `string_data` points to `buf: Vec<u8>` owned by `read_string` on this stack frame.
    let out = unsafe { &mut *(string_data as *mut Vec<u8>) };
    out.clear();
    out.resize(length as usize, 0);
    // SAFETY: `buffer` is non-null and `out` buffer lives until `AParcel_readString` returns.
    unsafe { *buffer = out.as_mut_ptr() as *mut c_char };
    true
}

impl ParcelReader for NdkParcel {
    fn read_i32(&self) -> Result<i32, ()> {
        let mut val = 0i32;
        // SAFETY: `self.ptr` is driver-owned and valid during `on_transact`.
        let rc = unsafe { AParcel_readInt32(self.ptr, &mut val) };
        if rc == STATUS_OK {
            Ok(val)
        } else {
            Err(())
        }
    }

    fn read_bool(&self) -> Result<bool, ()> {
        let mut val = false;
        // SAFETY: `self.ptr` is driver-owned and valid during `on_transact`.
        let rc = unsafe { AParcel_readBool(self.ptr, &mut val) };
        if rc == STATUS_OK {
            Ok(val)
        } else {
            Err(())
        }
    }

    fn read_string(&self) -> Result<String, ()> {
        let mut buf: Vec<u8> = Vec::new();
        // SAFETY: `buf` remains live and unmoved while `AParcel_readString` invokes `alloc_vec`.
        let rc = unsafe {
            AParcel_readString(
                self.ptr,
                (&mut buf as *mut Vec<u8>) as *mut c_void,
                Some(alloc_vec),
            )
        };
        if rc != STATUS_OK {
            return Err(());
        }
        if buf.last() == Some(&0) {
            buf.pop();
        }
        String::from_utf8(buf).map_err(|_| ())
    }
}

impl ParcelWriter for NdkParcel {
    fn write_status_ok(&mut self) -> bool {
        // SAFETY: `AStatus_newOk` allocates a valid status that is deleted right after writing.
        unsafe {
            let status = AStatus_newOk();
            if status.is_null() {
                return false;
            }
            let rc = AParcel_writeStatusHeader(self.ptr, status);
            AStatus_delete(status);
            rc == STATUS_OK
        }
    }

    fn write_i32(&mut self, value: i32) -> bool {
        // SAFETY: `self.ptr` is driver-owned and valid during `on_transact`.
        unsafe { AParcel_writeInt32(self.ptr, value) == STATUS_OK }
    }

    fn write_string(&mut self, value: &str) -> bool {
        let len = i32::try_from(value.len()).unwrap_or(i32::MAX);
        // SAFETY: `AParcel_writeString` accepts UTF-8 bytes with explicit byte length.
        unsafe {
            AParcel_writeString(self.ptr, value.as_ptr() as *const c_char, len) == STATUS_OK
        }
    }

    fn data_position(&self) -> i32 {
        // SAFETY: `self.ptr` is driver-owned and valid during `on_transact`.
        unsafe { AParcel_getDataPosition(self.ptr) }
    }

    fn set_data_position(&mut self, pos: i32) -> bool {
        // SAFETY: `self.ptr` is driver-owned and valid during `on_transact`.
        unsafe { AParcel_setDataPosition(self.ptr, pos) == STATUS_OK }
    }
}

extern "C" fn on_create(_args: *mut c_void) -> *mut c_void {
    std::ptr::null_mut()
}

extern "C" fn on_destroy(_context: *mut c_void) {}

extern "C" fn on_transact(
    _binder: *mut AIBinder,
    code: u32,
    in_parcel: *const AParcel,
    reply: *mut AParcel,
) -> c_int {
    let Some(adapter) = ADAPTER.get() else {
        return -1;
    };
    // SAFETY: both parcels are owned by libbinder_ndk for the duration of this callback.
    let inp = unsafe { NdkParcel::borrow(in_parcel) };
    let mut out = unsafe { NdkParcel::borrow(reply) };
    service::dispatch(adapter, code, &inp, &mut out)
}

extern "C" fn on_dump(
    _binder: *mut AIBinder,
    fd: c_int,
    _args: *mut *const c_char,
    _num_args: u32,
) -> c_int {
    if fd < 0 {
        return -22;
    }
    if let Some(adapter) = ADAPTER.get() {
        let report = service::dump_summary(adapter);
        // SAFETY: fd is validated >= 0 by caller; writing via a borrowed File must not close fd.
        unsafe {
            use std::io::Write;
            use std::os::unix::io::FromRawFd;
            let mut file = std::mem::ManuallyDrop::new(std::fs::File::from_raw_fd(fd));
            let _ = file.write_all(report.as_bytes());
        }
    }
    STATUS_OK
}

/// Registers `vendor.oplus.hardware.charger.ICharger/<instance>` with `@VintfStability`
/// and joins the Binder RPC threadpool.
pub fn register_and_run(adapter: &'static OplusChargerAdapter<XiaomiEmeraldBackend>) -> i32 {
    let _ = ADAPTER.set(adapter);
    // SAFETY: matches shipped V12 service (`ABinderProcess_setThreadPoolMaxThreadCount(0)`).
    unsafe {
        ABinderProcess_setThreadPoolMaxThreadCount(0);
    }

    let Ok(c_desc) = CString::new(INTERFACE_DESCRIPTOR) else {
        return -1;
    };
    // SAFETY: `c_desc` is NUL-terminated; callbacks are valid `extern "C"` functions.
    let class = unsafe {
        AIBinder_Class_define(
            c_desc.as_ptr(),
            Some(on_create),
            Some(on_destroy),
            Some(on_transact),
        )
    };
    if class.is_null() {
        log::error("AIBinder_Class_define failed");
        return -1;
    }
    // SAFETY: `class` is non-null.
    unsafe { AIBinder_Class_setOnDump(class, Some(on_dump)) };

    // SAFETY: `class` is valid and context is unused.
    let binder_obj = unsafe { AIBinder_new(class, std::ptr::null_mut()) };
    if binder_obj.is_null() {
        log::error("AIBinder_new failed");
        return -1;
    }

    if adapter.config().skip_vintf_stability_for_test {
        log::warn("OPLUS_CHARGER_NO_VINTF=1: skipping AIBinder_markVintfStability (test-only)");
    } else {
        // Critical for @VintfStability AIDL services declared in ODM/vendor VINTF manifest.
        // SAFETY: `binder_obj` is freshly constructed and owned by this thread.
        unsafe { AIBinder_markVintfStability(binder_obj) };
    }

    let fqname = adapter.config().service_fqname(INTERFACE_DESCRIPTOR);
    let Ok(c_name) = CString::new(fqname.as_str()) else {
        unsafe { AIBinder_decStrong(binder_obj) };
        return -1;
    };
    // SAFETY: `binder_obj` and `c_name` are valid for the registration call.
    let status = unsafe { AServiceManager_addService(binder_obj, c_name.as_ptr()) };
    if status != STATUS_OK {
        log::error(&format!("AServiceManager_addService({fqname}) failed: {status}"));
        unsafe { AIBinder_decStrong(binder_obj) };
        return status;
    }

    log::warn(&format!("registered {fqname} (AIDL V12, @VintfStability)"));
    // SAFETY: joins threadpool indefinitely.
    unsafe { ABinderProcess_joinThreadPool() };
    0
}
