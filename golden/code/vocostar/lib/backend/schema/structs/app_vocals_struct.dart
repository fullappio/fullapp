import 'package:flutter/material.dart';

class AppVocalsStruct {
  AppVocalsStruct({
    String? id,
    String? name,
    String? displayName,
    String? image,
    bool? isOnline,
    String? starCategory,
    String? styleCategory,
    String? refs,
    String? language,
    String? audioVideo,
    String? audioUnlock,
    String? audioAudio,
    String? audioText,
    DateTime? createdAt,
  }) : _id = id,
        _name = name,
        _displayName = displayName,
        _image = image,
        _isOnline = isOnline,
        _starCategory = starCategory,
        _styleCategory = styleCategory,
        _refs = refs,
        _language = language,
        _audioVideo = audioVideo,
        _audioUnlock = audioUnlock,
        _audioAudio = audioAudio,
        _audioText = audioText,
        _createdAt = createdAt;

  String? _id;
  String get id => _id ?? '';
  set id(String? val) => _id = val;
  bool hasId() => _id != null;

  String? _name;
  String get name => _name ?? '';
  set name(String? val) => _name = val;
  bool hasName() => _name != null;

  String? _displayName;
  String get displayName => _displayName ?? '';
  set displayName(String? val) => _displayName = val;
  bool hasDisplayName() => _displayName != null;

  String? _image;
  String get image => _image ?? '';
  set image(String? val) => _image = val;
  bool hasImage() => _image != null;

  bool? _isOnline;
  bool get isOnline => _isOnline ?? false;
  set isOnline(bool? val) => _isOnline = val;
  bool hasIsOnline() => _isOnline != null;

  String? _starCategory;
  String get starCategory => _starCategory ?? '';
  set starCategory(String? val) => _starCategory = val;
  bool hasStarCategory() => _starCategory != null;

  String? _styleCategory;
  String get styleCategory => _styleCategory ?? '';
  set styleCategory(String? val) => _styleCategory = val;
  bool hasStyleCategory() => _styleCategory != null;

  String? _refs;
  String get refs => _refs ?? '';
  set refs(String? val) => _refs = val;
  bool hasRefs() => _refs != null;

  String? _language;
  String get language => _language ?? '';
  set language(String? val) => _language = val;
  bool hasLanguage() => _language != null;

  String? _audioVideo;
  String get audioVideo => _audioVideo ?? '';
  set audioVideo(String? val) => _audioVideo = val;
  bool hasAudioVideo() => _audioVideo != null;

  String? _audioUnlock;
  String get audioUnlock => _audioUnlock ?? '';
  set audioUnlock(String? val) => _audioUnlock = val;
  bool hasAudioUnlock() => _audioUnlock != null;

  String? _audioAudio;
  String get audioAudio => _audioAudio ?? '';
  set audioAudio(String? val) => _audioAudio = val;
  bool hasAudioAudio() => _audioAudio != null;

  String? _audioText;
  String get audioText => _audioText ?? '';
  set audioText(String? val) => _audioText = val;
  bool hasAudioText() => _audioText != null;

  DateTime? _createdAt;
  DateTime? get createdAt => _createdAt;
  set createdAt(DateTime? val) => _createdAt = val;
  bool hasCreatedAt() => _createdAt != null;


  static AppVocalsStruct fromMap(Map<String, dynamic> data) => AppVocalsStruct(
        id: data['id'],
        name: data['name'],
        displayName: data['display_name'],
        image: data['image'],
        isOnline: data['is_online'],
        starCategory: data['star_category'],
        styleCategory: data['style_category'],
        refs: data['refs'],
        language: data['language'],
        audioVideo: data['audio_video'],
        audioUnlock: data['audio_unlock'],
        audioAudio: data['audio_audio'],
        audioText: data['audio_text'],
        createdAt: data['created_at'],
      );

  Map<String, dynamic> toMap() => {
        'id': _id,
        'name': _name,
        'display_name': _displayName,
        'image': _image,
        'is_online': _isOnline,
        'star_category': _starCategory,
        'style_category': _styleCategory,
        'refs': _refs,
        'language': _language,
        'audio_video': _audioVideo,
        'audio_unlock': _audioUnlock,
        'audio_audio': _audioAudio,
        'audio_text': _audioText,
        'created_at': _createdAt,
      };

  dynamic operator [](String key) => toMap()[key];
}
