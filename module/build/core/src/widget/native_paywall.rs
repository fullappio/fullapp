use crate::core::dart::Call;
use crate::core::model::{Kind, Node, Project};
use crate::editor::property::widget_specs::{F, R, r};
use crate::export::codegen::Gen;
use super::{PropSpec, PropType, SpecValue, WidgetSpec, spec_prop};

pub static SPEC: WidgetSpec = WidgetSpec {
    kind: Kind::NativePaywall,
    label: "NativePaywall",
    new: |_| {},
    children: Vec::new,
    dropped: |_| {},
    code: |g, n, _| super::Code::Call(code(g, n)),
    rows: &ROWS,
    title: Some("Native Paywall"),
    packages: &["purchases_ui_flutter"],
    stored: &[],
    description: "An embedded native paywall widget («native_paywall») backed by FullRevenue / RevenueCat PaywallView (purchases_ui_flutter).",
    props: &PROPS,
    rules,
    icon: super::WidgetIcon::new("material", '\u{e8a1}'),
    value: None,
    triggers: super::TAPS,
    advanced: &[],
    bound_switches: &["Display Close Button"],
    plain_half: &[],
    plain_icon_titles: false,
    unwritten: super::always_written,
    dart_new: &[],
};

pub static ROWS: [R; 3] = [
    r("Offering ID", "offering", F::Text("")),
    r("Display Close Button", "display_close_button", F::Switch(true)),
    r("Custom Variables", "custom_variables", F::Long("")),
];

pub static PROPS: [PropSpec; 3] = [
    spec_prop!(
        "offering",
        "Offering ID",
        PropType::Text,
        SpecValue::Text,
        "offering",
        Some("offering"),
        "the FullRevenue / RevenueCat offering identifier; blank uses current offering"
    ),
    spec_prop!(
        "displayCloseButton",
        "Display Close Button",
        PropType::Bool,
        SpecValue::Bool,
        "display_close_button",
        Some("display_close_button"),
        "whether PaywallView displays a close button; null: on"
    ),
    spec_prop!(
        "customVariables",
        "Custom Variables",
        PropType::Text,
        SpecValue::Text,
        "custom_variables",
        Some("custom_variables"),
        "key=value lines or JSON map passed to PaywallView customVariables"
    ),
];

fn rules(p: &Project, _: &Node) -> Vec<(u8, String)> {
    if !crate::core::project_setting::revenuecat::ENABLED.on(p)
        && !crate::core::project_setting::fullrevenue::ENABLED.on(p)
    {
        return vec![(
            1,
            "NativePaywall requires RevenueCat / FullRevenue to be enabled in Project Settings › In App Purchases.".into(),
        )];
    }
    vec![]
}

pub fn code(g: &Gen, n: &Node) -> Call {
    use crate::editor::property::widget_specs as ws;
    let p = &n.props;
    let k = n.kind;
    let has_offering = p.bindings.contains_key("offering") || !ws::text(p, k, "offering").trim().is_empty();
    let has_vars = p.bindings.contains_key("custom_variables") || !ws::text(p, k, "custom_variables").trim().is_empty();
    Call::new(g.names.native_paywall)
        .one_line()
        .arg_if(has_offering, "offeringId", || g.spec_text(p, k, "offering"))
        .arg("displayCloseButton", g.spec_on(p, k, "display_close_button"))
        .arg_if(has_vars, "customVariables", || g.spec_text(p, k, "custom_variables"))
}

pub const HELPER: &str = r#"
class «native_paywall» extends StatefulWidget {
  const «native_paywall»({
    super.key,
    this.offeringId = '',
    this.displayCloseButton = true,
    this.customVariables = '',
    this.onPurchaseCompleted,
    this.onDismiss,
  });

  final String offeringId;
  final bool displayCloseButton;
  final String customVariables;
  final void Function(CustomerInfo customerInfo, StoreTransaction storeTransaction)? onPurchaseCompleted;
  final VoidCallback? onDismiss;

  @override
  State<«native_paywall»> createState() => _«native_paywall»State();
}

class _«native_paywall»State extends State<«native_paywall»> {
  Offering? _offering;
  bool _loading = true;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final offering = await FullRevenueService.findOffering(widget.offeringId);
    if (!mounted) return;
    setState(() {
      _offering = offering;
      _loading = false;
    });
  }

  @override
  Widget build(BuildContext context) {
    if (_loading) {
      return const Center(child: CircularProgressIndicator());
    }
    return PaywallView(
      offering: _offering,
      displayCloseButton: widget.displayCloseButton,
      customVariables: FullRevenueService.parseCustomVariables(widget.customVariables),
      onPurchaseCompleted: widget.onPurchaseCompleted,
      onDismiss: widget.onDismiss,
    );
  }
}
"#;
