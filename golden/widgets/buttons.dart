            SizedBox(width: (value).toDouble(), height: (value).toDouble(), child: FullButton(
              onPressed: () async {
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: tint,
                foregroundColor: tint,
                elevation: (value).toDouble(),
                padding: EdgeInsetsDirectional.fromSTEB(16.0, 0.0, 16.0, 0.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular((value).toDouble()), side: BorderSide(color: tint, width: (value).toDouble())),
              ),
              icon: Icon(Icons.add, color: tint, size: (value).toDouble()),
              showLoadingIndicator: flag,
              loadingColor: tint,
              child: Text(name, style: context.appTextStyles.titleSmall.override(color: tint, fontSize: (value).toDouble(), letterSpacing: (value).toDouble(), lineHeight: (value).toDouble())),
            )),
            SizedBox(width: double.infinity, height: 48.0, child: ElevatedButton(
              onPressed: () async {
                context.safePop();
              },
              style: ElevatedButton.styleFrom(
                backgroundColor: context.appColors.primary,
                foregroundColor: Color(0xFFFFFFFF),
                elevation: 0.0,
                padding: EdgeInsets.all(8.0),
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.only(topLeft: Radius.circular(4.0), topRight: Radius.circular(8.0), bottomLeft: Radius.circular(12.0), bottomRight: Radius.circular(16.0))),
              ),
              child: Text(AppLocalizations.of(context).getText('txt_cbd20f75d75e6136', fallback: 'Réserver', variables: {}), style: context.appTextStyles.labelLarge.override(color: Color(0xFFFFFFFF), fontFamily: 'Inter', fontWeight: FontWeight.w700, fontSize: 18.0, fontStyle: FontStyle.italic, decoration: TextDecoration.combine([TextDecoration.underline, TextDecoration.lineThrough]), letterSpacing: 0.5, lineHeight: 1.40, shadows: [Shadow(color: Color(0x40000000), offset: Offset(2.0, 2.0), blurRadius: 4.0)])),
            )),