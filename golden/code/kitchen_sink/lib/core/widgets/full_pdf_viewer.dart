import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:internet_file/internet_file.dart';
import 'package:pdfx/pdfx.dart';

/// PDF Viewer (right/pdfviewer): pdfx's PdfViewPinch on the network file (internet_file) or the
/// asset; Horizontal Scroll turns the pages sideways. On the web, with Use Proxy, the file's URL
/// goes after a proxy: the custom one, else the default proxy of the app user's region (from the
/// device's time zone offset: the Americas, Asia and Oceania, the rest EMEA).
class FullPdfViewer extends StatefulWidget {
  const FullPdfViewer({super.key, required this.path, this.isAsset = false, this.width, this.height, this.horizontal = false, this.useProxy = true, this.proxyUrl});
  final String path;
  final bool isAsset;
  final double? width;
  final double? height;
  final bool horizontal;
  final bool useProxy;
  final String? proxyUrl;

  @override
  State<FullPdfViewer> createState() => _FullPdfViewerState();
}

class _FullPdfViewerState extends State<FullPdfViewer> {
  static const regionalProxies = ['https://us-central1-flutterflowcors.cloudfunctions.net/corsAmericas?url=', 'https://europe-west1-flutterflowcors.cloudfunctions.net/corsEMEA?url=', 'https://asia-southeast1-flutterflowcors.cloudfunctions.net/corsAsia?url='];

  String get proxy {
    final custom = widget.proxyUrl ?? '';
    if (custom.isNotEmpty) return custom;
    final hours = DateTime.now().timeZoneOffset.inHours;
    return regionalProxies[hours <= -3 ? 0 : hours >= 5 ? 2 : 1];
  }

  late final PdfControllerPinch controller = PdfControllerPinch(
    document: widget.isAsset
        ? PdfDocument.openAsset(widget.path)
        : PdfDocument.openData(InternetFile.get(kIsWeb && widget.useProxy ? '$proxy${Uri.encodeComponent(widget.path)}' : widget.path)),
  );

  @override
  void dispose() {
    controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => SizedBox(
        width: widget.width,
        height: widget.height,
        child: PdfViewPinch(controller: controller, scrollDirection: widget.horizontal ? Axis.horizontal : Axis.vertical),
      );
}
