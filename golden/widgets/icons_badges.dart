            Icon(Icons.arrow_back, color: AppTheme.of(context).primaryText, size: 24.0),
            Icon(Icons.favorite, color: AppState().tint, size: (AppState().value).toDouble()),
            Icon(FontAwesomeIcons.house.data, color: Color(0x80112233), size: 18.0),
            FullIconButton(
              borderColor: AppTheme.of(context).secondary,
              borderWidth: 2.5,
              disabledColor: AppTheme.of(context).alternate,
              disabledIconColor: Color(0xFF112233),
              hoverColor: AppTheme.of(context).accent1,
              hoverIconColor: AppTheme.of(context).primaryText,
              showLoadingIndicator: true,
              disabled: true,
              borderRadius: 12.0,
              buttonSize: 48.0,
              fillColor: AppTheme.of(context).primary,
              icon: Icon(Icons.star, color: AppTheme.of(context).info, size: 24.0),
              onPressed: () async {
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('Tapped'), duration: Duration(milliseconds: 4000)),
                );
                context.safePop();
              },
            ),
            FullIconButton(
              borderColor: AppState().tint,
              borderWidth: (AppState().value).toDouble(),
              showLoadingIndicator: AppState().flag,
              borderRadius: (AppState().value).toDouble(),
              buttonSize: (AppState().value).toDouble(),
              fillColor: AppState().tint,
              icon: Icon(Icons.arrow_back, color: AppState().tint, size: (AppState().value).toDouble()),
              onPressed: () async {
              },
            ),
            Material(
              color: AppTheme.of(context).primary,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              clipBehavior: Clip.antiAlias,
              child: InkWell(
                onTap: () async {
                },
                child: SizedBox(width: MediaQuery.sizeOf(context).width * 0.20, height: MediaQuery.sizeOf(context).width * 0.20, child: Center(child: Icon(Icons.arrow_back, color: AppTheme.of(context).info, size: 24.0))),
              ),
            ),
            IconButton(
              onPressed: () async {
                safeSetState(() => AppState().flag = !AppState().flag);
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('Toggled'), duration: Duration(milliseconds: 4000)),
                );
              },
              icon: AppState().flag ? Icon(Icons.check_box, color: AppTheme.of(context).primary, size: 24.0) : Icon(Icons.check_box_outline_blank, color: AppTheme.of(context).secondaryText, size: 24.0),
            ),
            IconButton(
              onPressed: () async {
                safeSetState(() { _ffValues['9005'] = !(_ffValues['9005'] as bool? ?? true); });
              },
              icon: (_ffValues['9005'] as bool? ?? true) ? Icon(Icons.star, color: AppTheme.of(context).primary, size: 30.0) : Icon(Icons.star_border, color: AppTheme.of(context).secondaryText, size: 30.0),
            ),
            IconButton(
              onPressed: () async {
                safeSetState(() { _ffValues['9006'] = !(_ffValues['9006'] as bool? ?? false); });
              },
              icon: (_ffValues['9006'] as bool? ?? false) ? Icon(Icons.check_box, color: AppTheme.of(context).primary, size: 24.0) : Icon(Icons.check_box_outline_blank, color: AppState().tint, size: (AppState().value).toDouble()),
            ),
            badges.Badge(
              badgeContent: Text((AppState().value).toString(), style: AppTheme.of(context).bodySmall.override(color: Color(0xFFFFFFFF), fontSize: 11.0)),
              showBadge: false,
              shape: badges.BadgeShape.circle,
              badgeColor: AppTheme.of(context).primary,
              elevation: 2.5,
              padding: EdgeInsetsDirectional.fromSTEB(4.0, 2.0, 4.0, 2.0),
              position: badges.BadgePosition.topStart(),
              animationType: badges.BadgeAnimationType.scale,
              toAnimate: true,
              child:
                Text('Inside',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                ),
            ),
            badges.Badge(badgeContent: Text('1', style: AppTheme.of(context).titleSmall.override(color: Color(0xFFFFFFFF))), showBadge: true, shape: badges.BadgeShape.circle, badgeColor: AppTheme.of(context).primary, elevation: 4.0, padding: EdgeInsets.all(8.0), position: badges.BadgePosition.topEnd(), animationType: badges.BadgeAnimationType.scale, toAnimate: true),