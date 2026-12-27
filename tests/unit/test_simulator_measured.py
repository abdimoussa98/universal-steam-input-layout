"""What a real Steam did differently, as options of the press simulator (`MEASURED`), on tiny made-up layouts.

The record is findings/2026-12-27-right-stick-ring-and-steering-order/README.md. The defaults keep the older reading.

Fixture responsibility: unit. See docs/testing.md and tests/test-map.csv.
"""
from steam_layout.simulator import MEASURED
from tests.support.fixtures.simulator import *


def tapped_then_held(**options):
    """LB waits 200 ms to add P; a 50 ms tap and what is on 200 ms after it began."""
    s = sim({"Base": {"switch": (SW, {"left_bumper": press(add("P"), delay_start=200)})}, "P": {}}, **options)
    s.press(LB).wait(50).release(LB)
    before = s.stack
    return before, s.wait(160).stack


class MeasuredTests(unittest.TestCase):
    def test_letting_go_cancels_a_start_delay_or_lets_it_end_as_a_tap(self):                       # A87
        self.assertEqual(tapped_then_held(), (("Base",), ("Base",)))
        self.assertEqual(tapped_then_held(delays_outlive_release=True), (("Base",), ("Base", "P")))

    def test_a_soft_presss_delay_ends_with_the_press_either_way(self):                             # A87
        for outlive in (False, True):
            s = sim({"Base": {"switch": (SW, {"left_bumper": key("Q", "Soft_Press", delay_start=200)})}},
                    delays_outlive_release=outlive)
            self.assertEqual(s.press(LB).wait(50).release(LB).wait(400).typed(), [])

    def test_a_key_whose_delay_outlived_its_press_is_a_tap_and_not_held(self):                     # A87
        s = sim({"Base": {"switch": (SW, {"left_bumper": key("Q", delay_start=200)})}}, delays_outlive_release=True)
        s.press(LB).wait(50).release(LB).wait(400)
        self.assertEqual((s.typed(), s.down()), (["Q"], []))

    def test_no_repeat_is_faster_than_the_floor_and_slower_ones_keep_their_rate(self):             # A85
        def times(rate, floor):
            s = sim({"Base": {"switch": (SW, {"left_bumper": key("Q", hold_repeats=1, repeat_rate=rate)})}}, min_repeat_ms=floor)
            return len(s.press(LB).wait(410).typed())
        self.assertEqual((times(50, 0), times(50, 68)), (9, 7))
        self.assertEqual((times(200, 0), times(200, 68)), (3, 3))

    def test_the_measured_options_are_the_simulators_and_not_its_defaults(self):
        plain, measured = sim(hold()), sim(hold(), **MEASURED)
        for option, value in MEASURED.items():
            self.assertEqual(getattr(measured, option), value)
            self.assertNotEqual(getattr(plain, option), value, option)


if __name__ == "__main__":
    unittest.main()
