// FlowCraft page "EventPage" — edit it, then check it (see dsl/README.md).
final eventPage = Page(
  name: 'EventPage',
  route: '/event',
  root: Scaffold(
    appBar: AppBar(title: Text('Concert'), centerTitle: true),
    body: Column(
      scrollable: true,
      crossAxisAlignment: CrossAxisAlignment.start,
      padding: EdgeInsets.all(16.0),
      children: [
        Image.network(
          'https://images.unsplash.com/photo-1501386761578-eac5c94b800a?w=1200',
          width: double.infinity,
          height: 220.0,
          fit: BoxFit.cover,
          borderRadius: BorderRadius.circular(12.0),
        ),
        SizedBox(height: 16.0),
        Text(
          'Nuit Électrique – Live Tour 2026',
          fontSize: 24.0,
          fontWeight: FontWeight.bold,
          color: Theme.of(context).colorScheme.primaryText,
        ),
        SizedBox(height: 12.0),
        Row(
          children: [
            Icon(Icons.calendar_today, color: Theme.of(context).colorScheme.primary, size: 20.0),
            SizedBox(width: 8.0),
            Text(
              'Samedi 12 décembre 2026 · 20h30',
              fontSize: 16.0,
              color: Theme.of(context).colorScheme.primaryText,
            ),
          ],
        ),
        SizedBox(height: 8.0),
        Row(
          children: [
            Icon(Icons.location_on, color: Theme.of(context).colorScheme.primary, size: 20.0),
            SizedBox(width: 8.0),
            Text(
              'Zénith de Paris – 211 avenue Jean Jaurès, 75019 Paris',
              fontSize: 16.0,
              color: Theme.of(context).colorScheme.primaryText,
            ),
          ],
        ),
        SizedBox(height: 16.0),
        Divider(),
        SizedBox(height: 16.0),
        Text(
          'À propos du concert',
          fontSize: 18.0,
          fontWeight: FontWeight.w600,
          color: Theme.of(context).colorScheme.primaryText,
        ),
        SizedBox(height: 8.0),
        Text(
          'Une soirée exceptionnelle de musique live : deux heures de show, des invités surprises et une mise en scène lumineuse inédite. Ouverture des portes à 19h00. Placement libre, bar et restauration sur place. Les billets sont nominatifs et non remboursables.',
          fontSize: 14.0,
          color: Theme.of(context).colorScheme.secondaryText,
        ),
        SizedBox(height: 24.0),
        Button(
          text: 'S\'inscrire',
          width: double.infinity,
          height: 48.0,
          fillColor: 'Primary',
          color: 'Info',
          fontSize: 16.0,
          fontWeight: FontWeight.w600,
          borderRadius: BorderRadius.circular(8.0),
          onPressed: () => launchUrl(Uri.parse('https://example.com/tickets')),
        ),
      ],
    ),
  ),
);
