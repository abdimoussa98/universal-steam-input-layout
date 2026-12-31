use super::data::number;
use super::{Engine, Settings};
use serde::Serialize;

/// Steam's outer ring where a group states none: Valve's own templates write 24995 to 24999 (A41, A50).
const DEFAULT_RING: f64 = 24996.;
/// Half of a 45° sector: how far off an axis a direction still counts when diagonals press two.
const OVERLAP: f64 = 0.382_683;
pub(crate) const DIRECTIONS: [&str; 4] = ["dpad_north", "dpad_east", "dpad_south", "dpad_west"];
#[derive(Clone, Default, Serialize)]
pub(crate) struct Surface {
    pub position: [f64; 2],
    /// First instant inside the optional WASD zone. This never generates a key.
    #[serde(skip)]
    pub modifier_since: Option<u64>,
    /// Continuous travel inside the drawn zone, independent of temporary pad windows.
    #[serde(skip)]
    pub preview_since: Option<u64>,
    pub touching: bool,
    /// The layout doesn't feel the thumb that is on it, until that lifts: see `Input::Feel`.
    pub numb: bool,
    pub click: bool,
    pub mode: String,
    pub angle: Option<f64>,
    pub accumulated: f64,
    /// Where this touch began, and the direction it swiped, once it has: one touch is one swipe (A79).
    pub origin: [f64; 2],
    pub swiped: Option<usize>,
    pub glide: super::pointer::Glide,
}
impl Surface {
    /// Distance from the centre on the 0 to 32767 scale the layout's thresholds use.
    pub fn radius(&self) -> f64 {
        self.position[0].hypot(self.position[1]).min(1.) * 32767.
    }
}
/// Which of up, right, down and left a thumb position presses.
///
/// `layout` 0 is Radial Without Overlap, the nearest direction only; anything else lets a diagonal press two
/// (A51). A pad that doesn't state `requires_click` needs one; a stick has nothing to click.
fn directions(source: &str, mode: &str, settings: &Settings, surface: &Surface) -> [bool; 4] {
    let pad = source.ends_with("trackpad");
    let dpad = mode == "dpad";
    let deflects = !pad && matches!(mode, "joystick_mouse" | "joystick_move");
    let click = pad && number(settings, "requires_click", 1.) != 0.;
    if !(dpad || deflects) || (pad && !surface.touching) || (click && !surface.click) {
        return [false; 4];
    }
    let deadzone = if dpad {
        number(settings, "deadzone", 13276.)
    } else {
        number(settings, "deadzone_inner_radius", 3280.)
    };
    if surface.radius() <= deadzone {
        return [false; 4];
    }
    let [x, y] = surface.position;
    if dpad && settings.get("layout").is_some_and(|v| v == "0") {
        let vertical = y.abs() >= x.abs();
        return [
            vertical && y < 0.,
            !vertical && x > 0.,
            vertical && y > 0.,
            !vertical && x < 0.,
        ];
    }
    let reach = x.hypot(y) * OVERLAP;
    [y < -reach, x > reach, y > reach, x < -reach]
}
impl Engine {
    /// Read a stick or pad by position from now on, rather than as separate held-or-not inputs.
    pub(crate) fn enable_analog(&mut self, source: &str) {
        if self.surfaces.contains_key(source) {
            return;
        }
        for name in DIRECTIONS.into_iter().chain(["edge"]) {
            for phase in [super::Phase::Down, super::Phase::Up] {
                self.end(&format!("{source}/{name}"), phase, true);
            }
        }
        self.surfaces.insert(source.into(), Surface::default());
        self.rebind(self.stack.clone());
        self.drain();
    }
    /// Feel for the capacitive touch only where the controller has one: the Edge's sticks don't.
    fn feels(&self, source: &str) -> bool {
        self.marks.felt.contains(source)
    }
    pub(crate) fn surface(
        &mut self,
        source: &str,
        position: [f64; 2],
        touching: bool,
        click: bool,
    ) {
        self.enable_analog(source);
        // A single report can release pressure and lift the thumb together. Release the
        // captured click first, while the pad still owns its layer, so the click selector
        // cannot reopen under the next touch. Both changes happen at the same instant.
        if (source == "right_trackpad" || source == "left_trackpad" && !self.surfaces[source].numb)
            && !touching
            && !click
            && self.surfaces[source].click
            && self.pad_hold(source).is_some()
        {
            self.update_surface(source, self.surfaces[source].position, true, false);
        }
        self.update_surface(source, position, touching, click);
    }
    fn update_surface(&mut self, source: &str, position: [f64; 2], touching: bool, click: bool) {
        let old = self.surfaces[source].clone();
        let mut next = old.clone();
        next.position = position;
        next.touching = touching;
        next.click = click;
        if touching != old.touching {
            next.angle = None;
            next.accumulated = 0.;
            next.origin = position;
            next.swiped = None;
        }
        self.surfaces.insert(source.into(), next);
        let pad = source.ends_with("trackpad");
        if pad && (old.touching && !touching || old.click && !click) {
            self.leave_directions(source);
        }
        // A thumb that lifts is gone from the edge before its touch ends, as the reviewed scenarios' `lift` has it. It didn't
        // come to the middle, which is what leaving the edge says to a window that the lift opens.
        if pad && !touching {
            self.clear_surface_edges(source);
        }
        // Position is available before touch/click changes expose new bindings.
        if touching || !pad {
            self.surface_edge(source);
            self.soft_moved(source);
        }
        if pad && touching && !old.touching {
            self.center_contact(source);
        }
        if old.numb {
            self.leave_unfelt(source, old.touching && !touching);
        } else {
            self.touch_switch(source, position[0], touching);
            self.touch(source, touching);
        }
        if click && !old.click {
            self.half_click(source, position[0], true);
        }
        self.button(&format!("{source}/click"), click, false);
        if !click && old.click {
            self.half_click(source, position[0], false);
        }
        let (mode, settings, _) = self.effective(source);
        self.surface_directions(source, &mode, &settings);
        if touching && old.touching && mode == old.mode {
            match mode.as_str() {
                "scrollwheel" => self.circular(source, &settings, &old),
                "absolute_mouse" => self.pad_pointer(position, &old, &settings),
                "2dscroll" => self.swipe(source, &settings),
                _ => {}
            }
        }
        self.soft_moved(source);
        self.glide_contact(source, &mode, &old);
        if let Some(surface) = self.surfaces.get_mut(source) {
            surface.mode = mode;
            surface.numb &= touching;
        }
    }
    fn touch(&mut self, source: &str, down: bool) {
        if self.feels(source) {
            self.button(&format!("{source}/touch"), down, false);
        }
    }
    /// Whether the layout feels the thumb on a stick or pad, from now until that lifts.
    pub(crate) fn feel(&mut self, source: &str, on: bool) {
        self.enable_analog(source);
        let surface = self.surfaces.get_mut(source).unwrap();
        surface.numb = !on;
        let (x, touching) = (surface.position[0], surface.touching);
        self.touch_switch(source, x, touching && on);
        self.touch(source, touching && on);
    }
    /// A touch that wasn't felt ends all the same: the layout puts away what a click brought when the thumb leaves.
    fn leave_unfelt(&mut self, source: &str, lifted: bool) {
        if lifted && self.feels(source) {
            self.release(&format!("{source}/touch"));
        }
    }
    /// A pad's touch is also a switch input, which Base uses to mode-shift the D-pad and face buttons. The
    /// Edge has one touchpad, and its two switches are the halves (A76).
    fn touch_switch(&mut self, source: &str, x: f64, down: bool) {
        let side = match source {
            "left_trackpad" => "left",
            "right_trackpad" => "right",
            "center_trackpad" if x < 0. => "left",
            "center_trackpad" => "right",
            _ => return,
        };
        let halves: &[&str] = match source {
            "center_trackpad" => &["left", "right"],
            _ => &[side],
        };
        for half in halves {
            let control = format!("switch/{half}_trackpad_touch");
            self.button(&control, down && *half == side, false);
        }
    }
    /// The Edge's pad clicks as one button, and Steam also reports the half under the thumb as a switch:
    /// pressed before the pad's click, released after it, as the Python scenarios do. Base mode-shifts the
    /// pad to its arrow keys on those switches since DSE 1.3.
    fn half_click(&mut self, source: &str, x: f64, down: bool) {
        if source != "center_trackpad" {
            return;
        }
        let side = if x < 0. { "left" } else { "right" };
        for half in ["left", "right"] {
            let control = format!("switch/{half}_click");
            let held = self.held.contains(&control);
            if down && half == side && !held {
                self.button(&control, true, false);
            } else if !down && held {
                // What the half pressed ends with it. Under that the pad swipes, and this thumb hasn't moved.
                for name in DIRECTIONS {
                    self.button(&format!("{source}/{name}"), false, false);
                }
                self.button(&control, false, false);
            }
        }
    }
    /// The ring a stick or pad edge answers at: the answering group's own radius, or Steam's default near the
    /// rim. A group doesn't take the radius of the one it replaces lower down (A41, A50).
    pub(crate) fn ring_radius(&self, source: &str) -> f64 {
        let owner = self.owner(&format!("{source}/edge"));
        owner.map_or(DEFAULT_RING, |(_, gid)| {
            number(
                &self.layout.groups[gid].settings,
                "edge_binding_radius",
                DEFAULT_RING,
            )
        })
    }
    fn surface_edge(&mut self, source: &str) {
        let radius = self.surfaces[source].radius();
        let edge = self.ring_radius(source);
        self.button(
            &format!("{source}/edge"),
            radius >= edge && radius > 0.,
            false,
        );
    }
    fn center_contact(&mut self, source: &str) {
        let (mode, settings, _) = self.effective(source);
        let position = self.surfaces[source].position;
        if mode != "dpad"
            || position[0].hypot(position[1]) * 32767. > number(&settings, "deadzone", 0.)
        {
            return;
        }
        let control = format!("{source}/edge");
        self.end(&control, super::Phase::Up, false);
        self.establish(&control, super::Phase::Up, "pressed");
        self.drain();
    }
    fn clear_surface_edges(&mut self, source: &str) {
        for name in DIRECTIONS.into_iter().chain(["edge"]) {
            let control = format!("{source}/{name}");
            if self.held.contains(&control) {
                self.button(&control, false, false);
            }
        }
    }
    /// A direction lets go before the click or touch it depends on, so that it isn't left held over a swipe of the
    /// same name in the layer below, as the reviewed scenarios' `let_go_pad` has it.
    fn leave_directions(&mut self, source: &str) {
        let (mode, settings, _) = self.effective(source);
        let hits = directions(source, &mode, &settings, &self.surfaces[source]);
        for (name, hit) in DIRECTIONS.iter().zip(hits) {
            if !hit {
                self.button(&format!("{source}/{name}"), false, false);
            }
        }
    }
    fn surface_directions(&mut self, source: &str, mode: &str, settings: &Settings) {
        let surface = self.surfaces[source].clone();
        // Pressure and contact end independently on a self-held click layer.
        let hits = if !surface.click && self.pad_hold(source).is_some() {
            [false; 4]
        } else {
            directions(source, mode, settings, &surface)
        };
        // Releases precede newly entered directions; diagonal sticks may hold two.
        for down in [false, true] {
            for (index, name) in DIRECTIONS.iter().enumerate() {
                if hits[index] == down {
                    self.button(&format!("{source}/{name}"), down, false);
                }
            }
        }
    }
    pub(crate) fn trigger(&mut self, source: &str, value: f64) {
        self.trigger_values.insert(source.into(), value);
        let (_, settings, _) = self.effective(source);
        let held = self.held.contains(&format!("{source}/edge"));
        let radius = number(&settings, "edge_binding_radius", 0.) / 32767.;
        let threshold = if held { radius * 0.95 } else { radius };
        self.button(&format!("{source}/edge"), value > threshold, false);
        self.button(
            &format!("{source}/click"),
            value >= if held { 0.94 } else { 0.98 },
            false,
        );
        if let Some(output) = settings.get("output_trigger") {
            self.output
                .axes
                .insert(format!("trigger:{output}"), [value, 0.]);
        }
    }
}
