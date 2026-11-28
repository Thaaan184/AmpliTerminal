use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use ampli_dsp::util::sanitize_sample;
use hound::{SampleFormat, WavSpec, WavWriter};
use rtrb::{Producer, RingBuffer};

#[derive(Debug, Clone)]
pub struct RecorderSummary {
    pub path: String,
    pub written_frames: u64,
    pub dropped_frames: u64,
}

pub struct WavRecorder {
    path: String,
    producer: Producer<f32>,
    dropped_frames: Arc<AtomicU64>,
    written_frames: Arc<AtomicU64>,
    stop_flag: Arc<AtomicBool>,
    worker: Option<JoinHandle<Result<(), String>>>,
}

impl WavRecorder {
    pub fn start(path: &Path, sample_rate: u32) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create recordings dir failed: {e}"))?;
        }
        let spec = WavSpec {
            channels: 2,
            sample_rate,
            bits_per_sample: 24,
            sample_format: SampleFormat::Int,
        };
        let mut writer =
            WavWriter::create(path, spec).map_err(|e| format!("create WAV failed: {e}"))?;

        let (producer, mut consumer) = RingBuffer::<f32>::new(32_768 * 2);
        let dropped_frames = Arc::new(AtomicU64::new(0));
        let written_frames = Arc::new(AtomicU64::new(0));
        let stop_flag = Arc::new(AtomicBool::new(false));

        let wf = Arc::clone(&written_frames);
        let sf = Arc::clone(&stop_flag);

        let worker = thread::Builder::new()
            .name("ampli-wav-writer".into())
            .spawn(move || -> Result<(), String> {
                let scale = 8_388_607.0_f32;
                loop {
                    let avail = consumer.slots() / 2;
                    if avail > 0 {
                        if let Ok(chunk) = consumer.read_chunk(avail * 2) {
                            let (s1, s2) = chunk.as_slices();
                            for &s in s1.iter().chain(s2.iter()) {
                                let i24 = (sanitize_sample(s).clamp(-1.0, 1.0) * scale).round() as i32;
                                writer.write_sample(i24).map_err(|e| format!("wav write: {e}"))?;
                            }
                            chunk.commit_all();
                            wf.fetch_add(avail as u64, Ordering::Relaxed);
                        }
                    } else if sf.load(Ordering::Acquire) {
                        break;
                    } else {
                        thread::sleep(std::time::Duration::from_millis(5));
                    }
                }
                writer.finalize().map_err(|e| format!("wav finalize: {e}"))
            })
            .map_err(|e| format!("spawn wav writer failed: {e}"))?;

        Ok(Self {
            path: path.display().to_string(),
            producer,
            dropped_frames,
            written_frames,
            stop_flag,
            worker: Some(worker),
        })
    }

    /// Zero-allocation audio-thread push. Never blocks; increments `dropped_frames` on full ring.
    #[inline]
    pub fn push_audio(&mut self, left: &[f32], right: &[f32]) {
        let frames = left.len().min(right.len());
        let avail = self.producer.slots() / 2;
        if frames > avail {
            self.dropped_frames.fetch_add((frames - avail) as u64, Ordering::Relaxed);
        }
        let to_write = frames.min(avail);
        if to_write == 0 {
            return;
        }
        if let Ok(chunk) = self.producer.write_chunk_uninit(to_write * 2) {
            chunk.fill_from_iter((0..to_write).flat_map(|i| [sanitize_sample(left[i]), sanitize_sample(right[i])]));
        }
    }

    pub fn elapsed_sec(&self, sample_rate: u32) -> f32 {
        self.written_frames.load(Ordering::Relaxed) as f32 / sample_rate.max(1) as f32
    }

    pub fn stop(mut self) -> Result<RecorderSummary, String> {
        self.stop_flag.store(true, Ordering::Release);
        if let Some(h) = self.worker.take() {
            h.join().map_err(|_| "wav writer panicked".to_string())??;
        }
        Ok(RecorderSummary {
            path: self.path.clone(),
            written_frames: self.written_frames.load(Ordering::Relaxed),
            dropped_frames: self.dropped_frames.load(Ordering::Relaxed),
        })
    }
}
