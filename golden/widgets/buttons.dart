            SizedBox(width: (AppState().value).toDouble(), height: (AppState().value).toDouble(), child: FullButton(
              onPressed: () async {
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppState().tint,
                foregroundColor: AppState().tint,
                elevation: (AppState().value).toDouble(),
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular((AppState().value).toDouble()), side: BorderSide(color: AppState().tint, width: (AppState().value).toDouble())),
              ),
              icon: Icon(Icons.add, color: AppState().tint, size: (AppState().value).toDouble()),
              showLoadingIndicator: AppState().flag,
              loadingColor: AppState().tint,
              child: Text(AppState().name, style: AppTheme.of(context).titleSmall.override(color: AppState().tint, fontSize: (AppState().value).toDouble(), letterSpacing: (AppState().value).toDouble(), lineHeight: (AppState().value).toDouble())),
            )),
            SizedBox(width: double.infinity, height: 48.0, child: ElevatedButton(
              onPressed: () async {
                context.safePop();
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: AppTheme.of(context).primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsets.all(8.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(16.0))),
              ),
              child: Text(AppLocalizations.of(context).getText('txt_cbd20f75d75e6136', fallback: 'Réserver', variables: {}), style: AppTheme.of(context).labelLarge.override(color: Color(0xFFFFFFFF), fontFamily: 'Inter', fontWeight: FontWeight.w700, fontSize: 18.0, fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)])),
            )),