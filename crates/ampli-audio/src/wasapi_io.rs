use std::ptr::NonNull;

use windows::core::{w, Error as WinError, GUID, HRESULT, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Media::Audio::{
    AudioClientProperties, IAudioCaptureClient, IAudioClient3, IAudioRenderClient, IMMDevice,
    IMMDeviceEnumerator, MMDeviceEnumerator, AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED,
    AUDCLNT_E_DEVICE_IN_USE, AUDCLNT_E_DEVICE_INVALIDATED, AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED,
    AUDCLNT_SHAREMODE_EXCLUSIVE, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
    AUDCLNT_STREAMFLAGS_LOOPBACK, AUDCLNT_STREAMOPTIONS_RAW, WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
};
use windows::Win32::Media::Multimedia::{
    KSDATAFORMAT_SUBTYPE_IEEE_FLOAT, WAVE_FORMAT_IEEE_FLOAT,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    COINIT_MULTITHREADED,
};
use windows::Win32::System::Threading::{
    AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW, AvSetMmThreadPriority,
    CreateEventW, WaitForSingleObject, AVRT_PRIORITY_CRITICAL, INFINITE,
};

const WAVE_FORMAT_PCM_TAG: u16 = 1;
const WAVE_FORMAT_EXTENSIBLE_TAG: u16 = 0xFFFE;
const KSDATAFORMAT_SUBTYPE_PCM_GUID: GUID = GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71);

#[derive(Debug, Clone)]
pub struct WasapiError {
    pub code: String,
    pub message: String,
    pub recoverable: bool,
}

impl WasapiError {
    pub fn from_win(context: &str, err: WinError) -> Self {
        let hr = err.code();
        let code = if hr == AUDCLNT_E_DEVICE_IN_USE {
            "AUDCLNT_E_DEVICE_IN_USE".to_string()
        } else if hr == AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED {
            "AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED".to_string()
        } else if hr == AUDCLNT_E_DEVICE_INVALIDATED {
            "AUDCLNT_E_DEVICE_INVALIDATED".to_string()
        } else {
            format!("HRESULT_0x{:08X}", hr.0 as u32)
        };
        Self {
            code: code.clone(),
            message: format!("{context} ({code}): {}", err.message()),
            recoverable: true,
        }
    }
}

pub struct MmcssGuard(HANDLE);

impl MmcssGuard {
    pub fn enter_pro_audio() -> Option<Self> {
        unsafe {
            let mut task_idx = 0_u32;
            let h = AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task_idx).ok()?;
            let _ = AvSetMmThreadPriority(h, AVRT_PRIORITY_CRITICAL);
            Some(Self(h))
        }
    }
}

impl Drop for MmcssGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = AvRevertMmThreadCharacteristics(self.0);
        }
    }
}

pub struct EventHandle(HANDLE);
unsafe impl Send for EventHandle {}

impl EventHandle {
    pub fn new() -> Result<Self, WasapiError> {
        unsafe {
            let h = CreateEventW(None, false, false, None)
                .map_err(|e| WasapiError::from_win("CreateEventW", e))?;
            Ok(Self(h))
        }
    }

    pub fn raw(&self) -> HANDLE {
        self.0
    }

    pub fn wait(&self, timeout_ms: u32) -> u32 {
        unsafe { WaitForSingleObject(self.0, timeout_ms) }.0
    }

    pub fn wait_infinite(&self) -> u32 {
        self.wait(INFINITE)
    }
}

impl Drop for EventHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum SampleEncoding {
    Pcm16,
    Pcm24In32,
    Float32,
}

#[derive(Debug, Clone, Copy)]
pub struct StreamFormat {
    pub sample_rate: u32,
    pub channels: u16,
    pub encoding: SampleEncoding,
    pub period_frames: u32,
    pub period_ms: f32,
    pub stream_latency_ms: f32,
}

pub struct OpenedStream {
    pub client: IAudioClient3,
    pub format: StreamFormat,
    pub event: Option<EventHandle>,
}

// Safety: All OpenedStream instances are activated and used inside COINIT_MULTITHREADED (MTA).
unsafe impl Send for OpenedStream {}

pub fn init_com_mta() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

pub fn get_device_by_id(device_id: &str) -> Result<IMMDevice, WasapiError> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            match CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) {
                Ok(e) => e,
                Err(_) => {
                    // Use STA on uninitialized UI/main threads so OleInitialize (Tauri drag-drop) never hits RPC_E_CHANGED_MODE.
                    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                        .map_err(|e| WasapiError::from_win("MMDeviceEnumerator", e))?
                }
            };
        let wide: Vec<u16> = device_id.encode_utf16().chain(std::iter::once(0)).collect();
        enumerator
            .GetDevice(PCWSTR(wide.as_ptr()))
            .map_err(|e| WasapiError::from_win("IMMDeviceEnumerator::GetDevice", e))
    }
}

fn make_extensible_pcm(sr: u32, ch: u16, bits: u16, valid_bits: u16) -> WAVEFORMATEXTENSIBLE {
    let block_align = ch * (bits / 8);
    WAVEFORMATEXTENSIBLE {
        Format: WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_EXTENSIBLE_TAG,
            nChannels: ch,
            nSamplesPerSec: sr,
            nAvgBytesPerSec: sr * block_align as u32,
            nBlockAlign: block_align,
            wBitsPerSample: bits,
            cbSize: 22,
        },
        Samples: windows::Win32::Media::Audio::WAVEFORMATEXTENSIBLE_0 {
            wValidBitsPerSample: valid_bits,
        },
        dwChannelMask: if ch == 1 { 0x4 } else { 0x3 },
        SubFormat: KSDATAFORMAT_SUBTYPE_PCM_GUID,
    }
}

fn make_pcm16(sr: u32, ch: u16) -> WAVEFORMATEX {
    let block_align = ch * 2;
    WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM_TAG,
        nChannels: ch,
        nSamplesPerSec: sr,
        nAvgBytesPerSec: sr * block_align as u32,
        nBlockAlign: block_align,
        wBitsPerSample: 16,
        cbSize: 0,
    }
}

pub fn open_exclusive_stream(device_id: &str) -> Result<OpenedStream, WasapiError> {
    unsafe {
        let dev = get_device_by_id(device_id)?;
        let candidates: &[(u32, u16, SampleEncoding)] = &[
            (48_000, 2, SampleEncoding::Pcm24In32),
            (48_000, 2, SampleEncoding::Pcm16),
            (44_100, 2, SampleEncoding::Pcm24In32),
            (44_100, 2, SampleEncoding::Pcm16),
        ];

        let mut last_err: Option<WasapiError> = None;

        for &(sr, ch, enc) in candidates {
            let mut client: IAudioClient3 = dev
                .Activate(CLSCTX_ALL, None)
                .map_err(|e| WasapiError::from_win("Activate IAudioClient3", e))?;

            let mut ext_fmt = make_extensible_pcm(sr, ch, 32, 24);
            let mut pcm_fmt = make_pcm16(sr, ch);
            let fmt_ptr: *const WAVEFORMATEX = match enc {
                SampleEncoding::Pcm24In32 => &ext_fmt.Format,
                SampleEncoding::Pcm16 => &pcm_fmt,
                SampleEncoding::Float32 => &pcm_fmt,
            };

            if client
                .IsFormatSupported(AUDCLNT_SHAREMODE_EXCLUSIVE, fmt_ptr, None)
                != HRESULT(0)
            {
                continue;
            }

            let mut def_p = 0_i64;
            let mut min_p = 0_i64;
            client
                .GetDevicePeriod(Some(&mut def_p), Some(&mut min_p))
                .map_err(|e| WasapiError::from_win("GetDevicePeriod", e))?;
            let hns = min_p.max(10_000);

            let res = client.Initialize(
                AUDCLNT_SHAREMODE_EXCLUSIVE,
                AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                hns,
                hns,
                fmt_ptr,
                None,
            );

            let init_ok = match res {
                Ok(()) => Ok(()),
                Err(e) if e.code() == AUDCLNT_E_BUFFER_SIZE_NOT_ALIGNED => {
                    let aligned_frames = client
                        .GetBufferSize()
                        .map_err(|er| WasapiError::from_win("GetBufferSize", er))?;
                    let aligned_hns = ((10_000_000.0_f64 * aligned_frames as f64) / sr as f64 + 0.5) as i64;
                    client = dev
                        .Activate(CLSCTX_ALL, None)
                        .map_err(|er| WasapiError::from_win("Re-Activate IAudioClient3", er))?;
                    let retry_ptr: *const WAVEFORMATEX = match enc {
                        SampleEncoding::Pcm24In32 => &ext_fmt.Format,
                        _ => &pcm_fmt,
                    };
                    client.Initialize(
                        AUDCLNT_SHAREMODE_EXCLUSIVE,
                        AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                        aligned_hns,
                        aligned_hns,
                        retry_ptr,
                        None,
                    )
                }
                Err(e) => Err(e),
            };

            if let Err(e) = init_ok {
                let code_hr = e.code();
                let we = WasapiError::from_win("Exclusive Initialize", e);
                if code_hr == AUDCLNT_E_DEVICE_IN_USE || code_hr == AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED {
                    return Err(we);
                }
                last_err = Some(we);
                continue;
            }

            let event = EventHandle::new()?;
            client
                .SetEventHandle(event.raw())
                .map_err(|e| WasapiError::from_win("SetEventHandle", e))?;

            let period_frames = client
                .GetBufferSize()
                .map_err(|e| WasapiError::from_win("GetBufferSize", e))?;
            let stream_lat_hns = client.GetStreamLatency().unwrap_or(0);
            let period_ms = (period_frames as f32 / sr as f32) * 1000.0;
            let _ = (&mut ext_fmt, &mut pcm_fmt);

            return Ok(OpenedStream {
                client,
                format: StreamFormat {
                    sample_rate: sr,
                    channels: ch,
                    encoding: enc,
                    period_frames,
                    period_ms,
                    stream_latency_ms: stream_lat_hns as f32 / 10_000.0,
                },
                event: Some(event),
            });
        }

        Err(last_err.unwrap_or_else(|| WasapiError {
            code: "NO_SUPPORTED_EXCLUSIVE_FORMAT".into(),
            message: "Device rejected all Exclusive PCM formats".into(),
            recoverable: true,
        }))
    }
}

unsafe fn parse_mix_encoding(fmt: *const WAVEFORMATEX) -> SampleEncoding {
    let wf = &*fmt;
    if wf.wFormatTag as u32 == WAVE_FORMAT_IEEE_FLOAT {
        return SampleEncoding::Float32;
    }
    if wf.wFormatTag == WAVE_FORMAT_EXTENSIBLE_TAG && wf.cbSize >= 22 {
        let ext = &*(fmt as *const WAVEFORMATEXTENSIBLE);
        let sub_fmt = std::ptr::addr_of!(ext.SubFormat).read_unaligned();
        if sub_fmt == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT {
            return SampleEncoding::Float32;
        }
        if sub_fmt == KSDATAFORMAT_SUBTYPE_PCM_GUID && wf.wBitsPerSample == 32 {
            return SampleEncoding::Pcm24In32;
        }
    }
    SampleEncoding::Pcm16
}

pub fn open_shared_stream(device_id: &str, loopback: bool) -> Result<OpenedStream, WasapiError> {
    unsafe {
        let dev = get_device_by_id(device_id)?;
        let client: IAudioClient3 = dev
            .Activate(CLSCTX_ALL, None)
            .map_err(|e| WasapiError::from_win("Activate IAudioClient3 Shared", e))?;

        let fmt_ptr = client
            .GetMixFormat()
            .map_err(|e| WasapiError::from_win("GetMixFormat", e))?;
        let sr = (*fmt_ptr).nSamplesPerSec;
        let ch = (*fmt_ptr).nChannels;
        let encoding = parse_mix_encoding(fmt_ptr);

        if loopback {
            let init_ev = client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                0,
                0,
                fmt_ptr,
                None,
            );
            let event = if init_ev.is_ok() {
                let ev = EventHandle::new()?;
                client
                    .SetEventHandle(ev.raw())
                    .map_err(|e| WasapiError::from_win("Loopback SetEventHandle", e))?;
                Some(ev)
            } else {
                client
                    .Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 0, 0, fmt_ptr, None)
                    .map_err(|e| WasapiError::from_win("Loopback Initialize", e))?;
                None
            };
            let buf_frames = client.GetBufferSize().unwrap_or(480);
            let lat_hns = client.GetStreamLatency().unwrap_or(0);
            CoTaskMemFree(Some(fmt_ptr as *const _));
            return Ok(OpenedStream {
                client,
                format: StreamFormat {
                    sample_rate: sr,
                    channels: ch,
                    encoding,
                    period_frames: buf_frames,
                    period_ms: (buf_frames as f32 / sr as f32) * 1000.0,
                    stream_latency_ms: lat_hns as f32 / 10_000.0,
                },
                event,
            });
        }

        // Try RAW processing for lowest shared latency
        let props = AudioClientProperties {
            cbSize: std::mem::size_of::<AudioClientProperties>() as u32,
            bIsOffload: false.into(),
            eCategory: Default::default(),
            Options: AUDCLNT_STREAMOPTIONS_RAW,
        };
        let _ = client.SetClientProperties(&props);

        let mut s_def = 0_u32;
        let mut s_fund = 0_u32;
        let mut s_min = 0_u32;
        let mut s_max = 0_u32;
        let initialized_small = if client
            .GetSharedModeEnginePeriod(fmt_ptr, &mut s_def, &mut s_fund, &mut s_min, &mut s_max)
            .is_ok()
            && s_min > 0
        {
            client
                .InitializeSharedAudioStream(AUDCLNT_STREAMFLAGS_EVENTCALLBACK, s_min, fmt_ptr, None)
                .is_ok()
        } else {
            false
        };

        if !initialized_small {
            client
                .Initialize(
                    AUDCLNT_SHAREMODE_SHARED,
                    AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                    0,
                    0,
                    fmt_ptr,
                    None,
                )
                .map_err(|e| WasapiError::from_win("Shared Initialize", e))?;
        }

        let event = EventHandle::new()?;
        client
            .SetEventHandle(event.raw())
            .map_err(|e| WasapiError::from_win("Shared SetEventHandle", e))?;

        let mut cur_period = 0_u32;
        let mut cur_fmt_ptr: *mut WAVEFORMATEX = std::ptr::null_mut();
        let period_frames = if client
            .GetCurrentSharedModeEnginePeriod(&mut cur_fmt_ptr, &mut cur_period)
            .is_ok()
            && cur_period > 0
        {
            if !cur_fmt_ptr.is_null() {
                CoTaskMemFree(Some(cur_fmt_ptr as *const _));
            }
            cur_period
        } else {
            client.GetBufferSize().unwrap_or(480)
        };
        let lat_hns = client.GetStreamLatency().unwrap_or(0);
        CoTaskMemFree(Some(fmt_ptr as *const _));

        Ok(OpenedStream {
            client,
            format: StreamFormat {
                sample_rate: sr,
                channels: ch,
                encoding,
                period_frames,
                period_ms: (period_frames as f32 / sr as f32) * 1000.0,
                stream_latency_ms: lat_hns as f32 / 10_000.0,
            },
            event: Some(event),
        })
    }
}

#[inline]
pub unsafe fn decode_frames_to_stereo(
    ptr: *const u8,
    frames: usize,
    fmt: &StreamFormat,
    out_interleaved: &mut [f32],
) {
    let ch = fmt.channels.max(1) as usize;
    match fmt.encoding {
        SampleEncoding::Float32 => {
            let src = std::slice::from_raw_parts(ptr as *const f32, frames * ch);
            for i in 0..frames {
                let l = src[i * ch];
                let r = if ch > 1 { src[i * ch + 1] } else { l };
                out_interleaved[i * 2] = l;
                out_interleaved[i * 2 + 1] = r;
            }
        }
        SampleEncoding::Pcm24In32 => {
            let src = std::slice::from_raw_parts(ptr as *const i32, frames * ch);
            let scale = 1.0 / 2_147_483_648.0_f32;
            for i in 0..frames {
                let l = src[i * ch] as f32 * scale;
                let r = if ch > 1 { src[i * ch + 1] as f32 * scale } else { l };
                out_interleaved[i * 2] = l;
                out_interleaved[i * 2 + 1] = r;
            }
        }
        SampleEncoding::Pcm16 => {
            let src = std::slice::from_raw_parts(ptr as *const i16, frames * ch);
            let scale = 1.0 / 32_768.0_f32;
            for i in 0..frames {
                let l = src[i * ch] as f32 * scale;
                let r = if ch > 1 { src[i * ch + 1] as f32 * scale } else { l };
                out_interleaved[i * 2] = l;
                out_interleaved[i * 2 + 1] = r;
            }
        }
    }
}

#[inline]
pub unsafe fn encode_stereo_to_wasapi(
    left: &[f32],
    right: &[f32],
    frames: usize,
    fmt: &StreamFormat,
    dst_ptr: NonNull<u8>,
) {
    let ch = fmt.channels.max(1) as usize;
    match fmt.encoding {
        SampleEncoding::Float32 => {
            let dst = std::slice::from_raw_parts_mut(dst_ptr.as_ptr() as *mut f32, frames * ch);
            for i in 0..frames {
                dst[i * ch] = left[i];
                if ch > 1 {
                    dst[i * ch + 1] = right[i];
                }
                for extra in 2..ch {
                    dst[i * ch + extra] = 0.0;
                }
            }
        }
        SampleEncoding::Pcm24In32 => {
            let dst = std::slice::from_raw_parts_mut(dst_ptr.as_ptr() as *mut i32, frames * ch);
            let scale = 2_147_483_392.0_f32;
            for i in 0..frames {
                let l = (left[i].clamp(-1.0, 1.0) * scale) as i32 & !0xFF;
                let r = (right[i].clamp(-1.0, 1.0) * scale) as i32 & !0xFF;
                dst[i * ch] = l;
                if ch > 1 {
                    dst[i * ch + 1] = r;
                }
                for extra in 2..ch {
                    dst[i * ch + extra] = 0;
                }
            }
        }
        SampleEncoding::Pcm16 => {
            let dst = std::slice::from_raw_parts_mut(dst_ptr.as_ptr() as *mut i16, frames * ch);
            let scale = 32_767.0_f32;
            for i in 0..frames {
                dst[i * ch] = (left[i].clamp(-1.0, 1.0) * scale).round() as i16;
                if ch > 1 {
                    dst[i * ch + 1] = (right[i].clamp(-1.0, 1.0) * scale).round() as i16;
                }
                for extra in 2..ch {
                    dst[i * ch + extra] = 0;
                }
            }
        }
    }
}

pub fn get_render_and_capture_services(
    client: &IAudioClient3,
) -> (Option<IAudioRenderClient>, Option<IAudioCaptureClient>) {
    unsafe {
        let ren = client.GetService::<IAudioRenderClient>().ok();
        let cap = client.GetService::<IAudioCaptureClient>().ok();
        (ren, cap)
    }
}

pub fn _unused_guid() -> GUID {
    GUID::zeroed()
}
