import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';

/// Stand-in for media and online widgets (video, maps, web views, chat): shows what it is and opens its link.
class FullEmbed extends StatelessWidget {
  const FullEmbed({super.key, required this.kind, this.url = '', this.width, this.height = 200});
  final String kind;
  final String url;
  final double? width;
  final double? height;

  @override
  Widget build(BuildContext context) => Container(
        width: width,
        height: height,
        decoration: BoxDecoration(color: Colors.black87, borderRadius: BorderRadius.circular(8)),
        child: Center(
          child: Column(mainAxisSize: MainAxisSize.min, children: [
            Text(kind, style: const TextStyle(color: Colors.white, fontSize: 16)),
            if (url.isNotEmpty)
              TextButton(onPressed: () => launchUrl(Uri.parse(url)), child: const Text('Open')),
          ]),
        ),
      );
}
