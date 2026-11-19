// Tableau de bord compact : objectifs du mois et raccourcis d'administration.
final adminDashboardPage = Page(
  name: 'DashboardPage',
  route: '/dashboard',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Administration'),
      backgroundColor: Theme.of(context).colorScheme.primaryContainer,
      actions: [
        IconButton(
          icon: const Icon(Icons.notifications_none),
          onPressed: () => context.pushNamed('HomePage'),
        ),
        IconButton(
          icon: const Icon(Icons.logout),
          onPressed: () async {
            await actions.logout();
            AppState.instance.isLoggedIn = false;
            context.goNamed('LoginPage');
          },
        ),
      ],
    ),
    body: ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text('Objectif de ventes', style: Theme.of(context).textTheme.titleMedium),
                const SizedBox(height: 12),
                const LinearProgressIndicator(value: 0.68, minHeight: 8),
                const SizedBox(height: 8),
                const Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text('68 %', style: TextStyle(fontWeight: FontWeight.bold)),
                    Text('8 480 € / 12 500 €', style: TextStyle(color: Colors.grey)),
                  ],
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 16),
        Text('Gestion', style: Theme.of(context).textTheme.titleMedium),
        const SizedBox(height: 8),
        Card(
          child: Column(
            children: [
              ListTile(
                leading: const Icon(Icons.inventory_2_outlined),
                title: const Text('Produits'),
                subtitle: const Text('148 références'),
                trailing: const Icon(Icons.chevron_right),
                onTap: () => context.pushNamed('ProductsPage'),
              ),
              const Divider(height: 1),
              ListTile(
                leading: const Icon(Icons.people_outline),
                title: const Text('Clients'),
                subtitle: const Text('2 310 inscrits'),
                trailing: const Icon(Icons.chevron_right),
                onTap: () {
                  ScaffoldMessenger.of(context).showSnackBar(
                    const SnackBar(content: Text('Bientôt disponible')),
                  );
                },
              ),
              const Divider(height: 1),
              ListTile(
                leading: const Icon(Icons.settings_outlined),
                title: const Text('Paramètres de la boutique'),
                trailing: const Icon(Icons.chevron_right),
                onTap: () => context.pushNamed('SettingsPage'),
              ),
            ],
          ),
        ),
      ],
    ),
    floatingActionButton: FloatingActionButton.extended(
      onPressed: () => context.pushNamed('ProductsPage'),
      icon: const Icon(Icons.add),
      label: const Text('Nouveau produit'),
    ),
  ),
);
