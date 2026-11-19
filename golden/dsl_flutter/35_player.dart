// FlowCraft page "PlayerPage" — edit it, then check it (see dsl/README.md).
final playerPage = Page(
  name: 'PlayerPage',
  route: '/player',
  state: [
    {'name': 'progress', 'ty': 'Double', 'default': '0.0'},
    {'name': 'isPlaying', 'ty': 'Boolean', 'default': 'false'},
  ],
  root: Scaffold(
    appBar: AppBar(title: Text('Lecture en cours'), centerTitle: true),
    body: Column(
      mainAxisAlignment: MainAxisAlignment.center,
      crossAxisAlignment: CrossAxisAlignment.center,
      padding: EdgeInsets.all(24.0),
      children: [
        ClipRRect(
          borderRadius: BorderRadius.circular(24.0),
          child: Image.network(
            'https://picsum.photos/seed/album/600/600',
            width: 280.0,
            height: 280.0,
            fit: BoxFit.cover,
          ),
        ),
        SizedBox(height: 32.0),
        Text(
          'Nuit étoilée',
          fontSize: 24.0,
          fontWeight: FontWeight.bold,
          color: Theme.of(context).colorScheme.primaryText,
          textAlign: TextAlign.center,
        ),
        SizedBox(height: 8.0),
        Text(
          'Les Lumières',
          fontSize: 16.0,
          color: Theme.of(context).colorScheme.secondaryText,
          textAlign: TextAlign.center,
        ),
        SizedBox(height: 32.0),
        Slider(
          name: 'progressSlider',
          value: 0.0,
          min: 0.0,
          max: 1.0,
          activeColor: Theme.of(context).colorScheme.primary,
          inactiveColor: Theme.of(context).colorScheme.alternate,
          flows: [
            {
              'trigger': 'OnChanged',
              'actions': [
                {'Do': {'kind': 'update_page_state', 'params': {'op': 'Set Value', 'value': '{{widget:progressSlider}}', 'variable': 'progress'}}},
              ],
            },
          ],
        ),
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          padding: EdgeInsets.symmetric(horizontal: 8.0),
          children: [
            Text('0:00', fontSize: 12.0, color: Theme.of(context).colorScheme.secondaryText),
            Text('3:45', fontSize: 12.0, color: Theme.of(context).colorScheme.secondaryText),
          ],
        ),
        SizedBox(height: 24.0),
        Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            IconButton(
              icon: Icon(Icons.skip_previous),
              iconSize: 40.0,
              color: Theme.of(context).colorScheme.primaryText,
              flows: [
                {
                  'trigger': 'OnTap',
                  'actions': [
                    {'Do': {'kind': 'update_page_state', 'params': {'op': 'Set Value', 'value': '0.0', 'variable': 'progress'}}},
                    {'ShowSnackBar': {'message': 'Piste précédente', 'millis': 1500}},
                  ],
                },
              ],
            ),
            SizedBox(width: 24.0),
            IconButton(
              icon: Icon(Icons.play_arrow),
              iconSize: 56.0,
              color: Theme.of(context).colorScheme.primary,
              flows: [
                {
                  'trigger': 'OnTap',
                  'actions': [
                    {'Do': {'kind': 'update_page_state', 'params': {'op': 'Toggle Value', 'variable': 'isPlaying'}}},
                  ],
                },
              ],
            ),
            SizedBox(width: 24.0),
            IconButton(
              icon: Icon(Icons.skip_next),
              iconSize: 40.0,
              color: Theme.of(context).colorScheme.primaryText,
              flows: [
                {
                  'trigger': 'OnTap',
                  'actions': [
                    {'Do': {'kind': 'update_page_state', 'params': {'op': 'Set Value', 'value': '0.0', 'variable': 'progress'}}},
                    {'ShowSnackBar': {'message': 'Piste suivante', 'millis': 1500}},
                  ],
                },
              ],
            ),
          ],
        ),
      ],
    ),
  ),
);
