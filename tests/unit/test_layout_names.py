"""What a layout is called, in its file name and its title, before and since the names of R189.

Fixture responsibility: unit. See docs/testing.md.
"""
from tests.support.fixtures.controllers import *


class NameTests(unittest.TestCase):
    def test_a_title_names_its_variant_and_gyro_in_either_form(self):                                    # R189
        for title, found in (("single-set-default :: always-gyro :: 1.8", ("always", "default")),
                             ("single-set-alternative :: always-gyro :: 1.8", ("always", "alternative")),
                             ("Universal Layout :: Always Gyro :: Alternative :: 1.9", ("always", "alternative")),
                             ("Universal Layout :: Hold Gyro :: Default :: 1.9", ("hold", "default")),
                             (None, ("always", "default"))):
            with self.subTest(title):
                self.assertEqual((controllers.title_gyro(title), controllers.title_variant(title)), found)

    def test_a_release_up_to_the_last_single_set_keeps_its_names(self):                                  # R189
        for controller, old, last, new in ((controllers.IBEX, "ibex_", "1.8", "1.9"),
                                           (controllers.NEPTUNE, "", "90.84", "90.85"),
                                           (controllers.DSE, "dse_", "1.9", "1.10")):
            with self.subTest(controller.name):
                saved = controller.snapshot("alternative", last)
                self.assertEqual(saved.name, f"{old}single-set-alternative_hold-gyro_{last}.json")
                self.assertEqual(controller.layout_of(saved), ("always", "alternative"))   # the old name said hold
                self.assertEqual(controller.layouts(last), [("always", "default"), ("always", "alternative")])
                self.assertEqual(controller.title("default", "always", last), f"single-set-default :: always-gyro :: {last}")
                with self.assertRaises(ValueError):
                    controller.snapshot("default", last, gyro="hold")
                made = controller.snapshot("alternative", new, gyro="hold")
                self.assertEqual(made.name, f"{controller.name}_universal-layout_hold-gyro_alternative_{new}.json")
                self.assertEqual(controller.layout_of(made), ("hold", "alternative"))
                self.assertEqual(len(controller.layouts(new)), 4)


if __name__ == "__main__":
    unittest.main()
