// FlowCraft page "WeatherPage" — edit it, then check it (see dsl/README.md).
final weatherPage = Page(
  name: 'WeatherPage',
  route: '/weather',
  root: Scaffold(
    appBar: AppBar(title: Text('Météo'), centerTitle: true, automaticallyImplyLeading: false),
    body: Column(
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.center,
      padding: EdgeInsets.all(16.0),
      children: [
        SizedBox(height: 24),
        Text(
          'Paris',
          fontSize: 28.0,
          fontWeight: FontWeight.w600,
          textAlign: TextAlign.center,
        ),
        SizedBox(height: 8),
        Text(
          '21°',
          fontSize: 96.0,
          fontWeight: FontWeight.bold,
          textAlign: TextAlign.center,
        ),
        SizedBox(height: 8),
        Icon(Icons.wb_sunny, size: 96.0, color: Colors.orange),
        SizedBox(height: 8),
        Text(
          'Ensoleillé',
          fontSize: 18.0,
          color: Colors.grey,
          textAlign: TextAlign.center,
        ),
        SizedBox(height: 32),
        Text(
          'Prochains jours',
          fontSize: 16.0,
          fontWeight: FontWeight.w600,
        ),
        SizedBox(height: 12),
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Card(
              flex: 1,
              padding: EdgeInsets.all(8.0),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: [
                  Text('Lun', fontSize: 14.0, fontWeight: FontWeight.w600),
                  SizedBox(height: 8),
                  Icon(Icons.wb_sunny, size: 28.0, color: Colors.orange),
                  SizedBox(height: 8),
                  Text('23°', fontSize: 16.0),
                ],
              ),
            ),
            Card(
              flex: 1,
              padding: EdgeInsets.all(8.0),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: [
                  Text('Mar', fontSize: 14.0, fontWeight: FontWeight.w600),
                  SizedBox(height: 8),
                  Icon(Icons.cloud, size: 28.0, color: Colors.blueGrey),
                  SizedBox(height: 8),
                  Text('19°', fontSize: 16.0),
                ],
              ),
            ),
            Card(
              flex: 1,
              padding: EdgeInsets.all(8.0),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: [
                  Text('Mer', fontSize: 14.0, fontWeight: FontWeight.w600),
                  SizedBox(height: 8),
                  Icon(Icons.umbrella, size: 28.0, color: Colors.blue),
                  SizedBox(height: 8),
                  Text('16°', fontSize: 16.0),
                ],
              ),
            ),
            Card(
              flex: 1,
              padding: EdgeInsets.all(8.0),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: [
                  Text('Jeu', fontSize: 14.0, fontWeight: FontWeight.w600),
                  SizedBox(height: 8),
                  Icon(Icons.cloud, size: 28.0, color: Colors.blueGrey),
                  SizedBox(height: 8),
                  Text('18°', fontSize: 16.0),
                ],
              ),
            ),
            Card(
              flex: 1,
              padding: EdgeInsets.all(8.0),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: [
                  Text('Ven', fontSize: 14.0, fontWeight: FontWeight.w600),
                  SizedBox(height: 8),
                  Icon(Icons.wb_sunny, size: 28.0, color: Colors.orange),
                  SizedBox(height: 8),
                  Text('22°', fontSize: 16.0),
                ],
              ),
            ),
          ],
        ),
      ],
    ),
  ),
);
