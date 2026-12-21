use super::Volume;
use ::windows::Win32::{
    Media::Audio::{
        eMultimedia, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator,
        MMDeviceEnumerator,
    },
    System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
    },
};

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

pub(super) struct Output {
    endpoint: IAudioEndpointVolume,
    _apartment: Apartment,
}

impl Output {
    pub fn open() -> Option<Self> {
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok().ok()?;
            let apartment = Apartment;
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let endpoint: IAudioEndpointVolume = devices
                .GetDefaultAudioEndpoint(eRender, eMultimedia)
                .ok()?
                .Activate(CLSCTX_ALL, None)
                .ok()?;
            if endpoint.GetMute().ok()?.as_bool() {
                return None;
            }
            Some(Self {
                endpoint,
                _apartment: apartment,
            })
        }
    }
}

impl Volume for Output {
    fn level(&self) -> Option<f32> {
        unsafe { self.endpoint.GetMasterVolumeLevelScalar().ok() }
    }
    fn set(&self, level: f32) -> bool {
        unsafe {
            self.endpoint
                .SetMasterVolumeLevelScalar(level, std::ptr::null())
                .is_ok()
        }
    }
}
