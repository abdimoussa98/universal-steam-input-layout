use super::super::js_error;
use crate::core::{Control, Device, InputChange, InputFrame, Kind, raw_order};
use wasm_bindgen::JsCast;

pub(super) fn devices() -> Result<Vec<Device>, String> {
    let navigator = web_sys::window().ok_or("No browser window")?.navigator();
    // Some browsers have no Gamepad API. The on-screen controls and HID still work.
    let blocked = "This browser blocked gamepad access. You can still use the on-screen controls.";
    let reader = js_sys::Reflect::get(&navigator, &"getGamepads".into()).map_err(|_| blocked)?;
    if !reader.is_function() {
        return Ok(Vec::new());
    }
    let pads = navigator.get_gamepads().map_err(|_| blocked)?;
    let mut devices = vec![];
    for value in pads.iter() {
        if value.is_null() || value.is_undefined() {
            continue;
        }
        let pad: web_sys::Gamepad = value.dyn_into().map_err(js_error)?;
        if pad.connected() {
            devices.push(device(&pad));
        }
    }
    Ok(devices)
}

/// A gamepad that the browser lists. Where it doesn't know the order of its buttons, this page may.
fn device(pad: &web_sys::Gamepad) -> Device {
    let standard = pad.mapping() == web_sys::GamepadMappingType::Standard;
    let known = (!standard).then(|| in_its_order(pad)).flatten();
    let device = |standard: bool, input: InputFrame| Device {
        held: [Control::L1, Control::R1].map(|control| input.down(control)),
        input,
        id: format!("{}:{}", pad.index(), pad.id()),
        name: Kind::of(&pad.id()).name,
        standard,
    };
    match known {
        Some(input) => device(true, input),
        None => device(standard, in_standard_order(pad)),
    }
}
fn in_its_order(pad: &web_sys::Gamepad) -> Option<InputFrame> {
    let button = |b: wasm_bindgen::JsValue| {
        let button = b.dyn_into::<web_sys::GamepadButton>();
        button.is_ok_and(|b| b.pressed())
    };
    let buttons: Vec<_> = pad.buttons().iter().map(button).collect();
    let axes = pad.axes();
    let axes: Vec<_> = axes.iter().map(|a| a.as_f64().unwrap_or(0.)).collect();
    raw_order::frame(&pad.id(), &buttons, &axes)
}
fn in_standard_order(pad: &web_sys::Gamepad) -> InputFrame {
    let buttons = pad.buttons();
    let pressed = |i| {
        buttons
            .get(i)
            .dyn_into::<web_sys::GamepadButton>()
            .is_ok_and(|b| b.pressed())
    };
    let mut input = InputFrame::default();
    for (n, index) in [0, 1, 2, 3, 8, 9, 12, 15, 13, 14, 10, 11, 4, 5, 6, 7]
        .into_iter()
        .enumerate()
    {
        input.buttons[n] = pressed(index);
    }
    for (n, trigger) in input.triggers.iter_mut().enumerate() {
        *trigger = buttons
            .get(6 + n as u32)
            .dyn_into::<web_sys::GamepadButton>()
            .map(|b| (b.value().clamp(0.0, 1.0) * 1000.0).round() as u16)
            .unwrap_or(0);
    }
    sample_sticks(pad, &mut input);
    input
}

fn sample_sticks(pad: &web_sys::Gamepad, input: &mut InputFrame) {
    let axes = pad.axes();
    for n in 0..2 {
        let xy: Option<Vec<f64>> = (0..2)
            .map(|a| {
                axes.get((n * 2 + a) as u32)
                    .as_f64()
                    .filter(|v| v.is_finite())
            })
            .collect();
        if let Some(xy) = xy {
            for (a, v) in xy.into_iter().enumerate() {
                InputChange::StickAxis(n, a, (v.clamp(-1.0, 1.0) * 1000.0).round() as i16)
                    .apply(input);
            }
        }
    }
}
