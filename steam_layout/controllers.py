"""The controllers this repo has layouts for, in one place.

Ibex, the Steam Controller 2, is the base layout (R177): every layout change is made on it, and
the Steam Deck's, the DualSense Edge's and the generic layouts are converted from an Ibex release by their
rules (steam_layout/convert.py). Each controller has a working directory with a
`<stem>_latest.json` and `.vdf` for each way the gyro turns on and each variant, four in all, and
its snapshots under `versions/<name>/<version>/`. A release up to `last_single_set` has the names of
its time, `single-set-<variant>_hold-gyro`, and always gyro only (R189).

    controllers.BASE                                  # the Ibex entry
    controllers.get("dse").controller_type            # "controller_ps5_edge"
    controllers.get("neptune").working_json("default")                           # always gyro
    controllers.get("neptune").working_json("default", "hold")
    controllers.for_name("dse_universal-layout_hold-gyro_default_latest.json").name     # "dse"
    controllers.for_type("controller_neptune").name                              # "neptune"
    controllers.with_layouts()                        # the ones whose directory has working layouts

The header values are what Steam writes for each controller: `controller_caps` from Steam's
own exports (the Deck from the working layouts, the Steam Controller 2 from the exploratory
layout of findings/2026-07-11-layer-order-swap/, the DualSense Edge from archived/dse/, the generic one from a Flydigi Apex 5).

Plan: plans/2026-10-15-controller-dirs-and-release-pipeline.md, part 1.
"""
from dataclasses import dataclass, field
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent.parent
VARIANTS = ("default", "alternative")
GYROS = ("always", "hold")                       # how the gyro turns on in `Gyro`: with a thumb, or with a button too (R190)
# gyro_to_2d_conversion_style, "3DOF to 2D Conversion Style" in Steam's editor (read from the Steam client, 2026-10-15)
GYRO_STYLES = {0: "Yaw", 1: "Roll", 2: "Yaw + Roll", 3: "Local Space", 4: "Player Space", 5: "World Space",
               6: "Laser Pointer"}
GYRO_STYLE = "gyro_to_2d_conversion_style"
STICK_TOUCHES = (("joystick", "touch"), ("right_joystick", "touch"))
PAD_TOUCHES = (("switch", "left_trackpad_touch"), ("switch", "right_trackpad_touch"))

_DESCRIPTION = ("WASD movement, gyro aiming, right-stick turn assist, and circular trackpad scrolling. "
                "{fire}: mouse buttons; {mods}: modifiers. Includes Fn controls, Steering, Cursor Gyro, "
                "and Gamepad modes.")
_EDGE_DESCRIPTION = ("WASD movement, gyro aiming, right-stick turn assist, and touchpad swipes for Escape, "
                     "Enter, Tab and Backspace. {fire}: mouse buttons; {mods}: modifiers; mute: middle mouse. "
                     "Includes Fn controls, Steering, Cursor Gyro, and Gamepad modes.")
_GENERIC_DESCRIPTION = ("WASD movement, gyro aiming and right-stick turn assist. {fire}: mouse buttons; {mods}: "
                        "modifiers. Back buttons, where the controller has them: Space, Shift, Ctrl and Alt. "
                        "Includes Fn controls, Steering, Cursor Gyro, and Gamepad modes.")
# Historical releases keep their original Steam descriptions.
_LAST_DESCRIPTION = {"ibex": "1.10", "neptune": "90.86", "dse": "1.10", "generic": "1.0"}
_ROLES = {"default": {"fire": "L2/R2", "mods": "L1/R1"}, "alternative": {"fire": "L1/R1", "mods": "L2/R2"}}
_THUMB = {"always": "Always gyro: a thumb on a stick turns the gyro on.",
          "hold": "Hold gyro: a thumb on a stick and any bumper or trigger held turn the gyro on."}
_NO_THUMB = {"always": "Always gyro: the gyro is on without holding anything.",
             "hold": "Hold gyro: any bumper or trigger held turns the gyro on."}


@dataclass(frozen=True)
class Controller:
    """One controller: where its files are, what Steam calls it, and how Ibex converts to it."""
    name: str                     # the directory, and the first word of a release tag (`neptune-v90.75`)
    label: str                    # what the controller is called
    controller_type: str          # controller_mappings.controller_type
    controller_caps: str          # controller_mappings.controller_caps, as Steam exports it for this controller
    prefix: str                   # the start of every file stem: "ibex_", "neptune_", "dse_"
    gyro_style: int               # gyro_to_2d_conversion_style in every gyro-to-mouse group (Part 3 of the plan)
    about: str                    # controller_mappings.description, with the variant's {fire} and {mods}
    about_gyro: dict              # gyro -> the sentence that ends the description since R189
    last_single_set: str          # the last release with the names from before R189, and with always gyro only; or none
    urls: dict = field(default_factory=dict)     # (gyro, variant) -> controller_mappings.url, a Steam Workshop item
    old_prefix: str = None        # the prefix up to `last_single_set`, where it was another
    base: bool = False            # the base layout (R177); every other one is a conversion of it
    absent: frozenset = frozenset()          # (source, input) the controller lacks or the author left out (R178)
    absent_sources: frozenset = frozenset()  # sources it lacks: every bind on them is absent (R178)
    swaps: tuple = ()             # ((source, input), (source, input)): inputs that trade places (R181)
    whole_pad: bool = False       # the left pad's role goes to the whole touchpad, center_trackpad (R183); the
                                  # two pad-touch switches stay: on the Edge they are the touchpad's halves
    mute: str = ""                # the input of the mute button, bound in Base (R184)
    always_gyro: bool = False     # the gyro enable masks come off (R185)
    arrow_shift: bool = False     # the whole pad's click mode-shifts it to the arrow keys; no CTP: click layers (R183)
    swipe_sensitivity: str = ""   # Base's whole-pad swipe; the layers' swipes follow it (R183)
    first_version: str = "1.0"    # the version of a controller's first layout (Ibex's and the Edge's own lines)
    built_until: str = ""         # the last version built directly, before the base layout (R177)

    @property
    def directory(self):
        return ROOT / self.name

    @property
    def versions(self):
        return ROOT / "versions" / self.name

    def single_set(self, version):
        """True if `version` is from before R189: the old names, and always gyro only."""
        return bool(self.last_single_set) and version_key(version) <= version_key(self.last_single_set)

    def gyros(self, version):
        """The gyros a version has layouts for."""
        return GYROS[:1] if self.single_set(version) else GYROS

    def layouts(self, version):
        """(gyro, variant) of every layout a version has, always gyro's first."""
        return [(gyro, variant) for gyro in self.gyros(version) for variant in VARIANTS]

    def single_set_stem(self, variant):
        """The stem up to `last_single_set`. It said `hold-gyro` although the gyro was always on."""
        prefix = self.prefix if self.old_prefix is None else self.old_prefix
        return f"{prefix}single-set-{variant}_hold-gyro"

    def stem(self, variant, gyro="always", version=None):
        """A file name without `_latest` or its version: as named now, or as `version` was."""
        if gyro not in GYROS or variant not in VARIANTS:
            raise ValueError(f"no layout {gyro!r} {variant!r}")
        if version is None or not self.single_set(version):
            return f"{self.prefix}universal-layout_{gyro}-gyro_{variant}"
        if gyro != "always":
            raise ValueError(f"{self.name} {version} has no {gyro} gyro")
        return self.single_set_stem(variant)

    def title(self, variant, gyro, version):
        """controller_mappings.title, the name Steam shows (R189)."""
        if self.single_set(version):
            return f"single-set-{variant} :: always-gyro :: {version}"
        return f"Universal Layout :: {gyro.title()} Gyro :: {variant.title()} :: {version}"

    def description(self, variant, gyro, version):
        """controller_mappings.description, as `version` states it."""
        if version_key(version) > version_key(_LAST_DESCRIPTION[self.name]):
            roles = _ROLES[variant]
            extra = {
                "generic": "Back buttons, where available, send Space, Shift, Ctrl and Alt.",
                "dse": "Swipe the touchpad for Escape, Enter, Tab or Backspace. Mute is middle mouse.",
            }.get(self.name, "Circle the trackpad to scroll.")
            return (f"Mouse and keyboard controls for shooters. Tap both {roles['mods']} buttons for Gyro mode. "
                    f"{self.about_gyro[gyro]} {roles['fire']} are mouse buttons. Hold either {roles['mods']} button for more keys. "
                    "Assign a walk key to the left stick’s empty WASD Modifier. Push gently to walk or flick past it. "
                    f"{extra} Includes Steering, Cursor Gyro, Menu Keys and Gamepad.")
        text = self.about.format(**_ROLES[variant])
        return text if self.single_set(version) else f"{text} {self.about_gyro[gyro]}"

    def url(self, variant, gyro="always"):
        """controller_mappings.url: the layout's Steam Workshop item, or empty."""
        return self.urls.get((gyro, variant), "")

    def working_json(self, variant, gyro="always"):
        return self.directory / f"{self.stem(variant, gyro)}_latest.json"

    def working_vdf(self, variant, gyro="always"):
        return self.working_json(variant, gyro).with_suffix(".vdf")

    def snapshot(self, variant, version, suffix=".json", gyro="always"):
        """`versions/<name>/<version>/<stem>_<version>.json` (or `.vdf`)."""
        return self.versions / version / f"{self.stem(variant, gyro, version)}_{version}{suffix}"

    def working(self, gyro=None):
        """The working layouts that exist, as paths: always gyro's, then hold gyro's, each in variant order."""
        return [path for one in GYROS if gyro in (None, one) for variant in VARIANTS
                for path in [self.working_json(variant, one)] if path.exists()]

    def has_layouts(self):
        return bool(self.working())

    def lacks(self, source, name):
        """True if a bind on (source, input) can never fire on this controller (R178)."""
        return source in self.absent_sources or (source, name) in self.absent

    def layout_of(self, path):
        """(gyro, variant) of a working layout or snapshot of this controller, from its file name, old or new."""
        name = Path(path).name
        for variant in VARIANTS:
            for gyro in GYROS:
                if name.startswith(self.stem(variant, gyro) + "_"):
                    return gyro, variant
            if name.startswith(self.single_set_stem(variant) + "_"):
                return "always", variant
        raise ValueError(f"{name} is no layout of {self.name}")

    def variant_of(self, path):
        return self.layout_of(path)[1]

    def gyro_of(self, path):
        return self.layout_of(path)[0]


IBEX = Controller(
    name="ibex", label="Steam Controller 2", controller_type="controller_triton", controller_caps="1096859647",
    prefix="ibex_", gyro_style=4, about=_DESCRIPTION, about_gyro=_THUMB, last_single_set="1.8",
    base=True)
NEPTUNE = Controller(
    name="neptune", label="Steam Deck", controller_type="controller_neptune", controller_caps="23117823",
    prefix="neptune_", old_prefix="", gyro_style=2, about=_DESCRIPTION, about_gyro=_THUMB,
    last_single_set="90.84", built_until="90.74",
    urls={("always", "default"): "workshop://3660206238", ("always", "alternative"): "workshop://3660203920"})
DSE = Controller(
    name="dse", label="DualSense Edge", controller_type="controller_ps5_edge", controller_caps="852975615",
    prefix="dse_", gyro_style=4, about=_EDGE_DESCRIPTION, about_gyro=_NO_THUMB, last_single_set="1.9",
    absent=frozenset(STICK_TOUCHES), absent_sources=frozenset({"right_trackpad"}),
    swaps=((("switch", "button_back_left_upper"), ("switch", "button_back_left")),
           (("switch", "button_back_right_upper"), ("switch", "button_back_right"))),
    whole_pad=True, mute="button_capture", always_gyro=True, arrow_shift=True,
    swipe_sensitivity="550")                    # the author's 1.2.2
# Any other pad: the Edge's rules without a touchpad and a mute button (R192). The caps are a Flydigi Apex 5's as Steam
# exports them. Bit 22, the upper back buttons, has to be there: else L4 and R4 do what Y and B do on a pad of another type.
GENERIC = Controller(
    name="generic", label="Generic controller", controller_type="controller_generic", controller_caps="6448500735",
    prefix="generic_", gyro_style=4, about=_GENERIC_DESCRIPTION, about_gyro=_NO_THUMB, last_single_set="",
    absent=frozenset(STICK_TOUCHES + PAD_TOUCHES), absent_sources=frozenset({"left_trackpad", "right_trackpad"}),
    swaps=DSE.swaps, always_gyro=True)

CONTROLLERS = (IBEX, NEPTUNE, DSE, GENERIC)
BASE = IBEX
_BY_NAME = {controller.name: controller for controller in CONTROLLERS}
_BY_TYPE = {controller.controller_type: controller for controller in CONTROLLERS}


def get(name):
    """The controller of a directory name: "ibex", "neptune", "dse" or "generic"."""
    if name not in _BY_NAME:
        raise ValueError(f"unknown controller {name!r}: one of {', '.join(_BY_NAME)}")
    return _BY_NAME[name]


def for_type(controller_type):
    """The controller of a `controller_type`, or None."""
    return _BY_TYPE.get(controller_type)


def of_layout(data):
    """The controller a layout dict is for, by its `controller_type`, or None."""
    return for_type(data.get("controller_mappings", {}).get("controller_type"))


def for_name(name):
    """The controller a working layout or snapshot file name belongs to: the one whose stem prefix starts
    it, else the Deck, whose stems had none up to 90.84."""
    name = Path(name).name
    for controller in CONTROLLERS:
        if controller.prefix and name.startswith(controller.prefix):
            return controller
    return NEPTUNE


def for_path(path):
    """The controller of a file under a controller directory or its versions folder, else by its name."""
    parts = Path(path).resolve().parts
    for controller in CONTROLLERS:
        for top in (controller.directory, controller.versions):
            if parts[:len(top.parts)] == top.parts:
                return controller
    return for_name(path)


def with_layouts():
    """The controllers whose directory has working layouts, base first."""
    return [controller for controller in CONTROLLERS if controller.has_layouts()]


def working_layouts():
    """Every working layout of every controller, base first."""
    return [path for controller in with_layouts() for path in controller.working()]


def without_gyro_style(value):
    """`value`, a group's settings or anything holding them, with every gyro style left out: for comparing a layout
    with one from before each controller stated its own style in every gyro group (R177, R179, R180)."""
    if isinstance(value, dict):
        return {key: without_gyro_style(item) for key, item in value.items() if key != GYRO_STYLE}
    if isinstance(value, list):
        return [without_gyro_style(item) for item in value]
    return value


VERSION = re.compile(r"^\d+(\.\d+)+$")


def version_key(text):
    """A version as a tuple that orders by number: "90.10" -> (90, 10), higher than "90.9"."""
    if not VERSION.match(text or ""):
        raise ValueError(f"not a version: {text!r}")
    return tuple(int(part) for part in text.split("."))


def title_version(title):
    """The version at the end of a layout title: `single-set-default :: always-gyro :: 90.74` -> "90.74"."""
    return title.rsplit(" :: ", 1)[-1]


def title_variant(title):
    """The variant a layout title names, old (`single-set-alternative :: ...`) or new (`... :: Alternative :: ...`)."""
    return "alternative" if "alternative" in (title or "").lower() else "default"


def title_gyro(title):
    """The gyro a layout title names. Up to `last_single_set` every title said always-gyro."""
    return "hold" if "hold gyro" in (title or "").lower() else "always"


def next_version(text):
    """The version after this one: "90.74" -> "90.75", "1.0" -> "1.1"."""
    parts = list(version_key(text))
    parts[-1] += 1
    return ".".join(str(part) for part in parts)
