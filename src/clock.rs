// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The time of day for the Show Player's masthead clock (the computer's local time).
//! Uses the operating system directly (GetLocalTime on Windows, localtime_r elsewhere), so no
//! extra library is needed.

/// Hours, minutes and seconds of the local time now.
pub fn local_hms() -> (u32, u32, u32) {
    imp::local_hms()
}

/// "19:42:07".
pub fn local_time_text() -> String {
    let (h, m, s) = local_hms();
    format!("{h:02}:{m:02}:{s:02}")
}

/// "1:02:03" for long times, "2:03" for short ones.
pub fn hms(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

#[cfg(windows)]
mod imp {
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(st: *mut SystemTime);
    }
    pub fn local_hms() -> (u32, u32, u32) {
        let mut st = SystemTime::default();
        // SAFETY: GetLocalTime only writes the SYSTEMTIME structure it is given.
        unsafe { GetLocalTime(&mut st) };
        (st.hour as u32, st.minute as u32, st.second as u32)
    }
}

#[cfg(not(windows))]
mod imp {
    /// The start of C's `struct tm` (every platform begins with these nine ints), with room
    /// for the platform's extra fields after them.
    #[repr(C)]
    struct Tm {
        sec: i32,
        min: i32,
        hour: i32,
        _rest: [i32; 6],
        _extra: [u64; 8],
    }
    extern "C" {
        fn time(t: *mut i64) -> i64;
        fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
    }
    pub fn local_hms() -> (u32, u32, u32) {
        let mut tm = Tm { sec: 0, min: 0, hour: 0, _rest: [0; 6], _extra: [0; 8] };
        // SAFETY: time() and localtime_r() write only into the values passed (time_t is 64-bit
        // on the 64-bit Linux and macOS targets Stagecraft is built for).
        let ok = unsafe {
            let now = time(std::ptr::null_mut());
            !localtime_r(&now, &mut tm).is_null()
        };
        if !ok {
            let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            return (((s / 3600) % 24) as u32, ((s / 60) % 60) as u32, (s % 60) as u32);
        }
        (tm.hour.clamp(0, 23) as u32, tm.min.clamp(0, 59) as u32, tm.sec.clamp(0, 60) as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_time_is_a_real_time_of_day() {
        let (h, m, s) = local_hms();
        assert!(h < 24 && m < 60 && s <= 60);
        assert_eq!(local_time_text().len(), 8);
        assert_eq!(hms(125.0), "2:05");
        assert_eq!(hms(3725.0), "1:02:05");
    }
}
