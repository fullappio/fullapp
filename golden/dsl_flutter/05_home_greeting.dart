// Accueil : salutation personnalisée et raccourcis.
final homePage = Page(
  name: 'HomePage',
  route: '/home',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Accueil'),
      actions: [
        IconButton(
          icon: const Icon(Icons.person),
          onPressed: () => context.pushNamed('ProfilePage'),
        ),
      ],
    ),
    body: Padding(
      padding: const EdgeInsets.all(20),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            'Bonjour ${context.watch<AppState>().userName} 👋',
            style: Theme.of(context).textTheme.headlineSmall,
          ),
          const SizedBox(height: 8),
          const Text(
            'Que souhaitez-vous faire aujourd’hui ?',
            style: TextStyle(fontSize: 16, color: Colors.grey),
          ),
          const SizedBox(height: 24),
          Card(
            child: ListTile(
              leading: const Icon(Icons.storefront, color: Colors.indigo),
              title: const Text('Parcourir les produits'),
              trailing: const Icon(Icons.arrow_forward_ios, size: 16),
              onTap: () => context.pushNamed('ProductsPage'),
            ),
          ),
          Card(
            child: ListTile(
              leading: const Icon(Icons.shopping_cart, color: Colors.orange),
              title: const Text('Voir mon panier'),
              trailing: const Icon(Icons.arrow_forward_ios, size: 16),
              onTap: () => context.pushNamed('CartPage'),
            ),
          ),
          Card(
            child: ListTile(
              leading: const Icon(Icons.settings, color: Colors.blueGrey),
              title: const Text('Réglages'),
              trailing: const Icon(Icons.arrow_forward_ios, size: 16),
              onTap: () => context.pushNamed('SettingsPage'),
            ),
          ),
        ],
      ),
    ),
  ),
);
