// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/actions/index.dart'; // Imports other custom actions
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom action code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!

import 'dart:io';

Future userMediaCleanLocal(String? userMediaPath) async {
  if (userMediaPath == null || userMediaPath.isEmpty) {
    print('Aucun chemin de média fourni.');
    return;
  }

  try {
    File file = File(userMediaPath);

    // 1. Extraire l'extension du fichier (ex: .m4a, .mp4, .mov, .wav)
    // On récupère tout ce qui suit le dernier point
    String extension = '.' + userMediaPath.split('.').last.toLowerCase();

    // Sécurité au cas où le chemin n'a pas d'extension
    if (!userMediaPath.contains('.') || extension.length < 2) {
      print(
          'Extension non détectée. Suppression du fichier unique uniquement.');
      if (await file.exists()) await file.delete();
      return;
    }

    // 2. Accéder au dossier parent
    Directory directory = file.parent;

    if (await directory.exists()) {
      // Lister tous les fichiers du dossier
      List<FileSystemEntity> files = directory.listSync();

      for (FileSystemEntity entity in files) {
        if (entity is File) {
          String currentPath = entity.path.toLowerCase();

          // 3. Supprimer UNIQUEMENT les fichiers ayant la même extension
          // Cela permet de supprimer tous les .m4a si c'est de l'audio,
          // ou tous les .mp4 si c'est de la vidéo, sans mélanger les deux.
          if (currentPath.endsWith(extension)) {
            try {
              await entity.delete();
              print('Fichier nettoyé : ${entity.path}');
            } catch (e) {
              print('Erreur lors de la suppression d\'un fichier : $e');
            }
          }
        }
      }
      print('Nettoyage local terminé pour les fichiers en $extension');
    }
  } catch (e) {
    print('Erreur lors de l\'exécution de userMediaCleanLocal : $e');
  }
}