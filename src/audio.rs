// Copyright (C) 2026 Doug Rumble
// SPDX-License-Identifier: GPL-3.0-only

//! The sound engine for audio cues: decoding WAV / MP3 / OGG / FLAC files (pure Rust,
//! Symphonia), a mixer with fades, pan, trims, loops and playback rate, and sound output
//! through each system's own audio service: Windows multimedia (waveOut, works on Windows
//! 7 too), PulseAudio / PipeWire on Linux (loaded when first needed), and an Audio Queue
//! on macOS. Two routes: Stereo FOH and Stage Monitor (a second output device, or mixed
//! into FOH when none is chosen).

use crate::show::{Curve, Route};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub const OUT_RATE: u32 = 48_000;

/// A decoded sound: interleaved stereo samples.
pub struct Clip {
    pub data: Vec<f32>,
    pub rate: u32,
    pub secs: f32,
}

/// Decode a sound file's bytes (the extension helps pick the format).
pub fn decode(bytes: Vec<u8>, ext: &str) -> Result<Clip, String> {
    use symphonia::core::audio::SampleBuffer;
    use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
    use symphonia::core::errors::Error;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;

    let mss = MediaSourceStream::new(Box::new(std::io::Cursor::new(bytes)), Default::default());
    let mut hint = Hint::new();
    if !ext.is_empty() {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|e| format!("Not a sound file this app can read ({e})"))?;
    let mut format = probed.format;
    let track = format.tracks().iter().find(|t| t.codec_params.codec != CODEC_TYPE_NULL).ok_or("No sound in that file")?;
    let id = track.id;
    let rate = track.codec_params.sample_rate.unwrap_or(44_100);
    let mut dec = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default()).map_err(|e| format!("Can't decode that format ({e})"))?;
    let mut data: Vec<f32> = Vec::new();
    let mut sb: Option<SampleBuffer<f32>> = None;
    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(_) => break,
        };
        if packet.track_id() != id {
            continue;
        }
        match dec.decode(&packet) {
            Ok(buf) => {
                let spec = *buf.spec();
                let ch = spec.channels.count().max(1);
                if sb.as_ref().map(|b| b.capacity() < buf.capacity() * ch).unwrap_or(true) {
                    sb = Some(SampleBuffer::<f32>::new(buf.capacity() as u64, spec));
                }
                let b = sb.as_mut().unwrap();
                b.copy_interleaved_ref(buf);
                for f in b.samples().chunks(ch) {
                    let l = f[0];
                    let r = if ch > 1 { f[1] } else { l };
                    data.push(l);
                    data.push(r);
                }
            }
            Err(Error::DecodeError(_)) => continue,
            Err(_) => break,
        }
    }
    if data.is_empty() {
        return Err("The file has no sound in it".into());
    }
    let secs = data.len() as f32 / 2.0 / rate as f32;
    Ok(Clip { data, rate, secs })
}

/// A value gliding from one level to another.
#[derive(Clone, Copy, Debug)]
pub struct Ramp {
    pub from: f32,
    pub to: f32,
    pub t: f32,
    pub dur: f32,
    pub curve: Curve,
}

impl Ramp {
    pub fn flat(v: f32) -> Self {
        Ramp { from: v, to: v, t: 0.0, dur: 0.0, curve: Curve::Linear }
    }
    pub fn value(&self) -> f32 {
        if self.dur <= 0.0 || self.t >= self.dur {
            return self.to;
        }
        let x = (self.t / self.dur).clamp(0.0, 1.0);
        self.from + (self.to - self.from) * self.curve.shape(x)
    }
    pub fn done(&self) -> bool {
        self.dur <= 0.0 || self.t >= self.dur
    }
    /// Glide from wherever it is now to `to`.
    pub fn retarget(&mut self, to: f32, dur: f32, curve: Curve) {
        *self = Ramp { from: self.value(), to, t: 0.0, dur, curve };
    }
}

pub struct Voice {
    pub id: u64,
    pub cue: u32,
    clip: Arc<Clip>,
    pos: f64,
    start: f64,
    end: f64,
    looped: bool,
    pub gain: Ramp,
    pub rate: Ramp,
    pan: f32,
    pub route: Route,
    pub paused: bool,
    /// Stop when the gain ramp ends (a fade out or panic).
    pub stop_after_ramp: bool,
    fade_out: f32,
}

impl Voice {
    #[allow(dead_code)]
    pub fn position_secs(&self) -> f32 {
        (self.pos - self.start) as f32 / self.clip.rate as f32
    }
    #[allow(dead_code)]
    pub fn length_secs(&self) -> f32 {
        (self.end - self.start) as f32 / self.clip.rate as f32
    }
}

pub struct Mixer {
    pub voices: Vec<Voice>,
    next: u64,
    /// Level meters (peak since last read), per route.
    pub peak: [f32; 2],
    /// Sound master level (0..1), applied to everything.
    pub master: f32,
}

impl Default for Mixer {
    fn default() -> Self {
        Mixer { voices: Vec::new(), next: 0, peak: [0.0; 2], master: 1.0 }
    }
}

pub struct PlayOpts {
    pub gain: f32,
    pub pan: f32,
    pub route: Route,
    pub start: f32,
    pub end: f32,
    pub looped: bool,
    pub fade_in: f32,
    pub fade_out: f32,
    pub curve: Curve,
}

impl Mixer {
    pub fn play(&mut self, cue: u32, clip: Arc<Clip>, o: &PlayOpts) -> u64 {
        self.next += 1;
        let rate = clip.rate as f64;
        let frames = (clip.data.len() / 2) as f64;
        let start = (o.start.max(0.0) as f64 * rate).min(frames - 1.0).max(0.0);
        let end = if o.end > o.start { (o.end as f64 * rate).min(frames) } else { frames };
        let gain = if o.fade_in > 0.0 { Ramp { from: 0.0, to: o.gain, t: 0.0, dur: o.fade_in, curve: o.curve } } else { Ramp::flat(o.gain) };
        self.voices.push(Voice {
            id: self.next,
            cue,
            clip,
            pos: start,
            start,
            end: end.max(start + 1.0),
            looped: o.looped,
            gain,
            rate: Ramp::flat(1.0),
            pan: o.pan.clamp(-1.0, 1.0),
            route: o.route,
            paused: false,
            stop_after_ramp: false,
            fade_out: o.fade_out,
        });
        self.next
    }

    pub fn is_playing(&self, id: u64) -> bool {
        self.voices.iter().any(|v| v.id == id)
    }

    /// Fade (and optionally stop) every voice of a cue, or all voices when cue is None.
    pub fn fade(&mut self, cue: Option<u32>, gain: f32, rate: Option<f32>, secs: f32, curve: Curve, stop: bool) {
        for v in self.voices.iter_mut().filter(|v| cue.map(|c| v.cue == c).unwrap_or(true)) {
            v.gain.retarget(gain, secs, curve);
            if let Some(r) = rate {
                v.rate.retarget(r, secs, curve);
            }
            v.stop_after_ramp |= stop;
        }
    }

    pub fn stop(&mut self, cue: Option<u32>) {
        self.voices.retain(|v| cue.map(|c| v.cue != c).unwrap_or(false));
    }

    /// Fade (and optionally stop) one voice.
    pub fn fade_voice(&mut self, id: u64, gain: f32, secs: f32, curve: Curve, stop: bool) {
        for v in self.voices.iter_mut().filter(|v| v.id == id) {
            v.gain.retarget(gain, secs, curve);
            v.stop_after_ramp |= stop;
        }
    }

    pub fn stop_voice(&mut self, id: u64) {
        self.voices.retain(|v| v.id != id);
    }

    pub fn pause_voice(&mut self, id: u64, p: bool) {
        for v in self.voices.iter_mut().filter(|v| v.id == id) {
            v.paused = p;
        }
    }

    /// End a loop: the voice plays on to its end.
    pub fn devamp(&mut self, id: u64) {
        for v in self.voices.iter_mut().filter(|v| v.id == id) {
            v.looped = false;
        }
    }

    #[allow(dead_code)]
    pub fn pause_all(&mut self, p: bool) {
        for v in self.voices.iter_mut() {
            v.paused = p;
        }
    }

    /// Mix the voices on these routes into `out` (interleaved stereo, cleared first).
    pub fn render(&mut self, routes: &[Route], out: &mut [f32]) {
        for s in out.iter_mut() {
            *s = 0.0;
        }
        let dt = 1.0 / OUT_RATE as f32;
        let frames = out.len() / 2;
        let master = self.master.clamp(0.0, 1.5);
        for v in self.voices.iter_mut() {
            if v.paused || !routes.contains(&v.route) {
                continue;
            }
            let src = &v.clip.data;
            let n = (src.len() / 2) as f64;
            let step = v.clip.rate as f64 / OUT_RATE as f64;
            let pl = (1.0 - v.pan).min(1.0);
            let pr = (1.0 + v.pan).min(1.0);
            for f in 0..frames {
                if v.pos >= v.end {
                    break;
                }
                let i = v.pos as usize;
                let fr = (v.pos - i as f64) as f32;
                let j = ((i + 1) as f64).min(n - 1.0) as usize;
                let l = src[2 * i] * (1.0 - fr) + src[2 * j] * fr;
                let r = src[2 * i + 1] * (1.0 - fr) + src[2 * j + 1] * fr;
                let mut g = v.gain.value();
                if !v.looped && v.fade_out > 0.0 {
                    let left = ((v.end - v.pos) / v.clip.rate as f64) as f32;
                    if left < v.fade_out {
                        g *= v.fade_out.max(1e-3).recip() * left;
                    }
                }
                g *= master;
                out[2 * f] += l * g * pl;
                out[2 * f + 1] += r * g * pr;
                v.gain.t += dt;
                v.rate.t += dt;
                v.pos += step * v.rate.value().max(0.05) as f64;
                if v.pos >= v.end && v.looped {
                    v.pos = v.start + (v.pos - v.end);
                }
                if v.stop_after_ramp && v.gain.done() {
                    v.pos = v.end;
                    break;
                }
            }
        }
        self.voices.retain(|v| v.pos < v.end);
        let pk = out.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        let k = if routes.contains(&Route::Foh) { 0 } else { 1 };
        self.peak[k] = self.peak[k].max(pk);
        for s in out.iter_mut() {
            *s = s.clamp(-1.0, 1.0);
        }
    }
}

/// Where a cue's sound comes from: a file on disk, or bytes kept inside the project.
pub enum Source {
    File(std::path::PathBuf),
    Bytes(Vec<u8>, String),
}

/// Decoded sounds and the outputs that play them.
pub struct AudioSystem {
    pub mixer: Arc<Mutex<Mixer>>,
    outs: Vec<Output>,
    pub clips: Arc<Mutex<HashMap<String, Result<Arc<Clip>, String>>>>,
    loading: Vec<String>,
    pub error: Option<String>,
    pub devices_in_use: (String, String),
}

impl Default for AudioSystem {
    fn default() -> Self {
        AudioSystem { mixer: Arc::new(Mutex::new(Mixer::default())), outs: Vec::new(), clips: Arc::new(Mutex::new(HashMap::new())), loading: Vec::new(), error: None, devices_in_use: (String::new(), String::new()) }
    }
}

impl AudioSystem {
    /// Start decoding a sound in the background (once per key).
    pub fn load(&mut self, key: &str, src: Source) {
        if self.loading.iter().any(|k| k == key) {
            return;
        }
        self.loading.push(key.to_string());
        let clips = self.clips.clone();
        let key = key.to_string();
        std::thread::spawn(move || {
            let r = match src {
                Source::File(p) => {
                    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                    std::fs::read(&p).map_err(|e| format!("Can't read {} ({e})", p.display())).and_then(|b| decode(b, &ext))
                }
                Source::Bytes(b, ext) => decode(b, &ext),
            };
            clips.lock().unwrap().insert(key, r.map(Arc::new));
        });
    }

    /// Forget a sound (its file changed).
    pub fn forget(&mut self, key: &str) {
        self.loading.retain(|k| k != key);
        self.clips.lock().unwrap().remove(key);
    }

    pub fn clip(&self, key: &str) -> Option<Result<Arc<Clip>, String>> {
        self.clips.lock().unwrap().get(key).cloned()
    }

    #[allow(dead_code)]
    pub fn is_loading(&self, key: &str) -> bool {
        self.loading.iter().any(|k| k == key) && self.clip(key).is_none()
    }

    /// Open the sound outputs (FOH, and Stage Monitor if it is a different device).
    pub fn start(&mut self, foh: &str, monitor: &str) {
        if !self.outs.is_empty() && self.devices_in_use == (foh.to_string(), monitor.to_string()) {
            return;
        }
        self.outs.clear();
        self.error = None;
        let separate = !monitor.is_empty() && monitor != foh;
        let foh_routes = if separate { vec![Route::Foh] } else { vec![Route::Foh, Route::Monitor] };
        match Output::open(foh, self.mixer.clone(), foh_routes) {
            Ok(o) => self.outs.push(o),
            Err(e) => self.error = Some(format!("Sound output: {e}")),
        }
        if separate {
            match Output::open(monitor, self.mixer.clone(), vec![Route::Monitor]) {
                Ok(o) => self.outs.push(o),
                Err(e) => self.error = Some(format!("Stage monitor output: {e}")),
            }
        }
        self.devices_in_use = (foh.to_string(), monitor.to_string());
    }
}

/// Sound output devices on this computer ("" = the system default).
pub fn output_devices() -> Vec<String> {
    imp::devices()
}

pub struct Output {
    stop: Arc<AtomicBool>,
    #[allow(dead_code)]
    inner: imp::Handle,
}

impl Output {
    fn open(device: &str, mixer: Arc<Mutex<Mixer>>, routes: Vec<Route>) -> Result<Output, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let inner = imp::open(device, mixer, routes, stop.clone())?;
        Ok(Output { stop, inner })
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

/// 20 ms blocks.
const BLOCK: usize = 960;

// ---------------------------------------------------------------------------- Windows

#[cfg(windows)]
mod imp {
    use super::*;

    #[repr(C)]
    struct WaveFormatEx {
        tag: u16,
        channels: u16,
        rate: u32,
        bytes_per_sec: u32,
        align: u16,
        bits: u16,
        size: u16,
    }

    #[repr(C)]
    struct WaveHdr {
        data: *mut u8,
        len: u32,
        recorded: u32,
        user: usize,
        flags: u32,
        loops: u32,
        next: *mut WaveHdr,
        reserved: usize,
    }

    #[repr(C)]
    struct WaveOutCaps {
        mid: u16,
        pid: u16,
        version: u32,
        name: [u16; 32],
        formats: u32,
        channels: u16,
        reserved: u16,
        support: u32,
    }

    #[link(name = "winmm")]
    extern "system" {
        fn waveOutGetNumDevs() -> u32;
        fn waveOutGetDevCapsW(id: usize, caps: *mut WaveOutCaps, size: u32) -> u32;
        fn waveOutOpen(h: *mut isize, id: u32, fmt: *const WaveFormatEx, cb: usize, inst: usize, flags: u32) -> u32;
        fn waveOutPrepareHeader(h: isize, hdr: *mut WaveHdr, size: u32) -> u32;
        fn waveOutUnprepareHeader(h: isize, hdr: *mut WaveHdr, size: u32) -> u32;
        fn waveOutWrite(h: isize, hdr: *mut WaveHdr, size: u32) -> u32;
        fn waveOutReset(h: isize) -> u32;
        fn waveOutClose(h: isize) -> u32;
    }

    pub struct Handle;

    fn name_of(id: u32) -> Option<String> {
        let mut c: WaveOutCaps = unsafe { std::mem::zeroed() };
        if unsafe { waveOutGetDevCapsW(id as usize, &mut c, std::mem::size_of::<WaveOutCaps>() as u32) } != 0 {
            return None;
        }
        let n = c.name.iter().position(|x| *x == 0).unwrap_or(32);
        Some(String::from_utf16_lossy(&c.name[..n]))
    }

    pub fn devices() -> Vec<String> {
        (0..unsafe { waveOutGetNumDevs() }).filter_map(name_of).collect()
    }

    pub fn open(device: &str, mixer: Arc<Mutex<Mixer>>, routes: Vec<Route>, stop: Arc<AtomicBool>) -> Result<Handle, String> {
        let id = if device.is_empty() {
            u32::MAX // WAVE_MAPPER: the default device
        } else {
            (0..unsafe { waveOutGetNumDevs() }).find(|i| name_of(*i).as_deref() == Some(device)).ok_or("That sound device isn't connected")?
        };
        let fmt = WaveFormatEx { tag: 1, channels: 2, rate: OUT_RATE, bytes_per_sec: OUT_RATE * 4, align: 4, bits: 16, size: 0 };
        let mut h: isize = 0;
        let r = unsafe { waveOutOpen(&mut h, id, &fmt, 0, 0, 0) };
        if r != 0 {
            return Err(format!("couldn't open the sound device (error {r})"));
        }
        std::thread::spawn(move || {
            const N: usize = 4;
            let mut bufs: Vec<Vec<i16>> = (0..N).map(|_| vec![0i16; BLOCK * 2]).collect();
            let mut hdrs: Vec<WaveHdr> = (0..N).map(|_| unsafe { std::mem::zeroed() }).collect();
            let mut mix = vec![0f32; BLOCK * 2];
            let sz = std::mem::size_of::<WaveHdr>() as u32;
            let fill = |b: &mut Vec<i16>, mix: &mut Vec<f32>| {
                mixer.lock().unwrap().render(&routes, mix);
                for (o, s) in b.iter_mut().zip(mix.iter()) {
                    *o = (s * 32767.0) as i16;
                }
            };
            for i in 0..N {
                fill(&mut bufs[i], &mut mix);
                hdrs[i].data = bufs[i].as_mut_ptr() as *mut u8;
                hdrs[i].len = (BLOCK * 4) as u32;
                unsafe {
                    waveOutPrepareHeader(h, &mut hdrs[i], sz);
                    waveOutWrite(h, &mut hdrs[i], sz);
                }
            }
            while !stop.load(Ordering::SeqCst) {
                let mut any = false;
                for i in 0..N {
                    // WHDR_DONE
                    if unsafe { std::ptr::read_volatile(&hdrs[i].flags) } & 1 != 0 {
                        fill(&mut bufs[i], &mut mix);
                        unsafe { waveOutWrite(h, &mut hdrs[i], sz) };
                        any = true;
                    }
                }
                if !any {
                    std::thread::sleep(std::time::Duration::from_millis(3));
                }
            }
            unsafe {
                waveOutReset(h);
                for hd in hdrs.iter_mut() {
                    waveOutUnprepareHeader(h, hd, sz);
                }
                waveOutClose(h);
            }
        });
        Ok(Handle)
    }
}

// ---------------------------------------------------------------------------- Linux

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use super::*;
    use std::ffi::{c_char, c_int, c_void, CString};

    #[link(name = "dl")]
    extern "C" {
        fn dlopen(file: *const c_char, flag: c_int) -> *mut c_void;
        fn dlsym(h: *mut c_void, name: *const c_char) -> *mut c_void;
    }

    #[repr(C)]
    struct SampleSpec {
        format: c_int,
        rate: u32,
        channels: u8,
    }

    #[repr(C)]
    struct BufferAttr {
        maxlength: u32,
        tlength: u32,
        prebuf: u32,
        minreq: u32,
        fragsize: u32,
    }

    type NewFn = unsafe extern "C" fn(*const c_char, *const c_char, c_int, *const c_char, *const c_char, *const SampleSpec, *const c_void, *const BufferAttr, *mut c_int) -> *mut c_void;
    type WriteFn = unsafe extern "C" fn(*mut c_void, *const c_void, usize, *mut c_int) -> c_int;
    type FreeFn = unsafe extern "C" fn(*mut c_void);

    pub struct Handle;

    /// PulseAudio / PipeWire sinks can't be listed without the full client library; the
    /// default output is used, or a sink name typed in the Network tab.
    pub fn devices() -> Vec<String> {
        Vec::new()
    }

    pub fn open(device: &str, mixer: Arc<Mutex<Mixer>>, routes: Vec<Route>, stop: Arc<AtomicBool>) -> Result<Handle, String> {
        unsafe {
            let lib = dlopen(c"libpulse-simple.so.0".as_ptr(), 2);
            if lib.is_null() {
                return Err("PulseAudio / PipeWire (libpulse-simple.so.0) isn't installed".into());
            }
            let f_new = dlsym(lib, c"pa_simple_new".as_ptr());
            let f_write = dlsym(lib, c"pa_simple_write".as_ptr());
            let f_free = dlsym(lib, c"pa_simple_free".as_ptr());
            if f_new.is_null() || f_write.is_null() || f_free.is_null() {
                return Err("libpulse-simple is incomplete".into());
            }
            let f_new: NewFn = std::mem::transmute(f_new);
            let f_write: WriteFn = std::mem::transmute(f_write);
            let f_free: FreeFn = std::mem::transmute(f_free);
            let spec = SampleSpec { format: 5 /* FLOAT32LE */, rate: OUT_RATE, channels: 2 };
            let attr = BufferAttr { maxlength: u32::MAX, tlength: (BLOCK * 8 * 3) as u32, prebuf: u32::MAX, minreq: u32::MAX, fragsize: u32::MAX };
            let dev = CString::new(device).unwrap_or_default();
            let mut err: c_int = 0;
            let s = f_new(
                std::ptr::null(),
                c"Stagecraft 3D".as_ptr(),
                1,
                if device.is_empty() { std::ptr::null() } else { dev.as_ptr() },
                c"Show cues".as_ptr(),
                &spec,
                std::ptr::null(),
                &attr,
                &mut err,
            );
            if s.is_null() {
                return Err(format!("couldn't connect to the sound server (error {err})"));
            }
            let sp = s as usize;
            std::thread::spawn(move || {
                let mut mix = vec![0f32; BLOCK * 2];
                while !stop.load(Ordering::SeqCst) {
                    mixer.lock().unwrap().render(&routes, &mut mix);
                    let mut e: c_int = 0;
                    if f_write(sp as *mut c_void, mix.as_ptr() as *const c_void, mix.len() * 4, &mut e) < 0 {
                        break;
                    }
                }
                f_free(sp as *mut c_void);
            });
            Ok(Handle)
        }
    }
}

// ---------------------------------------------------------------------------- macOS

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use std::ffi::c_void;

    #[repr(C)]
    struct Asbd {
        rate: f64,
        format_id: u32,
        flags: u32,
        bytes_per_packet: u32,
        frames_per_packet: u32,
        bytes_per_frame: u32,
        channels: u32,
        bits: u32,
        reserved: u32,
    }

    #[repr(C)]
    struct AqBuffer {
        capacity: u32,
        data: *mut c_void,
        size: u32,
        user: *mut c_void,
        desc_capacity: u32,
        descs: *mut c_void,
        desc_count: u32,
    }

    type Cb = extern "C" fn(*mut c_void, *mut c_void, *mut AqBuffer);

    #[link(name = "AudioToolbox", kind = "framework")]
    extern "C" {
        fn AudioQueueNewOutput(fmt: *const Asbd, cb: Cb, user: *mut c_void, rl: *const c_void, mode: *const c_void, flags: u32, out: *mut *mut c_void) -> i32;
        fn AudioQueueAllocateBuffer(q: *mut c_void, size: u32, out: *mut *mut AqBuffer) -> i32;
        fn AudioQueueEnqueueBuffer(q: *mut c_void, b: *mut AqBuffer, n: u32, d: *const c_void) -> i32;
        fn AudioQueueStart(q: *mut c_void, t: *const c_void) -> i32;
        fn AudioQueueStop(q: *mut c_void, immediate: u8) -> i32;
        fn AudioQueueDispose(q: *mut c_void, immediate: u8) -> i32;
    }

    struct Ctx {
        mixer: Arc<Mutex<Mixer>>,
        routes: Vec<Route>,
        stop: Arc<AtomicBool>,
    }

    pub struct Handle {
        q: *mut c_void,
        ctx: *mut Ctx,
    }

    unsafe impl Send for Handle {}

    impl Drop for Handle {
        fn drop(&mut self) {
            unsafe {
                AudioQueueStop(self.q, 1);
                AudioQueueDispose(self.q, 1);
                drop(Box::from_raw(self.ctx));
            }
        }
    }

    extern "C" fn callback(user: *mut c_void, q: *mut c_void, b: *mut AqBuffer) {
        unsafe {
            let ctx = &*(user as *const Ctx);
            let n = (*b).capacity as usize / 4;
            let out = std::slice::from_raw_parts_mut((*b).data as *mut f32, n);
            if ctx.stop.load(Ordering::SeqCst) {
                out.iter_mut().for_each(|s| *s = 0.0);
            } else {
                ctx.mixer.lock().unwrap().render(&ctx.routes, out);
            }
            (*b).size = (*b).capacity;
            AudioQueueEnqueueBuffer(q, b, 0, std::ptr::null());
        }
    }

    /// The Mac plays on its current default output.
    pub fn devices() -> Vec<String> {
        Vec::new()
    }

    pub fn open(_device: &str, mixer: Arc<Mutex<Mixer>>, routes: Vec<Route>, stop: Arc<AtomicBool>) -> Result<Handle, String> {
        let fmt = Asbd {
            rate: OUT_RATE as f64,
            format_id: u32::from_be_bytes(*b"lpcm"),
            flags: 1 | 8, // float, packed
            bytes_per_packet: 8,
            frames_per_packet: 1,
            bytes_per_frame: 8,
            channels: 2,
            bits: 32,
            reserved: 0,
        };
        unsafe {
            let ctx = Box::into_raw(Box::new(Ctx { mixer, routes, stop }));
            let mut q: *mut c_void = std::ptr::null_mut();
            let r = AudioQueueNewOutput(&fmt, callback, ctx as *mut c_void, std::ptr::null(), std::ptr::null(), 0, &mut q);
            if r != 0 {
                drop(Box::from_raw(ctx));
                return Err(format!("couldn't open sound output (error {r})"));
            }
            for _ in 0..3 {
                let mut b: *mut AqBuffer = std::ptr::null_mut();
                if AudioQueueAllocateBuffer(q, (BLOCK * 8) as u32, &mut b) == 0 {
                    callback(ctx as *mut c_void, q, b);
                }
            }
            AudioQueueStart(q, std::ptr::null());
            Ok(Handle { q, ctx })
        }
    }
}

/// Base64 (for sounds kept inside the project file).
pub fn b64_encode(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len() * 4 / 3 + 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}

pub fn b64_decode(s: &str) -> Vec<u8> {
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    };
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.bytes() {
        if let Some(v) = val(c) {
            acc = (acc << 6) | v;
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                out.push((acc >> bits) as u8);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(secs: f32) -> Vec<u8> {
        let n = (secs * 8000.0) as u32;
        let mut b = Vec::new();
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36 + n * 2).to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&[1, 0, 1, 0]);
        b.extend_from_slice(&8000u32.to_le_bytes());
        b.extend_from_slice(&16000u32.to_le_bytes());
        b.extend_from_slice(&[2, 0, 16, 0]);
        b.extend_from_slice(b"data");
        b.extend_from_slice(&(n * 2).to_le_bytes());
        for i in 0..n {
            b.extend_from_slice(&(((i as f32 * 0.3).sin() * 16000.0) as i16).to_le_bytes());
        }
        b
    }

    #[test]
    fn decodes_a_wav_to_stereo() {
        let c = decode(wav(0.5), "wav").unwrap();
        assert_eq!(c.rate, 8000);
        assert!((c.secs - 0.5).abs() < 0.01);
        assert_eq!(c.data[0], c.data[1]);
        assert!(decode(b"not audio at all".to_vec(), "wav").is_err());
    }

    #[test]
    fn mixer_fades_and_finishes() {
        let clip = Arc::new(decode(wav(0.2), "wav").unwrap());
        let mut m = Mixer::default();
        let o = PlayOpts { gain: 1.0, pan: 0.0, route: Route::Foh, start: 0.0, end: 0.0, looped: false, fade_in: 0.1, fade_out: 0.0, curve: Curve::Linear };
        let id = m.play(1, clip.clone(), &o);
        let mut buf = vec![0f32; 960];
        m.render(&[Route::Foh], &mut buf);
        assert!(buf[2].abs() < 0.01, "fade in starts silent");
        assert!(m.is_playing(id));
        // Monitor-only rendering doesn't advance FOH voices.
        m.render(&[Route::Monitor], &mut buf);
        assert!(buf.iter().all(|s| *s == 0.0));
        for _ in 0..30 {
            m.render(&[Route::Foh], &mut buf);
        }
        assert!(!m.is_playing(id), "0.2 s clip is over after 0.3 s");
        // Looping keeps going; a fade with stop ends it.
        let o2 = PlayOpts { looped: true, fade_in: 0.0, ..o };
        let id2 = m.play(2, clip, &o2);
        for _ in 0..30 {
            m.render(&[Route::Foh], &mut buf);
        }
        assert!(m.is_playing(id2));
        m.fade(Some(2), 0.0, None, 0.05, Curve::Linear, true);
        for _ in 0..10 {
            m.render(&[Route::Foh], &mut buf);
        }
        assert!(!m.is_playing(id2));
    }

    #[test]
    fn base64_round_trip() {
        for n in 0..10 {
            let b: Vec<u8> = (0..n).map(|i| (i * 37 + 5) as u8).collect();
            assert_eq!(b64_decode(&b64_encode(&b)), b);
        }
        assert_eq!(b64_encode(b"Man"), "TWFu");
    }
}

/// Opens this computer's real sound output and plays a silent clip through it: the clip only
/// finishes if the device keeps asking the mixer for sound. Run with `cargo test -- --ignored`.
#[cfg(test)]
#[test]
#[ignore]
fn real_output_pulls_sound() {
    let mut a = AudioSystem::default();
    a.start("", "");
    assert!(a.error.is_none(), "{:?}", a.error);
    let clip = Arc::new(Clip { data: vec![0.0; 2 * 9600], rate: 48_000, secs: 0.2 });
    let o = PlayOpts { gain: 0.0, pan: 0.0, route: Route::Foh, start: 0.0, end: 0.0, looped: false, fade_in: 0.0, fade_out: 0.0, curve: Curve::Linear };
    let id = a.mixer.lock().unwrap().play(1, clip, &o);
    std::thread::sleep(std::time::Duration::from_millis(900));
    assert!(!a.mixer.lock().unwrap().is_playing(id), "the sound device didn't take the samples");
}
