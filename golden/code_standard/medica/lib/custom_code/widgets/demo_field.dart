import 'package:flutter/material.dart';
import '/app_state.dart';

class DemoField extends StatefulWidget {
  const DemoField({super.key, this.width, this.height, required this.field, required this.hint});
  final double? width;
  final double? height;
  final String field;
  final String hint;
  @override
  State<DemoField> createState() => _DemoFieldState();
}

class _DemoFieldState extends State<DemoField> {
  late final TextEditingController controller;
  String readValue() {
    final s = AppState.instance;
    switch (widget.field) {
      case 'patientName': return s.patientName;
      case 'patientEmail': return s.patientEmail;
      case 'patientPhone': return s.patientPhone;
      case 'patientBirth': return s.patientBirth;
      case 'messageDraft': return s.messageDraft;
      default: return s.searchQuery;
    }
  }
  @override
  void initState() { super.initState(); controller = TextEditingController(text: readValue()); }
  @override
  void dispose() { controller.dispose(); super.dispose(); }
  @override
  Widget build(BuildContext context) {
    return TextField(
      controller: controller,
      onChanged: (value) => AppState.instance.update(() {
        final s = AppState.instance;
        switch (widget.field) {
          case 'patientName': s.patientName = value; break;
          case 'patientEmail': s.patientEmail = value; break;
          case 'patientPhone': s.patientPhone = value; break;
          case 'patientBirth': s.patientBirth = value; break;
          case 'messageDraft': s.messageDraft = value; break;
          default: s.searchQuery = value;
        }
      }),
      keyboardType: widget.field == 'patientEmail' ? TextInputType.emailAddress : widget.field == 'patientPhone' ? TextInputType.phone : TextInputType.text,
      style: const TextStyle(fontSize:14,color:Color(0xFF203D32)),
      decoration: InputDecoration(
        hintText:widget.hint, hintStyle:const TextStyle(fontSize:14,color:Color(0xFF7B8882)),
        prefixIcon: widget.field == 'searchQuery' ? const Icon(Icons.search_rounded,color:Color(0xFF7B8882),size:21) : null,
        filled:true, fillColor:Colors.white, contentPadding:const EdgeInsets.symmetric(horizontal:16,vertical:17),
        enabledBorder:OutlineInputBorder(borderSide:const BorderSide(color:Color(0xFFE8EDE9)),borderRadius:BorderRadius.circular(10)),
        focusedBorder:OutlineInputBorder(borderSide:const BorderSide(color:Color(0xFF245C49)),borderRadius:BorderRadius.circular(10)),
      ),
    );
  }
}
