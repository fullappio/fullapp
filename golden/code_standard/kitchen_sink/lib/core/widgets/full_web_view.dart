import 'package:flutter/foundation.dart' show Factory, kIsWeb;
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:webview_flutter/webview_flutter.dart';

/// WebView (right/webview): webview_flutter, a URL or HTML, optional forced scrolling.
class FullWebView extends StatefulWidget {
  const FullWebView({super.key, required this.url, this.html, this.width, this.height, this.verticalScroll = false, this.horizontalScroll = false, this.bypass = false});
  final String url;
  /// Bypass Domain Restrictions: on the web, the page comes through a CORS proxy (a page that refuses to be framed
  /// shows all the same), as webviewx_plus's urlBypass.
  final bool bypass;
  final String? html;
  final double? width;
  final double? height;
  final bool verticalScroll;
  final bool horizontalScroll;

  @override
  State<FullWebView> createState() => _FullWebViewState();
}

class _FullWebViewState extends State<FullWebView> {
  late final WebViewController controller = WebViewController()..setJavaScriptMode(JavaScriptMode.unrestricted);

  @override
  void initState() {
    super.initState();
    final html = widget.html;
    if (html != null && html.isNotEmpty) {
      controller.loadHtmlString(html);
    } else {
      controller.loadRequest(Uri.parse(kIsWeb && widget.bypass ? 'https://api.codetabs.com/v1/proxy/?quest=${Uri.encodeComponent(widget.url)}' : widget.url));
    }
  }

  @override
  Widget build(BuildContext context) => SizedBox(
        width: widget.width,
        height: widget.height,
        child: WebViewWidget(controller: controller, gestureRecognizers: {
          if (widget.verticalScroll) Factory<VerticalDragGestureRecognizer>(() => VerticalDragGestureRecognizer()),
          if (widget.horizontalScroll) Factory<HorizontalDragGestureRecognizer>(() => HorizontalDragGestureRecognizer()),
        }),
      );
}
