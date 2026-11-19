            Row(
              mainAxisSize: MainAxisSize.min,
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Text('A',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                ),
                Text('B',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                ),
              ].divide(SizedBox(width: 12.0)).addToStart(SizedBox(width: 8.0)).addToEnd(SizedBox(width: 4.5)),
            ),
            SingleChildScrollView(
              primary: false,
              physics: const BouncingScrollPhysics(),
              controller: _ffScrollControllers['8002'] ??= ScrollController(),
              child:
                IntrinsicWidth(child:
                  Column(
                    mainAxisSize: MainAxisSize.max,
                    mainAxisAlignment: MainAxisAlignment.start,
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: <Widget>[
                      Text('C',
                        style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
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
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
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
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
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
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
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
                      style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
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
                            style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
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
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                ),
                Text('J',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                ),
              ].divide(SizedBox(height: (AppState().value).toDouble())).addToStart(SizedBox(height: (AppState().value).toDouble())).addToEnd(SizedBox(height: (AppState().value).toDouble())),
            ),
            Row(
              mainAxisSize: MainAxisSize.max,
              mainAxisAlignment: MainAxisAlignment.start,
              crossAxisAlignment: CrossAxisAlignment.center,
              children: <Widget>[
                Text('K',
                  style: AppTheme.of(context).bodyMedium.override(color: AppTheme.of(context).primaryText),
                ),
              ].divide(SizedBox(width: 5.0)).addToStart(SizedBox(width: 5.0)).addToEnd(SizedBox(width: 5.0)),
            ),
            SizedBox(height: 40.0, child: 