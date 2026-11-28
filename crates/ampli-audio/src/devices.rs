use serde::{Deserialize, Serialize};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    eCapture, eRender, AudioClientProperties, EDataFlow, IAudioClient3, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDCLNT_STREAMOPTIONS_RAW, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantClear;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::UI::Shell::PropertiesSystem::PROPERTYKEY;
use windows::core::GUID;

const PKEY_AUDIO_ENDPOINT_FORM_FACTOR: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x1da5d803_d492_4edd_8c23_e0c0ffee7f0e),
    pid: 0,
};
const FORM_FACTOR_LINE_LEVEL: u32 = 4;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub is_render: bool,
    pub is_line_in: bool,
    pub is_virtual_bus: bool,
    pub mix_sample_rate: u32,
    pub mix_channels: u16,
    pub excl_min_ms: f32,
    pub shared_default_frames: u32,
    pub shared_min_frames: u32,
    pub shared_raw_min_frames: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCatalog {
    pub render: Vec<DeviceInfo>,
    pub capture: Vec<DeviceInfo>,
}

fn is_virtual_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("voicemeeter") || lower.contains("vb-audio") || lower.contains("cable input")
}

unsafe fn enumerate_flow(enumerator: &IMMDeviceEnumerator, flow: EDataFlow) -> Vec<DeviceInfo> {
    let mut out = Vec::new();
    let Ok(coll) = enumerator.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE) else {
        return out;
    };
    let count = coll.GetCount().unwrap_or(0);
    for idx in 0..count {
        let Ok(dev) = coll.Item(idx) else { continue };
        let Ok(id_pwstr) = dev.GetId() else { continue };
        let id = id_pwstr.to_string().unwrap_or_default();
        CoTaskMemFree(Some(id_pwstr.as_ptr() as *const _));

        let mut name = String::from("Unknown Audio Device");
        let mut is_line_in = false;
        if let Ok(store) = dev.OpenPropertyStore(STGM_READ) {
            if let Ok(mut pv) = store.GetValue(&PKEY_Device_FriendlyName) {
                let s = pv.to_string();
                if !s.is_empty() {
                    name = s;
                }
                let _ = PropVariantClear(&mut pv);
            }
            if let Ok(mut pv) = store.GetValue(&PKEY_AUDIO_ENDPOINT_FORM_FACTOR) {
                let ff = pv.as_raw().Anonymous.Anonymous.Anonymous.uintVal;
                is_line_in = ff == FORM_FACTOR_LINE_LEVEL;
                let _ = PropVariantClear(&mut pv);
            }
        }
        if !is_line_in && name.to_ascii_lowercase().contains("line in") {
            is_line_in = true;
        }

        let mut mix_sample_rate = 48_000_u32;
        let mut mix_channels = 2_u16;
        let mut excl_min_ms = 10.0_f32;
        let mut shared_default_frames = 480_u32;
        let mut shared_min_frames = 480_u32;
        let mut shared_raw_min_frames = None;

        if let Ok(ac3) = dev.Activate::<IAudioClient3>(CLSCTX_ALL, None) {
            if let Ok(fmt_ptr) = ac3.GetMixFormat() {
                mix_sample_rate = (*fmt_ptr).nSamplesPerSec;
                mix_channels = (*fmt_ptr).nChannels;

                let mut def_p = 0_i64;
                let mut min_p = 0_i64;
                if ac3.GetDevicePeriod(Some(&mut def_p), Some(&mut min_p)).is_ok() && min_p > 0 {
                    excl_min_ms = min_p as f32 / 10_000.0;
                }

                let mut s_def = 0_u32;
                let mut s_fund = 0_u32;
                let mut s_min = 0_u32;
                let mut s_max = 0_u32;
                if ac3
                    .GetSharedModeEnginePeriod(fmt_ptr, &mut s_def, &mut s_fund, &mut s_min, &mut s_max)
                    .is_ok()
                {
                    shared_default_frames = s_def;
                    shared_min_frames = s_min;
                }

                let props = AudioClientProperties {
                    cbSize: std::mem::size_of::<AudioClientProperties>() as u32,
                    bIsOffload: false.into(),
                    eCategory: Default::default(),
                    Options: AUDCLNT_STREAMOPTIONS_RAW,
                };
                if ac3.SetClientProperties(&props).is_ok() {
                    let mut r_def = 0_u32;
                    let mut r_fund = 0_u32;
                    let mut r_min = 0_u32;
                    let mut r_max = 0_u32;
                    if ac3
                        .GetSharedModeEnginePeriod(fmt_ptr, &mut r_def, &mut r_fund, &mut r_min, &mut r_max)
                        .is_ok()
                    {
                        shared_raw_min_frames = Some(r_min);
                    }
                }
                CoTaskMemFree(Some(fmt_ptr as *const _));
            }
        }

        out.push(DeviceInfo {
            id,
            is_virtual_bus: is_virtual_name(&name),
            name,
            is_render: flow == eRender,
            is_line_in,
            mix_sample_rate,
            mix_channels,
            excl_min_ms,
            shared_default_frames,
            shared_min_frames,
            shared_raw_min_frames,
        });
    }
    out
}

pub fn enumerate_audio_devices() -> Result<DeviceCatalog, String> {
    std::thread::Builder::new()
        .name("ampli-enum".into())
        .spawn(|| unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| format!("IMMDeviceEnumerator failed: {e}"))?;
            let render = enumerate_flow(&enumerator, eRender);
            let capture = enumerate_flow(&enumerator, eCapture);
            Ok(DeviceCatalog { render, capture })
        })
        .map_err(|e| format!("spawn enumerator failed: {e}"))?
        .join()
        .map_err(|_| "enumerator thread panicked".to_string())?
}
