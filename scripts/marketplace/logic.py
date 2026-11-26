"""The logic of a decoded marketplace template brought to the shape FlutterFlow's « Download Project YAMLs » writes.

The templates were saved by older FlutterFlow editors: their actions, conditions, variables, page references and
backend keep the proto's old fields (`legacy…`), which the editor migrates when it opens a project. This does the same
for what the actions read (`ff_import_actions`, `ff_import_data`): the widgets' tree, properties and theme are
`migrate.py`'s. Each rule only fills a current field that is absent, so running it twice changes nothing.

- triggers: `legacyTriggerType` → `trigger.triggerType`; a widget's `legacyActions` (each action naming its trigger)
  → `triggerActions`;
- actions: the action's own `trigger` and `legacyHasBeenUpdated` dropped, `legacyNonBlocking` → `nonBlocking`, a
  disabled action (`disableAction.actionNode`) → the action with `disableAction: true`, `legacyUploadMedia` →
  `uploadData`; the widgets, pages and components an action names (`legacy…Key`, `legacy…NodeKey`, `legacy…Name`) →
  their `…NodeKeyRef` / `…KeyPath`;
- conditions: `legacyCondition` / `legacyTrueAction` → `trueActions`;
- variables: `legacyNodeKey` → `nodeKeyRef`, `legacyActionKey` → `actionKeyRef`, `legacyFunctionCall` → `functionCall`,
  `legacyReducers` → `operations`;
- declared types: `legacyType`, `legacyIsList`, `legacyCollectionIdentifier`, `legacyDataStructIdentifier`,
  `legacyNonNullable` → `dataType`;
- queries: `legacyWhere` → `where.filters`, `legacyFilters` → `filters`;
- the project: `authPageInfo`'s pages (by key, or by name in the oldest templates), the nav bar's page order, the
  template author's Firebase configuration left out (the clone connects its own), the API calls kept in
  `legacyEndpoints`, the Firestore collections (`collections/id-<key>.yaml`) and the pages' and components' own
  action blocks (`…/widget-class-action-components/`).
"""

# The widget, page or component an action or a variable names: the old field (a key, or a name) → the current one.
NODE_REFS = {
    "legacyPageNodeKey": "pageNodeKeyRef",
    "legacyComponentClassNodeKey": "componentClassNodeKeyRef",
    "legacyWidgetClassNodeKey": "widgetClassNodeKeyRef",
    "legacyDatabaseRequestNodeKey": "databaseRequestNodeKeyRef",
    "legacyPageViewKey": "pageViewNodeKeyRef",
    "legacyCarouselKey": "carouselNodeKeyRef",
    "legacyScrollableKey": "scrollableNodeKeyRef",
    "legacyAnimationKey": "animationNodeKeyRef",
    "legacyEmailFieldKey": "emailFieldKeyRef",
    "legacyPasswordFieldKey": "passwordFieldKeyRef",
    "legacyConfirmPasswordFieldKey": "confirmPasswordFieldKeyRef",
    "legacyTimerActionKey": "timerActionKeyRef",
    "legacyNodeKey": "nodeKeyRef",
    "legacyActionKey": "actionKeyRef",
    "legacyOriginalNodeKey": "originalNodeKeyRef",
    "legacySwipeableStackKey": "swipeableStackNodeKeyRef",
    "legacySmsCodeVerifyPageNodeKey": "smsCodeVerifyPageNodeKeyRef",
}
# A page or component an action names by its name (the oldest templates): its key once the project's are known.
NAME_REFS = {
    "legacyPageName": "pageNodeKeyRef",
    "legacyComponentClassName": "componentClassNodeKeyRef",
    "legacyFfWidgetClass": "widgetClassNodeKeyRef",
    "legacySmsCodeVerifyPageName": "smsCodeVerifyPageNodeKeyRef",
}
# The project's widget classes while it is migrated (`migrate`), for the references by name.
CLASSES = {}
# The same as a key path (`{keyPath: [{key}]}`), or a list of them.
NODE_PATHS = {"legacyFormKey": "formNodeKeyPath", "legacyFormKeyRef": "formNodeKeyPath"}
NODE_PATH_LISTS = {"legacyTextFieldNodeKeys": "nodeKeyPaths", "legacyTextFieldNodeKeyRefs": "nodeKeyPaths"}
NODE_REF_LISTS = {"legacySignatureNodeKeys": "signatureNodeKeyRefs"}

TYPE_FIELDS = ("legacyType", "legacyIsList", "legacyCollectionIdentifier", "legacyDataStructIdentifier", "legacyNonNullable",
               "legacyEnumIdentifier", "legacyWidgetPropertyType")

# A trigger's old name → the current one.
TRIGGERS = {"ON_FORM_WIDGET_SELECTED": "ON_SELECTED"}


def ref(value):
    """`"Scaffold_x"` or `{key: …}` → `{key: …}`; None for an empty one."""
    if isinstance(value, dict):
        return value if value.get("key") else None
    return {"key": value} if isinstance(value, str) and value else None


def data_type(v):
    """`legacyType` & co. → `dataType` (`{scalarType}` or `{listType: {scalarType}}`, with its `subType`)."""
    kind = v.get("legacyType")
    if not kind or kind == "DATA_TYPE_UNDEFINED":
        return None
    scalar = {"scalarType": kind}
    t = {"listType": scalar} if v.get("legacyIsList") else dict(scalar)
    sub = {}
    if v.get("legacyCollectionIdentifier"):
        sub["collectionIdentifier"] = v["legacyCollectionIdentifier"]
    if v.get("legacyDataStructIdentifier"):
        sub["dataStructIdentifier"] = v["legacyDataStructIdentifier"]
    if v.get("legacyEnumIdentifier"):
        sub["enumIdentifier"] = v["legacyEnumIdentifier"]
    if sub:
        t["subType"] = sub
    if v.get("legacyNonNullable"):
        t["nonNullable"] = True
    return t


def reducers(reducers, base_type):
    """The old operations on a variable (`legacyReducers`) as the current `operations`."""
    out = []
    for r in reducers or []:
        if "accessField" in r:
            field = {"fieldIdentifier": {k: v for k, v in r["accessField"].get("identifier", {}).items()}}
            out.append({"accessDataStructField" if base_type == "DataStruct" else "accessDocumentField": field})
        elif "operation" in r:
            op = {k: v for k, v in r["operation"].items() if k != "returnParam"}
            out.extend({k: v} for k, v in op.items())
    return out


def variable(v):
    """A variable (`source`, `baseVariable`…) in the current shape."""
    if "legacyFunctionCall" in v and "functionCall" not in v:
        v["functionCall"] = v.pop("legacyFunctionCall")
    if "legacyReducers" in v:
        base = (v.get("legacyInitialParameter") or {}).get("legacyType")
        ops = reducers(v.pop("legacyReducers"), base)
        if ops and not v.get("operations"):
            v["operations"] = ops
    v.pop("legacyInitialParameter", None)


def condition_actions(c):
    """`legacyCondition` / `legacyTrueAction` → `trueActions: [{condition, trueAction}]`."""
    if "legacyCondition" in c or "legacyTrueAction" in c:
        case = {}
        if "legacyCondition" in c:
            case["condition"] = c.pop("legacyCondition")
        if "legacyTrueAction" in c:
            case["trueAction"] = c.pop("legacyTrueAction")
        c.setdefault("trueActions", []).insert(0, case)


def action(a):
    """An action (`{key, <kind>: {…}}`) in the current shape."""
    a.pop("trigger", None)
    a.pop("legacyHasBeenUpdated", None)
    if "legacyNonBlocking" in a:
        a.setdefault("nonBlocking", a.pop("legacyNonBlocking"))
    disabled = a.get("disableAction")
    if isinstance(disabled, dict):
        inner = (disabled.get("actionNode") or {}).get("action") or {}
        a.pop("disableAction")
        for k, x in inner.items():
            if k != "key":
                a.setdefault(k, x)
        a["disableAction"] = True
    if "legacyUploadMedia" in a and "uploadData" not in a:
        a["uploadData"] = {"settings": a.pop("legacyUploadMedia")}
    if "legacyOutputParameter" in a:
        a.pop("legacyOutputParameter")


def keys(v):
    """The old references of one object (a widget, a page, a component by key) as the current ones."""
    for old, new in NODE_REFS.items():
        if old in v:
            r = ref(v.pop(old))
            if r and new not in v:
                v[new] = r
    for old, new in NAME_REFS.items():
        if old in v:
            key = page_key(v.pop(old), CLASSES)
            if key and new not in v:
                v[new] = {"key": key}
    for old, new in NODE_PATHS.items():
        if old in v:
            r = ref(v.pop(old))
            if r and new not in v:
                v[new] = {"keyPath": [r]}
    for old, new in NODE_PATH_LISTS.items():
        if old in v:
            refs = [r for r in map(ref, v.pop(old)) if r]
            if refs and new not in v:
                v[new] = [{"keyPath": [r]} for r in refs]
    for old, new in NODE_REF_LISTS.items():
        if old in v:
            refs = [r for r in map(ref, v.pop(old)) if r]
            if refs and new not in v:
                v[new] = refs
    if "legacySignatureKey" in v:
        r = ref(v.pop("legacySignatureKey"))
        if r:
            v.setdefault("signatureNodeKeyRef", r)


def where(q):
    """A Firestore query's `legacyWhere` list → `where: {filters: [{baseFilter}]}`; a Supabase one's `legacyFilters`."""
    if "legacyWhere" in q:
        filters = q.pop("legacyWhere") or []
        if filters and "where" not in q:
            q["where"] = {"filters": [{"baseFilter": f} for f in filters]}
    if "legacyFilters" in q and "filters" not in q:
        q["filters"] = q.pop("legacyFilters")


def walk(x):
    """Every object under `x` brought to the current shape."""
    if isinstance(x, list):
        for y in x:
            walk(y)
        return
    if not isinstance(x, dict):
        return
    if "legacyTriggerType" in x:
        kind = x.pop("legacyTriggerType")
        x.setdefault("trigger", {}).setdefault("triggerType", TRIGGERS.get(kind, kind))
    trigger = x.get("trigger")
    if isinstance(trigger, dict) and trigger.get("triggerType") in TRIGGERS:
        trigger["triggerType"] = TRIGGERS[trigger["triggerType"]]
    if "legacyActions" in x:
        # A widget's oldest actions: each one names its trigger; one chain per trigger, in their order.
        chains = {}
        for a in x.pop("legacyActions") or []:
            kind = a.get("trigger") or "ON_TAP"
            chains.setdefault(kind, []).append(dict(a))
        for kind, chain in chains.items():
            root = None
            for a in reversed(chain):
                step = {"action": a}
                if root:
                    step["followUpAction"] = root
                root = step
            x.setdefault("triggerActions", []).append({"trigger": {"triggerType": TRIGGERS.get(kind, kind)}, "rootAction": root})
    if "conditionActions" in x and isinstance(x["conditionActions"], dict):
        condition_actions(x["conditionActions"])
    if isinstance(x.get("action"), dict):
        action(x["action"])
    if isinstance(x.get("source"), str):
        variable(x)
    if "legacyType" in x and "dataType" not in x:
        t = data_type(x)
        # An input value's own type (`inputValue.legacyType`) only says what it is: dropped.
        if t and "serializedValue" not in x:
            x["dataType"] = t
    if "legacyType" in x or "legacyIsList" in x:
        for k in TYPE_FIELDS:
            x.pop(k, None)
    keys(x)
    if "legacyWhere" in x or "legacyFilters" in x:
        where(x)
    for k, y in list(x.items()):
        walk(y)


def collections(data):
    """The Firestore collections (`backend.collections`) as `collections/id-<key>.yaml`: name, fields and their types."""
    out = {}
    for key, c in ((data.get("backend") or {}).get("collections") or {}).items():
        if not isinstance(c, dict):
            continue
        c = dict(c)
        c.pop("editMetadata", None)
        fields = c.get("fields") or {}
        for f in fields.values() if isinstance(fields, dict) else fields:
            walk(f)
        name = (c.get("identifier") or {}).get("name") or key
        c.setdefault("identifier", {"name": name})
        out[f"collections/id-{(c.get('identifier') or {}).get('key') or key}.yaml"] = c
    return out


def page_key(name_or_key, classes):
    """A page named by its key, or (the oldest templates) by its name, as its Scaffold's key."""
    if not name_or_key:
        return None
    if name_or_key in classes:
        return classes[name_or_key]["node"]["key"]
    for k, w in classes.items():
        if w.get("name") == name_or_key or w.get("node", {}).get("key") == name_or_key:
            return w["node"]["key"]
    return None


def migrate(data):
    """The decoded project (`FFProject` as JSON) with its logic in the current shape; returns the files it adds."""
    classes = data.get("widgetClasses") or {}
    CLASSES.clear()
    CLASSES.update(classes)
    # Pages, components and blocks: their actions (and the variables they read), and the pages' and components'
    # parameters and state.
    for w in classes.values():
        walk(w.get("node"))
        for k in ("params", "classModel", "actionComponents"):
            if k in w:
                walk(w[k])
    state = data.get("appState") or {}
    walk(state.get("actionComponentsConfig"))
    walk(state.get("fields"))
    walk(data.get("appEvents"))
    walk((data.get("appConstants") or {}).get("fields"))
    schema = (data.get("backend") or {}).get("dataSchemaConfig") or {}
    walk(schema.get("dataStructs"))
    code = data.get("customCode") or {}
    for k in ("customFunctions", "customActions", "customWidgets"):
        walk(code.get(k))
    # The API calls kept by name (`legacyEndpoints`): in the list of endpoints.
    api = (data.get("backend") or {}).get("apiConfig") or {}
    if isinstance(api.get("legacyEndpoints"), dict):
        names = {(e.get("identifier") or {}).get("name") for e in api.get("endpoints") or []}
        for name, e in api.pop("legacyEndpoints").items():
            if name not in names:
                e.setdefault("identifier", {"name": name})
                api.setdefault("endpoints", []).append(e)
    walk(api.get("endpoints"))
    walk(api.get("apiGroups"))
    # The template author's Firebase project (its configuration files, web config with keys): never the clone's, which
    # connects its own (Settings › Firebase), as FlutterFlow's clone does.
    authentication = data.get("authentication")
    if isinstance(authentication, dict):
        for k in ("firebaseConfigFileInfos", "legacyFirebaseConfigFileInfo"):
            authentication.pop(k, None)
        if isinstance(authentication.get("firebase"), dict):
            for k in ("legacyConfigFileInfo", "configFileInfo"):
                authentication["firebase"].pop(k, None)
    # The permissions' messages kept as old texts (`legacyText`).
    for perm in (((data.get("appSettings") or {}).get("permissionsSettings") or {}).get("userDefinedPermissions") or []):
        message = perm.get("message")
        if isinstance(message, dict) and "legacyText" in message:
            text = message.pop("legacyText")
            message.setdefault("textValue", {"inputValue": text})
    # The authentication's pages.
    auth = data.get("authPageInfo")
    if isinstance(auth, dict):
        for old, name, new in (("legacyHomePageNodeKey", "legacyHomePageName", "homePageNodeKeyRef"),
                               ("legacySignInPageNodeKey", "legacySignInPageName", "signInPageNodeKeyRef")):
            key = page_key(auth.pop(old, None), classes) or page_key(auth.pop(name, None), classes)
            auth.pop(name, None)
            if key and new not in auth:
                auth[new] = {"key": key}
    # The nav bar's pages in their order.
    nav = data.get("navBar")
    if isinstance(nav, dict):
        for old in ("legacyPageKeyOrder", "legacyPageOrder"):
            if old in nav:
                order = [k for k in (page_key(p, classes) for p in nav.pop(old) or []) if k]
                if order and "pageKeyRefOrder" not in nav:
                    nav["pageKeyRefOrder"] = [{"key": k} for k in order]
    added = collections(data)
    added.update(own_blocks(data))
    return added


def own_blocks(data):
    """The action blocks of a page or component (`classModel.actionComponentsConfig`) as the export writes them:
    `<page|component>/id-<root key>/widget-class-action-components/id-<key>.yaml` (native.project_files' folders)."""
    out = {}
    classes = data.get("widgetClasses") or {}
    pages = data.get("pageKeys") or data.get("legacyPages") or []
    for ref, widget in classes.items():
        blocks = ((widget.get("classModel") or {}).get("actionComponentsConfig") or {}).get("actionComponents") or []
        if not blocks:
            continue
        root = widget["node"]
        kind = "page" if ref in pages or root["key"] in pages or (root.get("type") == "Scaffold" and not data.get("componentKeys")) else "component"
        for i, block in enumerate(blocks):
            key = (block.get("identifier") or {}).get("key") or str(i)
            out[f"{kind}/id-{root['key']}/widget-class-action-components/id-{key}.yaml"] = block
    return out
