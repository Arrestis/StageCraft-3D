// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! MIDI input: a byte-stream parser (notes, controllers, program changes and MIDI Show
//! Control) and MIDI input ports using each system's own MIDI service (Windows multimedia
//! MIDI, ALSA raw MIDI on Linux loaded when needed, CoreMIDI on macOS). No extra libraries.

use std::sync::mpsc::Sender;

#[derive(Clone, Debug, PartialEq)]
pub enum MidiEvent {
    NoteOn { ch: u8, note: u8, vel: u8 },
    NoteOff { ch: u8, note: u8 },
    Cc { ch: u8, num: u8, val: u8 },
    Program { ch: u8, num: u8 },
    /// MIDI Show Control: device id, command (1 GO, 2 STOP, 3 RESUME, 0x0A ALL_OFF, 0x0C RESET...),
    /// cue number and cue list when given.
    Msc { device: u8, command: u8, cue: Option<String>, list: Option<String> },
}

impl MidiEvent {
    pub fn text(&self) -> String {
        match self {
            MidiEvent::NoteOn { ch, note, vel } => format!("Note on  ch {} note {note} vel {vel}", ch + 1),
            MidiEvent::NoteOff { ch, note } => format!("Note off ch {} note {note}", ch + 1),
            MidiEvent::Cc { ch, num, val } => format!("CC ch {} #{num} = {val}", ch + 1),
            MidiEvent::Program { ch, num } => format!("Program ch {} #{num}", ch + 1),
            MidiEvent::Msc { device, command, cue, list } => format!(
                "MSC {} dev {device}{}{}",
                msc_name(*command),
                cue.as_ref().map(|c| format!(" cue {c}")).unwrap_or_default(),
                list.as_ref().map(|l| format!(" list {l}")).unwrap_or_default()
            ),
        }
    }
}

pub fn msc_name(c: u8) -> &'static str {
    match c {
        0x01 => "GO",
        0x02 => "STOP",
        0x03 => "RESUME",
        0x04 => "TIMED_GO",
        0x05 => "LOAD",
        0x0A => "ALL_OFF",
        0x0B => "RESTORE",
        0x0C => "RESET",
        _ => "command",
    }
}

/// Turns a raw MIDI byte stream (with running status and system exclusive) into events.
#[derive(Default)]
pub struct Parser {
    status: u8,
    data: Vec<u8>,
    sysex: Option<Vec<u8>>,
}

impl Parser {
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<MidiEvent> {
        let mut out = Vec::new();
        for &b in bytes {
            if b == 0xF0 {
                self.sysex = Some(Vec::new());
                continue;
            }
            if b == 0xF7 {
                if let Some(sx) = self.sysex.take() {
                    if let Some(e) = parse_msc(&sx) {
                        out.push(e);
                    }
                }
                continue;
            }
            if b >= 0xF8 {
                continue; // clock / active sensing
            }
            if let Some(sx) = self.sysex.as_mut() {
                if b < 0x80 {
                    sx.push(b);
                    continue;
                }
                self.sysex = None;
            }
            if b >= 0x80 {
                self.status = if b < 0xF0 { b } else { 0 };
                self.data.clear();
                continue;
            }
            if self.status == 0 {
                continue;
            }
            self.data.push(b);
            let kind = self.status & 0xF0;
            let ch = self.status & 0x0F;
            let need = if kind == 0xC0 || kind == 0xD0 { 1 } else { 2 };
            if self.data.len() < need {
                continue;
            }
            let d = std::mem::take(&mut self.data);
            match kind {
                0x90 if d[1] > 0 => out.push(MidiEvent::NoteOn { ch, note: d[0], vel: d[1] }),
                0x90 | 0x80 => out.push(MidiEvent::NoteOff { ch, note: d[0] }),
                0xB0 => out.push(MidiEvent::Cc { ch, num: d[0], val: d[1] }),
                0xC0 => out.push(MidiEvent::Program { ch, num: d[0] }),
                _ => {}
            }
        }
        out
    }
}

/// MSC body (between F0 and F7): 7F <device> 02 <command format> <command> <data>.
fn parse_msc(sx: &[u8]) -> Option<MidiEvent> {
    if sx.len() < 5 || sx[0] != 0x7F || sx[2] != 0x02 {
        return None;
    }
    let device = sx[1];
    let command = sx[4];
    let mut fields = sx[5..].split(|b| *b == 0).map(|f| String::from_utf8_lossy(f).to_string()).filter(|s| !s.is_empty());
    let cue = fields.next();
    let list = fields.next();
    Some(MidiEvent::Msc { device, command, cue, list })
}

/// An open MIDI input; closing happens when it is dropped.
pub struct Input {
    #[allow(dead_code)]
    inner: imp::Port,
    #[allow(dead_code)]
    pub name: String,
}

/// MIDI input ports on this computer.
pub fn devices() -> Vec<String> {
    imp::devices()
}

/// Open an input port by name; its raw bytes are sent to `tx`.
pub fn open(name: &str, tx: Sender<Vec<u8>>) -> Result<Input, String> {
    let inner = imp::open(name, tx)?;
    Ok(Input { inner, name: name.to_string() })
}

// ---------------------------------------------------------------------------- Windows

#[cfg(windows)]
mod imp {
    use std::sync::mpsc::Sender;

    #[repr(C)]
    struct MidiInCaps {
        mid: u16,
        pid: u16,
        version: u32,
        name: [u16; 32],
        support: u32,
    }

    #[repr(C)]
    struct MidiHdr {
        data: *mut u8,
        len: u32,
        recorded: u32,
        user: usize,
        flags: u32,
        next: *mut MidiHdr,
        reserved: usize,
        offset: u32,
        reserved2: [usize; 8],
    }

    #[link(name = "winmm")]
    extern "system" {
        fn midiInGetNumDevs() -> u32;
        fn midiInGetDevCapsW(id: usize, caps: *mut MidiInCaps, size: u32) -> u32;
        fn midiInOpen(h: *mut isize, id: u32, cb: usize, inst: usize, flags: u32) -> u32;
        fn midiInStart(h: isize) -> u32;
        fn midiInStop(h: isize) -> u32;
        fn midiInReset(h: isize) -> u32;
        fn midiInClose(h: isize) -> u32;
        fn midiInPrepareHeader(h: isize, hdr: *mut MidiHdr, size: u32) -> u32;
        fn midiInUnprepareHeader(h: isize, hdr: *mut MidiHdr, size: u32) -> u32;
        fn midiInAddBuffer(h: isize, hdr: *mut MidiHdr, size: u32) -> u32;
    }

    const MIM_DATA: u32 = 0x3C3;
    const MIM_LONGDATA: u32 = 0x3C4;
    const CALLBACK_FUNCTION: u32 = 0x30000;
    const NBUF: usize = 4;

    struct Ctx {
        tx: Sender<Vec<u8>>,
        closing: std::sync::atomic::AtomicBool,
    }

    pub struct Port {
        h: isize,
        ctx: *mut Ctx,
        hdrs: Box<[MidiHdr; NBUF]>,
        _bufs: Vec<Vec<u8>>,
    }

    unsafe impl Send for Port {}

    fn name_of(id: u32) -> Option<String> {
        let mut caps: MidiInCaps = unsafe { std::mem::zeroed() };
        if unsafe { midiInGetDevCapsW(id as usize, &mut caps, std::mem::size_of::<MidiInCaps>() as u32) } != 0 {
            return None;
        }
        let n = caps.name.iter().position(|c| *c == 0).unwrap_or(32);
        Some(String::from_utf16_lossy(&caps.name[..n]))
    }

    pub fn devices() -> Vec<String> {
        (0..unsafe { midiInGetNumDevs() }).filter_map(name_of).collect()
    }

    extern "system" fn callback(h: isize, msg: u32, inst: usize, p1: usize, _p2: usize) {
        let ctx = unsafe { &*(inst as *const Ctx) };
        match msg {
            MIM_DATA => {
                let st = (p1 & 0xFF) as u8;
                let n = match st & 0xF0 {
                    0xC0 | 0xD0 => 2,
                    0x80..=0xE0 => 3,
                    _ => 1,
                };
                let b = [st, ((p1 >> 8) & 0x7F) as u8, ((p1 >> 16) & 0x7F) as u8];
                let _ = ctx.tx.send(b[..n].to_vec());
            }
            MIM_LONGDATA => {
                let hdr = p1 as *mut MidiHdr;
                unsafe {
                    let n = (*hdr).recorded as usize;
                    if n > 0 {
                        let _ = ctx.tx.send(std::slice::from_raw_parts((*hdr).data, n).to_vec());
                    }
                    if !ctx.closing.load(std::sync::atomic::Ordering::SeqCst) {
                        midiInAddBuffer(h, hdr, std::mem::size_of::<MidiHdr>() as u32);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn open(name: &str, tx: Sender<Vec<u8>>) -> Result<Port, String> {
        let id = (0..unsafe { midiInGetNumDevs() }).find(|i| name_of(*i).as_deref() == Some(name)).ok_or("That MIDI port isn't connected")?;
        let ctx = Box::into_raw(Box::new(Ctx { tx, closing: std::sync::atomic::AtomicBool::new(false) }));
        let mut h: isize = 0;
        let r = unsafe { midiInOpen(&mut h, id, callback as *const () as usize, ctx as usize, CALLBACK_FUNCTION) };
        if r != 0 {
            unsafe { drop(Box::from_raw(ctx)) };
            return Err(format!("Couldn't open the MIDI port (error {r}) – is another program using it?"));
        }
        let mut bufs: Vec<Vec<u8>> = (0..NBUF).map(|_| vec![0u8; 1024]).collect();
        let mut hdrs: Box<[MidiHdr; NBUF]> = Box::new(unsafe { std::mem::zeroed() });
        for i in 0..NBUF {
            hdrs[i].data = bufs[i].as_mut_ptr();
            hdrs[i].len = 1024;
            unsafe {
                midiInPrepareHeader(h, &mut hdrs[i], std::mem::size_of::<MidiHdr>() as u32);
                midiInAddBuffer(h, &mut hdrs[i], std::mem::size_of::<MidiHdr>() as u32);
            }
        }
        unsafe { midiInStart(h) };
        Ok(Port { h, ctx, hdrs, _bufs: bufs })
    }

    impl Drop for Port {
        fn drop(&mut self) {
            unsafe {
                (*self.ctx).closing.store(true, std::sync::atomic::Ordering::SeqCst);
                midiInStop(self.h);
                midiInReset(self.h);
                for i in 0..NBUF {
                    midiInUnprepareHeader(self.h, &mut self.hdrs[i], std::mem::size_of::<MidiHdr>() as u32);
                }
                midiInClose(self.h);
                drop(Box::from_raw(self.ctx));
            }
        }
    }
}

// ---------------------------------------------------------------------------- Linux

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use std::ffi::{c_char, c_int, c_void, CString};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::Sender;
    use std::sync::Arc;

    #[link(name = "dl")]
    extern "C" {
        fn dlopen(file: *const c_char, flag: c_int) -> *mut c_void;
        fn dlsym(h: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    type OpenFn = unsafe extern "C" fn(*mut *mut c_void, *mut *mut c_void, *const c_char, c_int) -> c_int;
    type ReadFn = unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> isize;
    type CloseFn = unsafe extern "C" fn(*mut c_void) -> c_int;

    pub struct Port {
        stop: Arc<AtomicBool>,
    }

    impl Drop for Port {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
        }
    }

    /// Raw MIDI devices, as "hw:card,device  (card name)".
    pub fn devices() -> Vec<String> {
        let mut out = Vec::new();
        if let Ok(rd) = std::fs::read_dir("/dev/snd") {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if let Some(rest) = n.strip_prefix("midiC") {
                    if let Some((c, d)) = rest.split_once('D') {
                        let id = std::fs::read_to_string(format!("/proc/asound/card{c}/id")).unwrap_or_default();
                        out.push(format!("hw:{c},{d}  {}", id.trim()));
                    }
                }
            }
        }
        out.sort();
        out
    }

    pub fn open(name: &str, tx: Sender<Vec<u8>>) -> Result<Port, String> {
        let hw = name.split_whitespace().next().unwrap_or(name).to_string();
        unsafe {
            let lib = dlopen(c"libasound.so.2".as_ptr(), 2);
            if lib.is_null() {
                return Err("ALSA (libasound.so.2) isn't installed".into());
            }
            let f_open = dlsym(lib, c"snd_rawmidi_open".as_ptr());
            let f_read = dlsym(lib, c"snd_rawmidi_read".as_ptr());
            let f_close = dlsym(lib, c"snd_rawmidi_close".as_ptr());
            if f_open.is_null() || f_read.is_null() || f_close.is_null() {
                return Err("This ALSA has no raw MIDI".into());
            }
            let f_open: OpenFn = std::mem::transmute(f_open);
            let f_read: ReadFn = std::mem::transmute(f_read);
            let f_close: CloseFn = std::mem::transmute(f_close);
            let cname = CString::new(hw).map_err(|e| e.to_string())?;
            let mut h: *mut c_void = std::ptr::null_mut();
            let r = f_open(&mut h, std::ptr::null_mut(), cname.as_ptr(), 2 /* NONBLOCK */);
            if r < 0 || h.is_null() {
                return Err(format!("Couldn't open the MIDI port (error {r})"));
            }
            let stop = Arc::new(AtomicBool::new(false));
            let st = stop.clone();
            let hp = h as usize;
            std::thread::spawn(move || {
                let mut buf = [0u8; 256];
                while !st.load(Ordering::SeqCst) {
                    let n = f_read(hp as *mut c_void, buf.as_mut_ptr() as *mut c_void, buf.len());
                    if n > 0 {
                        let _ = tx.send(buf[..n as usize].to_vec());
                    } else {
                        std::thread::sleep(std::time::Duration::from_millis(2));
                    }
                }
                f_close(hp as *mut c_void);
            });
            Ok(Port { stop })
        }
    }
}

// ---------------------------------------------------------------------------- macOS

#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::{c_char, c_void, CStr};
    use std::sync::mpsc::Sender;

    type CFStringRef = *const c_void;
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringCreateWithCString(alloc: *const c_void, s: *const c_char, enc: u32) -> CFStringRef;
        fn CFStringGetCString(s: CFStringRef, buf: *mut c_char, size: isize, enc: u32) -> u8;
        fn CFRelease(p: *const c_void);
    }
    #[link(name = "CoreMIDI", kind = "framework")]
    extern "C" {
        static kMIDIPropertyDisplayName: CFStringRef;
        fn MIDIGetNumberOfSources() -> usize;
        fn MIDIGetSource(i: usize) -> u32;
        fn MIDIObjectGetStringProperty(obj: u32, prop: CFStringRef, out: *mut CFStringRef) -> i32;
        fn MIDIClientCreate(name: CFStringRef, notify: *const c_void, refcon: *mut c_void, out: *mut u32) -> i32;
        fn MIDIInputPortCreate(client: u32, name: CFStringRef, read: extern "C" fn(*const u8, *mut c_void, *mut c_void), refcon: *mut c_void, out: *mut u32) -> i32;
        fn MIDIPortConnectSource(port: u32, src: u32, conn: *mut c_void) -> i32;
        fn MIDIPortDispose(port: u32) -> i32;
        fn MIDIClientDispose(client: u32) -> i32;
    }
    const UTF8: u32 = 0x0800_0100;

    fn cfstr(s: &str) -> CFStringRef {
        let c = std::ffi::CString::new(s).unwrap_or_default();
        unsafe { CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), UTF8) }
    }

    fn name_of(src: u32) -> String {
        unsafe {
            let mut s: CFStringRef = std::ptr::null();
            if MIDIObjectGetStringProperty(src, kMIDIPropertyDisplayName, &mut s) != 0 || s.is_null() {
                return format!("MIDI source {src}");
            }
            let mut buf = [0 as c_char; 256];
            CFStringGetCString(s, buf.as_mut_ptr(), 256, UTF8);
            CFRelease(s);
            CStr::from_ptr(buf.as_ptr()).to_string_lossy().to_string()
        }
    }

    pub fn devices() -> Vec<String> {
        (0..unsafe { MIDIGetNumberOfSources() }).map(|i| name_of(unsafe { MIDIGetSource(i) })).collect()
    }

    pub struct Port {
        client: u32,
        port: u32,
        ctx: *mut Sender<Vec<u8>>,
    }

    unsafe impl Send for Port {}

    /// MIDIPacketList: u32 count, then packets of { u64 time, u16 length, data } packed to 4 bytes
    /// (each following packet starts 4-byte aligned on ARM).
    extern "C" fn read(list: *const u8, refcon: *mut c_void, _src: *mut c_void) {
        unsafe {
            let tx = &*(refcon as *const Sender<Vec<u8>>);
            let n = std::ptr::read_unaligned(list as *const u32);
            let mut p = list.add(4);
            for _ in 0..n {
                let len = std::ptr::read_unaligned(p.add(8) as *const u16) as usize;
                let data = std::slice::from_raw_parts(p.add(10), len);
                let _ = tx.send(data.to_vec());
                let mut next = p.add(10 + len) as usize;
                if cfg!(target_arch = "aarch64") {
                    next = (next + 3) & !3;
                }
                p = next as *const u8;
            }
        }
    }

    pub fn open(name: &str, tx: Sender<Vec<u8>>) -> Result<Port, String> {
        let src = (0..unsafe { MIDIGetNumberOfSources() }).map(|i| unsafe { MIDIGetSource(i) }).find(|s| name_of(*s) == name).ok_or("That MIDI source isn't connected")?;
        unsafe {
            let ctx = Box::into_raw(Box::new(tx));
            let mut client = 0u32;
            let cn = cfstr("Stagecraft 3D");
            let r = MIDIClientCreate(cn, std::ptr::null(), std::ptr::null_mut(), &mut client);
            CFRelease(cn);
            if r != 0 {
                drop(Box::from_raw(ctx));
                return Err(format!("CoreMIDI error {r}"));
            }
            let mut port = 0u32;
            let pn = cfstr("Stagecraft 3D in");
            let r = MIDIInputPortCreate(client, pn, read, ctx as *mut c_void, &mut port);
            CFRelease(pn);
            if r != 0 {
                MIDIClientDispose(client);
                drop(Box::from_raw(ctx));
                return Err(format!("CoreMIDI error {r}"));
            }
            MIDIPortConnectSource(port, src, std::ptr::null_mut());
            Ok(Port { client, port, ctx })
        }
    }

    impl Drop for Port {
        fn drop(&mut self) {
            unsafe {
                MIDIPortDispose(self.port);
                MIDIClientDispose(self.client);
                drop(Box::from_raw(self.ctx));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_ccs_and_running_status() {
        let mut p = Parser::default();
        let e = p.feed(&[0x91, 60, 100, 62, 0, 0xB0, 7, 127, 0xF8, 0xC2, 5]);
        assert_eq!(
            e,
            vec![
                MidiEvent::NoteOn { ch: 1, note: 60, vel: 100 },
                MidiEvent::NoteOff { ch: 1, note: 62 },
                MidiEvent::Cc { ch: 0, num: 7, val: 127 },
                MidiEvent::Program { ch: 2, num: 5 },
            ]
        );
    }

    #[test]
    fn msc_go_with_cue_and_list() {
        let mut p = Parser::default();
        let mut msg = vec![0xF0, 0x7F, 0x01, 0x02, 0x10, 0x01];
        msg.extend_from_slice(b"12.5\x003");
        msg.push(0xF7);
        // Split across two reads, as ports deliver it.
        let mut e = p.feed(&msg[..5]);
        e.extend(p.feed(&msg[5..]));
        assert_eq!(e, vec![MidiEvent::Msc { device: 1, command: 1, cue: Some("12.5".into()), list: Some("3".into()) }]);
        assert_eq!(p.feed(&[0xF0, 0x7F, 0x7F, 0x02, 0x10, 0x0A, 0xF7]), vec![MidiEvent::Msc { device: 0x7F, command: 0x0A, cue: None, list: None }]);
    }
}
