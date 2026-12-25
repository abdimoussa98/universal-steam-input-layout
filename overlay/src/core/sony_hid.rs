//! DualSense and DualSense Edge HID input, wired and over Bluetooth.
//!
//! The reports and the gyro's calibration follow SDL 3.4.18's src/joystick/hidapi/SDL_hidapi_ps5.c.
//! This is an independent decoder. WebHID has separated the report's number from what it says.
use super::{Control, InputChange, InputFrame, MotionSample, PadContact, kind};

/// Over Bluetooth the controller only says what a plain gamepad has, until this was read once.
const CALIBRATION: u8 = 0x05;
const STATE: u8 = 0x01;
const BLUETOOTH_STATE: u8 = 0x31;
const PAD: [i32; 2] = [1920, 1070];

/// One axis of the gyro: what it reads at rest, and degrees a second for what it reads, as a fraction.
#[derive(Clone, Copy)]
struct Axis {
    bias: i32,
    speed: i32,
    range: i32,
}
/// Without its calibration a gyro reads sixteen for each degree a second.
const PLAIN: Axis = Axis {
    bias: 0,
    speed: 1,
    range: 16,
};
pub struct SonyHid {
    edge: bool,
    gyro: [Axis; 3],
}
impl SonyHid {
    /// The reader for this controller, which is named by its numbers as in `Kind`.
    pub fn of(make: &str) -> Option<Self> {
        let edge = match kind::usb(make)? {
            (kind::SONY, 0x0df2) => true,
            (kind::SONY, 0x0ce6) => false,
            _ => return None,
        };
        let gyro = [PLAIN; 3];
        Some(Self { edge, gyro })
    }
    pub fn read(&mut self, id: u8, bytes: &[u8]) -> Result<Option<InputFrame>, &'static str> {
        match (id, bytes.len()) {
            (CALIBRATION, _) => {
                self.calibrate(bytes);
                Ok(None)
            }
            (STATE, 9 | 77) => Ok(Some(simple(bytes))),
            (STATE, 40..) => Ok(Some(self.state(bytes))),
            (BLUETOOTH_STATE, 77..) if intact(id, bytes) => Ok(Some(self.state(&bytes[1..]))),
            // A report that was garbled on its way: the next one is a few milliseconds behind.
            (BLUETOOTH_STATE, 77..) => Ok(None),
            (STATE | BLUETOOTH_STATE, _) => Err("Incomplete DualSense input report"),
            _ => Ok(None),
        }
    }
    fn state(&self, bytes: &[u8]) -> InputFrame {
        let mut frame = InputFrame::default();
        sticks(&mut frame, bytes);
        buttons(&mut frame, [bytes[7], bytes[8]], [bytes[4], bytes[5]]);
        let more = |mask| Some(bytes[9] & mask != 0);
        frame.touchpad_click = more(0x02);
        frame.mute = more(0x04);
        if self.edge {
            // The two in front are L4 and R4, and the paddles L5 and R5.
            frame.back_buttons = [more(0x10), more(0x40), more(0x20), more(0x80)];
        }
        let fingers = [32, 36].map(|at| finger(&bytes[at..at + 4]));
        let touching = fingers.iter().position(|finger| finger.touching);
        frame.touchpad = Some(fingers[touching.unwrap_or(0)].clone());
        frame.pad_active = touching.is_some();
        frame.motion = Some(MotionSample {
            rate: std::array::from_fn(|i| self.rate(i, read(bytes, 15 + 2 * i))),
            // It counts thirds of a microsecond.
            timestamp: u32::from_le_bytes(bytes[27..31].try_into().unwrap()) / 3,
            tick_us: 1,
            modulus: (1 << 32) / 3,
        });
        frame
    }
    /// In thousandths of a degree a second.
    fn rate(&self, axis: usize, raw: i32) -> i32 {
        let Axis { bias, speed, range } = self.gyro[axis];
        (i64::from(raw - bias) * 1000 * i64::from(speed) / i64::from(range)) as i32
    }
    /// What the maker measured of this one. SDL leaves it when it is far from what any of them has.
    fn calibrate(&mut self, bytes: &[u8]) {
        // A browser may leave the report's number before what it says.
        let bytes = if bytes.len() > 40 && bytes[0] == CALIBRATION {
            &bytes[1..]
        } else {
            bytes
        };
        if bytes.len() < 34 {
            return;
        }
        let speed = read(bytes, 18) + read(bytes, 20);
        let axes = [0, 1, 2].map(|i| Axis {
            bias: read(bytes, 2 * i),
            speed,
            range: read(bytes, 6 + 4 * i) - read(bytes, 8 + 4 * i),
        });
        let sound = |axis: &Axis| {
            let usual = f64::from(axis.speed) * 16. / f64::from(axis.range);
            axis.bias.abs() <= 1024 && (0.5..=1.5).contains(&usual)
        };
        if axes.iter().all(sound) {
            self.gyro = axes;
        }
    }
}
fn read(bytes: &[u8], at: usize) -> i32 {
    i32::from(i16::from_le_bytes([bytes[at], bytes[at + 1]]))
}
fn sticks(frame: &mut InputFrame, bytes: &[u8]) {
    for (n, value) in bytes[..4].iter().enumerate() {
        let value = (i32::from(*value) * 257 - 32768) * 1000 / 32767;
        InputChange::StickAxis(n / 2, n % 2, value as i16).apply(frame);
    }
}
fn buttons(frame: &mut InputFrame, [face, rest]: [u8; 2], triggers: [u8; 2]) {
    // The D-pad is one number, from up on to the right.
    let way = usize::from(face & 0x0f);
    let ways = [Control::Up, Control::Right, Control::Down, Control::Left];
    for (n, control) in ways.into_iter().enumerate() {
        let near = [(2 * n + 7) % 8, 2 * n, 2 * n + 1];
        frame.buttons[control as usize] = near.contains(&way);
    }
    for (control, down) in [
        (Control::X, face & 0x10),
        (Control::A, face & 0x20),
        (Control::B, face & 0x40),
        (Control::Y, face & 0x80),
        (Control::L1, rest & 0x01),
        (Control::R1, rest & 0x02),
        (Control::Select, rest & 0x10),
        (Control::Start, rest & 0x20),
        (Control::L3, rest & 0x40),
        (Control::R3, rest & 0x80),
    ] {
        frame.buttons[control as usize] = down != 0;
    }
    for (side, pull) in triggers.into_iter().enumerate() {
        // One that is set to end early can say that it is pressed and not how far.
        let full = pull == 0 && rest & [0x04, 0x08][side] != 0;
        let pull = if full { 255 } else { u16::from(pull) };
        InputChange::Trigger(side, (u32::from(pull) * 1000 / 255) as u16).apply(frame);
    }
}
/// What it says over Bluetooth before it is asked for more.
fn simple(bytes: &[u8]) -> InputFrame {
    let mut frame = InputFrame::default();
    sticks(&mut frame, bytes);
    buttons(&mut frame, [bytes[4], bytes[5]], [bytes[7], bytes[8]]);
    frame
}
fn finger(bytes: &[u8]) -> PadContact {
    let [count, x, both, y] = [0, 1, 2, 3].map(|i| i32::from(bytes[i]));
    let at = [x | (both & 0x0f) << 8, both >> 4 | y << 4];
    let place = |n: usize| (at[n] * 2000 / PAD[n] - 1000).clamp(-1000, 1000) as i16;
    PadContact {
        touching: count & 0x80 == 0,
        position: [place(0), place(1)],
    }
}
/// Over the air a report ends with its CRC-32, which counts the byte that Bluetooth puts before it.
fn intact(id: u8, bytes: &[u8]) -> bool {
    let (said, end) = bytes.split_at(bytes.len() - 4);
    let crc = [0xa1, id].iter().chain(said).fold(!0_u32, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
            (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg())
        })
    });
    end == (!crc).to_le_bytes()
}
