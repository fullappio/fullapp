use crate::core::bindings::{bound, Source};
use crate::core::model::*;
use std::collections::BTreeMap;

fn archive(extra: &[(&str, &str)]) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    let mut put = |path: &str, text: &str| { files.insert(path.to_string(), text.to_string()); };
    put("app-details.yaml", "name: Sample\n");
    put("languages.yaml", "languages:\n  - language: en\n  - language: fr\nprimaryLanguage:\n  language: en\n");
    put("app-state.yaml", "fields:\n  - parameter:\n      identifier:\n        name: credits\n        key: st1\n      dataType:\n        scalarType: Integer\n  - parameter:\n      identifier:\n        name: tags\n        key: st2\n      dataType:\n        listType:\n          scalarType: String\n        scalarType: String\n");
    put("page/id-Scaffold_home.yaml", "name: Home\nclassModel:\n  stateFields:\n    - parameter:\n        identifier:\n          name: busy\n          key: ps1\n        dataType:\n          scalarType: Boolean\n");
    put("page/id-Scaffold_home/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_home\n  body:\n    key: Column_c1\n    children:\n      - key: Button_b1\n      - key: Container_w1\n");
    put("page/id-Scaffold_home/page-widget-tree-outline/node/id-Scaffold_home.yaml", "key: Scaffold_home\ntype: Scaffold\n");
    put("page/id-Scaffold_home/page-widget-tree-outline/node/id-Button_b1.yaml", "key: Button_b1\ntype: Button\nprops:\n  button:\n    text:\n      textValue:\n        inputValue: Go\n");
    put("page/id-Scaffold_home/page-widget-tree-outline/node/id-Container_w1.yaml", "key: Container_w1\ntype: Container\nparameterValues:\n  customWidgetIdentifier:\n    name: Player\n    key: cw1\ncustomWidgetIdentifier:\n  name: Player\n  key: cw1\n");
    put("page/id-Scaffold_next.yaml", "name: Next\nparams:\n  np1:\n    identifier:\n      name: vid\n      key: np1\n    dataType:\n      scalarType: String\n");
    put("page/id-Scaffold_next/page-widget-tree-outline.yaml", "node:\n  key: Scaffold_next\n");
    put("page/id-Scaffold_next/page-widget-tree-outline/node/id-Scaffold_next.yaml", "key: Scaffold_next\ntype: Scaffold\n");
    put("component/id-Container_card.yaml", "name: Card\nparams:\n  cp1:\n    identifier:\n      name: title\n      key: cp1\n    dataType:\n      scalarType: String\n");
    put("component/id-Container_card/component-widget-tree-outline.yaml", "node:\n  key: Container_card\n");
    put("component/id-Container_card/component-widget-tree-outline/node/id-Container_card.yaml", "key: Container_card\ntype: Container\n");
    put("custom-widgets/id-cw1.yaml", "identifier:\n  name: Player\n  key: cw1\nparameters:\n  - identifier:\n      name: onPosition\n      key: cb1\n    dataType:\n      scalarType: Action\n      nestedParams:\n        - identifier:\n            name: position\n          dataType:\n            scalarType: String\n  - identifier:\n      name: onEnd\n      key: cb2\n    dataType:\n      scalarType: Action\n");
    put("custom-widgets/id-cw1/widget-code.dart", "class Player extends StatefulWidget {\n  const Player({super.key, this.width, this.height, this.onPosition, this.onEnd});\n  final double? width;\n  final double? height;\n  final Future<dynamic> Function(String position)? onPosition;\n  final Future<dynamic> Function()? onEnd;\n  @override\n  State<Player> createState() => _PlayerState();\n}\n\nclass _PlayerState extends State<Player> {\n  @override\n  Widget build(BuildContext context) => const SizedBox();\n}\n");
    put("custom-actions/id-act1.yaml", "identifier:\n  name: save\n  key: act1\narguments:\n  - identifier:\n      name: amount\n      key: ca1\n    dataType:\n      scalarType: Integer\nreturnParameter:\n  dataType:\n    scalarType: Boolean\n");
    put("custom-actions/id-act1/action-code.dart", "Future<bool> save(int? amount) async {\n  return true;\n}\n");
    put("custom-functions/id-fn1.yaml", "identifier:\n  name: twice\n  key: fn1\narguments:\n  - identifier:\n      name: n\n      key: fa1\n    dataType:\n      scalarType: Integer\nreturnParameter:\n  dataType:\n    scalarType: Integer\n");
    put("custom-functions/id-fn1/function-code.dart", "  return (n ?? 0) * 2;\n");
    put("app-action-components/id-blk1.yaml", "identifier:\n  name: refresh\n  key: blk1\nactions:\n  rootAction:\n    key: q1\n    action:\n      localStateUpdate:\n        updates:\n          - fieldIdentifier:\n              key: st1\n            setValue:\n              inputValue:\n                serializedValue: \"0\"\n        stateVariableType: APP_STATE\n      key: x1\n");
    put("app_event/id-ev1.yaml", "identifier:\n  name: dataChanged\n  key: ev1\nname: dataChanged\nglobalHandlerActionComponentIdentifier:\n  name: reload\n  key: blk1\n");
    for (path, text) in extra { put(path, text); }
    files
}

const HOME: &str = "page/id-Scaffold_home/page-widget-tree-outline/node";

fn trigger(widget: &str, trigger: &str, chain: &str, actions: &[(&str, &str)]) -> Vec<(String, String)> {
    let base = format!("{HOME}/id-{widget}/trigger_actions/id-{trigger}");
    let mut out = vec![(format!("{base}.yaml"), chain.to_string())];
    for (key, body) in actions { out.push((format!("{base}/action/id-{key}.yaml"), format!("{body}key: {key}\n"))); }
    out
}

fn import(extra: &[(String, String)]) -> (Project, crate::import::flutterflow::Report) {
    let extra: Vec<(&str, &str)> = extra.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    crate::import::flutterflow::project_from(&archive(&extra)).unwrap()
}

fn page<'a>(p: &'a Project, name: &str) -> &'a Page { p.pages.iter().find(|x| x.name == name).unwrap() }

fn calls(list: &[Action]) -> Vec<&ActionCall> {
    let mut out = vec![];
    crate::action::walk(list, &mut |a| if let Action::Do(c) = a { out.push(c) });
    out
}

#[test]
fn chains_with_conditions_and_the_page_triggers_come_over_in_order() {
    let chain = "rootAction:\n  key: s1\n  action:\n    key: a1\n  followUpAction:\n    key: s2\n    conditionActions:\n      trueActions:\n        - condition:\n            variable:\n              source: FUNCTION_CALL\n              functionCall:\n                values:\n                  - variable:\n                      source: LOCAL_STATE\n                      baseVariable:\n                        localState:\n                          fieldIdentifier:\n                            key: st1\n                          stateVariableType: APP_STATE\n                  - inputValue:\n                      serializedValue: \"10\"\n                condition:\n                  relation: GREATER_THAN\n          trueAction:\n            key: s3\n            action:\n              key: a2\n        - condition:\n            variable:\n              source: LOCAL_STATE\n              baseVariable:\n                localState:\n                  fieldIdentifier:\n                    key: ps1\n                  stateVariableType: WIDGET_CLASS_STATE\n          trueAction:\n            key: s4\n            action:\n              key: a3\n      falseAction:\n        key: s5\n        action:\n          key: a4\n    followUpAction:\n      key: s6\n      action:\n        key: a5\ntrigger:\n  triggerType: ON_TAP\n";
    let mut extra = trigger("Button_b1", "ON_TAP", chain, &[
        ("a1", "waitAction:\n  durationMillisValue:\n    inputValue: 300\n"),
        ("a2", "navigate:\n  isNavigateBack: true\n"),
        ("a3", "setDarkModeSetting:\n  setting: DARK\n"),
        ("a4", "alertDialog:\n  informationalDialog:\n    title:\n      textValue:\n        inputValue: Low\n    message:\n      textValue:\n        inputValue: Not enough credits\n    dismissText:\n      inputValue:\n        serializedValue: Close\n"),
        ("a5", "rebuild:\n  updateType: WIDGET\n"),
    ]);
    extra.extend(trigger("Scaffold_home", "ON_INIT_STATE", "rootAction:\n  key: s1\n  action:\n    key: b1\ntrigger:\n  triggerType: ON_INIT_STATE\n", &[("b1", "setAppLanguage:\n  language:\n    language: fr\n")]));
    extra.extend(trigger("Scaffold_home", "ON_DISPOSE", "rootAction:\n  key: s1\n  action:\n    key: c1\ntrigger:\n  triggerType: ON_DISPOSE\n", &[("c1", "stopSound:\n  playSoundName: intro\n")]));
    let (project, report) = import(&extra);
    assert_eq!((report.actions_skipped, report.action_values_unread), (0, 0), "{:?}", report.action_notes);
    assert_eq!(report.actions, 8, "{:?}", report.action_triggers);
    assert_eq!(report.action_triggers.get("On Tap"), Some(&5), "{:?}", report.action_triggers);
    assert_eq!(report.action_triggers.get("On Page Load"), Some(&1), "{:?}", report.action_triggers);
    assert_eq!(report.action_triggers.get("On Dispose"), Some(&1), "{:?}", report.action_triggers);
    let home = page(&project, "Home");
    let flow = &home.root.children[0].flows[0];
    assert_eq!(flow.trigger, Trigger::OnTap);
    let [Action::Do(wait), Action::Conditional { condition, then, else_ifs, otherwise }, Action::Do(rebuild)] = flow.actions.as_slice() else { panic!("{:#?}", flow.actions) };
    assert_eq!((wait.kind.as_str(), wait.get("millis")), ("wait", "300"));
    assert_eq!(rebuild.kind, "rebuild");
    let b = bound(&condition.left).unwrap();
    assert_eq!((b.source, b.name.as_str(), b.ty, condition.op, condition.right.as_str()), (Source::AppState, "credits", Some(VarType::Integer), CondOp::Greater, "10"));
    assert_eq!(crate::action::cond_short(condition), "credits  >  10");
    assert_eq!(calls(then)[0].kind, "navigate_back");
    assert_eq!(else_ifs.len(), 1);
    let second = bound(&else_ifs[0].condition.left).unwrap();
    assert_eq!((second.source, second.name.as_str(), second.page), (Source::PageState, "busy", Some(home.id)));
    assert_eq!(calls(&else_ifs[0].actions)[0].get("mode"), "Dark");
    let dialog = calls(otherwise)[0];
    assert_eq!((dialog.kind.as_str(), dialog.get("title"), dialog.get("message"), dialog.get("button")), ("informational_dialog", "Low", "Not enough credits", "Close"));
    assert_eq!(calls(&home.on_load)[0].get("language"), "fr");
    assert_eq!((calls(&home.on_dispose)[0].kind.as_str(), calls(&home.on_dispose)[0].get("name")), ("stop_sound", "intro"));
    let code = crate::export::codegen::page_file(&project, home).text;
    assert!(code.contains("} else if ((") && code.contains("} else {"), "{code}");
    assert!(code.contains("    () async {\n") && code.contains("soundPlayers['intro']?.stop();"), "{code}");
}

#[test]
fn navigations_pass_their_parameters_and_transition() {
    let chain = "rootAction:\n  key: s1\n  action:\n    key: a1\n  followUpAction:\n    key: s2\n    action:\n      key: a2\ntrigger:\n  triggerType: ON_TAP\n";
    let extra = trigger("Button_b1", "ON_TAP", chain, &[
        ("a1", "navigate:\n  allowBack: true\n  isNavigateBack: false\n  passedParameters:\n    parameterPasses:\n      np1:\n        paramIdentifier:\n          name: vid\n          key: np1\n        variable:\n          source: LOCAL_STATE\n          baseVariable:\n            localState:\n              fieldIdentifier:\n                key: st1\n              stateVariableType: APP_STATE\n    widgetClassNodeKeyRef:\n      key: Scaffold_next\n  pageNodeKeyRef:\n    key: Scaffold_next\n  transition:\n    transitionType: INSTANT\n"),
        ("a2", "bottomSheet:\n  passedParameters:\n    parameterPasses:\n      cp1:\n        paramIdentifier:\n          name: label\n          key: cp1\n        inputValue:\n          serializedValue: Hello\n    widgetClassNodeKeyRef:\n      key: Container_card\n  isDismiss: false\n  componentClassNodeKeyRef:\n    key: Container_card\n"),
    ]);
    let (project, report) = import(&extra);
    assert_eq!(report.actions_skipped, 0, "{:?}", report.action_notes);
    let flow = &page(&project, "Home").root.children[0].flows[0];
    let [Action::Do(nav), Action::Do(sheet)] = flow.actions.as_slice() else { panic!("{:#?}", flow.actions) };
    assert_eq!((nav.get("page"), nav.get("transition"), nav.get("duration")), (page(&project, "Next").id.to_string().as_str(), "Fade", "0"));
    assert_eq!(bound(nav.get("arg:vid")).map(|b| (b.source, b.name)), Some((Source::AppState, "credits".into())));
    assert_eq!((sheet.get("arg:title"), sheet.get("dismissible")), ("Hello", "true"));
    let files = crate::export::codegen::all_files(&project);
    let home = &files.iter().find(|f| f.path.ends_with("pages/home/home.dart")).unwrap().text;
    assert!(home.contains("duration: Duration(milliseconds: 0)), arguments: {'vid': appState.credits});"), "{home}");
    assert!(home.contains("isDismissible: true, enableDrag: true, context: context, builder: (context) => Padding(padding: MediaQuery.viewInsetsOf(context), child: const CardWidget(title: 'Hello'))"), "{home}");
    let main = &files.iter().find(|f| f.path == "lib/main.dart").unwrap().text;
    assert!(main.contains("Next.routeName: (context) => Next(vid: RouteArguments.string(context, 'vid')),"), "{main}");
}

#[test]
fn callbacks_of_a_custom_widget_get_their_flows_and_arguments() {
    let mut extra = trigger("Container_w1", "CALLBACK-cb1", "rootAction:\n  key: s1\n  action:\n    key: a1\ntrigger:\n  triggerType: CALLBACK\n  parameterIdentifier:\n    name: onPosition\n    key: cb1\n",
        &[("a1", "localStateUpdate:\n  updates:\n    - fieldIdentifier:\n        key: st2\n      addToList:\n        variable:\n          source: ACTION_INPUTS\n          baseVariable:\n            actionInput:\n              actionInput: ACTION_PARAMETER\n              parameterIdentifier:\n                name: position\n  stateVariableType: APP_STATE\n")]);
    extra.extend(trigger("Container_w1", "CALLBACK-cb2", "rootAction:\n  key: s1\n  action:\n    key: a2\ntrigger:\n  triggerType: CALLBACK\n  parameterIdentifier:\n    name: onEnd\n    key: cb2\n",
        &[("a2", "navigate:\n  isNavigateBack: true\n")]));
    let (project, report) = import(&extra);
    assert_eq!((report.actions_skipped, report.action_values_unread), (0, 0), "{:?}", report.action_notes);
    let player = &page(&project, "Home").root.children[1];
    assert_eq!(player.kind, Kind::CustomWidget);
    let connected: BTreeMap<_, _> = player.props.custom_args().iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let position = Trigger::from_label(&connected["onPosition"]).unwrap();
    let end = Trigger::from_label(&connected["onEnd"]).unwrap();
    assert!(matches!(position, Trigger::Callback(_)) && matches!(end, Trigger::Callback(_)) && position != end);
    let add = calls(&player.flows.iter().find(|f| f.trigger == position).unwrap().actions)[0];
    assert_eq!((add.kind.as_str(), add.get("op")), ("update_app_state", "Add to List"));
    let code = crate::export::codegen::page_file(&project, page(&project, "Home")).text;
    assert!(code.contains("onPosition: (position) async {") && code.contains("onEnd: () async {"), "{code}");
    assert!(code.contains("return (position); })") || code.contains("= position; return computed;"), "{code}");
}

#[test]
fn custom_widget_theme_and_custom_color_parameters_import_and_export() {
    let extra = vec![
        (
            "custom-widgets/id-cw1.yaml".to_string(),
            "identifier:\n  name: Player\n  key: cw1\nparameters:\n  - identifier:\n      name: progressColor\n      key: col1\n    dataType:\n      scalarType: Color\n      nonNullable: true\n  - identifier:\n      name: backgroundColor\n      key: col2\n    dataType:\n      scalarType: Color\n      nonNullable: true\n  - identifier:\n      name: accentColor\n      key: col3\n    dataType:\n      scalarType: Color\n      nonNullable: true\n".to_string(),
        ),
        (
            "custom-widgets/id-cw1/widget-code.dart".to_string(),
            "class Player extends StatefulWidget {\n  const Player({super.key, this.width, this.height, required this.progressColor, required this.backgroundColor, required this.accentColor});\n  final double? width;\n  final double? height;\n  final Color progressColor;\n  final Color backgroundColor;\n  final Color accentColor;\n  @override\n  State<Player> createState() => _PlayerState();\n}\n\nclass _PlayerState extends State<Player> {\n  @override\n  Widget build(BuildContext context) => const SizedBox();\n}\n".to_string(),
        ),
        (
            format!("{HOME}/id-Container_w1.yaml"),
            "key: Container_w1\ntype: Container\nparameterValues:\n  parameterPasses:\n    col1:\n      paramIdentifier:\n        name: progressColor\n        key: col1\n      inputValue:\n        color:\n          themeColor: PRIMARY\n    col2:\n      paramIdentifier:\n        name: backgroundColor\n        key: col2\n      inputValue:\n        color:\n          value: \"4294967295\"\n    col3:\n      paramIdentifier:\n        name: accentColor\n        key: col3\n      inputValue:\n        color:\n          themeColor: SECONDARY_BACKGROUND\n  customWidgetIdentifier:\n    name: Player\n    key: cw1\ncustomWidgetIdentifier:\n  name: Player\n  key: cw1\n".to_string(),
        ),
    ];
    let (project, _) = import(&extra);
    let player = &page(&project, "Home").root.children[1];
    assert_eq!(player.props.custom_args().get("progressColor").map(String::as_str), Some("Primary"));
    assert_eq!(player.props.custom_args().get("backgroundColor").map(String::as_str), Some("#FFFFFFFF"));
    assert_eq!(player.props.custom_args().get("accentColor").map(String::as_str), Some("Secondary Background"));
    let code = crate::export::codegen::page_file(&project, page(&project, "Home")).text;
    assert!(code.contains("progressColor: context.appColors.primary"), "{code}");
    assert!(code.contains("backgroundColor: Color(0xFFFFFFFF)"), "{code}");
    assert!(code.contains("accentColor: context.appColors.secondaryBackground"), "{code}");
}

#[test]
fn state_updates_custom_code_blocks_events_and_translated_texts_come_over() {
    let chain = "rootAction:\n  key: s1\n  action:\n    key: a1\n  followUpAction:\n    key: s2\n    action:\n      key: a2\n    followUpAction:\n      key: s3\n      action:\n        key: a3\n      followUpAction:\n        key: s4\n        action:\n          key: a4\n        followUpAction:\n          key: s5\n          action:\n            key: a5\ntrigger:\n  triggerType: ON_LONG_PRESS\n";
    let extra = trigger("Button_b1", "ON_LONG_PRESS", chain, &[
        ("a1", "localStateUpdate:\n  updates:\n    - fieldIdentifier:\n        key: st1\n      increment:\n        inputValue:\n          serializedValue: \"5\"\n    - fieldIdentifier:\n        key: st2\n      clearValue: {}\n  stateVariableType: APP_STATE\n"),
        ("a2", "customAction:\n  customActionIdentifier:\n    name: oldSave\n    key: act1\n  argumentValues:\n    arguments:\n      ca1:\n        value:\n          variable:\n            source: FUNCTION_CALL\n            functionCall:\n              customFunction:\n                name: twice\n                key: fn1\n              values:\n                - variable:\n                    source: LOCAL_STATE\n                    baseVariable:\n                      localState:\n                        fieldIdentifier:\n                          key: st1\n                        stateVariableType: APP_STATE\noutputVariableName: saved\n"),
        ("a3", "executeActionComponent:\n  actionComponentIdentifier:\n    name: reload\n    key: blk1\n  argumentValues:\n    arguments: {}\n"),
        ("a4", "triggerAppEventAction:\n  appEventIdentifier:\n    name: dataChanged\n    key: ev1\n  waitForCompletion:\n    inputValue:\n      serializedValue: \"true\"\n  debugId:\n    inputValue:\n      serializedValue: home_screen\n"),
        ("a5", "alertDialog:\n  confirmDialog:\n    title:\n      variable:\n        source: INTERNATIONALIZATION\n        functionCall:\n          languageDependentText: {}\n          values:\n            - inputValue:\n                serializedValue: Remove?\n            - inputValue:\n                serializedValue: Supprimer ?\n    message:\n      textValue:\n        inputValue: Sure\n    dismissText:\n      textValue:\n        inputValue: No\n    confirmText:\n      textValue:\n        inputValue: Yes\n"),
    ]);
    let (project, report) = import(&extra);
    assert_eq!((report.actions_skipped, report.action_values_unread), (0, 0), "{:?}", report.action_notes);
    assert_eq!((report.actions, report.action_triggers.get("On Long Press"), report.action_triggers.get("Action block")), (6, Some(&5), Some(&1)), "{:?}", report.action_triggers);
    assert_eq!(report.action_triggers.values().sum::<usize>(), report.actions);
    let flow = &page(&project, "Home").root.children[0].flows[0];
    assert_eq!(flow.trigger, Trigger::OnLongPress);
    let c = calls(&flow.actions);
    let kinds: Vec<(&str, &str)> = c.iter().map(|c| (c.kind.as_str(), c.get("op"))).collect();
    assert_eq!(kinds, [("update_app_state", "Increment Value"), ("custom_action", ""), ("action_block", ""), ("trigger_app_event", ""), ("confirm_dialog", "")]);
    let more = crate::action::more_fields(c[0]);
    assert_eq!((more.len(), more[0]["variable"].as_str(), more[0]["op"].as_str()), (1, "tags", "Reset Value"));
    assert_eq!(crate::action::action_count(&flow.actions), 5);
    let c = &c[1..];
    assert_eq!((c[0].get("name"), c[0].output.as_str()), ("save", "saved"));
    let arg = bound(c[0].get("arg:amount")).unwrap();
    assert!(arg.args["expression"].value.starts_with("functions.twice(vCredits)"), "{arg:?}");
    assert_eq!(c[1].get("name"), "refresh");
    assert_eq!((c[2].get("event"), c[2].get("wait"), c[2].get("debug")), ("dataChanged", "true", "home_screen"));
    let block = project.action_blocks.iter().find(|b| b.name == "refresh").unwrap();
    assert_eq!(calls(&block.actions)[0].get("variable"), "credits");
    assert_eq!(project.app_events.iter().find(|e| e.name == "dataChanged").map(|e| (e.scope.as_str(), e.handler.as_str())), Some(("GLOBAL", "refresh")));
    assert!(project.custom_code.iter().any(|f| f.category == "Functions" && f.name == "twice" && f.source.contains("return (n ?? 0) * 2;")));
    let title = bound(c[3].get("title")).unwrap();
    assert!(title.args["expression"].value.contains("== 'fr' ? 'Supprimer ?' : 'Remove?'"), "{title:?}");
    let code = crate::export::codegen::page_file(&project, page(&project, "Home")).text;
    assert!(code.contains("final saved = await actions.save(") && code.contains("await action_blocks.refresh(context"), "{code}");
}

#[test]
fn non_blocking_and_update_page_after_come_over_for_blocks_and_dialogs() {
    let chain = "rootAction:\n  key: s1\n  action:\n    key: a1\n  followUpAction:\n    key: s2\n    action:\n      key: a2\n    followUpAction:\n      key: s3\n      action:\n        key: a3\n      followUpAction:\n        key: s4\n        action:\n          key: a4\ntrigger:\n  triggerType: ON_TAP\n";
    let extra = trigger("Button_b1", "ON_TAP", chain, &[
        ("a1", "executeActionComponent:\n  actionComponentIdentifier:\n    name: refresh\n    key: blk1\n  argumentValues:\n    arguments: {}\n  shouldSetState: false\nnonBlocking: true\n"),
        ("a2", "executeActionComponent:\n  actionComponentIdentifier:\n    name: refresh\n    key: blk1\n  argumentValues:\n    arguments: {}\n"),
        ("a3", "alertDialog:\n  informationalDialog:\n    title:\n      textValue:\n        inputValue: Hi\n    message:\n      textValue:\n        inputValue: There\nnonBlocking: true\n"),
        ("a4", "alertDialog:\n  informationalDialog:\n    title:\n      textValue:\n        inputValue: Hi\n    message:\n      textValue:\n        inputValue: There\n"),
    ]);
    let (project, report) = import(&extra);
    assert_eq!((report.actions_skipped, report.action_values_unread), (0, 0), "{:?}", report.action_notes);
    let flow = &page(&project, "Home").root.children[0].flows[0];
    let c = calls(&flow.actions);
    assert_eq!(c.len(), 4);
    assert_eq!((c[0].kind.as_str(), c[0].get("non_blocking"), c[0].get("update_page_after")), ("action_block", "true", "false"));
    assert_eq!((c[1].kind.as_str(), c[1].get("non_blocking"), c[1].get("update_page_after")), ("action_block", "false", "true"));
    assert_eq!((c[2].kind.as_str(), c[2].get("non_blocking")), ("informational_dialog", "true"));
    assert_eq!((c[3].kind.as_str(), c[3].get("non_blocking")), ("informational_dialog", "false"));
    let code = crate::export::codegen::page_file(&project, page(&project, "Home")).text;
    let lines: Vec<&str> = code.lines().map(str::trim).collect();
    let started = lines.iter().position(|l| *l == "action_blocks.refresh(context,);").unwrap_or_else(|| panic!("the non-blocking call is missing:\n{code}"));
    assert!(!lines.get(started + 1).is_some_and(|l| l.starts_with("safeSetState")), "Update Page After is off, the page shouldn't rebuild:\n{code}");
    let waited = lines.iter().position(|l| *l == "await action_blocks.refresh(context,);").unwrap_or_else(|| panic!("the awaited call is missing:\n{code}"));
    assert_eq!(lines.get(waited + 1), Some(&"safeSetState(() {});"), "{code}");
    assert_eq!(code.matches("showDialog(").count(), 2, "{code}");
    assert_eq!(code.matches("await showDialog(").count(), 1, "{code}");
}

#[test]
fn an_old_dialog_keeps_its_non_blocking() {
    let extra = trigger("Button_b1", "ON_TAP", "rootAction:\n  key: s1\n  action:\n    key: a1\ntrigger:\n  triggerType: ON_TAP\n", &[
        ("a1", "alertDialog:\n  informationalDialog:\n    title:\n      textValue:\n        inputValue: Hi\n    message:\n      textValue:\n        inputValue: There\n    legacyNonBlocking: true\n"),
    ]);
    let (project, report) = import(&extra);
    assert_eq!((report.actions_skipped, report.action_values_unread), (0, 0), "{:?}", report.action_notes);
    let call = calls(&page(&project, "Home").root.children[0].flows[0].actions)[0];
    assert_eq!((call.kind.as_str(), call.get("non_blocking")), ("informational_dialog", "true"));
    let code = crate::export::codegen::page_file(&project, page(&project, "Home")).text;
    assert!(!code.contains("await showDialog("), "{code}");
}

#[test]
fn local_app_event_handlers_keep_their_event_and_block() {
    let mut extra = trigger("Button_b1", "ON_TAP", "rootAction:\n  key: s1\n  action:\n    key: a1\n  followUpAction:\n    key: s2\n    action:\n      key: a2\ntrigger:\n  triggerType: ON_TAP\n", &[
        ("a1", "addLocalAppEventHandlerAction:\n  appEventIdentifier:\n    name: localChanged\n    key: ev2\n  onLocalEventHandlerActionComponentIdentifier:\n    name: refresh\n    key: blk1\n"),
        ("a2", "cancelLocalAppEventHandlerAction:\n  appEventIdentifier:\n    name: localChanged\n    key: ev2\n"),
    ]);
    extra.push(("app_event/id-ev2.yaml".into(), "identifier:\n  name: localChanged\n  key: ev2\nname: localChanged\nscope: LOCAL\n".into()));
    let (project, report) = import(&extra);
    assert_eq!((report.actions_skipped, report.action_values_unread), (0, 0), "{:?}", report.action_notes);
    let flow = &page(&project, "Home").root.children[0].flows[0];
    let c = calls(&flow.actions);
    assert_eq!((c[0].kind.as_str(), c[0].get("event"), c[0].get("block")), ("add_local_app_event_handler", "localChanged", "refresh"));
    assert_eq!((c[1].kind.as_str(), c[1].get("event")), ("cancel_local_app_event_handler", "localChanged"));
}

#[test]
fn what_cant_be_placed_is_counted_and_said() {
    let extra = trigger("Button_b1", "ON_SHAKE", "rootAction:\n  key: s1\n  action:\n    key: a1\ntrigger:\n  triggerType: ON_SHAKE\n", &[("a1", "navigate:\n  isNavigateBack: true\n")]);
    let (_, report) = import(&extra);
    assert_eq!(report.actions_skipped, 1);
    assert!(report.action_notes.iter().any(|n| n.contains("ON_SHAKE")), "{:?}", report.action_notes);
    assert_eq!(report.action_skips.get("trigger ON_SHAKE isn't one this build has"), Some(&1), "{:?}", report.action_skips);
    assert_eq!(report.action_skips.values().sum::<usize>(), report.actions_skipped);
}

#[test]
fn an_action_kind_this_build_doesnt_have_is_counted_by_reason() {
    let extra = trigger("Button_b1", "ON_TAP", "rootAction:\n  key: s1\n  action:\n    key: a1\ntrigger:\n  triggerType: ON_TAP\n", &[("a1", "someNewAction:\n  field: 1\n")]);
    let (_, report) = import(&extra);
    assert_eq!(report.actions_skipped, 1);
    assert_eq!(report.action_skips.get("someNewAction isn't an action this build has"), Some(&1), "{:?}", report.action_skips);
}

#[test]
fn every_trigger_is_read_and_counted_by_trigger_and_kind() {
    let mut extra = vec![];
    for (trigger_type, key, millis) in [("ON_DOUBLE_TAP", "d1", 100), ("ON_TOGGLE_ON", "t1", 200), ("ON_TOGGLE_OFF", "t2", 300),
        ("ON_WIDGET_SWIPE", "s1", 400), ("ON_SCROLL_DIRECTION_CHANGED", "c1", 500)] {
        let chain = format!("rootAction:\n  key: {key}1\n  action:\n    key: {key}\ntrigger:\n  triggerType: {trigger_type}\n");
        let body = format!("waitAction:\n  durationMillisValue:\n    inputValue: {millis}\n");
        extra.extend(trigger("Button_b1", trigger_type, &chain, &[(key, &body)]));
    }
    let (project, report) = import(&extra);
    assert_eq!((report.actions_skipped, report.action_values_unread), (0, 0), "{:?}", report.action_notes);
    assert_eq!(report.actions, 6, "{:?}", report.action_triggers);
    for label in ["On Double Tap", "On Toggled On", "On Toggled Off", "On Page Swipe", "On Scroll Direction Changed"] {
        assert_eq!(report.action_triggers.get(label), Some(&1), "{}: {:?}", label, report.action_triggers);
        let trigger = Trigger::from_label(label).unwrap();
        assert!(page(&project, "Home").root.children[0].flows.iter().any(|f| f.trigger == trigger), "{}", label);
    }
    assert_eq!(report.action_kinds.get("Wait (Delay)"), Some(&5), "{:?}", report.action_kinds);
    assert_eq!(report.action_triggers.values().sum::<usize>(), report.actions);
    assert_eq!(report.action_kinds.values().sum::<usize>(), report.actions);
}

#[test]
fn custom_authentication_logs_in_and_its_values_are_read() {
    let mut extra = vec![("authentication.yaml".to_string(), "active: true\ncustom:\n  persistAuthData: false\n".to_string())];
    extra.extend(trigger("Button_b1", "ON_TAP", "rootAction:\n  key: s1\n  action:\n    key: a1\n  followUpAction:\n    key: s2\n    action:\n      key: a2\ntrigger:\n  triggerType: ON_TAP\n", &[
        ("a1", "auth:\n  type: LOGIN\n  customAuthFields:\n    authToken:\n      source: LOCAL_STATE\n      baseVariable:\n        localState:\n          fieldIdentifier:\n            key: st1\n          stateVariableType: APP_STATE\n  disableAutoNavigate: true\n"),
        ("a2", "customAction:\n  customActionIdentifier:\n    key: act1\n  argumentValues:\n    arguments:\n      ca1:\n        value:\n          variable:\n            source: CUSTOM_AUTH_USER\n            baseVariable:\n              auth:\n                property: AUTH_TOKEN\n"),
    ]));
    let (project, report) = import(&extra);
    assert_eq!((report.actions_skipped, report.action_values_unread), (0, 0), "{:?}", report.action_notes);
    assert!(crate::editor::data::variable_sources::custom_auth(&project));
    let c = calls(&page(&project, "Home").root.children[0].flows[0].actions).into_iter().cloned().collect::<Vec<_>>();
    assert_eq!(c[0].kind, "custom_auth_login");
    assert_eq!(bound(c[1].get("arg:amount")).map(|b| (b.source, b.name)), Some((Source::Global, "Auth Token".into())));
    let files = crate::export::codegen::all_files(&project);
    let home = &files.iter().find(|f| f.path.ends_with("pages/home/home.dart")).unwrap().text;
    assert!(home.contains("variableServices.signIn(token: ") && home.contains("await actions.save(variableServices.authToken)"), "{home}");
    let services = &files.iter().find(|f| f.path.ends_with("variable_sources.dart")).unwrap().text;
    assert!(services.contains("String authToken = '';") && services.contains("void signIn("), "{services}");
}

#[test]
fn template_kinds_loops_and_undeclared_state_come_over() {
    let chain = "rootAction:\n  key: s1\n  action:\n    key: a1\n  followUpAction:\n    key: s2\n    loopAction:\n      condition:\n        variable:\n          source: CONSTANTS\n          baseVariable:\n            constants:\n              value: 'TRUE'\n      action:\n        key: s3\n        parallelActions:\n          actions:\n            - key: s4\n              action:\n                key: a2\n            - key: s5\n              action:\n                key: a3\n    followUpAction:\n      key: s6\n      action:\n        key: a4\n      followUpAction:\n        key: s7\n        terminate: {}\ntrigger:\n  triggerType: ON_TAP\n";
    let extra = trigger("Button_b1", "ON_TAP", chain, &[
        ("a1", "bottomSheet:\n  isDismiss: true\n  hasResult: true\n  resultValue:\n    inputValue:\n      serializedValue: done\n"),
        ("a2", "customCodeCall:\n  code: debugPrint('tick');\n"),
        ("a3", "localStateUpdate:\n  updates:\n    - fieldIdentifier:\n        name: ticks\n      increment:\n        inputValue:\n          serializedValue: '1'\n"),
        ("a4", "hapticFeedback:\n  type: FF_HAPTIC_FEEDBACK_MEDIUM\n"),
    ]);
    let (project, report) = import(&extra);
    assert_eq!(report.actions_skipped, 0, "{:?}", report.action_notes);
    let flow = &page(&project, "Home").root.children[0].flows[0];
    let [Action::Do(dismiss), Action::Loop { body, .. }, Action::Do(haptic), Action::Terminate] = flow.actions.as_slice() else { panic!("{:#?}", flow.actions) };
    assert_eq!((dismiss.kind.as_str(), dismiss.get("result")), ("dismiss_dialog", "done"));
    assert_eq!((haptic.kind.as_str(), haptic.get("type")), ("haptic_feedback", "Medium"));
    let [Action::Parallel { branches }] = body.as_slice() else { panic!("{body:#?}") };
    let [code, update] = [&branches[0][0], &branches[1][0]].map(|a| match a { Action::Do(c) => c.clone(), other => panic!("{other:?}") });
    assert_eq!((code.kind.as_str(), code.get("code")), ("custom_code_call", "debugPrint('tick');"));
    assert_eq!((update.kind.as_str(), update.get("variable")), ("update_app_state", "ticks"));
    assert!(project.app_state.iter().any(|v| v.name == "ticks" && v.ty == VarType::Integer));
}

#[test]
fn a_text_read_from_a_query_document_is_bound() {
    let read = |key: &str, pad: usize| ["variable:", "  source: FIRESTORE_REQUEST", "  baseVariable:", "    firestore: {}", "  nodeKeyRef:", format!("    key: {key}").as_str(),
        "  operations:", "    - accessDocumentField:", "        fieldIdentifier:", "          name: nomePacote"].iter().map(|l| format!("{}{l}\n", " ".repeat(pad))).collect::<String>();
    let query = "databaseRequest:\n  document:\n    collectionIdentifier:\n      name: pacotes\n";
    let extra = vec![
        ("page/id-Scaffold_home/page-widget-tree-outline.yaml".to_string(), "node:\n  key: Scaffold_home\n  body:\n    key: Column_c1\n    children:\n      - key: Button_b1\n      - key: Container_q1\n        children:\n          - key: Text_t1\n      - key: CheckboxListTile_k1\n".to_string()),
        (format!("{HOME}/id-Container_q1.yaml"), format!("key: Container_q1\ntype: Container\n{query}")),
        (format!("{HOME}/id-Text_t1.yaml"), format!("key: Text_t1\ntype: Text\nprops:\n  text:\n    textValue:\n{}", read("Container_q1", 6))),
        (format!("{HOME}/id-CheckboxListTile_k1.yaml"), format!("key: CheckboxListTile_k1\ntype: CheckboxListTile\n{query}props:\n  checkboxListTile:\n    title:\n      textValue:\n{}", read("CheckboxListTile_k1", 8))),
    ];
    let (project, _) = import(&extra);
    let home = page(&project, "Home");
    let mut found = vec![];
    home.walk_all(&mut |n| if matches!(n.kind, Kind::Text | Kind::CheckboxListTile) && n.props.text() == "[nomePacote]" { found.push((n.kind, n.props.bindings.get("text").cloned())) });
    assert_eq!(found.len(), 2, "{found:?}");
    for (kind, b) in &found { assert!(b.as_ref().is_some_and(|b| b.source == Source::CustomExpression), "{kind:?}: {b:?}"); }
    let files = crate::export::codegen::all_files(&project);
    let code = &files.iter().find(|f| f.path.ends_with("pages/home/home.dart")).unwrap().text;
    assert!(!code.contains("'[nomePacote]'") && code.matches("?['nomePacote']))?.toString() ?? '')").count() == 2, "{code}");
}

#[test]
fn the_oldest_state_updates_set_their_field() {
    let chain = "rootAction:\n  key: s1\n  action:\n    key: a1\n  followUpAction:\n    key: s2\n    action:\n      key: a2\n    followUpAction:\n      key: s3\n      action:\n        key: a3\ntrigger:\n  triggerType: ON_TAP\n";
    let extra = trigger("Button_b1", "ON_TAP", chain, &[
        ("a1", "localStateUpdate:\n  localStateField:\n    name: credits\n  increment:\n    inputValue:\n      serializedValue: '5'\n"),
        ("a2", "localStateUpdate:\n  localStateField:\n    name: tags\n  addToList:\n    inputValue:\n      serializedValue: new\n"),
        ("a3", "localStateUpdate:\n  localStateField:\n    name: busy\n  setValue:\n    inputValue:\n      serializedValue: 'true'\n"),
    ]);
    let (project, report) = import(&extra);
    assert_eq!(report.actions_skipped, 0, "{:?}", report.action_notes);
    let flow = &page(&project, "Home").root.children[0].flows[0];
    let [Action::Do(credits), Action::Do(tags), Action::Do(busy)] = flow.actions.as_slice() else { panic!("{:#?}", flow.actions) };
    assert_eq!((credits.kind.as_str(), credits.get("variable"), credits.get("op"), credits.get("value")), ("update_app_state", "credits", "Increment Value", "5"));
    assert_eq!((tags.kind.as_str(), tags.get("variable"), tags.get("op"), tags.get("value")), ("update_app_state", "tags", "Add to List", "new"));
    assert_eq!((busy.kind.as_str(), busy.get("variable"), busy.get("op")), ("update_page_state", "busy", "Set Value"));
}

#[test]
fn a_callback_changing_the_page_state_is_the_pages_and_written_where_given() {
    let action = "identifier:\n  name: withCallback\n  key: act2\narguments:\n  - identifier:\n      name: onDone\n      key: ca2\n    dataType:\n      scalarType: Action\n      nestedParams:\n        - identifier:\n            name: index\n          dataType:\n            scalarType: Integer\n";
    let mut extra = vec![
        ("custom-actions/id-act2.yaml".to_string(), action.to_string()),
        ("custom-actions/id-act2/action-code.dart".to_string(), "Future withCallback(Future Function(int index) onDone) async {\n  await onDone(0);\n}\n".to_string()),
    ];
    extra.extend(trigger("Button_b1", "ON_TAP", "rootAction:\n  key: s1\n  action:\n    key: a1\ntrigger:\n  triggerType: ON_TAP\n", &[
        ("a1", "customAction:\n  customActionIdentifier:\n    name: withCallback\n    key: act2\n  argumentValues:\n    arguments:\n      ca2:\n        action:\n          rootAction:\n            key: k1\n            action:\n              key: k2\n              localStateUpdate:\n                updates:\n                  - fieldIdentifier:\n                      key: ps1\n                    toggle: {}\n                stateVariableType: WIDGET_CLASS_STATE\n"),
    ]));
    let (project, report) = import(&extra);
    assert_eq!((report.actions_skipped, report.action_values_unread), (0, 0), "{:?}", report.action_notes);
    let home = page(&project, "Home");
    let block = project.action_blocks.iter().find(|b| b.name.starts_with("withCallbackOnDone")).unwrap();
    assert_eq!((block.page, block.callback), (Some(home.id), true));
    let update = calls(&block.actions)[0];
    assert_eq!((update.kind.as_str(), update.get("variable"), update.get("op")), ("update_page_state", "busy", "Toggle Value"));
    let files = crate::export::codegen::all_files(&project);
    let code = &files.iter().find(|f| f.path.ends_with("pages/home/home.dart")).unwrap().text;
    assert!(code.contains("await actions.withCallback((index) async {") && code.contains("busy = !busy"), "{code}");
    let blocks = &files.iter().find(|f| f.path == "lib/actions/action_blocks.dart").unwrap().text;
    assert!(!blocks.contains(&block.name), "{blocks}");
}

#[test]
fn a_disabled_action_on_a_deleted_widget_is_kept_disabled() {
    let extra = trigger("Button_b1", "ON_TAP", "rootAction:\n  key: s1\n  action:\n    key: a1\n  followUpAction:\n    key: s2\n    action:\n      key: a2\ntrigger:\n  triggerType: ON_TAP\n", &[
        ("a1", "animation:\n  widgetAnimation:\n    actionType: START_ANIMATION\n    animationNodeKeyRef:\n      key: Container_gone\ndisableAction: true\n"),
        ("a2", "alertDialog:\n  customDialog:\n    componentClassNodeKeyRef:\n      key: Container_gone2\ndisableAction: true\n"),
    ]);
    let (project, report) = import(&extra);
    assert_eq!(report.actions_skipped, 0, "{:?}", report.action_notes);
    let c = calls(&page(&project, "Home").root.children[0].flows[0].actions).into_iter().cloned().collect::<Vec<_>>();
    assert_eq!(c.iter().map(|c| (c.kind.as_str(), c.disabled)).collect::<Vec<_>>(), [("widget_animation", true), ("custom_dialog", true)]);
    let code = crate::export::codegen::page_file(&project, page(&project, "Home")).text;
    assert!(code.contains("(disabled)"), "{code}");
}

#[test]
fn renamed_outputs_old_local_state_and_gesture_details_are_read() {
    let tap = "rootAction:\n  key: s1\n  action:\n    key: a1\n  followUpAction:\n    key: s2\n    action:\n      key: a2\n    followUpAction:\n      key: s3\n      action:\n        key: a3\ntrigger:\n  triggerType: ON_TAP\n";
    let mut extra = trigger("Button_b1", "ON_TAP", tap, &[
        ("a1", "customAction:\n  customActionIdentifier:\n    name: save\n    key: act1\n  argumentValues:\n    arguments: {}\noutputVariableName: savedNow\n"),
        ("a2", "localStateUpdate:\n  updates:\n    - fieldIdentifier:\n        key: st1\n      setValue:\n        variable:\n          source: ACTION_OUTPUTS\n          baseVariable:\n            actionOutput:\n              outputVariableIdentifier:\n                name: saved\n              actionKeyRef:\n                key: a1\n  stateVariableType: APP_STATE\n"),
        ("a3", "localStateUpdate:\n  updates:\n    - fieldIdentifier:\n        key: st1\n      setValue:\n        variable:\n          source: LOCAL_STATE\n          baseVariable:\n            localState:\n              fieldIdentifier:\n                name: credits\n  stateVariableType: APP_STATE\n"),
    ]);
    extra.extend(trigger("Button_b1", "ON_HORIZONTAL_DRAG_UPDATE", "rootAction:\n  key: s1\n  action:\n    key: d1\ntrigger:\n  triggerType: ON_HORIZONTAL_DRAG_UPDATE\n", &[
        ("d1", "localStateUpdate:\n  updates:\n    - fieldIdentifier:\n        key: st1\n      setValue:\n        variable:\n          source: ACTION_INPUTS\n          baseVariable:\n            actionInput:\n              actionInput: ON_GESTURE_DETECTOR_DELTA_X\n  stateVariableType: APP_STATE\n"),
    ]));
    let (project, report) = import(&extra);
    assert_eq!(report.actions_skipped, 0, "{:?}", report.action_notes);
    let button = &page(&project, "Home").root.children[0];
    let flow = |t: Trigger| calls(&button.flows.iter().find(|f| f.trigger == t).unwrap().actions).into_iter().cloned().collect::<Vec<_>>();
    let expression = |c: &ActionCall| bound(c.get("value")).and_then(|b| b.args.get("expression").map(|e| e.value.clone()));
    let tap = flow(Trigger::OnTap);
    assert_eq!(tap[0].output, "savedNow");
    assert_eq!(expression(&tap[1]).as_deref(), Some("savedNow"));
    assert_eq!(bound(tap[2].get("value")).map(|b| (b.source, b.name)), Some((Source::AppState, "credits".to_string())));
    assert_eq!(expression(&flow(Trigger::OnHorizontalDragUpdate)[0]).as_deref(), Some("details.delta.dx"));
}

#[test]
fn tokens_enums_library_values_pickers_revenue_cat_permissions_and_empty_values_are_read() {
    let update = |key: &str, field: &str, value: &str| format!(r#"{{"key":"{key}","localStateUpdate":{{"updates":[{{"fieldIdentifier":{{"key":"{field}"}},"setValue":{value}}}],"stateVariableType":"APP_STATE"}}}}"#);
    let actions = [
        update("a1", "st1", r#"{"variable":{"source":"DESIGN_TOKENS","baseVariable":{"designToken":{"tokenType":"SPACING","token":{"name":"md","key":"md"}}}}}"#),
        update("a2", "st2", r#"{"variable":{"source":"ENUMS","baseVariable":{"enumVariable":{"enumIdentifier":{"key":"e1"},"enumElementsList":true}}}}"#),
        update("a3", "st1", r#"{"variable":{"source":"LIBRARY_VALUE","baseVariable":{"libraryValue":{"identifier":{"name":"apiKey","key":"lv1"}}}}}"#),
        update("a4", "st1", r#"{"variable":{"source":"FUNCTION_CALL","functionCall":{"values":[{"inputValue":{"serializedValue":"1700000000"}}],"dateTimeFromTimestamp":{"timeUnitType":"SECOND"}}}}"#),
        r#"{"key":"dp1","outputVariableName":"picked","datePicker":{"pickerType":"DATE"}}"#.to_string(),
        update("a6", "st1", r#"{"variable":{"source":"WIDGET_STATE","baseVariable":{"widgetState":{"actionType":"DATE_PICKER","actionKeyRef":{"key":"dp1"}}},"nodeKeyRef":{"key":"Button_b1"}}}"#),
        update("a7", "st1", r#"{"variable":{"source":"ENUMS","baseVariable":{"enumVariable":{"enumIdentifier":{"name":"Size","key":"e1"},"enumElementIdentifier":{"key":"e1b"}}}}}"#),
        r#"{"key":"a8","revenueCat":{"purchase":{"packageId":{"variable":{"source":"REVENUE_CAT","baseVariable":{"revenueCat":{"variableType":"CURRENT_OFFERING"}},"operations":[{"revenueCat":{"getOfferingAttribute":{"attribute":"ANNUAL"}}},{"revenueCat":{"getPackageAttribute":{"attribute":"PACKAGE_IDENTIFIER"}}}]}}}}}"#.to_string(),
    ];
    let mut chain = r#"{"key":"c1","conditionActions":{"trueActions":[
        {"condition":{"variable":{"source":"PERMISSIONS","baseVariable":{"permissionState":{"permissionType":"MICROPHONE"}}}},"trueAction":{"key":"t1","action":{"key":"n1","navigate":{"isNavigateBack":true}}}},
        {"condition":{"variable":{"source":"FUNCTION_CALL","functionCall":{"values":[{"variable":{"source":"LOCAL_STATE","baseVariable":{"localState":{"fieldIdentifier":{"key":"st2"},"stateVariableType":"APP_STATE"}},"operations":[{"listNumItems":{}}]}},{"variable":{}}],"condition":{"relation":"EXISTS_AND_NON_EMPTY"}}}},"trueAction":{"key":"t2","action":{"key":"n2","navigate":{"isNavigateBack":true}}}},
        {"condition":{"variable":{"source":"ACTION_OUTPUTS","baseVariable":{"actionOutput":{"outputVariableIdentifier":{"name":"picked"},"actionKeyRef":{"key":"dp1"}}},"operations":[{"accessDocumentField":{"documentProperty":"DOCUMENT_EXISTS"}}]}},"trueAction":{"key":"t3","action":{"key":"n3","navigate":{"isNavigateBack":true}}}}]}}"#.replace('\n', "");
    for (i, a) in actions.iter().enumerate().rev() { chain = format!(r#"{{"key":"s{i}","action":{a},"followUpAction":{chain}}}"#); }
    let chain = format!(r#"{{"rootAction":{chain},"trigger":{{"triggerType":"ON_TAP"}}}}"#);
    let mut extra = trigger("Button_b1", "ON_TAP", &chain, &[]);
    extra.push(("theme.yaml".into(), "spacingTokens:\n  - identifier:\n      name: md\n      key: md\n    value: 16\n".into()));
    extra.push(("enums/id-e1.yaml".into(), "identifier:\n  name: Size\n  key: e1\nelements:\n  - identifier:\n      name: small\n      key: e1a\n  - identifier:\n      name: large\n      key: e1b\n".into()));
    let (project, report) = import(&extra);
    assert_eq!((report.actions_skipped, report.action_values_unread), (0, 0), "{:?}", report.action_notes);
    let flow = &page(&project, "Home").root.children[0].flows[0].actions;
    let c = calls(flow);
    let expression = |v: &str| bound(v).and_then(|b| b.args.get("expression").map(|e| e.value.clone())).unwrap_or_default();
    assert_eq!(expression(c[0].get("value")), "16");
    assert_eq!(expression(c[1].get("value")), "Size.values.toList()");
    assert_eq!(expression(c[2].get("value")), "LibraryValues().apiKey");
    assert!(expression(c[3].get("value")).starts_with("DateTime.fromMillisecondsSinceEpoch(") && expression(c[3].get("value")).ends_with("* 1000)"), "{}", expression(c[3].get("value")));
    assert_eq!((c[4].kind.as_str(), c[4].output.as_str()), ("date_time_picker", "picked"));
    assert_eq!(expression(c[5].get("value")), "picked");
    assert_eq!(expression(c[6].get("value")), "Size.large");
    let package = expression(c[7].get("package"));
    assert!(package.contains("rc_annual") && package.contains("['identifier']") && package.contains("availablePackages"), "{package}");
    let Some(Action::Conditional { condition, else_ifs, .. }) = flow.last() else { panic!("{flow:#?}") };
    assert!(expression(&condition.left).contains("Permission.microphone.status"), "{}", expression(&condition.left));
    assert!(expression(&else_ifs[0].condition.left).contains("null"), "{}", expression(&else_ifs[0].condition.left));
    assert!(expression(&else_ifs[1].condition.left).contains("!= null"), "{}", expression(&else_ifs[1].condition.left));
}

#[test]
fn renamed_callback_arguments_and_unset_parents_are_read() {
    let player = "identifier:\n  name: Player\n  key: cw1\nparameters:\n  - identifier:\n      name: onPosition\n      key: cb1\n    dataType:\n      scalarType: Action\n      nestedParams:\n        - identifier:\n            name: position\n            key: k1\n          dataType:\n            scalarType: String\n        - identifier:\n            name: total\n            key: k2\n          dataType:\n            scalarType: Integer\n";
    let chain = r#"{"rootAction":{"key":"s1","action":{"key":"a1","localStateUpdate":{"updates":[{"fieldIdentifier":{"key":"st1"},"setValue":{"variable":{"source":"ACTION_INPUTS","baseVariable":{"actionInput":{"actionInput":"ACTION_PARAMETER","parameterIdentifier":{"name":"positions","key":"k1"}}}}}}],"stateVariableType":"APP_STATE"}},
        "followUpAction":{"key":"s2","action":{"key":"a2","database":{"createDocument":{"collectionIdentifier":{"name":"notes"},"write":{"updates":{}},"parentReference":{"source":"WIDGET_STATE","defaultValue":{},"baseVariable":{"widgetState":{}}}}}}}},
        "trigger":{"triggerType":"CALLBACK","parameterIdentifier":{"name":"onPosition","key":"cb1"}}}"#.replace('\n', "");
    let mut extra = trigger("Container_w1", "CALLBACK-cb1", &chain, &[]);
    extra.push(("custom-widgets/id-cw1.yaml".into(), player.into()));
    let (project, report) = import(&extra);
    assert_eq!((report.actions_skipped, report.action_values_unread), (0, 0), "{:?}", report.action_notes);
    assert!(!report.action_notes.iter().any(|n| n.contains("isn't one of this callback's")), "{:?}", report.action_notes);
    let widget = &page(&project, "Home").root.children[1];
    let c = calls(&widget.flows[0].actions);
    assert_eq!(bound(c[0].get("value")).and_then(|b| b.args.get("expression").map(|e| e.value.clone())).as_deref(), Some("position"));
    assert_eq!((c[1].kind.as_str(), c[1].get("parent")), ("create_document", ""));
}
