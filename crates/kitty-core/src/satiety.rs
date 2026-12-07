//! Hunger. A cat launched starving twice forgets how to hunt.

use serde::{Deserialize, Serialize};

use crate::paths;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launch {
    /// Fed this launch; instinct intact.
    Fed,
    /// Starving, still remembers how to hunt.
    Hungry,
    /// Starving, just forgot how to hunt.
    Forgot,
    /// Starving and already forgot.
    Hopeless,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Hunger {
    pub starve_count: u8,
    pub hunt_lost: bool,
}

impl Hunger {
    pub fn load() -> Self {
        std::fs::read_to_string(paths::hunger_file())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let bytes = serde_json::to_vec(self).map_err(std::io::Error::other)?;
        paths::write_atomic(&paths::hunger_file(), &bytes)
    }

    /// Record a launch. `fed` means something is in the stomach.
    pub fn record_launch(&mut self, fed: bool) -> Launch {
        if fed {
            self.starve_count = 0;
            self.hunt_lost = false;
            let _ = self.save();
            return Launch::Fed;
        }
        self.starve_count = self.starve_count.saturating_add(1);
        let outcome = if self.starve_count >= 2 && !self.hunt_lost {
            self.hunt_lost = true;
            Launch::Forgot
        } else if self.hunt_lost {
            Launch::Hopeless
        } else {
            Launch::Hungry
        };
        let _ = self.save();
        outcome
    }

    /// A fed cat relearns hunting.
    pub fn feed(&mut self) {
        *self = Hunger::default();
        let _ = self.save();
    }

    pub fn can_hunt(&self) -> bool {
        !self.hunt_lost
    }

    pub fn starving_hint(fish_present: bool, hunt_lost: bool, install_hint: &str) -> String {
        let mut s = String::from("cat is starving.\n");
        if hunt_lost {
            s.push_str("cat forgot how to hunt. Only -if can feed it now.\n");
        }
        s.push_str("  cat --install-fish <ver>   feed it a private fish\n");
        if fish_present {
            if hunt_lost {
                s.push_str("  (fish is on your PATH but this cat ignores it)\n");
            } else {
                s.push_str("  launching cat again will hunt the fish outside\n");
            }
        } else if !hunt_lost {
            s.push_str(&format!(
                "  {install_hint}   put one outside, then relaunch\n"
            ));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_starving_launches_forget_hunting() {
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CAT_STATE_DIR", dir.path());
        let mut h = Hunger::default();
        assert_eq!(h.record_launch(false), Launch::Hungry);
        assert!(h.can_hunt());
        assert_eq!(h.record_launch(false), Launch::Forgot);
        assert!(!h.can_hunt());
        assert_eq!(h.record_launch(false), Launch::Hopeless);
        assert_eq!(h.starve_count, 3);
    }

    #[test]
    fn feeding_resets() {
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CAT_STATE_DIR", dir.path());
        let mut h = Hunger {
            starve_count: 4,
            hunt_lost: true,
        };
        assert_eq!(h.record_launch(true), Launch::Fed);
        assert_eq!(h.starve_count, 0);
        assert!(h.can_hunt());
    }

    #[test]
    fn hint_content() {
        let pac = "sudo pacman -S fish";
        assert!(Hunger::starving_hint(false, false, pac).contains("pacman"));
        assert!(Hunger::starving_hint(true, false, pac).contains("will hunt"));
        assert!(Hunger::starving_hint(false, true, pac).contains("forgot"));
    }
}
