// FlowCraft page "PlansPage" — edit it, then check it (see dsl/README.md).
final plansPage = Page(
  name: 'PlansPage',
  route: '/plans',
  root: Scaffold(
    appBar: AppBar(title: Text('Abonnements'), centerTitle: true),
    body: Column(
      scrollable: true,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      padding: EdgeInsets.all(16.0),
      children: [
        Text(
          'Choisissez votre offre',
          fontSize: 24.0,
          fontWeight: FontWeight.bold,
          textAlign: TextAlign.center,
        ),
        SizedBox(height: 8),
        Text(
          'Changez d\'offre à tout moment, sans engagement.',
          fontSize: 14.0,
          color: Colors.grey.shade700,
          textAlign: TextAlign.center,
        ),
        SizedBox(height: 24),

        // Offre Gratuit
        Container(
          padding: EdgeInsets.all(20.0),
          decoration: BoxDecoration(
            color: Colors.white,
            border: Border.all(color: Colors.grey.shade300, width: 1.0),
            borderRadius: BorderRadius.circular(16),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('Gratuit', fontSize: 20.0, fontWeight: FontWeight.bold),
              SizedBox(height: 4),
              Text('Pour découvrir l\'application.', fontSize: 14.0, color: Colors.grey.shade700),
              SizedBox(height: 16),
              Row(
                crossAxisAlignment: CrossAxisAlignment.end,
                children: [
                  Text('0 €', fontSize: 32.0, fontWeight: FontWeight.bold),
                  SizedBox(width: 4),
                  Text('/ mois', fontSize: 14.0, color: Colors.grey.shade700, padding: EdgeInsets.only(bottom: 6.0)),
                ],
              ),
              SizedBox(height: 16),
              Divider(),
              SizedBox(height: 8),
              Row(
                children: [
                  Icon(Icons.check_circle, color: Colors.green, size: 20.0),
                  SizedBox(width: 8),
                  Text('1 projet actif', fontSize: 14.0, flex: 1),
                ],
              ),
              SizedBox(height: 8),
              Row(
                children: [
                  Icon(Icons.check_circle, color: Colors.green, size: 20.0),
                  SizedBox(width: 8),
                  Text('100 Mo de stockage', fontSize: 14.0, flex: 1),
                ],
              ),
              SizedBox(height: 8),
              Row(
                children: [
                  Icon(Icons.check_circle, color: Colors.green, size: 20.0),
                  SizedBox(width: 8),
                  Text('Support par e-mail', fontSize: 14.0, flex: 1),
                ],
              ),
              SizedBox(height: 20),
              OutlinedButton(
                width: double.infinity,
                onPressed: () async {
                  final subscription = await http.post(
                    Uri.parse('https://api.example.com/subscribe'),
                    headers: {'Content-Type': 'application/json'},
                    body: '{"plan": "free"}',
                  );
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(content: Text('Vous êtes maintenant sur l\'offre Gratuit.')),
                  );
                },
                child: Text('Commencer gratuitement'),
              ),
            ],
          ),
        ),
        SizedBox(height: 16),

        // Offre Pro (mise en avant)
        Container(
          padding: EdgeInsets.all(20.0),
          decoration: BoxDecoration(
            color: Theme.of(context).colorScheme.primary.withOpacity(0.06),
            border: Border.all(color: Theme.of(context).colorScheme.primary, width: 2.0),
            borderRadius: BorderRadius.circular(16),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Pro', fontSize: 20.0, fontWeight: FontWeight.bold),
                  Container(
                    padding: EdgeInsets.symmetric(horizontal: 10.0, vertical: 4.0),
                    decoration: BoxDecoration(
                      color: Theme.of(context).colorScheme.primary,
                      borderRadius: BorderRadius.circular(12),
                    ),
                    child: Text('Recommandé', fontSize: 12.0, fontWeight: FontWeight.w600, color: Colors.white),
                  ),
                ],
              ),
              SizedBox(height: 4),
              Text('Pour les indépendants et les créateurs.', fontSize: 14.0, color: Colors.grey.shade700),
              SizedBox(height: 16),
              Row(
                crossAxisAlignment: CrossAxisAlignment.end,
                children: [
                  Text('9,99 €', fontSize: 32.0, fontWeight: FontWeight.bold, color: Theme.of(context).colorScheme.primary),
                  SizedBox(width: 4),
                  Text('/ mois', fontSize: 14.0, color: Colors.grey.shade700, padding: EdgeInsets.only(bottom: 6.0)),
                ],
              ),
              SizedBox(height: 16),
              Divider(),
              SizedBox(height: 8),
              Row(
                children: [
                  Icon(Icons.check_circle, color: Colors.green, size: 20.0),
                  SizedBox(width: 8),
                  Text('Projets illimités', fontSize: 14.0, flex: 1),
                ],
              ),
              SizedBox(height: 8),
              Row(
                children: [
                  Icon(Icons.check_circle, color: Colors.green, size: 20.0),
                  SizedBox(width: 8),
                  Text('10 Go de stockage', fontSize: 14.0, flex: 1),
                ],
              ),
              SizedBox(height: 8),
              Row(
                children: [
                  Icon(Icons.check_circle, color: Colors.green, size: 20.0),
                  SizedBox(width: 8),
                  Text('Export sans filigrane', fontSize: 14.0, flex: 1),
                ],
              ),
              SizedBox(height: 8),
              Row(
                children: [
                  Icon(Icons.check_circle, color: Colors.green, size: 20.0),
                  SizedBox(width: 8),
                  Text('Support prioritaire', fontSize: 14.0, flex: 1),
                ],
              ),
              SizedBox(height: 20),
              FilledButton(
                width: double.infinity,
                style: FilledButton.styleFrom(
                  backgroundColor: Theme.of(context).colorScheme.primary,
                  foregroundColor: Colors.white,
                ),
                onPressed: () async {
                  final subscription = await http.post(
                    Uri.parse('https://api.example.com/subscribe'),
                    headers: {'Content-Type': 'application/json'},
                    body: '{"plan": "pro"}',
                  );
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(content: Text('Bienvenue dans l\'offre Pro ! Votre abonnement est activé.')),
                  );
                },
                child: Text('Passer à Pro'),
              ),
            ],
          ),
        ),
        SizedBox(height: 16),

        // Offre Équipe
        Container(
          padding: EdgeInsets.all(20.0),
          decoration: BoxDecoration(
            color: Colors.white,
            border: Border.all(color: Colors.grey.shade300, width: 1.0),
            borderRadius: BorderRadius.circular(16),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('Équipe', fontSize: 20.0, fontWeight: FontWeight.bold),
              SizedBox(height: 4),
              Text('Pour collaborer à plusieurs.', fontSize: 14.0, color: Colors.grey.shade700),
              SizedBox(height: 16),
              Row(
                crossAxisAlignment: CrossAxisAlignment.end,
                children: [
                  Text('29,99 €', fontSize: 32.0, fontWeight: FontWeight.bold),
                  SizedBox(width: 4),
                  Text('/ mois', fontSize: 14.0, color: Colors.grey.shade700, padding: EdgeInsets.only(bottom: 6.0)),
                ],
              ),
              SizedBox(height: 16),
              Divider(),
              SizedBox(height: 8),
              Row(
                children: [
                  Icon(Icons.check_circle, color: Colors.green, size: 20.0),
                  SizedBox(width: 8),
                  Text('Tout ce qui est inclus dans Pro', fontSize: 14.0, flex: 1),
                ],
              ),
              SizedBox(height: 8),
              Row(
                children: [
                  Icon(Icons.check_circle, color: Colors.green, size: 20.0),
                  SizedBox(width: 8),
                  Text('Jusqu\'à 10 membres', fontSize: 14.0, flex: 1),
                ],
              ),
              SizedBox(height: 8),
              Row(
                children: [
                  Icon(Icons.check_circle, color: Colors.green, size: 20.0),
                  SizedBox(width: 8),
                  Text('100 Go de stockage partagé', fontSize: 14.0, flex: 1),
                ],
              ),
              SizedBox(height: 8),
              Row(
                children: [
                  Icon(Icons.check_circle, color: Colors.green, size: 20.0),
                  SizedBox(width: 8),
                  Text('Gestion des rôles et permissions', fontSize: 14.0, flex: 1),
                ],
              ),
              SizedBox(height: 20),
              OutlinedButton(
                width: double.infinity,
                onPressed: () async {
                  final subscription = await http.post(
                    Uri.parse('https://api.example.com/subscribe'),
                    headers: {'Content-Type': 'application/json'},
                    body: '{"plan": "team"}',
                  );
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(content: Text('Votre équipe est prête : l\'offre Équipe est activée.')),
                  );
                },
                child: Text('Choisir Équipe'),
              ),
            ],
          ),
        ),
        SizedBox(height: 24),
      ],
    ),
  ),
);
