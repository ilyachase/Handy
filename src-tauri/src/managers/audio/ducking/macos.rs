use super::Volume;

extern "C" {
    fn handy_output() -> u32;
    fn handy_level(device: u32) -> f32;
    fn handy_set_level(device: u32, level: f32) -> i32;
}

pub(super) struct Output(u32);
impl Output {
    pub fn open() -> Option<Self> {
        let id = unsafe { handy_output() };
        (id != 0).then_some(Self(id))
    }
}
impl Volume for Output {
    fn level(&self) -> Option<f32> {
        let value = unsafe { handy_level(self.0) };
        (0.0..=1.0).contains(&value).then_some(value)
    }
    fn set(&self, level: f32) -> bool {
        unsafe { handy_set_level(self.0, level) == 0 }
    }
}
