// Automatic FlutterFlow imports
import '/flutter_flow/flutter_flow_theme.dart';
import '/flutter_flow/flutter_flow_util.dart';
import '/custom_code/widgets/index.dart'; // Imports other custom widgets
import 'package:flutter/material.dart' hide RepeatMode;
// Begin custom widget code
// DO NOT REMOVE OR MODIFY THE CODE ABOVE!
import '/backend/schema/structs/app_vocals_struct.dart';

import 'dart:async';

class CenteredScrollMenu extends StatefulWidget {
  const CenteredScrollMenu({
    super.key,
    this.width,
    this.height,
    required this.vocals,
    required this.selectedVocalId,
    this.onVocalSelected,
    this.activeColor,
    this.inactiveColor,
    this.activeTextColor,
    this.inactiveTextColor,
    this.backgroundColor,
    this.itemWidth,
    this.itemSpacing,
    this.borderRadius,
    this.fontSize,
  });

  final double? width;
  final double? height;

  /// Liste complète des AppVocalsStruct
  final List<AppVocalsStruct> vocals;

  /// ID du vocal actuellement sélectionné (vocal_id du média affiché)
  final String selectedVocalId;

  /// Callback avec l'ID du vocal cliqué
  final Future Function(String vocalId)? onVocalSelected;

  // Style
  final Color? activeColor;
  final Color? inactiveColor;
  final Color? activeTextColor;
  final Color? inactiveTextColor;
  final Color? backgroundColor;
  final double? itemWidth;
  final double? itemSpacing;
  final double? borderRadius;
  final double? fontSize;

  @override
  State<CenteredScrollMenu> createState() => _CenteredScrollMenuState();
}

class _CenteredScrollMenuState extends State<CenteredScrollMenu> {
  late String _selectedId;
  late ScrollController _scrollController;
  final List<GlobalKey> _itemKeys = [];

  /// Lookup O(1) : id → index, reconstruit quand vocals change
  Map<String, int> _idIndexMap = {};

  /// True pendant un scroll programmatique (animateTo/jumpTo)
  bool _isProgrammaticScroll = false;

  /// Debounce timer pour détecter la fin d'un swipe manuel
  Timer? _scrollDebounce;

  // ─── Lifecycle ───────────────────────────────────────────────────────────

  void _syncKeys(int length) {
    while (_itemKeys.length < length) {
      _itemKeys.add(GlobalKey());
    }
    while (_itemKeys.length > length) {
      _itemKeys.removeLast();
    }
  }

  void _rebuildIndexMap() {
    _idIndexMap = {
      for (int i = 0; i < widget.vocals.length; i++) widget.vocals[i].id: i,
    };
  }

  @override
  void initState() {
    super.initState();
    _selectedId = widget.selectedVocalId;
    _scrollController = ScrollController();

    _syncKeys(widget.vocals.length);
    _rebuildIndexMap();

    _scrollController.addListener(_onScrollListener);

    WidgetsBinding.instance.addPostFrameCallback((_) {
      _scrollToId(_selectedId, animate: false);
    });
  }

  @override
  void didUpdateWidget(CenteredScrollMenu oldWidget) {
    super.didUpdateWidget(oldWidget);

    // La liste vocals a changé (API chargée après initState)
    if (oldWidget.vocals.length != widget.vocals.length) {
      _syncKeys(widget.vocals.length);
      _rebuildIndexMap();
      setState(() => _selectedId = widget.selectedVocalId);
      // Un seul postFrameCallback suffit — _scrollToIndex n'en ajoute plus
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _scrollToId(_selectedId, animate: false);
      });
      return;
    }

    // Recentre si l'ID sélectionné change depuis FlutterFlow
    if (oldWidget.selectedVocalId != widget.selectedVocalId) {
      // setState minimal : on ne change que _selectedId, pas de rebuild complet
      _selectedId = widget.selectedVocalId;
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) {
          setState(() {}); // marque le nouvel item actif visuellement
          _scrollToId(_selectedId);
        }
      });
    }
  }

  @override
  void dispose() {
    _scrollDebounce?.cancel();
    _scrollController.removeListener(_onScrollListener);
    _scrollController.dispose();
    super.dispose();
  }

  // ─── Scroll logic ─────────────────────────────────────────────────────────

  /// Listener brut — debounce 150ms pour détecter la fin du swipe manuel
  void _onScrollListener() {
    // On ignore les scrolls déclenchés par notre propre code
    if (_isProgrammaticScroll) return;
    _scrollDebounce?.cancel();
    _scrollDebounce = Timer(const Duration(milliseconds: 150), _onScrollEnd);
  }

  /// Détecte l'item centré quand l'utilisateur a fini de swiper
  void _onScrollEnd() {
    if (!mounted || widget.vocals.isEmpty) return;
    if (!_scrollController.hasClients) return;

    final iw = widget.itemWidth ?? 80.0;
    final spacing = widget.itemSpacing ?? 8.0;
    final offset = _scrollController.offset;
    final viewportWidth = _scrollController.position.viewportDimension;

    final rawIndex = (offset + viewportWidth / 2 - iw / 2) / (iw + spacing);
    final index = rawIndex.round().clamp(0, widget.vocals.length - 1);
    final detectedId = widget.vocals[index].id;

    if (detectedId != _selectedId) {
      setState(() => _selectedId = detectedId);
      widget.onVocalSelected?.call(detectedId);
    }
  }

  /// Lookup O(1) via Map
  int _indexOfId(String id) => _idIndexMap[id] ?? 0;

  void _scrollToId(String id, {bool animate = true}) {
    _scrollToIndex(_indexOfId(id), animate: animate);
  }

  /// Scroll vers un index — PAS de postFrameCallback ici.
  /// Les appelants gèrent déjà le timing (initState via postFrameCallback,
  /// didUpdateWidget idem). Supprimer le double callback était le bug principal.
  void _scrollToIndex(int index, {bool animate = true}) {
    if (!mounted) return;
    if (index < 0 || index >= widget.vocals.length) return;
    if (!_scrollController.hasClients) return;
    if (!_scrollController.position.hasContentDimensions) return;

    final iw = widget.itemWidth ?? 80.0;
    final spacing = widget.itemSpacing ?? 8.0;
    final itemCenter = index * (iw + spacing) + iw / 2;
    final viewportWidth = _scrollController.position.viewportDimension;
    final targetScroll = itemCenter - viewportWidth / 2;

    final clamped = targetScroll.clamp(
      _scrollController.position.minScrollExtent,
      _scrollController.position.maxScrollExtent,
    );

    _isProgrammaticScroll = true;
    _scrollDebounce?.cancel();

    if (animate) {
      _scrollController
          .animateTo(
            clamped,
            duration: const Duration(milliseconds: 300),
            curve: Curves.easeInOut,
          )
          .then((_) => _isProgrammaticScroll = false);
    } else {
      _scrollController.jumpTo(clamped);
      _isProgrammaticScroll = false;
    }
  }

  void _onTap(AppVocalsStruct vocal) {
    setState(() => _selectedId = vocal.id);
    _scrollToId(vocal.id);
    widget.onVocalSelected?.call(vocal.id);
  }

  // ─── Build ────────────────────────────────────────────────────────────────

  @override
  Widget build(BuildContext context) {
    final activeColor =
        widget.activeColor ?? FlutterFlowTheme.of(context).primary;
    final inactiveColor = widget.inactiveColor ??
        FlutterFlowTheme.of(context).secondaryBackground;
    final activeTextColor =
        widget.activeTextColor ?? FlutterFlowTheme.of(context).primaryText;
    final inactiveTextColor =
        widget.inactiveTextColor ?? FlutterFlowTheme.of(context).secondaryText;
    final bgColor = widget.backgroundColor ?? Colors.transparent;
    final itemW = widget.itemWidth ?? 70.0;
    final spacing = widget.itemSpacing ?? 10.0;
    final radius = widget.borderRadius ?? 12.0;
    final fontSize = widget.fontSize ?? 11.0;

    return Container(
      width: widget.width,
      height: widget.height ?? 100,
      color: bgColor,
      child: ListView.separated(
        controller: _scrollController,
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.symmetric(horizontal: 20),
        itemCount: widget.vocals.length,
        separatorBuilder: (_, __) => SizedBox(width: spacing),
        itemBuilder: (context, index) {
          final vocal = widget.vocals[index];
          final isSelected = vocal.id == _selectedId;

          // RepaintBoundary isole chaque item : un item sélectionné ne
          // force pas le repaint des voisins
          return RepaintBoundary(
            child: _VocalItem(
              key: _itemKeys[index],
              vocal: vocal,
              isSelected: isSelected,
              activeColor: activeColor,
              inactiveColor: inactiveColor,
              inactiveTextColor: inactiveTextColor,
              itemWidth: itemW,
              borderRadius: radius,
              fontSize: fontSize,
              onTap: () => _onTap(vocal),
            ),
          );
        },
      ),
    );
  }
}

// ─── Widget item extrait pour éviter les rebuilds en cascade ────────────────

class _VocalItem extends StatelessWidget {
  const _VocalItem({
    super.key,
    required this.vocal,
    required this.isSelected,
    required this.activeColor,
    required this.inactiveColor,
    required this.inactiveTextColor,
    required this.itemWidth,
    required this.borderRadius,
    required this.fontSize,
    required this.onTap,
  });

  final AppVocalsStruct vocal;
  final bool isSelected;
  final Color activeColor;
  final Color inactiveColor;
  final Color inactiveTextColor;
  final double itemWidth;
  final double borderRadius;
  final double fontSize;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: onTap,
      child: AnimatedContainer(
        duration: const Duration(milliseconds: 250),
        curve: Curves.easeInOut,
        width: itemWidth,
        decoration: BoxDecoration(
          color: isSelected ? activeColor.withOpacity(0.15) : inactiveColor,
          borderRadius: BorderRadius.circular(borderRadius),
          border: Border.all(
            color: isSelected ? activeColor : Colors.transparent,
            width: isSelected ? 2 : 0,
          ),
        ),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            // Avatar avec image cachée (evite le re-téléchargement)
            AnimatedContainer(
              duration: const Duration(milliseconds: 250),
              width: isSelected ? 46 : 38,
              height: isSelected ? 46 : 38,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                border: Border.all(
                  color: isSelected ? activeColor : Colors.transparent,
                  width: 2,
                ),
              ),
              child: ClipOval(
                child: vocal.image.isNotEmpty
                    ? Image.network(
                        vocal.image,
                        fit: BoxFit.cover,
                        // Cache l'image décodée à 92x92 px max → économie mémoire GPU
                        cacheWidth: 92,
                        cacheHeight: 92,
                        errorBuilder: (_, __, ___) => _placeholder(activeColor),
                      )
                    : _placeholder(activeColor),
              ),
            ),
            const SizedBox(height: 4),
            // Nom
            Text(
              vocal.name,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              textAlign: TextAlign.center,
              style: TextStyle(
                color: isSelected ? activeColor : inactiveTextColor,
                fontSize: fontSize,
                fontWeight: isSelected ? FontWeight.w700 : FontWeight.normal,
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _placeholder(Color color) => Container(
        color: color.withOpacity(0.15),
        child: Icon(Icons.person, color: color, size: 18),
      );
}