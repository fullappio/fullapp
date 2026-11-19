// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/widgets/index.dart'; // Imports other custom widgets
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom widget code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!

import 'dart:async';
import 'dart:io';

import 'package:audioplayers/audioplayers.dart';
import 'package:path_provider/path_provider.dart';
import 'package:record/record.dart';

class AudioRecord extends StatefulWidget {
  const AudioRecord({
    Key? key,
    this.width,
    this.height,
    required this.readyText,
    required this.recordingText,
    required this.mainColor,
    required this.recordingColor,
    required this.backgroundColor,
    required this.fontSize,
    required this.iconSize,
    required this.chronoSize,
    required this.isRecordingAudio,
    required this.isDeleteAudio,
    this.onRecordComplete,
    this.onAudioAutoStop,
    this.onAudioError,
  }) : super(key: key);

  final double? width;
  final double? height;
  final String readyText;
  final String recordingText;
  final Color mainColor;
  final Color recordingColor;
  final Color backgroundColor;
  final double fontSize;
  final double iconSize;
  final double chronoSize;
  final bool isRecordingAudio;
  final bool isDeleteAudio;

  final Future<dynamic> Function(String? audioPath, int audioCount)?
      onRecordComplete;

  final Future<dynamic> Function(bool audioStop)? onAudioAutoStop;

  final Future<dynamic> Function(bool audioError)? onAudioError;

  @override
  State<AudioRecord> createState() => _AudioRecordState();
}

class _AudioRecordState extends State<AudioRecord> {
  static const int _maxRecordingSeconds = 120;
  static const int _minRecordingMilliseconds = 5000;

  late final Record _audioRecorder;
  late final AudioPlayer _audioPlayer;

  StreamSubscription<Duration>? _durationSubscription;
  StreamSubscription<Duration>? _positionSubscription;

  bool _isRecording = false;
  bool _isStarting = false;
  bool _isStopping = false;
  bool _isResetting = false;
  bool _ignoreDeleteUntilFalse = false;

  String? _currentAudioPath;
  DateTime? _startTime;
  Timer? _autoStopTimer;
  Timer? _recordingTickTimer;

  Duration _duration = Duration.zero;
  Duration _position = Duration.zero;
  Duration _recordingElapsed = Duration.zero;

  @override
  void initState() {
    super.initState();

    _audioRecorder = Record();
    _audioPlayer = AudioPlayer();
    _audioPlayer.setReleaseMode(ReleaseMode.loop);

    _durationSubscription = _audioPlayer.onDurationChanged.listen((value) {
      if (mounted) setState(() => _duration = value);
    });

    _positionSubscription = _audioPlayer.onPositionChanged.listen((value) {
      if (mounted) setState(() => _position = value);
    });
  }

  @override
  void didUpdateWidget(AudioRecord oldWidget) {
    super.didUpdateWidget(oldWidget);

    if (!widget.isDeleteAudio) {
      _ignoreDeleteUntilFalse = false;
    }

    final hasAudio = _currentAudioPath != null;

    if (widget.isDeleteAudio &&
        !_ignoreDeleteUntilFalse &&
        (hasAudio || _isRecording || _isStarting || _isStopping)) {
      _resetRecording();
      return;
    }

    if (widget.isRecordingAudio && !_isRecording && !_isStarting && !hasAudio) {
      _startRecording();
      return;
    }

    if (!widget.isRecordingAudio && _isRecording) {
      _stopRecording();
    }
  }

  Future<void> _startRecording() async {
    if (_isStarting || _isRecording || _isResetting) return;

    _isStarting = true;

    try {
      await _audioPlayer.stop();

      final hasPermission = await _audioRecorder.hasPermission();
      if (!hasPermission) return;

      _ignoreDeleteUntilFalse = widget.isDeleteAudio;

      final dir = await getTemporaryDirectory();
      final path =
          '${dir.path}/audio_${DateTime.now().millisecondsSinceEpoch}.m4a';

      _startTime = DateTime.now();

      await _audioRecorder.start(path: path);

      if (!mounted) return;

      setState(() {
        _isRecording = true;
        _currentAudioPath = null;
        _duration = Duration.zero;
        _position = Duration.zero;
        _recordingElapsed = Duration.zero;
      });

      _recordingTickTimer?.cancel();
      _recordingTickTimer = Timer.periodic(const Duration(seconds: 1), (_) {
        if (!mounted || !_isRecording || _startTime == null) return;

        setState(() {
          _recordingElapsed = DateTime.now().difference(_startTime!);
        });
      });

      _autoStopTimer?.cancel();
      _autoStopTimer = Timer(
        const Duration(seconds: _maxRecordingSeconds),
        () => _stopRecording(autoStopped: true),
      );
    } catch (e) {
      debugPrint('AudioRecord start error: $e');
    } finally {
      _isStarting = false;
    }
  }

  Future<void> _stopRecording({bool autoStopped = false}) async {
    if (_isStopping || !_isRecording) return;

    _isStopping = true;
    _autoStopTimer?.cancel();
    _recordingTickTimer?.cancel();

    try {
      final elapsed = _startTime == null
          ? Duration.zero
          : DateTime.now().difference(_startTime!);

      final path = await _audioRecorder.stop();
      final score = _calculateScore();

      if (!mounted) return;

      setState(() {
        _isRecording = false;
      });

      if (elapsed.inMilliseconds < _minRecordingMilliseconds) {
        await _deleteAudioFile(path);

        if (mounted) {
          setState(() {
            _currentAudioPath = null;
            _startTime = null;
            _duration = Duration.zero;
            _position = Duration.zero;
            _recordingElapsed = Duration.zero;
          });
        }

        if (widget.onAudioError != null) {
          await widget.onAudioError!(true);
        }

        return;
      }

      setState(() {
        _currentAudioPath = path;
      });

      if (path == null) return;

      if (widget.onRecordComplete != null) {
        await widget.onRecordComplete!(path, score);
      }

      if (autoStopped && widget.onAudioAutoStop != null) {
        await widget.onAudioAutoStop!(true);
      }

      await _audioPlayer.play(DeviceFileSource(path));
    } catch (e) {
      debugPrint('AudioRecord stop error: $e');

      if (mounted) {
        setState(() {
          _isRecording = false;
        });
      }
    } finally {
      _isStopping = false;
    }
  }

  Future<void> _deleteAudioFile(String? path) async {
    if (path == null || path.isEmpty) return;

    try {
      final file = File(path);
      if (await file.exists()) {
        await file.delete();
      }
    } catch (e) {
      debugPrint('AudioRecord delete file error: $e');
    }
  }

  Future<void> _resetRecording() async {
    if (_isResetting) return;

    _isResetting = true;
    _autoStopTimer?.cancel();
    _recordingTickTimer?.cancel();

    try {
      await _audioPlayer.stop();

      final audioPathToDelete = _currentAudioPath;

      if (_isRecording || _isStarting || _isStopping) {
        try {
          final stoppedPath = await _audioRecorder.stop();
          await _deleteAudioFile(stoppedPath);
        } catch (_) {}
      }

      await _deleteAudioFile(audioPathToDelete);
    } finally {
      if (mounted) {
        setState(() {
          _isRecording = false;
          _currentAudioPath = null;
          _startTime = null;
          _duration = Duration.zero;
          _position = Duration.zero;
          _recordingElapsed = Duration.zero;
        });
      }

      _isResetting = false;
    }
  }

  int _calculateScore() {
    if (_startTime == null) return 2000;

    final seconds = DateTime.now().difference(_startTime!).inSeconds;

    if (seconds <= 15) return 250;
    if (seconds <= 30) return 500;
    if (seconds <= 45) return 750;
    if (seconds <= 60) return 1000;
    if (seconds <= 75) return 1250;
    if (seconds <= 90) return 1500;
    if (seconds <= 105) return 1750;

    return 2000;
  }

  String _formatDuration(Duration value) {
    final minutes = value.inMinutes.remainder(60).toString().padLeft(2, '0');
    final seconds = value.inSeconds.remainder(60).toString().padLeft(2, '0');
    return '$minutes:$seconds';
  }

  @override
  void dispose() {
    _autoStopTimer?.cancel();
    _recordingTickTimer?.cancel();
    _durationSubscription?.cancel();
    _positionSubscription?.cancel();
    _audioRecorder.dispose();
    _audioPlayer.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final appStyle = FlutterFlowTheme.of(context).bodyMedium;

    return Container(
      width: widget.width ?? double.infinity,
      height: widget.height ?? 200,
      decoration: BoxDecoration(
        color: widget.backgroundColor,
        borderRadius: BorderRadius.circular(20),
      ),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 24),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            if (_isRecording) _buildRecordingView(appStyle),
            if (!_isRecording && _currentAudioPath == null)
              _buildIdleView(appStyle),
            if (!_isRecording && _currentAudioPath != null)
              _buildPlayerView(appStyle),
          ],
        ),
      ),
    );
  }

  Widget _buildRecordingView(TextStyle style) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(
          _formatDuration(_recordingElapsed),
          style: style.copyWith(
            color: widget.recordingColor,
            fontSize: widget.chronoSize,
            fontWeight: FontWeight.bold,
          ),
        ),
        const SizedBox(height: 8),
        Text(
          widget.recordingText,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: style.copyWith(
            color: widget.recordingColor,
            fontSize: widget.fontSize,
            fontWeight: FontWeight.bold,
          ),
        ),
        const SizedBox(height: 16),
        LinearProgressIndicator(
          color: widget.recordingColor,
          backgroundColor: widget.recordingColor.withValues(alpha: 0.1),
          minHeight: 12,
        ),
      ],
    );
  }

  Widget _buildIdleView(TextStyle style) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Icon(
          Icons.mic_none_rounded,
          size: widget.iconSize,
          color: widget.mainColor,
        ),
        const SizedBox(height: 12),
        Text(
          widget.readyText,
          maxLines: 2,
          textAlign: TextAlign.center,
          overflow: TextOverflow.ellipsis,
          style: style.copyWith(
            color: widget.mainColor,
            fontSize: widget.fontSize,
          ),
        ),
      ],
    );
  }

  Widget _buildPlayerView(TextStyle style) {
    final max = _duration.inMilliseconds > 0
        ? _duration.inMilliseconds.toDouble()
        : 1.0;

    final value = _position.inMilliseconds.toDouble().clamp(0.0, max);

    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Text(
          _formatDuration(_position),
          style: style.copyWith(
            color: widget.mainColor,
            fontSize: widget.chronoSize,
            fontWeight: FontWeight.bold,
          ),
        ),
        const SizedBox(height: 15),
        Slider(
          activeColor: widget.mainColor,
          inactiveColor: widget.mainColor.withValues(alpha: 0.1),
          value: value,
          max: max,
          onChanged: (newValue) {
            _audioPlayer.seek(Duration(milliseconds: newValue.toInt()));
          },
        ),
      ],
    );
  }
}