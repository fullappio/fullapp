import 'package:flutter/material.dart';

/// GenUI Chat's look: the header, the welcome message, the starter prompts, the conversation and the input. Its
/// agent (Firebase AI Logic) isn't exported: a message sent joins the conversation, the Thinking Message answers.
class FullGenUIChat extends StatefulWidget {
  const FullGenUIChat({
    super.key,
    this.height,
    this.model = 'gemini-3-flash-preview',
    this.systemPrompt = '',
    this.thinkingMessage = 'Thinking...',
    this.buildingMessage = 'Putting it together...',
    this.backgroundColor = const Color(0xFFF5F5F5),
    this.borderRadius = 12,
    this.padding = const EdgeInsets.all(16),
    this.maxMessageWidth,
    this.messageSpacing = 8,
    this.userBubbleColor,
    this.userTextColor,
    this.userBubbleRadius = 16,
    this.aiBubbleColor,
    this.aiTextColor,
    this.aiBubbleRadius = 16,
    this.sendIconColor,
    this.sendButtonColor,
    this.inputColor = Colors.white,
    this.inputRadius = 24,
    this.inputPadding = EdgeInsets.zero,
    this.placeholderText = 'Type a message...',
    this.showWelcome = true,
    this.welcomeTitle = 'Start a conversation',
    this.welcomeSubtitle = 'Type a message below to begin.',
    this.showWelcomeIcon = true,
    this.welcomeIcon = Icons.chat_bubble_outline,
    this.welcomeIconColor,
    this.starterPrompts = const [],
    this.suggestFollowUps = false,
    this.showHeader = true,
    this.headerTitle = 'Chat Assistant',
    this.headerColor,
    this.headerTextColor,
    this.showHeaderIcon = true,
    this.headerIcon = Icons.smart_toy,
    this.showAvatars = true,
    this.avatarSize = 32,
    this.userAvatar = '',
    this.aiAvatar = '',
    this.autoScroll = true,
    this.scrollDuration = 300,
  });

  /// The chat's height; 400 while unset.
  final double? height;
  /// AI Model, Custom System Prompt, Building Message, Suggest Follow-ups: the agent's, online.
  final String model;
  final String systemPrompt;
  final String thinkingMessage;
  final String buildingMessage;
  final Color? backgroundColor;
  final double borderRadius;
  final EdgeInsetsGeometry padding;
  final double? maxMessageWidth;
  final double messageSpacing;
  final Color? userBubbleColor;
  final Color? userTextColor;
  final double userBubbleRadius;
  final Color? aiBubbleColor;
  final Color? aiTextColor;
  final double aiBubbleRadius;
  final Color? sendIconColor;
  final Color? sendButtonColor;
  final Color? inputColor;
  final double inputRadius;
  final EdgeInsetsGeometry inputPadding;
  final String placeholderText;
  final bool showWelcome;
  final String welcomeTitle;
  final String welcomeSubtitle;
  final bool showWelcomeIcon;
  final IconData welcomeIcon;
  final Color? welcomeIconColor;
  final List<String> starterPrompts;
  final bool suggestFollowUps;
  final bool showHeader;
  final String headerTitle;
  final Color? headerColor;
  final Color? headerTextColor;
  final bool showHeaderIcon;
  final IconData headerIcon;
  final bool showAvatars;
  final double avatarSize;
  final String userAvatar;
  final String aiAvatar;
  final bool autoScroll;
  final double scrollDuration;

  @override
  State<FullGenUIChat> createState() => _FullGenUIChatState();
}

class _FullGenUIChatState extends State<FullGenUIChat> {
  static const accent = Color(0xFF3C88ED);
  final controller = TextEditingController();
  final scroll = ScrollController();
  /// (sent by this user, text).
  final List<(bool, String)> messages = [];

  @override
  void dispose() {
    controller.dispose();
    scroll.dispose();
    super.dispose();
  }

  void send(String text) {
    text = text.trim();
    if (text.isEmpty) return;
    setState(() {
      messages.add((true, text));
      // The agent isn't exported: its Thinking Message answers.
      messages.add((false, widget.thinkingMessage));
      controller.clear();
    });
    if (widget.autoScroll) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (!scroll.hasClients) return;
        scroll.animateTo(scroll.position.maxScrollExtent, duration: Duration(milliseconds: widget.scrollDuration.round()), curve: Curves.easeOut);
      });
    }
  }

  Widget avatar(bool mine) {
    final path = mine ? widget.userAvatar : widget.aiAvatar;
    final image = path.isEmpty ? null : (path.startsWith('http') ? NetworkImage(path) : AssetImage(path)) as ImageProvider;
    return CircleAvatar(
      radius: widget.avatarSize / 2,
      backgroundColor: mine ? accent : const Color(0xFF9E9E9E),
      backgroundImage: image,
      child: image == null ? Icon(mine ? Icons.person : Icons.smart_toy, size: widget.avatarSize * 0.6, color: Colors.white) : null,
    );
  }

  Widget bubble(BuildContext context, bool mine, String text) {
    final maxWidth = widget.maxMessageWidth ?? MediaQuery.sizeOf(context).width * 0.75;
    final body = Flexible(
      child: Container(
        constraints: BoxConstraints(maxWidth: maxWidth),
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
        decoration: BoxDecoration(
          color: mine ? (widget.userBubbleColor ?? accent) : (widget.aiBubbleColor ?? Colors.white),
          borderRadius: BorderRadius.circular(mine ? widget.userBubbleRadius : widget.aiBubbleRadius),
        ),
        child: Text(text, style: TextStyle(color: mine ? (widget.userTextColor ?? Colors.white) : (widget.aiTextColor ?? Colors.black87), fontSize: 14)),
      ),
    );
    return Row(
      mainAxisAlignment: mine ? MainAxisAlignment.end : MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.end,
      children: [
        if (widget.showAvatars && !mine) ...[avatar(false), const SizedBox(width: 8)],
        body,
        if (widget.showAvatars && mine) ...[const SizedBox(width: 8), avatar(true)],
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final headerInk = widget.headerTextColor ?? accent;
    return Container(
      height: widget.height ?? 400,
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(color: widget.backgroundColor, borderRadius: BorderRadius.circular(widget.borderRadius)),
      child: Column(crossAxisAlignment: CrossAxisAlignment.stretch, children: [
        if (widget.showHeader)
          Container(
            height: 56,
            color: widget.headerColor ?? const Color(0xFFDFE9F4),
            padding: const EdgeInsets.symmetric(horizontal: 16),
            child: Row(children: [
              if (widget.showHeaderIcon) ...[Icon(widget.headerIcon, size: 24, color: headerInk), const SizedBox(width: 8)],
              Flexible(child: Text(widget.headerTitle, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: headerInk, fontSize: 16, fontWeight: FontWeight.w600))),
            ]),
          ),
        Expanded(
          child: messages.isNotEmpty
              ? ListView.separated(
                  controller: scroll,
                  padding: widget.padding,
                  itemCount: messages.length,
                  separatorBuilder: (_, __) => SizedBox(height: widget.messageSpacing),
                  itemBuilder: (context, i) => bubble(context, messages[i].$1, messages[i].$2),
                )
              : !widget.showWelcome
                  ? const SizedBox.shrink()
                  : Center(
                      child: SingleChildScrollView(
                        padding: widget.padding,
                        child: Column(mainAxisSize: MainAxisSize.min, children: [
                          if (widget.showWelcomeIcon) ...[Icon(widget.welcomeIcon, size: 64, color: widget.welcomeIconColor ?? accent), const SizedBox(height: 16)],
                          Text(widget.welcomeTitle, textAlign: TextAlign.center, style: const TextStyle(color: Color(0xFF1E1E1E), fontSize: 20, fontWeight: FontWeight.bold)),
                          const SizedBox(height: 8),
                          Text(widget.welcomeSubtitle, textAlign: TextAlign.center, style: const TextStyle(color: Color(0xFF616161), fontSize: 14)),
                        ]),
                      ),
                    ),
        ),
        if (messages.isEmpty && widget.starterPrompts.isNotEmpty)
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 0, 12, 8),
            child: Wrap(spacing: 8, runSpacing: 8, children: [
              for (final prompt in widget.starterPrompts) ActionChip(label: Text(prompt), onPressed: () => send(prompt)),
            ]),
          ),
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 0, 12, 12),
          child: Container(
            height: 50,
            padding: widget.inputPadding,
            decoration: BoxDecoration(color: widget.inputColor, borderRadius: BorderRadius.circular(widget.inputRadius)),
            child: Row(children: [
              const SizedBox(width: 16),
              Expanded(
                child: TextField(
                  controller: controller,
                  onSubmitted: send,
                  style: const TextStyle(fontSize: 16),
                  decoration: InputDecoration.collapsed(hintText: widget.placeholderText, hintStyle: const TextStyle(color: Color(0xFF757575), fontSize: 16)),
                ),
              ),
              InkWell(
                onTap: () => send(controller.text),
                customBorder: const CircleBorder(),
                child: Container(
                  width: 32,
                  height: 32,
                  decoration: BoxDecoration(color: widget.sendButtonColor ?? const Color(0xFF1F1F1F), shape: BoxShape.circle),
                  child: Icon(Icons.arrow_upward, size: 18, color: widget.sendIconColor ?? Colors.white),
                ),
              ),
              const SizedBox(width: 8),
            ]),
          ),
        ),
      ]),
    );
  }
}
