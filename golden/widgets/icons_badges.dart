            Icon(Icons.arrow_back, color: context.appColors.primaryText, size: 24.0),
            Icon(Icons.favorite, color: tint, size: (value).toDouble()),
            Icon(FontAwesomeIcons.house.data, color: Color(0x80112233), size: 18.0),
            FullIconButton(
              borderColor: context.appColors.secondary,
              borderWidth: 2.5,
              disabledColor: context.appColors.alternate,
              disabledIconColor: Color(0xFF112233),
              hoverColor: context.appColors.accent1,
              hoverIconColor: context.appColors.primaryText,
              showLoadingIndicator: true,
              disabled: true,
              borderRadius: 12.0,
              buttonSize: 48.0,
              fillColor: context.appColors.primary,
              icon: Icon(Icons.star, color: context.appColors.info, size: 24.0),
              onPressed: () async {
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('Tapped'), duration: Duration(milliseconds: 4000)),
                );
                context.safePop();
              },
            ),
            FullIconButton(
              borderColor: tint,
              borderWidth: (value).toDouble(),
              showLoadingIndicator: flag,
              borderRadius: (value).toDouble(),
              buttonSize: (value).toDouble(),
              fillColor: tint,
              icon: Icon(Icons.arrow_back, color: tint, size: (value).toDouble()),
              onPressed: () async {
              },
            ),
            Material(
              color: context.appColors.primary,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8.0)),
              clipBehavior: Clip.antiAlias,
              child: InkWell(
                onTap: () async {
                },
                child: SizedBox(width: MediaQuery.sizeOf(context).width * 0.20, height: MediaQuery.sizeOf(context).width * 0.20, child: Center(child: Icon(Icons.arrow_back, color: context.appColors.info, size: 24.0))),
              ),
            ),
            IconButton(
              onPressed: () async {
                safeSetState(() => context.read<AppState>().flag = !flag);
                ScaffoldMessenger.of(context).hideCurrentSnackBar();
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('Toggled'), duration: Duration(milliseconds: 4000)),
                );
              },
              icon: flag ? Icon(Icons.check_box, color: context.appColors.primary, size: 24.0) : Icon(Icons.check_box_outline_blank, color: context.appColors.secondaryText, size: 24.0),
              style: IconButton.styleFrom(tapTargetSize: MaterialTapTargetSize.shrinkWrap),
            ),
            IconButton(
              onPressed: () async {
                safeSetState(() { _values['9005'] = !(_values['9005'] as bool? ?? true); });
              },
              icon: (_values['9005'] as bool? ?? true) ? Icon(Icons.star, color: context.appColors.primary, size: 30.0) : Icon(Icons.star_border, color: context.appColors.secondaryText, size: 30.0),
              style: IconButton.styleFrom(tapTargetSize: MaterialTapTargetSize.shrinkWrap),
            ),
            IconButton(
              onPressed: () async {
                safeSetState(() { _values['9006'] = !(_values['9006'] as bool? ?? false); });
              },
              icon: (_values['9006'] as bool? ?? false) ? Icon(Icons.check_box, color: context.appColors.primary, size: 24.0) : Icon(Icons.check_box_outline_blank, color: tint, size: (value).toDouble()),
              style: IconButton.styleFrom(tapTargetSize: MaterialTapTargetSize.shrinkWrap),
            ),
            badges.Badge(
              badgeContent: Text((value).toString(), style: context.appTextStyles.bodySmall.override(color: Color(0xFFFFFFFF), fontSize: 11.0)),
              showBadge: false,
              shape: badges.BadgeShape.circle,
              badgeColor: context.appColors.primary,
              elevation: 2.5,
              padding: EdgeInsetsDirectional.fromSTEB(4.0, 2.0, 4.0, 2.0),
              position: badges.BadgePosition.topStart(),
              animationType: badges.BadgeAnimationType.scale,
              toAnimate: true,
              child:
                Text('Inside',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
            ),
            badges.Badge(badgeContent: Text('1', style: context.appTextStyles.titleSmall.override(color: Color(0xFFFFFFFF))), showBadge: true, shape: badges.BadgeShape.circle, badgeColor: context.appColors.primary, elevation: 4.0, padding: EdgeInsets.all(8.0), position: badges.BadgePosition.topEnd(), animationType: badges.BadgeAnimationType.scale, toAnimate: true),