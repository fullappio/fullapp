import "dart:convert";
import "dart:io";

import "package:flutterflow_ai/schema/gen/flutterflow.pb.dart";

void main(List<String> args) {
  final root = Directory(args.single);
  final output = Directory("${root.path}/decoded")..createSync(recursive: true);
  final sources = jsonDecode(
    File("${root.path}/free-sources.json").readAsStringSync(),
  ) as List;
  final reports = <String, dynamic>{};
  for (final item in sources) {
    final id = item["id"] as String;
    final file = File("${root.path}/templates/$id.pbtxt");
    try {
      final bytes = file.readAsBytesSync();
      final legacy = item["projectProto"] != true;
      final Object? json;
      if (legacy && item["type"] == "TEMPLATE") {
        final widget = FFWidgetClass.fromBuffer(bytes);
        if (widget.name.isEmpty || !widget.hasNode())
          throw const FormatException("Missing widget root");
        json = widget.toProto3Json();
        reports[id] = {"schema": "FFWidgetClass", "name": widget.name};
      } else if (legacy && item["type"] == "LIBRARY") {
        final code = FFCustomCode.fromBuffer(bytes);
        json = code.toProto3Json();
        reports[id] = {"schema": "FFCustomCode"};
      } else {
        final project = FFProject.fromBuffer(bytes);
        if (project.name.isEmpty &&
            project.widgetClasses.isEmpty &&
            !project.hasCustomCode()) {
          throw const FormatException("Unrecognized project structure");
        }
        json = project.toProto3Json();
        reports[id] = {
          "schema": "FFProject",
          "name": project.name,
          "widgetClasses": project.widgetClasses.length,
          "pages": project.pageKeys.length,
          "components": project.componentKeys.length,
        };
      }
      File("${output.path}/$id.json").writeAsStringSync(jsonEncode(json));
    } catch (e) {
      reports[id] = {"error": e.runtimeType.toString()};
    }
  }
  File("${root.path}/decode-report.json")
      .writeAsStringSync(jsonEncode(reports));
  final errors = reports.values.where((v) => v.containsKey("error")).length;
  print("${reports.length} inputs, $errors decoding errors");
  if (errors > 0) exitCode = 1;
}
