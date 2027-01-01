use rodio::source::SeekError;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

#[derive(Debug, Clone)]
pub struct WaveformData {
    pub path: PathBuf,
    /// Stereo peak envelopes: (min, max) in [-1.0, 1.0]
    pub left: Vec<(f32, f32)>,
    pub right: Vec<(f32, f32)>,
    pub ready: bool,
}

impl WaveformData {
    pub fn placeholder(path: PathBuf) -> Self {
        Self {
            path,
            left: Vec::new(),
            right: Vec::new(),
            ready: false,
        }
    }
}

/// Lock-free shared audio processing flags & live stereo peak meters
pub struct AudioMonitorState {
    pub mono: AtomicBool,
    pub ch1_enabled: AtomicBool,
    pub ch2_enabled: AtomicBool,
    pub peak_left_bits: AtomicU32,
    pub peak_right_bits: AtomicU32,
}

impl AudioMonitorState {
    pub fn new() -> Self {
        Self {
            mono: AtomicBool::new(false),
            ch1_enabled: AtomicBool::new(true),
            ch2_enabled: AtomicBool::new(true),
            peak_left_bits: AtomicU32::new(0.0_f32.to_bits()),
            peak_right_bits: AtomicU32::new(0.0_f32.to_bits()),
        }
    }

    pub fn peaks(&self) -> (f32, f32) {
        let l = f32::from_bits(self.peak_left_bits.load(Ordering::Relaxed));
        let r = f32::from_bits(self.peak_right_bits.load(Ordering::Relaxed));
        (l, r)
    }

    pub fn decay_peaks(&self) {
        let l = (f32::from_bits(self.peak_left_bits.load(Ordering::Relaxed)) * 0.86).max(0.0);
        let r = (f32::from_bits(self.peak_right_bits.load(Ordering::Relaxed)) * 0.86).max(0.0);
        self.peak_left_bits.store(l.to_bits(), Ordering::Relaxed);
        self.peak_right_bits.store(r.to_bits(), Ordering::Relaxed);
    }
}

/// Zero-allocation audio tap supporting Mono summing, Channel 1/2 mute, and live peak metering
struct MeteredSource<S>
where
    S: Source<Item = f32>,
{
    inner: S,
    channels: u16,
    frame_cursor: u16,
    pending_right: Option<f32>,
    monitor: Arc<AudioMonitorState>,
}

impl<S> MeteredSource<S>
where
    S: Source<Item = f32>,
{
    fn new(inner: S, monitor: Arc<AudioMonitorState>) -> Self {
        let channels = inner.channels().max(1);
        Self {
            inner,
            channels,
            frame_cursor: 0,
            pending_right: None,
            monitor,
        }
    }

    fn update_peak(slot: &AtomicU32, sample: f32) {
        let abs = sample.abs().min(1.0);
        let current = f32::from_bits(slot.load(Ordering::Relaxed));
        if abs > current {
            slot.store(abs.to_bits(), Ordering::Relaxed);
        }
    }
}

impl<S> Iterator for MeteredSource<S>
where
    S: Source<Item = f32>,
{
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.channels == 2 {
            if let Some(r) = self.pending_right.take() {
                Self::update_peak(&self.monitor.peak_right_bits, r);
                return Some(r);
            }
            let l_raw = self.inner.next()?;
            let r_raw = self.inner.next().unwrap_or(l_raw);

            let ch1 = self.monitor.ch1_enabled.load(Ordering::Relaxed);
            let ch2 = self.monitor.ch2_enabled.load(Ordering::Relaxed);
            let mono = self.monitor.mono.load(Ordering::Relaxed);

            let mut l = if ch1 { l_raw } else { 0.0 };
            let mut r = if ch2 { r_raw } else { 0.0 };

            if mono {
                let sum = (l + r) * 0.5;
                l = sum;
                r = sum;
            }

            Self::update_peak(&self.monitor.peak_left_bits, l);
            self.pending_right = Some(r);
            Some(l)
        } else {
            let s = self.inner.next()?;
            let ch_idx = self.frame_cursor % self.channels;
            self.frame_cursor = (self.frame_cursor + 1) % self.channels;
            let enabled = if ch_idx == 0 {
                self.monitor.ch1_enabled.load(Ordering::Relaxed)
            } else {
                self.monitor.ch2_enabled.load(Ordering::Relaxed)
            };
            let out = if enabled { s } else { 0.0 };
            Self::update_peak(&self.monitor.peak_left_bits, out);
            Self::update_peak(&self.monitor.peak_right_bits, out);
            Some(out)
        }
    }
}

impl<S> Source for MeteredSource<S>
where
    S: Source<Item = f32>,
{
    fn current_frame_len(&self) -> Option<usize> {
        self.inner.current_frame_len()
    }

    fn channels(&self) -> u16 {
        self.inner.channels()
    }

    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.pending_right = None;
        self.frame_cursor = 0;
        self.inner.try_seek(pos)
    }
}

pub struct AudioEngine {
    _stream: Option<OutputStream>,
    stream_handle: Option<OutputStreamHandle>,
    sink: Option<Sink>,
    pub monitor: Arc<AudioMonitorState>,
    pub waveform: Arc<Mutex<WaveformData>>,
    pub current_path: Option<PathBuf>,
    pub duration: Duration,
    pub volume: f32,
    pub muted: bool,
    pub speed: f32,
    pub last_error: Option<String>,
}

impl AudioEngine {
    pub fn new() -> Self {
        let (stream, handle, err) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h), None),
            Err(e) => (None, None, Some(format!("Audio device unavailable: {e}"))),
        };

        Self {
            _stream: stream,
            stream_handle: handle,
            sink: None,
            monitor: Arc::new(AudioMonitorState::new()),
            waveform: Arc::new(Mutex::new(WaveformData::placeholder(PathBuf::new()))),
            current_path: None,
            duration: Duration::ZERO,
            volume: 0.85,
            muted: false,
            speed: 1.0,
            last_error: err,
        }
    }

    pub fn load_and_play(&mut self, path: &Path, known_duration_secs: f32, autoplay: bool) -> Result<(), String> {
        let Some(handle) = &self.stream_handle else {
            let msg = "No Windows audio output device initialized.".to_string();
            self.last_error = Some(msg.clone());
            return Err(msg);
        };

        let file = File::open(path).map_err(|e| {
            let msg = format!("Could not open file: {e}");
            self.last_error = Some(msg.clone());
            msg
        })?;

        let decoder = Decoder::new(BufReader::new(file)).map_err(|e| {
            let msg = format!("Corrupted or unsupported audio file: {e}");
            self.last_error = Some(msg.clone());
            msg
        })?;

        let decoded_duration = decoder.total_duration();
        let effective_duration = if known_duration_secs > 0.1 {
            Duration::from_secs_f32(known_duration_secs)
        } else {
            decoded_duration.unwrap_or(Duration::ZERO)
        };

        if let Some(old) = self.sink.take() {
            old.stop();
        }

        let sink = Sink::try_new(handle).map_err(|e| {
            let msg = format!("Failed to create audio sink: {e}");
            self.last_error = Some(msg.clone());
            msg
        })?;

        let metered = MeteredSource::new(decoder.convert_samples::<f32>(), self.monitor.clone());
        sink.append(metered);
        sink.set_volume(if self.muted { 0.0 } else { self.volume });
        sink.set_speed(self.speed);
        if !autoplay {
            sink.pause();
        }

        self.sink = Some(sink);
        self.current_path = Some(path.to_path_buf());
        self.duration = effective_duration;
        self.last_error = None;

        // Kick off asynchronous waveform peak extraction
        self.spawn_waveform_extraction(path.to_path_buf());
        Ok(())
    }

    fn spawn_waveform_extraction(&self, path: PathBuf) {
        let target = self.waveform.clone();
        if let Ok(mut guard) = target.lock() {
            *guard = WaveformData::placeholder(path.clone());
        }

        thread::spawn(move || {
            if let Ok((left, right)) = extract_stereo_waveform(&path, 480) {
                if let Ok(mut guard) = target.lock() {
                    if guard.path == path {
                        guard.left = left;
                        guard.right = right;
                        guard.ready = true;
                    }
                }
            }
        });
    }

    pub fn toggle_play_pause(&self) {
        if let Some(sink) = &self.sink {
            if sink.is_paused() {
                sink.play();
            } else {
                sink.pause();
            }
        }
    }

    pub fn is_playing(&self) -> bool {
        self.sink
            .as_ref()
            .map(|s| !s.is_paused() && !s.empty())
            .unwrap_or(false)
    }

    pub fn is_finished(&self) -> bool {
        self.sink.as_ref().map(|s| s.empty()).unwrap_or(false) && self.current_path.is_some()
    }

    pub fn position(&self) -> Duration {
        self.sink
            .as_ref()
            .map(|s| s.get_pos())
            .unwrap_or(Duration::ZERO)
    }

    pub fn seek(&mut self, target: Duration) {
        let clamped = if !self.duration.is_zero() {
            target.min(self.duration)
        } else {
            target
        };
        if let Some(sink) = &self.sink {
            if let Err(err) = sink.try_seek(clamped) {
                self.last_error = Some(format!("Seek not supported for this stream: {err}"));
            }
        }
    }

    pub fn set_volume(&mut self, vol: f32) {
        self.volume = vol.clamp(0.0, 1.0);
        if let Some(sink) = &self.sink {
            sink.set_volume(if self.muted { 0.0 } else { self.volume });
        }
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        if let Some(sink) = &self.sink {
            sink.set_volume(if self.muted { 0.0 } else { self.volume });
        }
    }

    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed.clamp(0.5, 2.0);
        if let Some(sink) = &self.sink {
            sink.set_speed(self.speed);
        }
    }

    pub fn sync_channel_flags(&self, mono: bool, ch1: bool, ch2: bool) {
        self.monitor.mono.store(mono, Ordering::Relaxed);
        self.monitor.ch1_enabled.store(ch1, Ordering::Relaxed);
        self.monitor.ch2_enabled.store(ch2, Ordering::Relaxed);
    }

    pub fn volume_db(&self) -> String {
        if self.muted || self.volume <= 0.001 {
            "-∞ dB".to_string()
        } else {
            let db = 20.0 * self.volume.log10();
            format!("{db:+.1} dB")
        }
    }
}

/// Decodes stereo amplitude peaks in a background thread for the Reference-C waveform timeline.
fn extract_stereo_waveform(
    path: &Path,
    buckets: usize,
) -> Result<(Vec<(f32, f32)>, Vec<(f32, f32)>), String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| e.to_string())?;

    let mut format = probed.format;
    let track = format
        .tracks()
        .iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or_else(|| "No decodable audio track".to_string())?;

    let track_id = track.id;
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| e.to_string())?;

    // Collect downsampled peak chunks first to keep RAM footprint tiny even on long FLACs
    let mut raw_l: Vec<(f32, f32)> = Vec::with_capacity(4096);
    let mut raw_r: Vec<(f32, f32)> = Vec::with_capacity(4096);
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    while let Ok(packet) = format.next_packet() {
        if packet.track_id() != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(decoded) => {
                let spec = *decoded.spec();
                let ch = spec.channels.count().max(1);
                let duration = decoded.capacity() as u64;
                let buf = sample_buf.get_or_insert_with(|| SampleBuffer::<f32>::new(duration, spec));
                if buf.capacity() < decoded.frames() * ch {
                    *buf = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
                }
                buf.copy_interleaved_ref(decoded);
                let samples = buf.samples();

                let mut min_l = 0.0_f32;
                let mut max_l = 0.0_f32;
                let mut min_r = 0.0_f32;
                let mut max_r = 0.0_f32;

                // Stride for fast low-CPU extraction
                let step = (ch * 4).max(ch);
                let mut i = 0;
                while i < samples.len() {
                    let l = samples[i];
                    let r = if ch > 1 && i + 1 < samples.len() {
                        samples[i + 1]
                    } else {
                        l
                    };
                    if l < min_l { min_l = l; }
                    if l > max_l { max_l = l; }
                    if r < min_r { min_r = r; }
                    if r > max_r { max_r = r; }
                    i += step;
                }
                raw_l.push((min_l, max_l));
                raw_r.push((min_r, max_r));
            }
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(_) => break,
        }
    }

    if raw_l.is_empty() {
        return Err("Empty waveform".to_string());
    }

    let left = resample_peaks(&raw_l, buckets);
    let right = resample_peaks(&raw_r, buckets);
    Ok((left, right))
}

fn resample_peaks(src: &[(f32, f32)], buckets: usize) -> Vec<(f32, f32)> {
    let mut out = Vec::with_capacity(buckets);
    let len = src.len();
    for b in 0..buckets {
        let start = (b * len) / buckets;
        let end = (((b + 1) * len) / buckets).max(start + 1).min(len);
        let mut mn = 0.0_f32;
        let mut mx = 0.0_f32;
        for &(lo, hi) in &src[start..end] {
            if lo < mn { mn = lo; }
            if hi > mx { mx = hi; }
        }
        out.push((mn.clamp(-1.0, 1.0), mx.clamp(-1.0, 1.0)));
    }
    out
}
