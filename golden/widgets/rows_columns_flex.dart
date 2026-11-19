            Row(
              mainAxisSize: MainAxisSize.min,
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Text('A',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
                Text('B',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
              ].divide(SizedBox(width: 12.0)).addToStart(SizedBox(width: 8.0)).addToEnd(SizedBox(width: 4.5)),
            ),
            SingleChildScrollView(
              primary: false,
              physics: const BouncingScrollPhysics(),
              controller: _scrollControllers['8002'] ??= ScrollController(),
              child:
                IntrinsicWidth(child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      Text('C',
                        style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                      ),
                    ],
                  ),
                ),
            ),
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: (() {
                final items8003 = ((AppState().names) as List? ?? const []);
                return List<Widget>.generate(items8003.length, (nameIndex) {
                  // ignore: unused_local_variable
                  final name = items8003[nameIndex];
                  return [
                    Text('D',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                  ].first;
                });
              })().divide(SizedBox(height: 8.0)),
            ),
            SingleChildScrollView(
              child:
                Column(
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Text('E',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                  ],
                ),
            ),
            Flex(
              direction: Axis.vertical,
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.end,
              children: <Widget>[
                Text('F',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
              ].divide(SizedBox(height: 3.0)),
            ),
            SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              physics: const AlwaysScrollableScrollPhysics(),
              child:
                Flex(
                  direction: (AppState().wide) ? Axis.horizontal : Axis.vertical,
                  mainAxisSize: MainAxisSize.max,
                  mainAxisAlignment: MainAxisAlignment.start,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: <Widget>[
                    Text('G',
                      style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                    ),
                  ].addToStart(SizedBox(width: 6.0)),
                ),
            ),
            Column(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: <Widget>[
                SingleChildScrollView(
                  scrollDirection: Axis.horizontal,
                  child:
                    IntrinsicHeight(child:
                      Row(
                        mainAxisSize: MainAxisSize.max,
                        mainAxisAlignment: MainAxisAlignment.start,
                        crossAxisAlignment: CrossAxisAlignment.center,
                        children: <Widget>[
                          Text('H',
                            style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                          ),
                        ],
                      ),
                    ),
                ),
              ],
            ),
            Column(
              mainAxisSize: MainAxisSize.values.firstWhere((e) => e.name.toLowerCase() == (AppState().axis).toString().replaceAll(' ', '').toLowerCase(), orElse: () => MainAxisSize.max),
              mainAxisAlignment: MainAxisAlignment.values.firstWhere((e) => e.name.toLowerCase() == (AppState().axis).toString().replaceAll(' ', '').toLowerCase(), orElse: () => MainAxisAlignment.start),
              crossAxisAlignment: CrossAxisAlignment.values.firstWhere((e) => e.name.toLowerCase() == (AppState().axis).toString().replaceAll(' ', '').toLowerCase(), orElse: () => CrossAxisAlignment.start),
              children: <Widget>[
                Text('I',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
                Text('J',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
              ].divide(SizedBox(height: (AppState().value).toDouble())).addToStart(SizedBox(height: (AppState().value).toDouble())).addToEnd(SizedBox(height: (AppState().value).toDouble())),
            ),
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Text('K',
                  style: context.appTextStyles.bodyMedium.override(color: context.appColors.primaryText),
                ),
              ].divide(SizedBox(width: 5.0)).addToStart(SizedBox(width: 5.0)).addToEnd(SizedBox(width: 5.0)),
            ),
            SizedBox(height: 40.0, child: 