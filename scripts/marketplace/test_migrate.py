"""Tests of migrate.py (python3 -m unittest scripts/marketplace/test_migrate.py, from scripts/marketplace)."""
import unittest

import migrate


def page(props, **node):
    return {"name": "T", "widgetClasses": {"Scaffold_a": {"name": "Home", "node": {
        "key": "Scaffold_a", "type": "Scaffold", "children": [dict(key="Text_t", type="Text", props=props, **node)]}}}}


class Migration(unittest.TestCase):
    def migrate(self, data):
        report = migrate.Report()
        data = migrate.project(data, report)
        return data, report

    def test_values_take_their_current_fields(self):
        data, report = self.migrate(page({
            "text": {"legacyText": "Sign In", "legacyFontSize": 24, "legacyColor": {"themeColor": "PRIMARY"}, "themeStyle": "DISPLAY_SMALL"},
            "padding": {"legacyTop": 24, "type": "FF_PADDING_ONLY"}, "opacity": {"legacyOpacity": 1}}))
        props = data["widgetClasses"]["Scaffold_a"]["node"]["children"][0]["props"]
        self.assertEqual(props["text"]["textValue"], {"inputValue": "Sign In"})
        self.assertEqual(props["text"]["fontSizeValue"], {"inputValue": 24})
        self.assertEqual(props["text"]["colorValue"], {"inputValue": {"themeColor": "PRIMARY"}})
        self.assertEqual(props["padding"], {"topValue": {"inputValue": 24}, "type": "FF_PADDING_ONLY"})
        self.assertEqual(props["opacity"], {"opacityValue": {"inputValue": 1}})
        self.assertFalse(migrate.remaining(data))
        self.assertFalse(report.lost)

    def test_an_override_binds_the_value_its_tag_path_names(self):
        variable = {"source": "WIDGET_CLASS_PARAMETER", "legacyNodeKey": "Container_c", "baseVariable": {"widgetClass": {"paramIdentifier": {"name": "title"}}}}
        data, report = self.migrate(page({"text": {"legacyText": "Hello"}, "legacyOverrides": [{"tagPath": [2, 1], "variable": variable}]}))
        text = data["widgetClasses"]["Scaffold_a"]["node"]["children"][0]["props"]["text"]
        self.assertEqual(text["textValue"]["mostRecentInputValue"], "Hello")
        self.assertEqual(text["textValue"]["variable"]["nodeKeyRef"], {"key": "Container_c"})
        self.assertEqual(report.overrides, 1)

    def test_old_types_become_a_data_type(self):
        data, _ = self.migrate({"name": "T", "appState": {"fields": [{"parameter": {"identifier": {"name": "tags"}, "legacyType": "String", "legacyIsList": True}}]}})
        self.assertEqual(data["appState"]["fields"][0]["parameter"]["dataType"], {"listType": {"scalarType": "String"}})

    def test_actions_are_left_to_logic(self):
        action = {"rootAction": {"action": {"navigate": {"legacyPageNodeKey": "Scaffold_b"}}}}
        data, _ = self.migrate(page({"text": {"legacyText": "Go"}}, triggerActions=[action]))
        self.assertEqual(data["widgetClasses"]["Scaffold_a"]["node"]["children"][0]["triggerActions"][0], action)


if __name__ == "__main__":
    unittest.main()
