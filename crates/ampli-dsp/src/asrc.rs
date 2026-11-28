use rtrb::{Consumer, Producer, RingBuffer};

use crate::util::sanitize_sample;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsrcStatus {
    Master,
    Locked,
    Drift,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AsrcTelemetry {
    pub ppm: f32,
    pub status: AsrcStatus,
    pub underruns: u32,
    pub overruns: u32,
}

pub struct AsrcProducer {
    producer: Producer<f32>,
    overruns: u32,
}

impl AsrcProducer {
    /// Pushes interleaved stereo frames `[L, R, L, R, ...]` without allocating.
    pub fn push_interleaved_stereo(&mut self, samples: &[f32]) -> usize {
        let frames = samples.len() / 2;
        let avail_frames = self.producer.slots() / 2;
        if frames > avail_frames {
            self.overruns = self.overruns.saturating_add(1);
        }
        let to_write = frames.min(avail_frames) * 2;
        if let Ok(chunk) = self.producer.write_chunk_uninit(to_write) {
            let mut iter = samples[..to_write].iter().copied();
            chunk.fill_from_iter((0..to_write).map(|_| sanitize_sample(iter.next().unwrap_or(0.0))));
        }
        to_write / 2
    }

    pub fn overruns(&self) -> u32 {
        self.overruns
    }
}

pub struct AsrcConsumer {
    consumer: Consumer<f32>,
    target_fill_frames: f32,
    hist_l: [f32; 4],
    hist_r: [f32; 4],
    phase: f32,
    integral: f32,
    smoothed_ppm: f32,
    underruns: u32,
    started: bool,
}

impl AsrcConsumer {
    #[inline]
    fn hermite(y0: f32, y1: f32, y2: f32, y3: f32, t: f32) -> f32 {
        let c0 = y1;
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * t + c2) * t + c1) * t + c0
    }

    #[inline]
    fn pop_frame(&mut self) -> bool {
        if self.consumer.slots() < 2 {
            return false;
        }
        if let Ok(chunk) = self.consumer.read_chunk(2) {
            let (s1, s2) = chunk.as_slices();
            let (l, r) = if s1.len() >= 2 {
                (s1[0], s1[1])
            } else {
                (s1[0], s2[0])
            };
            chunk.commit_all();
            self.hist_l.copy_within(1..4, 0);
            self.hist_r.copy_within(1..4, 0);
            self.hist_l[3] = sanitize_sample(l);
            self.hist_r[3] = sanitize_sample(r);
            true
        } else {
            false
        }
    }

    pub fn pull_resampled(&mut self, out_l: &mut [f32], out_r: &mut [f32]) -> AsrcTelemetry {
        let frames = out_l.len().min(out_r.len());
        let avail_frames = (self.consumer.slots() / 2) as f32;
        if !self.started {
            if avail_frames < self.target_fill_frames * 0.5 {
                out_l[..frames].fill(0.0);
                out_r[..frames].fill(0.0);
                return AsrcTelemetry {
                    ppm: 0.0,
                    status: AsrcStatus::Locked,
                    underruns: 0,
                    overruns: 0,
                };
            }
            self.started = true;
        }
        let err = avail_frames - self.target_fill_frames;

        // Damped PI clock-drift controller
        self.integral = (self.integral + err * 0.000008).clamp(-0.005, 0.005);
        let ratio = (1.0 + err * 0.00035 + self.integral).clamp(0.995, 1.005);
        let ppm = (ratio - 1.0) * 1_000_000.0;
        self.smoothed_ppm = self.smoothed_ppm * 0.92 + ppm * 0.08;

        for i in 0..frames {
            while self.phase >= 1.0 {
                if !self.pop_frame() {
                    self.underruns = self.underruns.saturating_add(1);
                    self.phase = 0.0;
                    break;
                }
                self.phase -= 1.0;
            }
            out_l[i] = sanitize_sample(Self::hermite(
                self.hist_l[0],
                self.hist_l[1],
                self.hist_l[2],
                self.hist_l[3],
                self.phase,
            ));
            out_r[i] = sanitize_sample(Self::hermite(
                self.hist_r[0],
                self.hist_r[1],
                self.hist_r[2],
                self.hist_r[3],
                self.phase,
            ));
            self.phase += ratio;
        }

        let drift_alert = err.abs() > self.target_fill_frames * 0.75 || self.underruns > 0;
        AsrcTelemetry {
            ppm: self.smoothed_ppm,
            status: if drift_alert { AsrcStatus::Drift } else { AsrcStatus::Locked },
            underruns: self.underruns,
            overruns: 0,
        }
    }
}

pub fn asrc_pair(capacity_frames: usize, target_fill_frames: f32) -> (AsrcProducer, AsrcConsumer) {
    let (producer, consumer) = RingBuffer::new(capacity_frames.max(256) * 2);
    (
        AsrcProducer {
            producer,
            overruns: 0,
        },
        AsrcConsumer {
            consumer,
            target_fill_frames: target_fill_frames.max(32.0),
            hist_l: [0.0; 4],
            hist_r: [0.0; 4],
            phase: 0.0,
            integral: 0.0,
            smoothed_ppm: 0.0,
            underruns: 0,
            started: false,
        },
    )
}
