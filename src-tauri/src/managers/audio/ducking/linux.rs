#![cfg_attr(not(target_os = "linux"), allow(dead_code))]
use super::Volume;
use std::process::Command;

fn run(tool: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(tool)
        .env("LC_ALL", "C")
        .args(args)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn pulse_levels(raw: &str) -> Vec<f32> {
    raw.lines()
        .filter(|l| l.contains('/'))
        .flat_map(|l| l.split(','))
        .filter_map(|s| s.split_once('/')?.0.split_whitespace().last()?.parse().ok())
        .collect()
}
fn alsa_levels(raw: &str) -> Vec<f32> {
    raw.split_whitespace()
        .filter_map(|s| s.strip_prefix('[')?.strip_suffix("%]")?.parse().ok())
        .collect()
}
fn peak(levels: &[f32]) -> Option<f32> {
    levels.iter().copied().reduce(f32::max)
}

pub(super) enum Output {
    Pipe(String),
    Pulse(String, Vec<f32>),
    Alsa(Vec<f32>),
}
impl Output {
    pub fn open() -> Option<Self> {
        if let Some(id) = run("wpctl", &["inspect", "@DEFAULT_AUDIO_SINK@"]).and_then(|s| {
            s.trim_start()
                .strip_prefix("id ")?
                .split(',')
                .next()?
                .parse::<u32>()
                .ok()
        }) {
            let id = id.to_string();
            if let Some(line) = run("wpctl", &["get-volume", &id]) {
                return (!line.contains("[MUTED]")).then_some(Self::Pipe(id));
            }
        }
        if let Some(name) = run("pactl", &["get-default-sink"]) {
            let name = name.trim().to_owned();
            if run("pactl", &["get-sink-mute", &name])?.trim() != "Mute: no" {
                return None;
            }
            let levels = pulse_levels(&run("pactl", &["get-sink-volume", &name])?);
            return Some(Self::Pulse(name, levels));
        }
        let raw = run("amixer", &["get", "Master"])?;
        (!raw.contains("[off]")).then(|| Self::Alsa(alsa_levels(&raw)))
    }
}
// Scale all channels by the same factor, including on the way back from 0.
fn scaled(levels: &[f32], target: f32) -> Vec<String> {
    let max = peak(levels).unwrap_or_default();
    levels
        .iter()
        .map(|v| format!("{:.0}", v * (target / max)))
        .collect()
}
impl Volume for Output {
    fn level(&self) -> Option<f32> {
        match self {
            Self::Pipe(id) => run("wpctl", &["get-volume", id])?
                .split_whitespace()
                .nth(1)?
                .parse()
                .ok(),
            Self::Pulse(name, _) => peak(&pulse_levels(&run("pactl", &["get-sink-volume", name])?)),
            Self::Alsa(_) => peak(&alsa_levels(&run("amixer", &["get", "Master"])?)),
        }
    }
    fn set(&self, level: f32) -> bool {
        match self {
            Self::Pipe(id) => run("wpctl", &["set-volume", id, &format!("{level:.6}")]).is_some(),
            Self::Pulse(name, levels) => {
                let values = scaled(levels, level);
                let mut args = vec!["set-sink-volume", name.as_str()];
                args.extend(values.iter().map(String::as_str));
                run("pactl", &args).is_some()
            }
            Self::Alsa(levels) => {
                let values = scaled(levels, level).join("%,") + "%";
                run("amixer", &["set", "Master", &values]).is_some()
            }
        }
    }
}

#[test]
fn balance_and_parsing() {
    let v=pulse_levels("Volume: front-left: 32768 / 50% / -18 dB, front-right: 16384 / 25% / -36 dB\n balance -0.5");
    assert_eq!(scaled(&v, 16384.0), ["16384", "8192"]);
    assert_eq!(
        alsa_levels("Mono: Playback 36 [55%] [-10.00dB] [on]"),
        [55.0]
    );
}
