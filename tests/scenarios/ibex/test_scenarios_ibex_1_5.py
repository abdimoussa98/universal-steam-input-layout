"""Scenarios for Ibex 1.5 (Neptune 90.81, DSE 1.6): Start and Select while a bumper repeats its scroll.

The record is findings/2026-12-24-scroll-layer-menu-buttons/README.md. Tap a modifier button and hold it, and its scroll
layer repeats the wheel. There Select now types Escape and Start types Tab, the keys their taps type in Base; until 1.4
they were backtick and the middle mouse button. The layer, its cover and the scroll go on as before.
"""
import unittest

from tests.scenario import ScenarioCase, scenario

SCROLLS = {"L1": ("L1: Scroll Down", "mouse_wheel SCROLL_DOWN"), "R1": ("R1: Scroll Up", "mouse_wheel SCROLL_UP")}
MENU = {"Select": ("ESCAPE", "Menu Left"), "Start": ("TAB", "Menu Right")}


def keys(pad):
    """What was typed since the mark, without the wheel's own steps."""
    return [key for key in pad.typed() if not key.startswith("mouse_wheel")]


class MenuButtonsWhileScrolling(ScenarioCase):
    """The scroll layers of the Steam Controller 2 and the Deck, and below of the Edge, which has pads of its own to cover."""
    def scrolling(self, controller=None):
        """Each menu button in each scroll layer."""
        for button, (layer, wheel) in SCROLLS.items():
            for menu, (key, side) in MENU.items():
                for pad in self.each(controller=controller):
                    pad.tap(button).wait(30).hold(button).wait(100)
                    self.assertEqual(pad.names(), ("Base", layer), button)
                    yield pad.mark(), button, menu, key, side, layer, wheel

    def types_once_as_the_scroll_goes_on(self, controller=None):
        for pad, button, menu, key, _, layer, wheel in self.scrolling(controller):
            pad.tap(menu).wait(400)
            self.assertEqual(keys(pad), [key], (button, menu))
            self.assertGreater(pad.typed().count(wheel), 2, (button, menu, "the wheel still repeats"))
            self.assertTrue(pad.has(layer), (button, menu))
            pad.let_go(button).wait(500)
            self.assertEqual((pad.names(), keys(pad)), (("Base",), [key]), (button, menu))

    def becomes_fn_past_the_bumper(self, controller=None):
        for pad, button, menu, key, side, _, _ in self.scrolling(controller):
            pad.hold(menu).wait(200).let_go(button).wait(400)
            self.assertEqual((pad.top, keys(pad)), (f"{side}: Fn Layer", [key]), (button, menu, "held on, it is Fn"))
            pad.let_go(menu).wait(500)
            self.assertEqual((pad.names(), keys(pad)), (("Base",), [key]), (button, menu))

    def types_the_same_from_base_after_a_missed_release(self, controller=None):
        for pad, button, menu, key, _, layer, _ in self.scrolling(controller):
            pad.miss(button)
            self.assertTrue(pad.has(layer), (button, "stuck"))
            pad.mark().tap(menu).wait(400)
            self.assertEqual((pad.names(), keys(pad)), (("Base",), [key]), (button, menu))

    @scenario("ibex 1.5 S1", rules=("R171",), rests=("A10",))
    def test_a_menu_button_types_its_base_key_once_and_the_scroll_goes_on(self):
        self.types_once_as_the_scroll_goes_on()

    @scenario("ibex 1.5 S2", rules=("R171",), rests=("A10",))
    def test_a_menu_button_held_past_the_bumper_types_nothing_more(self):
        self.becomes_fn_past_the_bumper()

    @scenario("ibex 1.5 S3", rules=("R171",), rests=("A10", "A25"))
    def test_after_a_missed_bumper_release_a_menu_button_types_the_same_key_from_base(self):
        self.types_the_same_from_base_after_a_missed_release()

    @scenario("ibex 1.5 D1", rules=("R171",), rests=("A10",), controller="dse")
    def test_on_the_edge_a_menu_button_types_its_base_key_once_and_the_scroll_goes_on(self):
        self.types_once_as_the_scroll_goes_on("dse")

    @scenario("ibex 1.5 D2", rules=("R171",), rests=("A10",), controller="dse")
    def test_on_the_edge_a_menu_button_held_past_the_bumper_types_nothing_more(self):
        self.becomes_fn_past_the_bumper("dse")

    @scenario("ibex 1.5 D3", rules=("R171",), rests=("A10", "A25"), controller="dse")
    def test_on_the_edge_after_a_missed_bumper_release_a_menu_button_types_the_same_key_from_base(self):
        self.types_the_same_from_base_after_a_missed_release("dse")


if __name__ == "__main__":
    unittest.main()
