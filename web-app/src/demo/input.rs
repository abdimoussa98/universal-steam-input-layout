use super::{Engine, Phase};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Input {
    Button {
        control: String,
        down: bool,
    },
    Surface {
        source: String,
        position: [f64; 2],
        touching: bool,
        click: bool,
    },
    /// Whether the thumb that is about to land on a stick or pad, or is there, is felt as a touch. A pointer that only
    /// clicks isn't: it presses and leans, and what a touch brings stays away.
    Feel {
        source: String,
        on: bool,
    },
    Trigger {
        source: String,
        value: f64,
    },
    /// Angular displacement in degrees, not a pose delta inferred on repaint.
    Motion {
        degrees: [f64; 3],
        duration_ms: u64,
    },
    Recenter,
}
impl Input {
    /// Press or release a control by its name. A trigger's edge is a full pull.
    pub fn control(control: &str, down: bool) -> Self {
        match control.strip_suffix("/edge") {
            Some(source) if source.ends_with("_trigger") => Self::Trigger {
                source: source.into(),
                value: f64::from(u8::from(down)),
            },
            _ => Self::Button {
                control: control.into(),
                down,
            },
        }
    }
}
impl Engine {
    pub fn input(&mut self, input: &Input) {
        if self.error.is_some() {
            return;
        }
        self.integrate_sticks(self.now);
        match input {
            Input::Button { control, down } => self.button(control, *down, false),
            Input::Feel { source, on } => self.feel(source, *on),
            Input::Surface {
                source,
                position,
                touching,
                click,
            } if position.iter().all(|v| v.is_finite()) => self.surface(
                source,
                position.map(|v| v.clamp(-1., 1.)),
                *touching,
                *click,
            ),
            Input::Trigger { source, value } if value.is_finite() => {
                self.trigger(source, value.clamp(0., 1.))
            }
            Input::Motion {
                degrees,
                duration_ms,
            } if degrees.iter().all(|v| v.is_finite()) => {
                self.motion(degrees.map(|v| v.clamp(-360., 360.)), *duration_ms)
            }
            Input::Recenter => self.gyro.recenter(),
            _ => {}
        }
        // Mode changes must update axis indicators immediately, even at rest.
        self.integrate_sticks(self.now);
    }
    /// A stick's touch is also a switch input, which hold gyro binds. Both say the same.
    pub(crate) fn button(&mut self, control: &str, down: bool, between: bool) {
        self.set(control, down, between);
        let switch = match control {
            "joystick/touch" => "switch/left_stick_touch",
            "right_joystick/touch" => "switch/right_stick_touch",
            _ => return,
        };
        if self.marks.felt.contains(switch) {
            self.set(switch, down, between);
        }
    }
    fn set(&mut self, control: &str, down: bool, between: bool) {
        if self.held.contains(control) == down && self.between.contains(control) == between {
            return;
        }
        if self.held.contains(control) {
            self.release(control);
        }
        if down {
            self.press(control, between);
        }
    }
    fn press(&mut self, control: &str, between: bool) {
        self.note("press", control.into());
        if !between {
            self.end(control, Phase::Up, false);
            self.sync_outputs();
        }
        self.held.insert(control.into());
        if between {
            self.between.insert(control.into());
        }
        self.acts.retain(|_, a| {
            !(a.binding.inverted_chord()
                && a.binding
                    .entry
                    .condition
                    .as_ref()
                    .is_some_and(|c| c.contains(control)))
        });
        if between && !self.bound[Phase::Up as usize].contains_key(control) {
            self.establish(control, Phase::Up, "pressed");
        }
        self.establish(control, Phase::Down, "pressed");
        self.rebind(self.stack.clone());
        self.drain();
    }
    /// What a control does when it is let go. One that wasn't held, as a touch that wasn't felt, does it unnoticed.
    pub(crate) fn release(&mut self, control: &str) {
        if self.held.contains(control) {
            self.note("release", control.into());
        }
        let (_, found) = self.binding(control);
        let native = found.iter().any(|b| b.entry.kind == "Double_Press");
        let waiting: Vec<_> = self
            .acts
            .values()
            .filter(|a| {
                a.binding.control == control
                    && a.phase == Phase::Down
                    && a.first
                    && a.binding.entry.kind == "Full_Press"
                    && native
            })
            .cloned()
            .collect();
        self.end(control, Phase::Down, false);
        for mut act in waiting {
            act.phase = Phase::Tap;
            self.acts.insert(act.order, act);
        }
        self.held.remove(control);
        let was_between = self.between.remove(control);
        self.sync_outputs();
        if self.marks.inverted.contains(control)
            && !(was_between && self.bound[Phase::Up as usize].contains_key(control))
        {
            self.establish(control, Phase::Up, "pressed");
        }
        for b in found
            .iter()
            .filter(|b| b.entry.kind == "release" && !b.inverted)
        {
            self.output.cause = vec![control.into()];
            self.execute(b, None, true, true);
            self.output.cause.clear();
        }
        self.rebind(self.stack.clone());
        self.drain();
    }
}
