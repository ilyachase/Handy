use super::Volume;

extern "C" {
    fn handy_output() -> u32;
    fn handy_muted(device: u32) -> i32;
    fn handy_level(device: u32) -> f32;
    fn handy_set_level(device: u32, level: f32) -> i32;
}

pub(super) struct Output(u32);
impl Output {
    pub fn open() -> Option<Self> {
        let id = unsafe { handy_output() };
        (id != 0 && unsafe { handy_muted(id) } == 0).then_some(Self(id))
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

// Read only, so running the tests never mutes anything.
#[test]
fn coreaudio_mute_reads_the_same_switch_as_applescript() {
    let id = unsafe { handy_output() };
    if id == 0 || unsafe { handy_muted(id) } < 0 {
        return; // no output device with a mute switch, e.g. on CI
    };
    let out = std::process::Command::new("osascript")
        .args(["-e", "output muted of (get volume settings)"])
        .output()
        .unwrap();
    let applescript = String::from_utf8_lossy(&out.stdout).trim() == "true";
    assert_eq!(unsafe { handy_muted(id) } == 1, applescript);
}
