import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

/// The original's FlutterFlowExpandedImageView: the image full screen, zoomable, closed by its button.
class FlutterFlowExpandedImageView extends StatelessWidget {
  const FlutterFlowExpandedImageView({
    super.key,
    required this.image,
    this.allowRotation = false,
    this.useHeroAnimation = true,
    this.tag,
  });

  final Widget image;
  final bool allowRotation;
  final bool useHeroAnimation;
  final Object? tag;

  @override
  Widget build(BuildContext context) {
    final screenSize = MediaQuery.sizeOf(context);
    return AnnotatedRegion<SystemUiOverlayStyle>(
      value: SystemUiOverlayStyle.light,
      child: Scaffold(
        backgroundColor: Colors.black,
        body: Stack(
          children: [
            SizedBox(
              height: screenSize.height,
              width: screenSize.width,
              child: InteractiveViewer(
                minScale: 1.0,
                maxScale: 5.0,
                child: Center(
                  child: useHeroAnimation && tag != null
                      ? Hero(tag: tag!, child: image)
                      : image,
                ),
              ),
            ),
            Align(
              alignment: AlignmentDirectional.topStart,
              child: SafeArea(
                child: Padding(
                  padding: const EdgeInsetsDirectional.fromSTEB(8, 4, 0, 0),
                  child: IconButton(
                    color: Colors.white,
                    onPressed: () => Navigator.pop(context),
                    icon: const Icon(Icons.arrow_back_ios),
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
