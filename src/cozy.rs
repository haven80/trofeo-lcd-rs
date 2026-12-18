//! The options of the cosy screens (3.10.0): which of their objects may move, and how fast.
//!
//! The objects themselves (`fire`, `snow`, `lights`) are the `cozy` element of a free layout,
//! drawn in `free_draw/cozy_el.rs`. Everything here is a few switches: with `cozy_animation =
//! false` (or every switch off) a scene is a still picture drawn at the idle rate.

use trofeo_lcd::config::ConfigFile;
use trofeo_lcd::free::CozyObject;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// The master switch: false freezes every object.
    pub animation: bool,
    pub fire: bool,
    pub snow: bool,
    pub lights: bool,
    /// The little train runs along its track.
    pub train: bool,
    /// Smoke rises from the chimneys.
    pub smoke: bool,
    /// Fireflies wander and glow.
    pub fireflies: bool,
    /// Flying cars cross the sky.
    pub traffic: bool,
    /// The sea ripples.
    pub waves: bool,
    /// The northern lights sway.
    pub aurora: bool,
    /// Bubbles rise.
    pub bubbles: bool,
    /// Fish swim.
    pub fish: bool,
    /// The flames of a fire follow the CPU load.
    pub reactive: bool,
    /// Frames a second while something moves.
    pub fps: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { animation: true, fire: true, snow: false, lights: true, train: false, smoke: false, fireflies: false, traffic: false, waves: false, aurora: false, bubbles: false, fish: false, reactive: true, fps: 8 }
    }
}

impl Settings {
    /// May an object of this kind move?
    pub fn moves(&self, object: CozyObject) -> bool {
        self.animation
            && match object {
                CozyObject::Fire => self.fire,
                CozyObject::Snow => self.snow,
                CozyObject::Lights => self.lights,
                CozyObject::Train => self.train,
                CozyObject::Smoke => self.smoke,
                CozyObject::Fireflies => self.fireflies,
                CozyObject::Traffic => self.traffic,
                CozyObject::Waves => self.waves,
                CozyObject::Aurora => self.aurora,
                CozyObject::Bubbles => self.bubbles,
                CozyObject::Fish => self.fish,
                // still scenery
                _ => false,
            }
    }
}

pub fn parse(file: &ConfigFile) -> anyhow::Result<Settings> {
    let mut s = Settings::default();
    let flag = |key: &str, into: &mut bool| -> anyhow::Result<()> {
        if let Some(v) = file.get_bool(key).map_err(|e| anyhow::anyhow!(e))? {
            *into = v;
        }
        Ok(())
    };
    flag("cozy_animation", &mut s.animation)?;
    flag("cozy_fire", &mut s.fire)?;
    flag("cozy_snow", &mut s.snow)?;
    flag("cozy_lights", &mut s.lights)?;
    flag("cozy_train", &mut s.train)?;
    flag("cozy_smoke", &mut s.smoke)?;
    flag("cozy_fireflies", &mut s.fireflies)?;
    flag("cozy_traffic", &mut s.traffic)?;
    flag("cozy_waves", &mut s.waves)?;
    flag("cozy_aurora", &mut s.aurora)?;
    flag("cozy_bubbles", &mut s.bubbles)?;
    flag("cozy_fish", &mut s.fish)?;
    flag("cozy_reactive", &mut s.reactive)?;
    if let Some(v) = file.get_u32("cozy_fps").map_err(|e| anyhow::anyhow!(e))? {
        if !(2..=15).contains(&v) {
            anyhow::bail!("cozy_fps: must be between 2 and 15 (got {v})");
        }
        s.fps = v;
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(txt: &str) -> anyhow::Result<Settings> {
        parse(&ConfigFile::parse(txt).unwrap())
    }

    #[test]
    fn the_defaults_move_the_fire_and_the_lights_only() {
        let s = cfg("").unwrap();
        assert!(s.moves(CozyObject::Fire) && s.moves(CozyObject::Lights) && !s.moves(CozyObject::Snow));
        assert!(!s.moves(CozyObject::Train) && !s.moves(CozyObject::Smoke) && !s.moves(CozyObject::Fireflies) && !s.moves(CozyObject::Traffic) && !s.moves(CozyObject::Waves) && !s.moves(CozyObject::Aurora) && !s.moves(CozyObject::Bubbles) && !s.moves(CozyObject::Fish));
        assert!(cfg("cozy_train = true\ncozy_smoke = true\n").unwrap().moves(CozyObject::Train));
        assert_eq!(s.fps, 8);
        let s = cfg("cozy_snow = true\ncozy_fire = false\ncozy_fps = 12\n").unwrap();
        assert!(s.moves(CozyObject::Snow) && !s.moves(CozyObject::Fire) && s.fps == 12);
        let off = cfg("cozy_animation = false\ncozy_snow = true\n").unwrap();
        assert!(!off.moves(CozyObject::Fire) && !off.moves(CozyObject::Snow) && !off.moves(CozyObject::Lights));
        for bad in ["cozy_fps = 1", "cozy_fps = 16", "cozy_fire = maybe"] {
            assert!(cfg(&format!("{bad}\n")).is_err(), "{bad}");
        }
    }
}
