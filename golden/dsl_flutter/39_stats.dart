// FlowCraft page "StatsPage" — edit it, then check it (see dsl/README.md).
final statsPage = Page(
  name: 'StatsPage',
  route: '/stats',
  root: Scaffold(
    backgroundColor: Theme.of(context).colorScheme.primaryBackground,
    appBar: AppBar(
      title: Text('Mes statistiques'),
      centerTitle: true,
      backgroundColor: Theme.of(context).colorScheme.primary,
      foregroundColor: Colors.white,
      automaticallyImplyLeading: false,
    ),
    body: Stack(
      children: [
        SingleChildScrollView(
          child: Padding(
            padding: EdgeInsets.fromLTRB(16.0, 16.0, 16.0, 96.0),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  "Aujourd'hui",
                  style: TextStyle(
                    fontSize: 22.0,
                    fontWeight: FontWeight.bold,
                    color: Theme.of(context).colorScheme.primaryText,
                  ),
                ),
                SizedBox(height: 4.0),
                Text(
                  "Votre activité du jour en un coup d'œil",
                  style: TextStyle(
                    fontSize: 14.0,
                    color: Theme.of(context).colorScheme.secondaryText,
                  ),
                ),
                SizedBox(height: 16.0),
                Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Expanded(
                      child: Container(
                        padding: EdgeInsets.all(14.0),
                        decoration: BoxDecoration(
                          color: Theme.of(context).colorScheme.primary,
                          borderRadius: BorderRadius.circular(16.0),
                        ),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Icon(Icons.directions_walk, color: Colors.white, size: 26.0),
                            SizedBox(height: 10.0),
                            Text(
                              '6 420',
                              style: TextStyle(
                                fontSize: 22.0,
                                fontWeight: FontWeight.bold,
                                color: Colors.white,
                              ),
                            ),
                            SizedBox(height: 2.0),
                            Text(
                              'Pas',
                              style: TextStyle(fontSize: 13.0, color: Colors.white),
                            ),
                          ],
                        ),
                      ),
                    ),
                    SizedBox(width: 12.0),
                    Expanded(
                      child: Container(
                        padding: EdgeInsets.all(14.0),
                        decoration: BoxDecoration(
                          color: Theme.of(context).colorScheme.tertiary,
                          borderRadius: BorderRadius.circular(16.0),
                        ),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Icon(Icons.local_fire_department, color: Colors.white, size: 26.0),
                            SizedBox(height: 10.0),
                            Text(
                              '412',
                              style: TextStyle(
                                fontSize: 22.0,
                                fontWeight: FontWeight.bold,
                                color: Colors.white,
                              ),
                            ),
                            SizedBox(height: 2.0),
                            Text(
                              'Calories',
                              style: TextStyle(fontSize: 13.0, color: Colors.white),
                            ),
                          ],
                        ),
                      ),
                    ),
                    SizedBox(width: 12.0),
                    Expanded(
                      child: Container(
                        padding: EdgeInsets.all(14.0),
                        decoration: BoxDecoration(
                          color: Theme.of(context).colorScheme.secondary,
                          borderRadius: BorderRadius.circular(16.0),
                        ),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Icon(Icons.timer, color: Colors.white, size: 26.0),
                            SizedBox(height: 10.0),
                            Text(
                              '38',
                              style: TextStyle(
                                fontSize: 22.0,
                                fontWeight: FontWeight.bold,
                                color: Colors.white,
                              ),
                            ),
                            SizedBox(height: 2.0),
                            Text(
                              'Minutes',
                              style: TextStyle(fontSize: 13.0, color: Colors.white),
                            ),
                          ],
                        ),
                      ),
                    ),
                  ],
                ),
                SizedBox(height: 24.0),
                Text(
                  'Objectifs du jour',
                  style: TextStyle(
                    fontSize: 18.0,
                    fontWeight: FontWeight.bold,
                    color: Theme.of(context).colorScheme.primaryText,
                  ),
                ),
                SizedBox(height: 12.0),
                Container(
                  width: double.infinity,
                  padding: EdgeInsets.all(16.0),
                  decoration: BoxDecoration(
                    color: Theme.of(context).colorScheme.secondaryBackground,
                    borderRadius: BorderRadius.circular(16.0),
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          Text(
                            'Pas',
                            style: TextStyle(
                              fontSize: 15.0,
                              fontWeight: FontWeight.w600,
                              color: Theme.of(context).colorScheme.primaryText,
                            ),
                          ),
                          Text(
                            '6 420 / 10 000',
                            style: TextStyle(
                              fontSize: 13.0,
                              color: Theme.of(context).colorScheme.secondaryText,
                            ),
                          ),
                        ],
                      ),
                      SizedBox(height: 8.0),
                      ClipRRect(
                        borderRadius: BorderRadius.circular(8.0),
                        child: LinearProgressIndicator(
                          value: 0.64,
                          minHeight: 10.0,
                          color: Theme.of(context).colorScheme.primary,
                          backgroundColor: Theme.of(context).colorScheme.alternate,
                        ),
                      ),
                      SizedBox(height: 18.0),
                      Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          Text(
                            'Calories',
                            style: TextStyle(
                              fontSize: 15.0,
                              fontWeight: FontWeight.w600,
                              color: Theme.of(context).colorScheme.primaryText,
                            ),
                          ),
                          Text(
                            '412 / 600 kcal',
                            style: TextStyle(
                              fontSize: 13.0,
                              color: Theme.of(context).colorScheme.secondaryText,
                            ),
                          ),
                        ],
                      ),
                      SizedBox(height: 8.0),
                      ClipRRect(
                        borderRadius: BorderRadius.circular(8.0),
                        child: LinearProgressIndicator(
                          value: 0.69,
                          minHeight: 10.0,
                          color: Theme.of(context).colorScheme.tertiary,
                          backgroundColor: Theme.of(context).colorScheme.alternate,
                        ),
                      ),
                      SizedBox(height: 18.0),
                      Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          Text(
                            'Minutes actives',
                            style: TextStyle(
                              fontSize: 15.0,
                              fontWeight: FontWeight.w600,
                              color: Theme.of(context).colorScheme.primaryText,
                            ),
                          ),
                          Text(
                            '38 / 60 min',
                            style: TextStyle(
                              fontSize: 13.0,
                              color: Theme.of(context).colorScheme.secondaryText,
                            ),
                          ),
                        ],
                      ),
                      SizedBox(height: 8.0),
                      ClipRRect(
                        borderRadius: BorderRadius.circular(8.0),
                        child: LinearProgressIndicator(
                          value: 0.63,
                          minHeight: 10.0,
                          color: Theme.of(context).colorScheme.secondary,
                          backgroundColor: Theme.of(context).colorScheme.alternate,
                        ),
                      ),
                      SizedBox(height: 16.0),
                      Text(
                        'Encore 3 580 pas pour atteindre votre objectif.',
                        style: TextStyle(
                          fontSize: 13.0,
                          color: Theme.of(context).colorScheme.secondaryText,
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ),
        Align(
          alignment: Alignment.bottomRight,
          child: Padding(
            padding: EdgeInsets.all(20.0),
            child: FilledButton(
              onPressed: () => ScaffoldMessenger.of(context).showSnackBar(
                SnackBar(content: Text('Activité ajoutée !')),
              ),
              style: FilledButton.styleFrom(
                backgroundColor: Theme.of(context).colorScheme.primary,
                foregroundColor: Colors.white,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(28.0)),
              ),
              child: Text(
                '+  Ajouter une activité',
                style: TextStyle(fontSize: 16.0, fontWeight: FontWeight.w600),
              ),
            ),
          ),
        ),
      ],
    ),
  ),
);
