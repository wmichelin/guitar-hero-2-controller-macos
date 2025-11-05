//! macOS user-space HID shim in Rust
//! - Discovers the X-Plorer (VID 0x1430, PID 0x4748)
//! - Creates a virtual HID gamepad and forwards translated inputs
//! Note: This is a scaffold with minimal FFI to macOS frameworks.

use std::ffi::CString;
use std::os::raw::{c_char, c_int, c_uint, c_void};
use std::ptr::null;

// Constants for the X-Plorer controller
const XPLORER_VENDOR_ID: i32 = 0x1430;
const XPLORER_PRODUCT_ID: i32 = 0x4748;

// Simple CLI options
#[derive(Clone, Copy, Debug)]
struct Options {
    log_reports: bool,
    device_index: i32, // -1 means first match
}

// CoreFoundation / IOKit opaque types and aliases
type CFIndex = isize;
type CFTypeID = usize;
type CFAllocatorRef = *const c_void;
type CFTypeRef = *const c_void;
type CFStringRef = *const c_void;
type CFNumberRef = *const c_void;
type CFDataRef = *const c_void;
type CFDictionaryRef = *const c_void;
type CFMutableDictionaryRef = *const c_void;

type IOHIDManagerRef = *const c_void;
type IOHIDDeviceRef = *const c_void;
type IOHIDUserDeviceRef = *const c_void;

type IOReturn = i32;

const K_IO_RETURN_SUCCESS: IOReturn = 0;

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRunLoopGetCurrent() -> *mut c_void;
    fn CFRunLoopRun();
    fn CFRunLoopStop(rl: *mut c_void);

    fn CFStringCreateWithCString(alloc: CFAllocatorRef, c_str: *const c_char, encoding: u32) -> CFStringRef;
    fn CFRelease(obj: CFTypeRef);

    fn CFNumberCreate(alloc: CFAllocatorRef, theType: c_int, valuePtr: *const c_void) -> CFNumberRef;
    fn CFNumberGetValue(number: CFNumberRef, theType: c_int, valuePtr: *mut c_void) -> bool;

    fn CFDataCreate(alloc: CFAllocatorRef, bytes: *const u8, length: CFIndex) -> CFDataRef;

    fn CFDictionaryCreateMutable(alloc: CFAllocatorRef,
                                 capacity: CFIndex,
                                 keyCallBacks: *const c_void,
                                 valueCallBacks: *const c_void) -> CFMutableDictionaryRef;
    fn CFDictionarySetValue(theDict: CFMutableDictionaryRef, key: CFTypeRef, value: CFTypeRef);
}

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    // IOHIDManager
    fn IOHIDManagerCreate(allocator: CFAllocatorRef, options: u32) -> IOHIDManagerRef;
    fn IOHIDManagerOpen(manager: IOHIDManagerRef, options: u32) -> IOReturn;
    fn IOHIDManagerClose(manager: IOHIDManagerRef, options: u32) -> IOReturn;
    fn IOHIDManagerSetDeviceMatching(manager: IOHIDManagerRef, matching: CFDictionaryRef);
    fn IOHIDManagerScheduleWithRunLoop(manager: IOHIDManagerRef, runLoop: *mut c_void, runLoopMode: CFStringRef);
    fn IOHIDManagerUnscheduleFromRunLoop(manager: IOHIDManagerRef, runLoop: *mut c_void, runLoopMode: CFStringRef);
    fn IOHIDManagerRegisterDeviceMatchingCallback(manager: IOHIDManagerRef, callback: extern "C" fn(*mut c_void, IOReturn, *mut c_void, IOHIDDeviceRef), context: *mut c_void);
    fn IOHIDManagerRegisterDeviceRemovalCallback(manager: IOHIDManagerRef, callback: extern "C" fn(*mut c_void, IOReturn, *mut c_void, IOHIDDeviceRef), context: *mut c_void);

    // IOHIDDevice
    fn IOHIDDeviceOpen(device: IOHIDDeviceRef, options: u32) -> IOReturn;
    fn IOHIDDeviceRegisterInputReportCallback(device: IOHIDDeviceRef, report: *mut u8, reportLength: CFIndex, callback: extern "C" fn(*mut c_void, IOReturn, *mut c_void, u32, u8, *const u8, CFIndex), context: *mut c_void);
    fn IOHIDDeviceGetProperty(device: IOHIDDeviceRef, key: CFStringRef) -> CFTypeRef;

    // IOHIDUserDevice (virtual HID)
    fn IOHIDUserDeviceCreate(allocator: CFAllocatorRef, properties: CFDictionaryRef) -> IOHIDUserDeviceRef;
    fn IOHIDUserDeviceHandleReport(device: IOHIDUserDeviceRef, report: *const u8, reportLength: CFIndex) -> IOReturn;
}

// kCFStringEncodingUTF8
const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

// CFNumber types
const K_CF_NUMBER_SINT32_TYPE: c_int = 3;
const K_CF_NUMBER_CFINDEX_TYPE: c_int = 15;

// IOHID report type signature used by callback stub (we keep it in the signature but ignore it)

// CFSTR keys we need as plain strings
fn cfstr_lit(s: &str) -> CFStringRef {
    let c = CString::new(s).unwrap();
    unsafe { CFStringCreateWithCString(null(), c.as_ptr(), K_CF_STRING_ENCODING_UTF8) }
}

fn cfnumber_i32(v: i32) -> CFNumberRef {
    unsafe { CFNumberCreate(null(), K_CF_NUMBER_SINT32_TYPE, &v as *const _ as *const c_void) }
}

fn cfdata(bytes: &[u8]) -> CFDataRef {
    unsafe { CFDataCreate(null(), bytes.as_ptr(), bytes.len() as CFIndex) }
}

fn cf_dict_with_report_descriptor(desc: &[u8]) -> CFMutableDictionaryRef {
    unsafe {
        let dict = CFDictionaryCreateMutable(null(), 0, null(), null());
        let key_desc = cfstr_lit("HIDReportDescriptor");
        let key_product = cfstr_lit("Product");
        let key_vendor = cfstr_lit("VendorID");
        let key_pid = cfstr_lit("ProductID");
        let key_ver = cfstr_lit("VersionNumber");
        let key_page = cfstr_lit("PrimaryUsagePage");
        let key_usage = cfstr_lit("PrimaryUsage");

        let d = cfdata(desc);
        let product = cfstr_lit("X-Plorer Virtual Gamepad");
        let vendor = cfnumber_i32(0x1209); // placeholder vendor id
        let pid = cfnumber_i32(0x0001);
        let ver = cfnumber_i32(1);
        let page = cfnumber_i32(0x01);
        let usage = cfnumber_i32(0x05);

        CFDictionarySetValue(dict, key_desc, d);
        CFDictionarySetValue(dict, key_product, product);
        CFDictionarySetValue(dict, key_vendor, vendor);
        CFDictionarySetValue(dict, key_pid, pid);
        CFDictionarySetValue(dict, key_ver, ver);
        CFDictionarySetValue(dict, key_page, page);
        CFDictionarySetValue(dict, key_usage, usage);

        // We intentionally do not release here; the dictionary retains values for the user device lifetime.
        dict
    }
}

// Minimal gamepad HID report descriptor: 16 buttons, hat with null, 4 axes
const GAMEPAD_REPORT_DESC: &[u8] = &[
    0x05, 0x01, // Usage Page (Generic Desktop)
    0x09, 0x05, // Usage (Game Pad)
    0xA1, 0x01, // Collection (Application)
    0x85, 0x01, //   Report ID (1)
    0x05, 0x09, //   Usage Page (Button)
    0x19, 0x01, //   Usage Min (1)
    0x29, 0x10, //   Usage Max (16)
    0x15, 0x00, //   Logical Min (0)
    0x25, 0x01, //   Logical Max (1)
    0x75, 0x01, //   Report Size (1)
    0x95, 0x10, //   Report Count (16)
    0x81, 0x02, //   Input (Data,Var,Abs)
    // Hat
    0x05, 0x01, //   Usage Page (Generic Desktop)
    0x09, 0x39, //   Usage (Hat switch)
    0x15, 0x00, //   Logical Min (0)
    0x25, 0x07, //   Logical Max (7)
    0x35, 0x00, //   Physical Min (0)
    0x46, 0x3B, 0x01, // Physical Max (315)
    0x65, 0x14, //   Unit (Degrees)
    0x75, 0x04, //   Report Size (4)
    0x95, 0x01, //   Report Count (1)
    0x81, 0x42, //   Input (Data,Var,Abs,Null)
    0x65, 0x00, //   Unit (None)
    0x75, 0x04, //   Report Size (4)
    0x95, 0x01, //   Report Count (1)
    0x81, 0x03, //   Input (Const,Var,Abs) padding
    // Axes X,Y,Z,Rz
    0x15, 0x00, //   Logical Min (0)
    0x26, 0xFF, 0x00, // Logical Max (255)
    0x75, 0x08, //   Report Size (8)
    0x95, 0x04, //   Report Count (4)
    0x09, 0x30, //   Usage (X)
    0x09, 0x31, //   Usage (Y)
    0x09, 0x32, //   Usage (Z)
    0x09, 0x35, //   Usage (Rz)
    0x81, 0x02, //   Input (Data,Var,Abs)
    0xC0, // End Collection
];

#[derive(Default)]
struct AppCtx {
    opts: Options,
    seen_devices: i32,
    vdev: IOHIDUserDeviceRef,
}

extern "C" fn device_added_cb(ctx: *mut c_void, _result: IOReturn, _sender: *mut c_void, device: IOHIDDeviceRef) {
    unsafe {
        let app = &mut *(ctx as *mut AppCtx);
        // Filter by VID/PID using properties
        let key_vid = cfstr_lit("VendorID");
        let key_pid = cfstr_lit("ProductID");
        let vid_val = IOHIDDeviceGetProperty(device, key_vid);
        let pid_val = IOHIDDeviceGetProperty(device, key_pid);
        if vid_val.is_null() || pid_val.is_null() {
            return;
        }
        let mut vid: i32 = 0;
        let mut pid: i32 = 0;
        if number_get_i32(vid_val, &mut vid) && number_get_i32(pid_val, &mut pid) {
            if vid != XPLORER_VENDOR_ID || pid != XPLORER_PRODUCT_ID {
                return;
            }
        } else {
            return;
        }

        let index = app.seen_devices;
        app.seen_devices += 1;
        if app.opts.device_index >= 0 && index != app.opts.device_index {
            if app.opts.log_reports {
                eprintln!("Skipping device index {} (looking for {})", index, app.opts.device_index);
            }
            return;
        }

        let r = IOHIDDeviceOpen(device, 0);
        if r != K_IO_RETURN_SUCCESS {
            eprintln!("Failed to open device: 0x{:08x}", r);
            return;
        }

        // Max input report size
        let key_max = cfstr_lit("MaxInputReportSize");
        let max_val = IOHIDDeviceGetProperty(device, key_max);
        let mut max_len: isize = 64;
        if !max_val.is_null() {
            number_get_isize(max_val, &mut max_len);
        }
        let mut buf = vec![0u8; max_len as usize];

        // Register input callback
        IOHIDDeviceRegisterInputReportCallback(
            device,
            buf.as_mut_ptr(),
            max_len,
            input_report_cb,
            ctx,
        );

        if app.opts.log_reports {
            eprintln!("Device opened (index {}). Listening for reports...", index);
        }

        // Leak buffer to keep it alive for the callback lifetime; in a fuller impl, store per-device context
        std::mem::forget(buf);
    }
}

extern "C" fn device_removed_cb(_ctx: *mut c_void, _result: IOReturn, _sender: *mut c_void, _device: IOHIDDeviceRef) {
    eprintln!("Device removed.");
}

extern "C" fn input_report_cb(ctx: *mut c_void, _result: IOReturn, _sender: *mut c_void, _report_type: u32, _report_id: u8, report: *const u8, report_len: CFIndex) {
    unsafe {
        let app = &mut *(ctx as *mut AppCtx);
        if app.vdev.is_null() { return; }
        let raw = std::slice::from_raw_parts(report, report_len as usize);
        if app.opts.log_reports {
            eprint!("RAW: ");
            for (i, b) in raw.iter().enumerate() {
                if i > 0 && i % 16 == 0 { eprintln!(""); }
                eprint!("{:02X} ", b);
            }
            eprintln!("");
        }
        let mut out = [0u8; 8];
        translate_report(raw, &mut out);
        let r = IOHIDUserDeviceHandleReport(app.vdev, out.as_ptr(), out.len() as CFIndex);
        if r != K_IO_RETURN_SUCCESS && app.opts.log_reports {
            eprintln!("IOHIDUserDeviceHandleReport failed: 0x{:08x}", r);
        }
    }
}

fn number_get_i32(val: CFTypeRef, out: &mut i32) -> bool {
    unsafe { CFNumberGetValue(val as CFNumberRef, K_CF_NUMBER_SINT32_TYPE, out as *mut _ as *mut c_void) }
}

fn number_get_isize(val: CFTypeRef, out: &mut isize) -> bool {
    unsafe { CFNumberGetValue(val as CFNumberRef, K_CF_NUMBER_CFINDEX_TYPE, out as *mut _ as *mut c_void) }
}

fn create_virtual_gamepad() -> IOHIDUserDeviceRef {
    unsafe {
        let props = cf_dict_with_report_descriptor(GAMEPAD_REPORT_DESC);
        let dev = IOHIDUserDeviceCreate(null(), props);
        dev
    }
}

fn translate_report(raw: &[u8], out: &mut [u8; 8]) {
    // Placeholder mapping; set neutral values and no buttons pressed
    let _ = raw; // will be used once mapping is known
    out[0] = 0x01; // Report ID
    out[1] = 0x00; // btn_lo
    out[2] = 0x00; // btn_hi
    out[3] = 0x0F | 0xF0; // hat null + padding
    out[4] = 128; // X
    out[5] = 128; // Y
    out[6] = 0;   // Z (whammy)
    out[7] = 0;   // Rz (tilt)
}

fn parse_args() -> Options {
    let mut log_reports = false;
    let mut device_index: i32 = -1;
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--log" => log_reports = true,
            "--device-index" => {
                if i + 1 < args.len() {
                    device_index = args[i + 1].parse().unwrap_or(-1);
                    i += 1;
                }
            }
            "-h" | "--help" => {
                eprintln!("Usage: {} [--log] [--device-index N] [--help]", args[0]);
                std::process::exit(0);
            }
            x => {
                eprintln!("Unknown option: {}", x);
                eprintln!("Usage: {} [--log] [--device-index N] [--help]", args[0]);
                std::process::exit(2);
            }
        }
        i += 1;
    }
    Options { log_reports, device_index }
}

fn main() {
    let opts = parse_args();
    let mut app = AppCtx { opts, seen_devices: 0, vdev: null() };

    unsafe {
        // Create virtual device
        app.vdev = create_virtual_gamepad();
        if app.vdev.is_null() {
            eprintln!("Failed to create virtual HID gamepad.");
            std::process::exit(1);
        }

        // IOHIDManager
        let mgr = IOHIDManagerCreate(null(), 0);
        if mgr.is_null() {
            eprintln!("Failed to create IOHIDManager.");
            std::process::exit(1);
        }

        // Matching dict for VID/PID
        let dict = CFDictionaryCreateMutable(null(), 0, null(), null());
        let k_vid = cfstr_lit("VendorID");
        let k_pid = cfstr_lit("ProductID");
        let v_vid = cfnumber_i32(XPLORER_VENDOR_ID);
        let v_pid = cfnumber_i32(XPLORER_PRODUCT_ID);
        CFDictionarySetValue(dict, k_vid, v_vid);
        CFDictionarySetValue(dict, k_pid, v_pid);

        IOHIDManagerSetDeviceMatching(mgr, dict);

        // Register callbacks
        IOHIDManagerRegisterDeviceMatchingCallback(mgr, device_added_cb, &mut app as *mut _ as *mut c_void);
        IOHIDManagerRegisterDeviceRemovalCallback(mgr, device_removed_cb, &mut app as *mut _ as *mut c_void);

        // Schedule with run loop
        let rl = CFRunLoopGetCurrent();
        let mode = cfstr_lit("kCFRunLoopDefaultMode");
        IOHIDManagerScheduleWithRunLoop(mgr, rl, mode);

        let r = IOHIDManagerOpen(mgr, 0);
        if r != K_IO_RETURN_SUCCESS {
            eprintln!("IOHIDManagerOpen failed: 0x{:08x}", r);
            std::process::exit(1);
        }

        eprintln!("hid-shim (Rust) running. Press Ctrl+C to quit.");
        CFRunLoopRun();

        IOHIDManagerUnscheduleFromRunLoop(mgr, rl, mode);
        IOHIDManagerClose(mgr, 0);
        CFRelease(mgr as CFTypeRef);
        CFRelease(mode as CFTypeRef);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translate_report_sets_default_packet() {
        let raw = [0x00u8; 16];
        let mut out = [0xAAu8; 8]; // prefill to ensure all fields are set
        translate_report(&raw, &mut out);
        assert_eq!(out[0], 0x01, "report id");
        assert_eq!(out[1], 0x00, "btn_lo");
        assert_eq!(out[2], 0x00, "btn_hi");
        assert_eq!(out[3] & 0x0F, 0x0F, "hat is null");
        assert_eq!(out[4], 128, "X center");
        assert_eq!(out[5], 128, "Y center");
        assert_eq!(out[6], 0, "Z default");
        assert_eq!(out[7], 0, "Rz default");
    }

    #[test]
    fn report_descriptor_has_expected_fields() {
        // Must contain Report ID (0x85, 0x01) and hat usage (0x09, 0x39)
        assert!(GAMEPAD_REPORT_DESC.windows(2).any(|w| w == [0x85, 0x01]));
        assert!(GAMEPAD_REPORT_DESC.windows(2).any(|w| w == [0x09, 0x39]));
        // Contains 16 buttons: Usage Max 0x10 and Report Count 0x10
        assert!(GAMEPAD_REPORT_DESC.contains(&0x10));
        // Descriptor length sanity
        assert!(GAMEPAD_REPORT_DESC.len() > 40);
    }
}
