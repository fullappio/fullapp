import 'package:flutter/material.dart';
import '/core/app_theme.dart';

/// A chat's look (ChatPage, GenUI Chat): sample bubbles and the message input. A chat service isn't
/// exported: a message sent here only joins the bubbles on this device.
class FullChat extends StatefulWidget {
  const FullChat({super.key, this.ai = false, required this.hintText, this.bubbleColor, this.height});
  /// A GenUI Chat (its "✦ AI assistant" header), else a ChatPage.
  final bool ai;
  /// Input hint: the message input's hint.
  final String hintText;
  /// Bubble Color: the user's bubbles and the send button.
  final Color? bubbleColor;
  final double? height;

  @override
  State<FullChat> createState() => _FullChatState();
}

class _FullChatState extends State<FullChat> {
  final controller = TextEditingController();
  /// (sent by this user, text).
  final List<(bool, String)> messages = [(false, 'Hi! How can I help?'), (true, 'Show me something nice.')];

  @override
  void dispose() {
    controller.dispose();
    super.dispose();
  }

  void send() {
    final text = controller.text.trim();
    if (text.isEmpty) return;
    setState(() {
      messages.add((true, text));
      controller.clear();
    });
  }

  @override
  Widget build(BuildContext context) {
    final theme = AppThemeNames.of(context);
    final bubble = widget.bubbleColor ?? Colors.transparent;
    return Container(
      height: widget.height,
      decoration: BoxDecoration(color: theme.primaryBackground, borderRadius: BorderRadius.circular(12)),
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        if (widget.ai)
          Padding(
            padding: const EdgeInsets.fromLTRB(14, 14, 14, 0),
            child: SizedBox(height: 16, child: Text('✦ AI assistant', style: TextStyle(color: theme.primary, fontSize: 14, fontWeight: FontWeight.bold))),
          ),
        Expanded(
          child: LayoutBuilder(
            builder: (context, box) => ListView(
              padding: const EdgeInsets.fromLTRB(12, 14, 12, 0),
              children: [
                for (final (mine, text) in messages)
                  Padding(
                    padding: const EdgeInsets.only(bottom: 10),
                    child: Align(
                      alignment: mine ? Alignment.centerRight : Alignment.centerLeft,
                      child: Container(
                        constraints: BoxConstraints(maxWidth: box.maxWidth * 0.62 + 24),
                        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                        decoration: BoxDecoration(color: mine ? bubble : theme.secondaryBackground, borderRadius: BorderRadius.circular(14)),
                        child: Text(text, style: TextStyle(color: mine ? Colors.white : theme.primaryText, fontSize: 14)),
                      ),
                    ),
                  ),
              ],
            ),
          ),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(10, 0, 10, 10),
          child: Container(
            height: 44,
            decoration: BoxDecoration(color: theme.secondaryBackground, borderRadius: BorderRadius.circular(22)),
            child: Row(children: [
              const SizedBox(width: 16),
              Expanded(
                child: TextField(
                  controller: controller,
                  onSubmitted: (_) => send(),
                  style: TextStyle(color: theme.primaryText, fontSize: 14),
                  decoration: InputDecoration.collapsed(hintText: widget.hintText, hintStyle: TextStyle(color: theme.secondaryText, fontSize: 14)),
                ),
              ),
              InkWell(
                onTap: send,
                customBorder: const CircleBorder(),
                child: Container(
                  width: 32,
                  height: 32,
                  decoration: BoxDecoration(color: bubble, shape: BoxShape.circle),
                  child: const Icon(Icons.send, color: Colors.white, size: 16),
                ),
              ),
              const SizedBox(width: 6),
            ]),
          ),
        ),
      ]),
    );
  }
}
