"""Bring a marketplace template's widgets, components, theme and custom code to the current FlutterFlow format.

The templates are stored as FlutterFlow saved them, often years ago: their values sit in the proto's old fields
(`text: {legacyText: "Sign In"}`, `padding: {legacyTop: 24}`, `opacity: {legacyOpacity: 1}`), which FlutterFlow's
editor migrates when a project is opened, while "Download Project YAMLs" (what `ff_import` reads) writes the
current ones (`textValue: {inputValue: "Sign In"}`, `topValue: {inputValue: 24}`). This does that migration:

- the general rule, true of 300 000 values in the 629 templates: `legacyFoo: v` → `fooValue: {inputValue: v}`;
- the fields with another form, by name (`SPECIAL`) or by name and parent (`animation values`, gradients…);
- the bindings of the old format, `props.legacyOverrides: [{tagPath, variable}]`: each tagPath (proto field
  numbers, named with `legacy_tags.json`, see legacy_tags.py) points at the value it binds, which gets the variable;
- old references by key or name (`legacyNodeKey`, `legacyComponentClassKey`, `legacyFfWidgetClass`) → `…KeyRef`;
- old types (`legacyType`, `legacyIsList`, `legacyCollectionIdentifier`…) → `dataType`.

The actions (`triggerActions`, `legacyActions`), the routing (authPageInfo, the pages' order, the initial page),
the backend collections and the API config are migrated by `logic.py`: they are left as they are here.

Nothing is dropped without being counted: `Report` lists every field migrated, by rule, the obsolete ones left
out (`OBSOLETE`, settings of the editor itself) and anything that couldn't be placed (`lost`, expected empty).
"""
import json
from collections import Counter
from pathlib import Path

TAGS = json.loads(Path(__file__).with_name("legacy_tags.json").read_text())

# Subtrees migrated elsewhere (logic.py) or not FlutterFlow values.
SKIP = {"triggerActions", "legacyActions", "editMetadata"}
# Fields of the editor's own housekeeping, with no meaning in the project's content.
OBSOLETE = {"legacyHasMigrated", "legacyMigratedToNullSafety", "legacyUseLegacyFolders", "legacyNullSafety",
            "legacyVisibleToTeam", "legacyRandomData", "legacyAnimationKey", "legacyHasBeenUpdated"}
TYPE_KEYS = {"legacyType", "legacyIsList", "legacyNonNullable", "legacyCollectionIdentifier", "legacyDataStructIdentifier",
             "legacyEnumIdentifier", "legacyWidgetPropertyType", "legacyTableIdentifier", "legacySqliteQueryIdentifier"}
SUBTYPE = {"legacyCollectionIdentifier": "collectionIdentifier", "legacyDataStructIdentifier": "dataStructIdentifier",
           "legacyEnumIdentifier": "enumIdentifier", "legacyTableIdentifier": "tableIdentifier",
           "legacySqliteQueryIdentifier": "sqliteQueryIdentifier"}
# Animation effects and generated data keep their numbers as text: `{inputValue: {serializedValue: "600"}}`.
SERIALIZED_PARENTS = {"effects", "animations", "fade", "slide", "move", "scale", "rotate", "tilt", "shake", "saturate",
                      "blur", "randomData", "integer", "double", "shimmer", "flipH", "flipV", "rotate3d"}
SERIALIZED_KEYS = {"legacyBegin", "legacyEnd", "legacyBeginDx", "legacyBeginDy", "legacyEndDx", "legacyEndDy",
                   "legacyDuration", "legacyDelay", "legacyBeginVertical", "legacyBeginHorizontal", "legacyEndVertical",
                   "legacyEndHorizontal", "legacyHz", "legacyOffsetDx", "legacyOffsetDy", "legacyRotationDegrees",
                   "legacyMinLength", "legacyMaxLength", "legacyMin", "legacyMax", "legacyAngle", "legacySize"}
# Texts kept as plain strings in the old format, now a text value of their own.
TEXT_FIELDS = {"legacyHintText": "hintText", "legacyLabelText": "labelText", "legacyInitialText": "initialText",
               "legacyLabel": "label", "legacyTitle": "title", "legacySubtitle": "subtitle", "legacyDismissText": "dismissText",
               "legacyMessage": "message"}


class Report:
    def __init__(self):
        self.migrated = Counter()   # "<parent>.<field> → <rule>"
        self.obsolete = Counter()
        self.lost = Counter()       # fields that couldn't be placed: expected empty
        self.overrides = 0

    def merge(self, other):
        self.migrated.update(other.migrated)
        self.obsolete.update(other.obsolete)
        self.lost.update(other.lost)
        self.overrides += other.overrides

    def as_dict(self):
        return {"migrated": sum(self.migrated.values()), "obsolete": sum(self.obsolete.values()),
                "lost": dict(self.lost), "overrides": self.overrides}


def lower(name):
    return name[:1].lower() + name[1:]


def number_text(v):
    if isinstance(v, float) and v.is_integer():
        return str(int(v))
    return str(v).lower() if isinstance(v, bool) else str(v)


def text_value(v):
    return {"textValue": {"inputValue": v}} if isinstance(v, str) else v


def default_name(key):
    """legacyFoo → fooValue (legacyLegacyFoo → legacyFooValue: the field was renamed twice)."""
    return lower(key[len("legacy"):]) + "Value"


class Migration:
    def __init__(self, project):
        self.report = Report()
        # Components by name, for the oldest references (`legacyFfWidgetClass: "NavBarWithMiddleButton"`), as the key
        # of their root widget: the archive names a component by it (`component/id-<root key>`), and the oldest
        # projects key their classes by name (`widgetClasses: {messagePreview: {node: {key: Container_dr31gpj7}}}`).
        self.components = {w.get("name"): (w.get("node") or {}).get("key") or k
                           for k, w in (project.get("widgetClasses") or {}).items() if isinstance(w, dict)}

    # ------------------------------------------------------------------ types

    def types(self, d, path):
        """legacyType & co. → dataType (a list: listType; a collection, struct or enum: subType)."""
        if "legacyType" not in d and not any(k in d for k in SUBTYPE):
            return
        if path and path[-1] == "widgetProperty":
            # Which of its values a property pass holds (ICON, COLOR, DIMENSIONS): said by the value itself now.
            d.pop("legacyType", None)
            self.report.obsolete["widgetProperty.legacyType"] += 1
            return
        scalar = d.pop("legacyType", None)
        is_list = d.pop("legacyIsList", False)
        data_type = d.get("dataType") if isinstance(d.get("dataType"), dict) else None
        fresh = data_type is None
        data_type = data_type if data_type is not None else {}
        if "legacyNonNullable" in d:
            data_type.setdefault("nonNullable", d.pop("legacyNonNullable"))
        for old, new in SUBTYPE.items():
            if old in d:
                ident = d.pop(old)
                if ident:
                    data_type.setdefault("subType", {}).setdefault(new, ident)
        if "legacyWidgetPropertyType" in d:
            data_type.setdefault("subType", {}).setdefault("widgetPropertyType", d.pop("legacyWidgetPropertyType"))
        if scalar is not None and "scalarType" not in data_type and "listType" not in data_type:
            if is_list:
                data_type["listType"] = {"scalarType": scalar}
            else:
                data_type["scalarType"] = scalar
        if fresh and data_type:
            d["dataType"] = data_type
        self.report.migrated[f"{path[-1] if path else ''}.legacyType → dataType"] += 1

    # ------------------------------------------------------------------ overrides

    def place_overrides(self, props):
        """props.legacyOverrides: each variable set on the value its tagPath names (resolved by `legacy_tags.json`)."""
        for override in props.pop("legacyOverrides", None) or []:
            variable = override.get("variable")
            tags = override.get("tagPath") or []
            ctx, target, names = "props", props, []
            for tag in tags:
                name = TAGS.get(ctx, {}).get(str(tag))
                if name is None:
                    break
                names.append(name)
                ctx += "." + name
            if len(names) != len(tags) or not names or variable is None:
                self.report.lost[f"override props.{'.'.join(map(str, tags))}"] += 1
                continue
            for name in names[:-1]:
                nxt = target.get(name)
                if not isinstance(nxt, dict):
                    nxt = target[name] = {}
                target = nxt
            target.setdefault("\0overrides", {})[names[-1]] = variable
            self.report.overrides += 1

    def apply_overrides(self, d, path):
        overrides = d.pop("\0overrides", None)
        if not overrides:
            return
        for name, variable in overrides.items():
            variable = self.tree(variable, path + ["variable"])
            new = self.rename(name, path)
            value = d.get(new)
            if new == "optionsLabels" or (isinstance(value, dict) and not ("inputValue" in value or "mostRecentInputValue" in value or new.endswith("Value"))):
                # A message bound whole (an icon a component's caller passes, a list of labels).
                (value if isinstance(value, dict) else d.setdefault(new, {}))["variable"] = variable
                continue
            bound = {"variable": variable}
            if isinstance(value, dict) and "inputValue" in value:
                bound["mostRecentInputValue"] = value["inputValue"]
                # A bound picture: FlutterFlow's builder keeps showing the one it had (Meal Planner's meal cards), as
                # the variable's UI Builder value.
                if new == "pathValue" and isinstance(variable, dict) and isinstance(value["inputValue"], str) and value["inputValue"]:
                    variable.setdefault("uiBuilderValue", {"serializedValue": value["inputValue"]})
            d[new] = bound

    def rename(self, name, path):
        if not name.startswith("legacy"):
            return name
        if name == "legacyzBorderColor":
            return "borderColorValue"
        if name in ("legacyOptionsLabels", "legacyOptionsValues"):
            return lower(name[6:])
        if name in TEXT_FIELDS:
            return TEXT_FIELDS[name]
        if name.startswith("legacyLegacy") and name != "legacyLegacyOverriddenTextMaxChars":
            # The oldest value of a field renamed twice (legacyLegacyFillColor): the current field's.
            return default_name(name[len("legacy"):])
        return default_name(name)

    # ------------------------------------------------------------------ the walk

    def tree(self, v, path):
        if isinstance(v, list):
            return [self.tree(x, path) for x in v]
        if not isinstance(v, dict):
            return v
        if "props" in v and isinstance(v["props"], dict):
            self.place_overrides(v["props"])
        self.types(v, path)
        for key in list(v):
            if key in SKIP or key not in v or key.startswith("\0"):
                continue
            if key.startswith("legacy"):
                self.legacy(v, key, path)
            else:
                v[key] = self.tree(v[key], path + [key])
        self.late(v, path)
        self.apply_overrides(v, path)
        return v

    def put(self, d, name, value, rule, key, path):
        """Sets `name` unless the current format already has it (then the old value is superseded, not lost)."""
        parent = path[-1] if path else ""
        if name in d and d[name] not in ({}, None):
            self.report.migrated[f"{parent}.{key} → superseded by {name}"] += 1
            return
        d[name] = value
        self.report.migrated[f"{parent}.{key} → {rule}"] += 1

    def legacy(self, d, key, path):
        v = d.pop(key)
        parent = path[-1] if path else ""
        here = path + [key]
        if key in OBSOLETE:
            self.report.obsolete[f"{parent}.{key}"] += 1
            return
        if key.endswith("NodeKey") or key.endswith("ActionKey") or key in ("legacyComponentClassKey", "legacyFormKey", "legacyScrollableKey", "legacyPageViewKey", "legacyTimerActionKey"):
            # legacyNodeKey: "Text_x" → nodeKeyRef: {key: "Text_x"}
            if isinstance(v, str):
                self.put(d, lower(key[6:]) + "Ref", {"key": v}, "keyRef", key, path)
                return
        if key.endswith("NodeKeys") and isinstance(v, list):
            self.put(d, lower(key[6:-1]) + "Refs", [{"key": k} for k in v], "keyRefs", key, path)
            return
        if key == "legacyKeys" and isinstance(v, list):
            refs = d.setdefault("keyRefs", [])
            refs.extend({"key": k} for k in v if {"key": k} not in refs)
            self.report.migrated[f"{parent}.legacyKeys → keyRefs"] += 1
            return
        if key in ("legacyFfWidgetClass", "legacyComponentClassName"):
            ref = self.components.get(v)
            if ref is None:
                self.report.lost[f"{parent}.{key}: no component named {v!r}"] += 1
                return
            name = "widgetClassNodeKeyRef" if parent == "parameterValues" else ("componentClassNodeKeyRef" if key == "legacyComponentClassName" else "componentClassKeyRef")
            self.put(d, name, {"key": ref}, "component by name", key, path)
            return
        if key == "legacyExpanded":
            self.put(d, "expandedType", "EXPANDED" if v else "UNEXPANDED", "expandedType", key, path)
            return
        if key == "legacyOverflowReplacement":
            self.put(d, "overflowReplacement", str(v).upper(), "enum", key, path)
            return
        if key == "legacyButtonSize":
            self.put(d, "buttonSize", {"pixelsValue": {"inputValue": v}}, "dimension", key, path)
            return
        if key in TEXT_FIELDS and parent not in SERIALIZED_PARENTS and not (key == "legacyTitle" and isinstance(v, dict)):
            value = self.tree(text_value(v), here)
            if isinstance(d.get(TEXT_FIELDS[key]), dict) and isinstance(value, dict):
                existing = d[TEXT_FIELDS[key]]
                if "textValue" not in existing:
                    existing.update({k: x for k, x in value.items() if k not in existing})
                    self.report.migrated[f"{parent}.{key} → text"] += 1
                    return
            self.put(d, TEXT_FIELDS[key], value, "text", key, path)
            return
        if key == "legacyText" and parent == "tab":
            self.put(d, "text", {"textValue": {"inputValue": v}}, "text", key, path)
            return
        if key == "legacyOptionsLabels":
            labels = [{"translatableText": {k: x for k, x in self.tree(o, here).items()}} if isinstance(o, dict) else
                      {"translatableText": {"textValue": {"inputValue": o}}} for o in v or []]
            self.put(d, "optionsLabels", {"values": labels}, "values", key, path)
            return
        if key == "legacyOptionsValues":
            self.put(d, "optionsValues", {"values": self.tree(v, here)}, "values", key, path)
            return
        if key == "legacyInitialOptionKeyValue":
            self.put(d, "initialOptionKeyValue", {"values": [self.tree(v, here)]}, "values", key, path)
            return
        if key in ("legacyOptions", "legacyOption", "legacyInitiallySelected") and isinstance(v, list):
            texts = [self.tree(text_value(o) if isinstance(o, str) else o, here) for o in v]
            self.put(d, "options" if key == "legacyOption" else lower(key[6:]), {"texts": texts}, "texts", key, path)
            return
        if parent == "colors" and key in ("legacyColor", "legacyTransitionPoint"):
            value = {"color": v} if key == "legacyColor" else {"serializedValue": number_text(v)}
            self.put(d, lower(key[6:]), {"inputValue": value}, "gradient", key, path)
            return
        if key == "legacyListPieChartColors":
            self.put(d, "listPieChartColors", [{"inputValue": {"color": c}} for c in v or []], "colors", key, path)
            return
        if key == "legacyDonutHoleColor":
            self.put(d, "donutHoleColor", {"inputValue": {"color": v}}, "colour", key, path)
            return
        if key in SERIALIZED_KEYS and parent in SERIALIZED_PARENTS and not isinstance(v, dict):
            self.put(d, lower(key[6:]), {"inputValue": {"serializedValue": number_text(v)}}, "serialized", key, path)
            return
        if key == "legacyHero":
            hero = d.setdefault("hero", {})
            hero.setdefault("enabled", bool(v))
            self.report.migrated[f"{parent}.legacyHero → hero"] += 1
            return
        if key == "legacyHeroTag":
            hero = d.setdefault("hero", {})
            if "tagValue" not in hero:
                hero["tagValue"] = {"inputValue": v}
            self.report.migrated[f"{parent}.legacyHeroTag → hero.tagValue"] += 1
            return
        if key == "legacyRotate" and parent == "transform":
            import math
            self.put(d, "rotateInDegreesValue", {"inputValue": round(math.degrees(v), 6)}, "radians → degrees", key, path)
            return
        if key == "legacyLegacyColor" and parent == "boxDecoration":
            self.put(d, "colorValue", {"inputValue": {"value": str(v)}}, "colour", key, path)
            return
        if key in ("legacyFunctionCall", "legacyCondition") and isinstance(v, dict):
            self.put(d, lower(key[6:]), self.tree(v, here), "renamed", key, path)
            return
        if key == "legacyInitialParameter":
            self.initial_parameter(d, v, path)
            return
        if key == "legacyReducers":
            self.put(d, "operations", [op for r in v or [] for op in self.reducer(r, here)], "operations", key, path)
            return
        if key in ("legacyWhere", "legacyFilters") and isinstance(v, list):
            self.put(d, lower(key[6:]), {"filters": self.tree(v, here), "isAnd": True}, "filters", key, path)
            return
        if key == "legacyPubspecDependencies":
            # Gathered into customCode.pubspecPackageInfo by `project`.
            d["\0pubspec"] = v
            self.report.migrated[f"{parent}.legacyPubspecDependencies → custom-code-dependencies"] += 1
            return
        if key == "legacyDefaultAppBar":
            d["\0defaultAppBar"] = self.tree(v, ["defaultAppBar"])
            self.report.migrated[f"{parent}.legacyDefaultAppBar → defaultAppBar"] += 1
            return
        if key in ("legacyWidth", "legacyHeight") and parent == "button":
            # The button's size before `dimensions`: kept when `dimensions` doesn't say it.
            axis = "width" if key == "legacyWidth" else "height"
            dims = d.setdefault("dimensions", {})
            if isinstance(dims, dict) and not dims.get(axis):
                dims[axis] = {"pixelsValue": {"inputValue": v}}
                self.report.migrated[f"button.{key} → dimensions.{axis}"] += 1
            else:
                self.report.migrated[f"button.{key} → superseded by dimensions.{axis}"] += 1
            return
        if key == "legacyIconSize" and parent == "iconButton":
            d["\0iconSize"] = v
            return
        name = self.rename(key, path)
        self.put(d, name, {"inputValue": self.tree(v, here)}, "value", key, path)

    def late(self, d, path):
        """What depends on other fields being migrated first."""
        if "\0iconSize" in d:
            size = d.pop("\0iconSize")
            icon = d.setdefault("iconValue", {}).setdefault("inputValue", {})
            if isinstance(icon, dict) and "sizeValue" not in icon:
                icon["sizeValue"] = {"inputValue": size}
                self.report.migrated["iconButton.legacyIconSize → iconValue.sizeValue"] += 1
            else:
                self.report.migrated["iconButton.legacyIconSize → superseded by iconValue.sizeValue"] += 1
        # A colour passed to a component's parameter (widgetProperty.legacyColor) is the pass's value now.
        prop = d.get("widgetProperty")
        if isinstance(prop, dict) and isinstance(prop.get("colorValue"), dict):
            colour = prop.pop("colorValue").get("inputValue")
            if colour is not None and "inputValue" not in d:
                d["inputValue"] = {"color": colour}
            if not prop:
                d.pop("widgetProperty")
        # The old `dataType.legacyNonNullable`.
        if path and path[-1] == "dataType" and "nonNullableValue" in d:
            d.setdefault("nonNullable", d.pop("nonNullableValue").get("inputValue"))

    def initial_parameter(self, d, v, path):
        """A variable's old declaration: its name is the component parameter it reads; its type is said again by
        the variable's source and operations."""
        parent = path[-1] if path else ""
        if not isinstance(v, dict):
            self.report.obsolete[f"{parent}.legacyInitialParameter"] += 1
            return
        name = (v.get("identifier") or {}).get("name")
        if d.get("source") == "WIDGET_CLASS_PARAMETER" and name and not d.get("baseVariable"):
            d["baseVariable"] = {"widgetClass": {"paramIdentifier": {"name": name}}}
            self.report.migrated[f"{parent}.legacyInitialParameter → baseVariable.widgetClass"] += 1
        else:
            self.report.obsolete[f"{parent}.legacyInitialParameter (type of {d.get('source')})"] += 1

    def reducer(self, r, path):
        """An old operation on a value: a document's field, or the operation itself (item at the current index…)."""
        if not isinstance(r, dict):
            return []
        if "accessField" in r:
            ident = (r["accessField"] or {}).get("identifier") or {}
            self.report.migrated["legacyReducers.accessField → accessDocumentField"] += 1
            return [{"accessDocumentField": {"fieldIdentifier": ident}}]
        if "operation" in r and isinstance(r["operation"], dict):
            ops = {k: self.tree(x, path) for k, x in r["operation"].items() if k not in ("returnParam", "legacyReturnParam")}
            self.report.migrated["legacyReducers.operation → operations"] += 1
            return [ops] if ops else []
        self.report.lost["legacyReducers: " + ",".join(r)] += 1
        return []


def lift(d, migration, project):
    """The values gathered on the way (`\\0…`) put where the current format keeps them."""
    if isinstance(d, dict):
        if "\0defaultAppBar" in d:
            bar = d.pop("\0defaultAppBar")
            if not project.get("defaultAppBar"):
                project["defaultAppBar"] = bar
        if "\0pubspec" in d:
            deps = project.setdefault("customCode", {}).setdefault("pubspecPackageInfo", {}).setdefault("pubspecDependencies", [])
            for line in d.pop("\0pubspec") or []:
                name, _, version = str(line).partition(":")
                if name.strip() and not any(x.get("name") == name.strip() for x in deps):
                    deps.append({"name": name.strip(), "version": version.strip()})
        for x in list(d.values()):
            lift(x, migration, project)
    elif isinstance(d, list):
        for x in d:
            lift(x, migration, project)


LIST_OPERATIONS = ("listContains", "listNumItems", "listItemAtIndex", "listHasValueOperation", "listTakeOperation",
                   "listMapOperation", "listFilterOperation", "listSortOperation", "listUniqueOperation", "indexInList")
LIST_UPDATES = ("addToList", "removeFromList", "removeFromListAtIndex", "updateAtIndex", "insertAtIndex", "clearList")


def state_kinds(data, report):
    """A state variable an old template reads without saying whose it is (`localState: {fieldIdentifier}` without
    `stateVariableType`): the page's or component's own when it declares one of that name
    (`classModel.stateFields`), else the app's (iMessage's « messageReaction »).

    A variable declared nowhere (a page or component template of the marketplace, which comes without the project's
    app state: BMW APP's « Blue », Dynamic item selector's « itemsSelected ») is declared: the page's or component's
    when its updates say so (`updateType: WIDGET`), else the app's (FlutterFlow's former « Local State »), with the
    type its uses give it: a list when it is read or updated as one, of the values it is given (Boolean when they are
    true or false, or none is given)."""
    app = {((f.get("parameter") or {}).get("identifier") or {}).get("name") for f in (data.get("appState") or {}).get("fields") or []}

    def kind_of(use):
        if not use["values"] and use.get("hint"):
            return use["hint"]
        # A list nothing types: of texts (a generated list's items, compared with them).
        if not use["values"] and use["list"]:
            return "String"
        return scalar(use["values"])

    def scalar(values):
        def number(x, kind):
            try:
                kind(x)
                return True
            except ValueError:
                return False
        if values <= {"true", "false"}:
            return "Boolean"
        if all(number(x, int) for x in values):
            return "Integer"
        if all(number(x, float) for x in values):
            return "Double"
        return "String"

    def hint(key):
        """The type of the value a property `key` takes (the variable set on it)."""
        key = (key or "").lower()
        return ("Color" if "color" in key else "Boolean" if any(k in key for k in ("visible", "condition", "toggle", "value_value", "valuevalue", "checked"))
                else "Double" if any(k in key for k in ("pixels", "width", "height", "size", "opacity")) else "ImagePath" if "path" in key
                else "String" if "text" in key else None)

    def walk(v, refs, uses, update_type=None, prop=None):
        if isinstance(v, dict):
            update_type = v.get("updateType", update_type)
            base = v.get("baseVariable") if isinstance(v.get("baseVariable"), dict) else {}
            local = base.get("localState")
            if isinstance(local, dict) and "stateVariableType" not in local and isinstance(local.get("fieldIdentifier"), dict):
                name = local["fieldIdentifier"].get("name")
                if name:
                    refs.append(local)
                    use = uses.setdefault(name, {"values": set(), "list": False, "types": set()})
                    operations = [o for o in v.get("operations") or [] if isinstance(o, dict)]
                    # A list when read as one, or when a list is generated from it.
                    if any(any(k in o for k in LIST_OPERATIONS) for o in operations) or prop == "generatorVariable":
                        use["list"] = True
                    # Read as it is, or as a list's item: the type of the property it is set on.
                    if hint(prop) and (not operations or all("listItemAtIndex" in o for o in operations)):
                        use.setdefault("hint", hint(prop))
            field = v.get("fieldIdentifier") or v.get("localStateField")
            if isinstance(field, dict) and field.get("name") and any(k in v for k in ("setValue", "clearValue") + LIST_UPDATES):
                use = uses.setdefault(field["name"], {"values": set(), "list": False, "types": set()})
                use["types"].add(update_type)
                if any(k in v for k in LIST_UPDATES):
                    use["list"] = True
                for k in ("setValue",) + LIST_UPDATES:
                    value = ((v.get(k) or {}).get("inputValue") or {}).get("serializedValue") if isinstance(v.get(k), dict) else None
                    if value is not None:
                        use["values"].add(str(value))
            for k, x in v.items():
                walk(x, refs, uses, update_type, prop if k in ("variable", "baseVariable", "inputValue", "value") else k)
        elif isinstance(v, list):
            for x in v:
                walk(x, refs, uses, update_type, prop)

    missing_app = {}
    for widget in (data.get("widgetClasses") or {}).values():
        if not isinstance(widget, dict):
            continue
        model = widget.setdefault("classModel", {}) if isinstance(widget.get("classModel", {}), dict) else {}
        own = {((f.get("parameter") or {}).get("identifier") or {}).get("name") for f in model.get("stateFields") or []}
        refs, uses = [], {}
        walk(widget, refs, uses)
        for local in refs:
            name = local["fieldIdentifier"]["name"]
            use = uses.get(name, {"values": set(), "list": False, "types": set()})
            if name not in own and name not in app:
                if "WIDGET" in use["types"]:
                    data_type = {"listType": {"scalarType": kind_of(use)}} if use["list"] else {"scalarType": kind_of(use)}
                    model.setdefault("stateFields", []).append({"parameter": {"identifier": {"name": name}, "dataType": data_type}})
                    own.add(name)
                    report.migrated["page or component state added for an undeclared local state"] += 1
                else:
                    known = missing_app.setdefault(name, {"values": set(), "list": False})
                    known["values"] |= use["values"]
                    known["list"] |= use["list"]
                    if use.get("hint"):
                        known.setdefault("hint", use["hint"])
            kind = "WIDGET_CLASS_STATE" if name in own else "APP_STATE"
            local["stateVariableType"] = kind
            report.migrated[f"localState → stateVariableType {kind}"] += 1
        if not model and "classModel" in widget:
            widget.pop("classModel")
    if missing_app:
        fields = data.setdefault("appState", {}).setdefault("fields", [])
        for name in sorted(missing_app):
            use = missing_app[name]
            data_type = {"listType": {"scalarType": kind_of(use)}} if use["list"] else {"scalarType": kind_of(use)}
            fields.append({"parameter": {"identifier": {"name": name}, "dataType": data_type}, "persisted": False})
            report.migrated["app state added for an undeclared local state"] += 1


def project(data, report=None):
    """The project (FFProject, as native.py wraps the other schemas) in the current format; `report` accumulates."""
    m = Migration(data)
    for key, widget in (data.get("widgetClasses") or {}).items():
        if isinstance(widget, dict):
            data["widgetClasses"][key] = m.tree(widget, ["widgetClass"])
    for key in ("theme", "navBar", "defaultAppBar", "customCode", "appState", "appConstants"):
        if isinstance(data.get(key), dict):
            keep = data[key].pop("legacyPageKeyOrder", None) if key == "navBar" else None
            data[key] = m.tree(data[key], [key])
            if keep is not None:
                data[key]["legacyPageKeyOrder"] = keep   # logic.py's
    languages = (data.get("appSettings") or {}).get("internationalizationSettings")
    if isinstance(languages, dict):
        data["appSettings"]["internationalizationSettings"] = m.tree(languages, ["internationalizationSettings"])
    schema = (data.get("backend") or {}).get("dataSchemaConfig")
    if isinstance(schema, dict):
        data["backend"]["dataSchemaConfig"] = m.tree(schema, ["dataSchemaConfig"])
    lift(data, m, data)
    state_kinds(data, m.report)
    if report is not None:
        report.merge(m.report)
    return data


def remaining(value, skip=SKIP | {"authPageInfo", "backend", "appSettings", "authentication", "routingSettings"}):
    """The legacy fields left in what this migrates (expected none but the obsolete ones and logic.py's)."""
    out = Counter()

    def walk(v, parent):
        if isinstance(v, dict):
            for k, x in v.items():
                if k in skip:
                    continue
                # (legacyOverriddenTextMaxCharsValue and the like are current fields named so.)
                if k.startswith("legacy") and k != "legacyPageKeyOrder" and not k.endswith("Value"):
                    out[f"{parent}.{k}"] += 1
                walk(x, k)
        elif isinstance(v, list):
            for x in v:
                walk(x, parent)

    for key in ("widgetClasses", "theme", "navBar", "defaultAppBar", "customCode", "appState", "appConstants"):
        walk(value.get(key), key)
    return out
