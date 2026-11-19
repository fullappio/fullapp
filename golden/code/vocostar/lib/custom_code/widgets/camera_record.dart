// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/widgets/index.dart'; // Imports other custom widgets
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom widget code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!

import 'dart:async';
import 'dart:io';
import 'package:camera/camera.dart';
import 'package:path_provider/path_provider.dart';
import 'package:video_player/video_player.dart';

class CameraRecord extends StatefulWidget {
  const CameraRecord({
    Key? key,
    this.width,
    this.height,
    required this.maxWidth,
    required this.maxHeight,
    required this.isRecordingVideo,
    required this.isSwitchCamera,
    required this.isDeleteVideo,
    required this.timerBottomPadding,
    required this.timerFontSize,
    required this.timerColor,
    this.onRecordComplete,
    this.onVideoAutoStop,
    this.onVideoError,
  }) : super(key: key);

  final double? width;
  final double? height;
  final double maxWidth;
  final double maxHeight;
  final bool isRecordingVideo;
  final bool isSwitchCamera;
  final bool isDeleteVideo;
  final double timerBottomPadding;
  final double timerFontSize;
  final Color timerColor;

  final Future<dynamic> Function(String videoPath, int videoCount)?
      onRecordComplete;
  final Future<dynamic> Function(bool videoStop)? onVideoAutoStop;
  final Future<dynamic> Function(bool videoError)? onVideoError;

  @override
  State<CameraRecord> createState() => _CameraRecordState();
}

class _CameraRecordState extends State<CameraRecord> {
  static const int _maxRecordingSeconds = 120;
  static const int _minRecordingMilliseconds = 5000;

  CameraController? _cameraController;
  VideoPlayerController? _videoPlayerController;
  List<CameraDescription> _cameras = const [];
  int _selectedCameraIndex = 0;

  bool _isInitializing = true;
  bool _isCurrentlyRecording = false;
  bool _startingRecording = false;
  bool _stoppingRecording = false;
  bool _resetting = false;
  bool _ignoreDeleteUntilFalse = false;

  String? _recordedVideoPath;
  DateTime? _startTime;
  Timer? _recordingTimer;
  Timer? _recordingTickTimer;
  Duration _recordingElapsed = Duration.zero;

  final ValueNotifier<bool> _isCameraVisible = ValueNotifier<bool>(true);

  @override
  void initState() {
    super.initState();
    _initializeCamera();
  }

  @override
  void didUpdateWidget(CameraRecord oldWidget) {
    super.didUpdateWidget(oldWidget);

    if (!widget.isDeleteVideo) {
      _ignoreDeleteUntilFalse = false;
    }

    if (widget.isDeleteVideo &&
        !_ignoreDeleteUntilFalse &&
        (_recordedVideoPath != null ||
            _isCurrentlyRecording ||
            _startingRecording ||
            _stoppingRecording)) {
      _resetToCamera();
      return;
    }

    if (widget.isSwitchCamera != oldWidget.isSwitchCamera &&
        widget.isSwitchCamera) {
      _toggleCamera();
    }

    final hasRecordedVideo = _recordedVideoPath != null;

    if (widget.isRecordingVideo &&
        !_isCurrentlyRecording &&
        !_startingRecording &&
        !hasRecordedVideo) {
      _startRecording();
    } else if (!widget.isRecordingVideo && _isCurrentlyRecording) {
      _stopRecording();
    }
  }

  Future<void> _initializeCamera() async {
    try {
      _cameras = await availableCameras();

      if (_cameras.isEmpty) {
        if (mounted) setState(() => _isInitializing = false);
        return;
      }

      final frontIndex = _cameras.indexWhere(
        (camera) => camera.lensDirection == CameraLensDirection.front,
      );

      _selectedCameraIndex = frontIndex == -1 ? 0 : frontIndex;
      await _initCameraController(_cameras[_selectedCameraIndex]);
    } catch (error) {
      debugPrint('CameraRecord init failed: $error');
      if (mounted) setState(() => _isInitializing = false);
    }
  }

  Future<void> _initCameraController(
      CameraDescription cameraDescription) async {
    if (_isCurrentlyRecording || _startingRecording || _stoppingRecording) {
      return;
    }

    if (mounted) setState(() => _isInitializing = true);

    final oldController = _cameraController;
    _cameraController = null;
    await oldController?.dispose();

    final controller = CameraController(
      cameraDescription,
      ResolutionPreset.high,
      enableAudio: true,
    );

    _cameraController = controller;

    try {
      await controller.initialize();
    } catch (error) {
      debugPrint('CameraRecord controller init failed: $error');
    } finally {
      if (mounted && identical(_cameraController, controller)) {
        setState(() => _isInitializing = false);
      }
    }
  }

  Future<void> _toggleCamera() async {
    if (_cameras.length < 2 || _isInitializing || _isCurrentlyRecording) {
      return;
    }

    _selectedCameraIndex = (_selectedCameraIndex + 1) % _cameras.length;
    await _initCameraController(_cameras[_selectedCameraIndex]);
  }

  Future<void> _startRecording() async {
    final controller = _cameraController;

    if (_startingRecording ||
        _isCurrentlyRecording ||
        _resetting ||
        controller == null ||
        !controller.value.isInitialized ||
        controller.value.isRecordingVideo) {
      return;
    }

    _startingRecording = true;

    try {
      await _disposeVideoPlayer();

      _isCameraVisible.value = true;
      _recordedVideoPath = null;
      _ignoreDeleteUntilFalse = widget.isDeleteVideo;

      await controller.startVideoRecording();

      _startTime = DateTime.now();

      if (mounted) {
        setState(() {
          _isCurrentlyRecording = true;
          _recordingElapsed = Duration.zero;
        });
      }

      _recordingTickTimer?.cancel();
      _recordingTickTimer = Timer.periodic(const Duration(seconds: 1), (_) {
        if (!mounted || !_isCurrentlyRecording || _startTime == null) return;

        setState(() {
          _recordingElapsed = DateTime.now().difference(_startTime!);
        });
      });

      _recordingTimer?.cancel();
      _recordingTimer = Timer(
        const Duration(seconds: _maxRecordingSeconds),
        () => _stopRecording(autoStopped: true),
      );
    } catch (e) {
      debugPrint('CameraRecord start failed: $e');
    } finally {
      _startingRecording = false;
    }
  }

  Future<void> _stopRecording({bool autoStopped = false}) async {
    final controller = _cameraController;

    if (_stoppingRecording ||
        !_isCurrentlyRecording ||
        controller == null ||
        !controller.value.isInitialized ||
        !controller.value.isRecordingVideo) {
      return;
    }

    _stoppingRecording = true;
    _recordingTimer?.cancel();
    _recordingTickTimer?.cancel();

    try {
      final elapsed = _startTime == null
          ? Duration.zero
          : DateTime.now().difference(_startTime!);

      final xFile = await controller.stopVideoRecording();

      if (mounted) {
        setState(() {
          _isCurrentlyRecording = false;
        });
      }

      if (elapsed.inMilliseconds < _minRecordingMilliseconds) {
        await _deleteVideoFile(xFile.path);

        _recordedVideoPath = null;
        _startTime = null;
        _recordingElapsed = Duration.zero;
        _isCameraVisible.value = true;

        if (widget.onVideoError != null) {
          await widget.onVideoError!(true);
        }

        if (mounted) {
          setState(() {});
        }

        return;
      }

      final score = _calculateScore();
      final directory = await getTemporaryDirectory();
      final localPath =
          '${directory.path}/video_${DateTime.now().millisecondsSinceEpoch}.mp4';

      final savedFile = await File(xFile.path).copy(localPath);
      _recordedVideoPath = savedFile.path;

      if (widget.onRecordComplete != null) {
        await widget.onRecordComplete!(savedFile.path, score);
      }

      if (autoStopped && widget.onVideoAutoStop != null) {
        await widget.onVideoAutoStop!(true);
      }

      await _initVideoPlayer(savedFile.path);
      _isCameraVisible.value = false;

      if (mounted) {
        setState(() {});
      }
    } catch (e) {
      debugPrint('CameraRecord stop failed: $e');

      if (mounted) {
        setState(() {
          _isCurrentlyRecording = false;
        });
      }
    } finally {
      _stoppingRecording = false;
    }
  }

  Future<void> _deleteVideoFile(String? path) async {
    if (path == null || path.isEmpty) return;

    try {
      final file = File(path);
      if (await file.exists()) {
        await file.delete();
      }
    } catch (e) {
      debugPrint('CameraRecord delete file failed: $e');
    }
  }

  Future<void> _resetToCamera() async {
    if (_resetting) return;

    _resetting = true;
    _recordingTimer?.cancel();
    _recordingTickTimer?.cancel();

    try {
      final controller = _cameraController;

      if (controller != null &&
          controller.value.isInitialized &&
          controller.value.isRecordingVideo) {
        try {
          final xFile = await controller.stopVideoRecording();
          await _deleteVideoFile(xFile.path);
        } catch (_) {}
      }

      await _disposeVideoPlayer();
      await _deleteVideoFile(_recordedVideoPath);

      _recordedVideoPath = null;
      _startTime = null;
      _recordingElapsed = Duration.zero;
      _isCameraVisible.value = true;

      if (mounted) {
        setState(() {
          _isCurrentlyRecording = false;
        });
      }
    } finally {
      _resetting = false;
    }
  }

  int _calculateScore() {
    if (_startTime == null) return 20000;

    final seconds = DateTime.now().difference(_startTime!).inSeconds;

    if (seconds <= 15) return 2500;
    if (seconds <= 30) return 5000;
    if (seconds <= 45) return 7500;
    if (seconds <= 60) return 10000;
    if (seconds <= 75) return 12500;
    if (seconds <= 90) return 15000;
    if (seconds <= 105) return 17500;

    return 20000;
  }

  String _formatDuration(Duration value) {
    final minutes = value.inMinutes.remainder(60).toString().padLeft(2, '0');
    final seconds = value.inSeconds.remainder(60).toString().padLeft(2, '0');
    return '$minutes:$seconds';
  }

  Future<void> _initVideoPlayer(String videoPath) async {
    await _disposeVideoPlayer();

    final controller = VideoPlayerController.file(File(videoPath));
    _videoPlayerController = controller;

    await controller.initialize();
    await controller.setLooping(true);
    await controller.play();

    if (mounted && identical(_videoPlayerController, controller)) {
      setState(() {});
    }
  }

  Future<void> _disposeVideoPlayer() async {
    final controller = _videoPlayerController;
    _videoPlayerController = null;
    await controller?.dispose();
  }

  @override
  void dispose() {
    _recordingTimer?.cancel();
    _recordingTickTimer?.cancel();
    _isCameraVisible.dispose();
    _cameraController?.dispose();
    _videoPlayerController?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return Container(
      width: widget.width,
      height: widget.height,
      color: Colors.black,
      child: Stack(
        children: [
          ValueListenableBuilder<bool>(
            valueListenable: _isCameraVisible,
            builder: (context, visible, child) {
              if (visible) {
                return _buildCameraPreview();
              }

              return _buildVideoPreview();
            },
          ),
          if (_isCurrentlyRecording) _buildRecordingTimer(),
        ],
      ),
    );
  }

  Widget _buildRecordingTimer() {
    return Align(
      alignment: Alignment.bottomCenter,
      child: Padding(
        padding: EdgeInsets.only(bottom: widget.timerBottomPadding),
        child: Text(
          _formatDuration(_recordingElapsed),
          textAlign: TextAlign.center,
          style: TextStyle(
            color: widget.timerColor,
            fontSize: widget.timerFontSize,
            fontWeight: FontWeight.bold,
          ),
        ),
      ),
    );
  }

  Widget _buildCoverVideoSurface({
    required double width,
    required double height,
    required Widget child,
  }) {
    return Center(
      child: SizedBox.expand(
        child: FittedBox(
          fit: BoxFit.cover,
          child: SizedBox(
            width: width,
            height: height,
            child: child,
          ),
        ),
      ),
    );
  }

  Widget _buildCameraPreview() {
    final controller = _cameraController;

    if (controller == null ||
        !controller.value.isInitialized ||
        _isInitializing) {
      return const Center(
        child: SizedBox(
          width: 40,
          height: 40,
          child: CircularProgressIndicator(
            color: Colors.white,
            strokeWidth: 4,
          ),
        ),
      );
    }

    final previewSize = controller.value.previewSize;

    return _buildCoverVideoSurface(
      width: previewSize?.height ?? widget.width ?? 1,
      height: previewSize?.width ?? widget.height ?? 1,
      child: CameraPreview(controller),
    );
  }

  Widget _buildVideoPreview() {
    final controller = _videoPlayerController;

    if (controller == null || !controller.value.isInitialized) {
      return const Center(
        child: SizedBox(
          width: 40,
          height: 40,
          child: CircularProgressIndicator(
            color: Colors.white,
            strokeWidth: 4,
          ),
        ),
      );
    }

    final size = controller.value.size;

    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      onTap: () async {
        if (controller.value.isPlaying) {
          await controller.pause();
        } else {
          await controller.play();
        }

        if (mounted) {
          setState(() {});
        }
      },
      child: Stack(
        children: [
          _buildCoverVideoSurface(
            width: size.width == 0 ? widget.width ?? 1 : size.width,
            height: size.height == 0 ? widget.height ?? 1 : size.height,
            child: VideoPlayer(controller),
          ),
          Center(
            child: AnimatedOpacity(
              opacity: controller.value.isPlaying ? 0.0 : 1.0,
              duration: const Duration(milliseconds: 180),
              child: Container(
                width: 64,
                height: 64,
                decoration: BoxDecoration(
                  color: Colors.black.withValues(alpha: 0.45),
                  shape: BoxShape.circle,
                ),
                child: const Icon(
                  Icons.play_arrow_rounded,
                  color: Colors.white,
                  size: 42,
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}