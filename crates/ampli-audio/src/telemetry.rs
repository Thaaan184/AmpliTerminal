use std::sync::atomic::{AtomicI32, AtomicU32, AtomicU8, Ordering};

use ampli_dsp::asrc::AsrcStatus;
use ampli_dsp::mixer::MAX_DYNAMIC_LINES;

/// "AMPT" in ASCII (little-endian 0x414D5054).
pub const TELEMETRY_MAGIC: u32 = 0x414D_5054;
pub const TELEMETRY_HEADER_BYTES: usize = 32;
pub const TELEMETRY_TUNER_BYTES: usize = 16;
pub const TELEMETRY_METER_BYTES: usize = 24;

// Meter status_flags bitmasks
pub const METER_FLAG_CLIPPED: u32 = 1 << 0;
pub const METER_FLAG_MASTER_CLOCK: u32 = 1 << 1;
pub const METER_FLAG_ASRC_LOCKED: u32 = 1 << 2;
pub const METER_FLAG_ASRC_DRIFT: u32 = 1 << 3;
pub const METER_FLAG_PAUSED_EXCL: u32 = 1 << 4;
pub const METER_FLAG_PAUSED_FEEDBACK: u32 = 1 << 5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TelemetryHeader {
    pub magic: u32,
    pub seq: u32,
    pub mode: u8,          // 0 = MultiAppShared, 1 = WasapiExclusive
    pub engine_status: u8, // 0 = Idle, 1 = Running, 2 = Fault
    pub rec_active: u8,    // 0 or 1
    pub flags: u8,         // bit0 = tight_ring, bit1 = hardware_floor_used
    pub sample_rate: u32,
    pub buffer_frames: u32,
    pub estimated_rtl_ms: f32,
    pub cpu_dsp_pct: f32,
    pub xrun_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TelemetryTuner {
    pub freq_hz: f32,
    pub cents: f32,
    pub midi_note: i16,
    pub locked: u8,
    pub pad: u8,
    pub rec_elapsed_sec: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeterEntry {
    pub strip_id_hash: u32,
    pub peak_l_db: f32,
    pub peak_r_db: f32,
    pub rms_l_db: f32,
    pub asrc_ppm: f32,
    pub status_flags: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TelemetryPacket {
    pub header: TelemetryHeader,
    pub tuner: TelemetryTuner,
    pub meters: Vec<MeterEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TelemetryDecodeError {
    TooShort,
    BadMagic(u32),
    UnalignedMeters,
}

pub fn encode_telemetry_packet(pkt: &TelemetryPacket, out: &mut Vec<u8>) {
    out.clear();
    out.reserve(TELEMETRY_HEADER_BYTES + TELEMETRY_TUNER_BYTES + pkt.meters.len() * TELEMETRY_METER_BYTES);

    // Header (32 bytes)
    out.extend_from_slice(&pkt.header.magic.to_le_bytes());
    out.extend_from_slice(&pkt.header.seq.to_le_bytes());
    out.push(pkt.header.mode);
    out.push(pkt.header.engine_status);
    out.push(pkt.header.rec_active);
    out.push(pkt.header.flags);
    out.extend_from_slice(&pkt.header.sample_rate.to_le_bytes());
    out.extend_from_slice(&pkt.header.buffer_frames.to_le_bytes());
    out.extend_from_slice(&pkt.header.estimated_rtl_ms.to_le_bytes());
    out.extend_from_slice(&pkt.header.cpu_dsp_pct.to_le_bytes());
    out.extend_from_slice(&pkt.header.xrun_count.to_le_bytes());

    // Tuner (16 bytes)
    out.extend_from_slice(&pkt.tuner.freq_hz.to_le_bytes());
    out.extend_from_slice(&pkt.tuner.cents.to_le_bytes());
    out.extend_from_slice(&pkt.tuner.midi_note.to_le_bytes());
    out.push(pkt.tuner.locked);
    out.push(pkt.tuner.pad);
    out.extend_from_slice(&pkt.tuner.rec_elapsed_sec.to_le_bytes());

    // Meters (24 bytes each)
    for m in &pkt.meters {
        out.extend_from_slice(&m.strip_id_hash.to_le_bytes());
        out.extend_from_slice(&m.peak_l_db.to_le_bytes());
        out.extend_from_slice(&m.peak_r_db.to_le_bytes());
        out.extend_from_slice(&m.rms_l_db.to_le_bytes());
        out.extend_from_slice(&m.asrc_ppm.to_le_bytes());
        out.extend_from_slice(&m.status_flags.to_le_bytes());
    }
}

pub fn decode_telemetry_packet(bytes: &[u8]) -> Result<TelemetryPacket, TelemetryDecodeError> {
    if bytes.len() < TELEMETRY_HEADER_BYTES + TELEMETRY_TUNER_BYTES {
        return Err(TelemetryDecodeError::TooShort);
    }
    let rem = bytes.len() - TELEMETRY_HEADER_BYTES - TELEMETRY_TUNER_BYTES;
    if rem % TELEMETRY_METER_BYTES != 0 {
        return Err(TelemetryDecodeError::UnalignedMeters);
    }

    let u32_at = |off: usize| u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap());
    let f32_at = |off: usize| f32::from_le_bytes(bytes[off..off + 4].try_into().unwrap());
    let i16_at = |off: usize| i16::from_le_bytes(bytes[off..off + 2].try_into().unwrap());

    let magic = u32_at(0);
    if magic != TELEMETRY_MAGIC {
        return Err(TelemetryDecodeError::BadMagic(magic));
    }

    let header = TelemetryHeader {
        magic,
        seq: u32_at(4),
        mode: bytes[8],
        engine_status: bytes[9],
        rec_active: bytes[10],
        flags: bytes[11],
        sample_rate: u32_at(12),
        buffer_frames: u32_at(16),
        estimated_rtl_ms: f32_at(20),
        cpu_dsp_pct: f32_at(24),
        xrun_count: u32_at(28),
    };

    let tuner = TelemetryTuner {
        freq_hz: f32_at(32),
        cents: f32_at(36),
        midi_note: i16_at(40),
        locked: bytes[42],
        pad: bytes[43],
        rec_elapsed_sec: f32_at(44),
    };

    let meter_count = rem / TELEMETRY_METER_BYTES;
    let mut meters = Vec::with_capacity(meter_count);
    let mut off = TELEMETRY_HEADER_BYTES + TELEMETRY_TUNER_BYTES;
    for _ in 0..meter_count {
        meters.push(MeterEntry {
            strip_id_hash: u32_at(off),
            peak_l_db: f32_at(off + 4),
            peak_r_db: f32_at(off + 8),
            rms_l_db: f32_at(off + 12),
            asrc_ppm: f32_at(off + 16),
            status_flags: u32_at(off + 20),
        });
        off += TELEMETRY_METER_BYTES;
    }

    Ok(TelemetryPacket { header, tuner, meters })
}

pub const MAX_TELEMETRY_METERS: usize = 5 + MAX_DYNAMIC_LINES; // Guitar(1), Mic(2), Backing(3), BusA(4), BusB(5), Dyn(100+id)

pub struct AtomicMeterSlot {
    pub strip_id_hash: AtomicU32,
    pub peak_l_bits: AtomicU32,
    pub peak_r_bits: AtomicU32,
    pub rms_l_bits: AtomicU32,
    pub asrc_ppm_bits: AtomicU32,
    pub status_flags: AtomicU32,
}

impl Default for AtomicMeterSlot {
    fn default() -> Self {
        Self {
            strip_id_hash: AtomicU32::new(0),
            peak_l_bits: AtomicU32::new((-120.0_f32).to_bits()),
            peak_r_bits: AtomicU32::new((-120.0_f32).to_bits()),
            rms_l_bits: AtomicU32::new((-120.0_f32).to_bits()),
            asrc_ppm_bits: AtomicU32::new(0.0_f32.to_bits()),
            status_flags: AtomicU32::new(0),
        }
    }
}

/// Lock-free atomic telemetry bridge written by the audio thread and sampled at 60 Hz by UI emitter.
pub struct AtomicTelemetryHub {
    pub seq: AtomicU32,
    pub mode: AtomicU8,
    pub engine_status: AtomicU8,
    pub rec_active: AtomicU8,
    pub flags: AtomicU8,
    pub sample_rate: AtomicU32,
    pub buffer_frames: AtomicU32,
    pub estimated_rtl_bits: AtomicU32,
    pub cpu_dsp_bits: AtomicU32,
    pub xrun_count: AtomicU32,
    pub tuner_freq_bits: AtomicU32,
    pub tuner_cents_bits: AtomicU32,
    pub tuner_midi: AtomicI32,
    pub tuner_locked: AtomicU8,
    pub rec_elapsed_bits: AtomicU32,
    pub meter_count: AtomicU32,
    pub meters: [AtomicMeterSlot; MAX_TELEMETRY_METERS],
}

impl Default for AtomicTelemetryHub {
    fn default() -> Self {
        Self::new()
    }
}

impl AtomicTelemetryHub {
    pub fn new() -> Self {
        Self {
            seq: AtomicU32::new(0),
            mode: AtomicU8::new(1),
            engine_status: AtomicU8::new(0),
            rec_active: AtomicU8::new(0),
            flags: AtomicU8::new(1),
            sample_rate: AtomicU32::new(48_000),
            buffer_frames: AtomicU32::new(0),
            estimated_rtl_bits: AtomicU32::new(0.0_f32.to_bits()),
            cpu_dsp_bits: AtomicU32::new(0.0_f32.to_bits()),
            xrun_count: AtomicU32::new(0),
            tuner_freq_bits: AtomicU32::new(0.0_f32.to_bits()),
            tuner_cents_bits: AtomicU32::new(0.0_f32.to_bits()),
            tuner_midi: AtomicI32::new(-1),
            tuner_locked: AtomicU8::new(0),
            rec_elapsed_bits: AtomicU32::new(0.0_f32.to_bits()),
            meter_count: AtomicU32::new(0),
            meters: std::array::from_fn(|_| AtomicMeterSlot::default()),
        }
    }

    #[inline]
    pub fn write_meter_slot(
        &self,
        slot_idx: usize,
        strip_id_hash: u32,
        peak_l_db: f32,
        peak_r_db: f32,
        rms_l_db: f32,
        asrc_ppm: f32,
        status_flags: u32,
    ) {
        if let Some(slot) = self.meters.get(slot_idx) {
            slot.strip_id_hash.store(strip_id_hash, Ordering::Relaxed);
            slot.peak_l_bits.store(peak_l_db.to_bits(), Ordering::Relaxed);
            slot.peak_r_bits.store(peak_r_db.to_bits(), Ordering::Relaxed);
            slot.rms_l_bits.store(rms_l_db.to_bits(), Ordering::Relaxed);
            slot.asrc_ppm_bits.store(asrc_ppm.to_bits(), Ordering::Relaxed);
            slot.status_flags.store(status_flags, Ordering::Relaxed);
        }
    }

    pub fn snapshot(&self) -> TelemetryPacket {
        let seq = self.seq.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
        let count = (self.meter_count.load(Ordering::Relaxed) as usize).min(MAX_TELEMETRY_METERS);
        let mut meters = Vec::with_capacity(count);
        for slot in self.meters.iter().take(count) {
            meters.push(MeterEntry {
                strip_id_hash: slot.strip_id_hash.load(Ordering::Relaxed),
                peak_l_db: f32::from_bits(slot.peak_l_bits.load(Ordering::Relaxed)),
                peak_r_db: f32::from_bits(slot.peak_r_bits.load(Ordering::Relaxed)),
                rms_l_db: f32::from_bits(slot.rms_l_bits.load(Ordering::Relaxed)),
                asrc_ppm: f32::from_bits(slot.asrc_ppm_bits.load(Ordering::Relaxed)),
                status_flags: slot.status_flags.load(Ordering::Relaxed),
            });
        }
        TelemetryPacket {
            header: TelemetryHeader {
                magic: TELEMETRY_MAGIC,
                seq,
                mode: self.mode.load(Ordering::Relaxed),
                engine_status: self.engine_status.load(Ordering::Relaxed),
                rec_active: self.rec_active.load(Ordering::Relaxed),
                flags: self.flags.load(Ordering::Relaxed),
                sample_rate: self.sample_rate.load(Ordering::Relaxed),
                buffer_frames: self.buffer_frames.load(Ordering::Relaxed),
                estimated_rtl_ms: f32::from_bits(self.estimated_rtl_bits.load(Ordering::Relaxed)),
                cpu_dsp_pct: f32::from_bits(self.cpu_dsp_bits.load(Ordering::Relaxed)),
                xrun_count: self.xrun_count.load(Ordering::Relaxed),
            },
            tuner: TelemetryTuner {
                freq_hz: f32::from_bits(self.tuner_freq_bits.load(Ordering::Relaxed)),
                cents: f32::from_bits(self.tuner_cents_bits.load(Ordering::Relaxed)),
                midi_note: self.tuner_midi.load(Ordering::Relaxed) as i16,
                locked: self.tuner_locked.load(Ordering::Relaxed),
                pad: 0,
                rec_elapsed_sec: f32::from_bits(self.rec_elapsed_bits.load(Ordering::Relaxed)),
            },
            meters,
        }
    }
}

pub fn asrc_status_to_flags(status: AsrcStatus, clipped: bool) -> u32 {
    let mut f = if clipped { METER_FLAG_CLIPPED } else { 0 };
    match status {
        AsrcStatus::Master => f |= METER_FLAG_MASTER_CLOCK,
        AsrcStatus::Locked => f |= METER_FLAG_ASRC_LOCKED,
        AsrcStatus::Drift => f |= METER_FLAG_ASRC_DRIFT,
    }
    f
}
