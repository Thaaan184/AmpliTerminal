use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use ampli_dsp::util::sanitize_sample;
use rtrb::{Consumer, RingBuffer};
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

#[derive(Debug, Clone)]
pub struct BackingState {
    pub loaded_path: Option<String>,
    pub playing: bool,
    pub position_sec: f32,
    pub duration_sec: f32,
    pub loop_a_sec: Option<f32>,
    pub loop_b_sec: Option<f32>,
    pub speed: f32,
}

struct SharedBacking {
    playing: AtomicBool,
    speed_bits: AtomicU32,
    position_frames: AtomicU64,
    total_frames: AtomicU64,
    seek_target_frame: AtomicU64,
    seek_requested: AtomicBool,
    loop_a_frame: AtomicU64,
    loop_b_frame: AtomicU64,
    shutdown: AtomicBool,
}

pub struct BackingPlayer {
    engine_sr: u32,
    consumer: Option<Consumer<f32>>,
    shared: Arc<SharedBacking>,
    worker: Option<JoinHandle<()>>,
    loaded_path: Option<String>,
    last_l: f32,
    last_r: f32,
}

impl BackingPlayer {
    pub fn new(engine_sr: u32) -> Self {
        Self {
            engine_sr: engine_sr.max(8_000),
            consumer: None,
            shared: Arc::new(SharedBacking {
                playing: AtomicBool::new(false),
                speed_bits: AtomicU32::new(1.0_f32.to_bits()),
                position_frames: AtomicU64::new(0),
                total_frames: AtomicU64::new(0),
                seek_target_frame: AtomicU64::new(0),
                seek_requested: AtomicBool::new(false),
                loop_a_frame: AtomicU64::new(u64::MAX),
                loop_b_frame: AtomicU64::new(u64::MAX),
                shutdown: AtomicBool::new(false),
            }),
            worker: None,
            loaded_path: None,
            last_l: 0.0,
            last_r: 0.0,
        }
    }

    pub fn load_file(&mut self, path: &Path) -> Result<(), String> {
        self.stop_worker();
        let (samples_l, samples_r) = decode_and_resample_file(path, self.engine_sr)?;
        let total = samples_l.len() as u64;
        self.shared.total_frames.store(total, Ordering::Relaxed);
        self.shared.position_frames.store(0, Ordering::Relaxed);
        self.shared.playing.store(false, Ordering::Relaxed);
        self.shared.shutdown.store(false, Ordering::Relaxed);
        self.loaded_path = Some(path.display().to_string());

        let (mut prod, cons) = RingBuffer::<f32>::new(4096 * 2);
        self.consumer = Some(cons);
        let shared = Arc::clone(&self.shared);

        let handle = thread::Builder::new()
            .name("ampli-backing-feed".into())
            .spawn(move || {
                let mut cursor = 0.0_f64;
                while !shared.shutdown.load(Ordering::Relaxed) {
                    if shared.seek_requested.swap(false, Ordering::AcqRel) {
                        cursor = (shared.seek_target_frame.load(Ordering::Relaxed) as f64)
                            .min(total.saturating_sub(1) as f64);
                    }
                    if !shared.playing.load(Ordering::Relaxed) || total == 0 {
                        thread::sleep(std::time::Duration::from_millis(8));
                        continue;
                    }
                    let loop_a = shared.loop_a_frame.load(Ordering::Relaxed);
                    let loop_b = shared.loop_b_frame.load(Ordering::Relaxed);
                    let speed = f32::from_bits(shared.speed_bits.load(Ordering::Relaxed)).clamp(0.5, 1.5) as f64;

                    let avail_frames = prod.slots() / 2;
                    if avail_frames < 128 {
                        thread::sleep(std::time::Duration::from_millis(3));
                        continue;
                    }
                    let batch = avail_frames.min(512);
                    if let Ok(chunk) = prod.write_chunk_uninit(batch * 2) {
                        let mut out_vec = Vec::with_capacity(batch * 2);
                        for _ in 0..batch {
                            if loop_a < loop_b && loop_b <= total && cursor >= loop_b as f64 {
                                cursor = loop_a as f64;
                            } else if cursor >= total as f64 {
                                cursor = 0.0;
                            }
                            let i0 = (cursor.floor() as usize).min(samples_l.len().saturating_sub(1));
                            let i1 = (i0 + 1).min(samples_l.len().saturating_sub(1));
                            let frac = (cursor - i0 as f64) as f32;
                            let l = samples_l[i0] + (samples_l[i1] - samples_l[i0]) * frac;
                            let r = samples_r[i0] + (samples_r[i1] - samples_r[i0]) * frac;
                            out_vec.push(sanitize_sample(l));
                            out_vec.push(sanitize_sample(r));
                            cursor += speed;
                        }
                        shared.position_frames.store(cursor as u64, Ordering::Relaxed);
                        chunk.fill_from_iter(out_vec);
                    }
                }
            })
            .map_err(|e| format!("spawn backing thread failed: {e}"))?;
        self.worker = Some(handle);
        Ok(())
    }

    pub fn play(&self) {
        self.shared.playing.store(true, Ordering::Relaxed);
    }

    pub fn pause(&self) {
        self.shared.playing.store(false, Ordering::Relaxed);
    }

    pub fn seek(&self, sec: f32) {
        let frame = (sec.max(0.0) * self.engine_sr as f32) as u64;
        self.shared.seek_target_frame.store(frame, Ordering::Relaxed);
        self.shared.seek_requested.store(true, Ordering::Release);
    }

    pub fn set_loop(&self, a_sec: Option<f32>, b_sec: Option<f32>) {
        let a = a_sec.map(|s| (s.max(0.0) * self.engine_sr as f32) as u64).unwrap_or(u64::MAX);
        let b = b_sec.map(|s| (s.max(0.0) * self.engine_sr as f32) as u64).unwrap_or(u64::MAX);
        self.shared.loop_a_frame.store(a, Ordering::Relaxed);
        self.shared.loop_b_frame.store(b, Ordering::Relaxed);
    }

    pub fn set_speed(&self, rate: f32) {
        self.shared.speed_bits.store(rate.clamp(0.5, 1.5).to_bits(), Ordering::Relaxed);
    }

    pub fn state(&self) -> BackingState {
        let sr = self.engine_sr as f32;
        let la = self.shared.loop_a_frame.load(Ordering::Relaxed);
        let lb = self.shared.loop_b_frame.load(Ordering::Relaxed);
        BackingState {
            loaded_path: self.loaded_path.clone(),
            playing: self.shared.playing.load(Ordering::Relaxed),
            position_sec: self.shared.position_frames.load(Ordering::Relaxed) as f32 / sr,
            duration_sec: self.shared.total_frames.load(Ordering::Relaxed) as f32 / sr,
            loop_a_sec: if la == u64::MAX { None } else { Some(la as f32 / sr) },
            loop_b_sec: if lb == u64::MAX { None } else { Some(lb as f32 / sr) },
            speed: f32::from_bits(self.shared.speed_bits.load(Ordering::Relaxed)),
        }
    }

    /// Zero-allocation pull called on the audio thread.
    pub fn pull_audio(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let n = out_l.len().min(out_r.len());
        if !self.shared.playing.load(Ordering::Relaxed) {
            out_l[..n].fill(0.0);
            out_r[..n].fill(0.0);
            return;
        }
        let Some(cons) = self.consumer.as_mut() else {
            out_l[..n].fill(0.0);
            out_r[..n].fill(0.0);
            return;
        };
        let avail = cons.slots() / 2;
        let read_frames = avail.min(n);
        if read_frames > 0 {
            if let Ok(chunk) = cons.read_chunk(read_frames * 2) {
                let (s1, s2) = chunk.as_slices();
                let mut idx = 0usize;
                for frame_idx in 0..read_frames {
                    let l = if idx < s1.len() { s1[idx] } else { s2[idx - s1.len()] };
                    idx += 1;
                    let r = if idx < s1.len() { s1[idx] } else { s2[idx - s1.len()] };
                    idx += 1;
                    self.last_l = l;
                    self.last_r = r;
                    out_l[frame_idx] = l;
                    out_r[frame_idx] = r;
                }
                chunk.commit_all();
            }
        }
        for i in read_frames..n {
            self.last_l *= 0.99;
            self.last_r *= 0.99;
            out_l[i] = self.last_l;
            out_r[i] = self.last_r;
        }
    }

    fn stop_worker(&mut self) {
        self.shared.shutdown.store(true, Ordering::Relaxed);
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
        self.consumer = None;
    }
}

impl Drop for BackingPlayer {
    fn drop(&mut self) {
        self.stop_worker();
    }
}

fn decode_and_resample_file(path: &Path, target_sr: u32) -> Result<(Vec<f32>, Vec<f32>), String> {
    let file = std::fs::File::open(path).map_err(|e| format!("open backing track failed: {e}"))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|e| format!("probe audio failed: {e}"))?;
    let mut format = probed.format;
    let track = format
        .default_track()
        .ok_or_else(|| "no playable audio track found".to_string())?;
    let track_id = track.id;
    let src_sr = track.codec_params.sample_rate.unwrap_or(target_sr);
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("create decoder failed: {e}"))?;

    let mut left = Vec::new();
    let mut right = Vec::new();

    while let Ok(packet) = format.next_packet() {
        if packet.track_id() != track_id {
            continue;
        }
        let Ok(decoded) = decoder.decode(&packet) else { continue };
        let spec = *decoded.spec();
        let channels = spec.channels.count().max(1);
        let mut sbuf = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
        sbuf.copy_interleaved_ref(decoded);
        let samples = sbuf.samples();
        for frame in samples.chunks_exact(channels) {
            left.push(frame[0]);
            right.push(if channels > 1 { frame[1] } else { frame[0] });
        }
    }

    if src_sr != target_sr && !left.is_empty() {
        let ratio = src_sr as f64 / target_sr as f64;
        let out_len = (left.len() as f64 / ratio).ceil() as usize;
        let mut rl = Vec::with_capacity(out_len);
        let mut rr = Vec::with_capacity(out_len);
        for i in 0..out_len {
            let pos = i as f64 * ratio;
            let idx = (pos.floor() as usize).min(left.len() - 1);
            let idx1 = (idx + 1).min(left.len() - 1);
            let f = (pos - idx as f64) as f32;
            rl.push(left[idx] + (left[idx1] - left[idx]) * f);
            rr.push(right[idx] + (right[idx1] - right[idx]) * f);
        }
        Ok((rl, rr))
    } else {
        Ok((left, right))
    }
}
