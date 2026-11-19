// À propos : logo, présentation de l'application et liens.
final aboutPage = Page(
  name: 'SettingsPage',
  route: '/settings',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('À propos'),
      centerTitle: true,
      leading: IconButton(
        icon: const Icon(Icons.arrow_back),
        onPressed: () => Navigator.pop(context),
      ),
    ),
    body: SingleChildScrollView(
      padding: const EdgeInsets.all(24),
      child: Column(
        children: [
          Container(
            width: 96,
            height: 96,
            decoration: BoxDecoration(
              color: Theme.of(context).colorScheme.primaryContainer,
              borderRadius: BorderRadius.circular(24),
            ),
            child: Icon(
              Icons.shopping_basket,
              size: 48,
              color: Theme.of(context).colorScheme.primary,
            ),
          ),
          const SizedBox(height: 16),
          Text('ShopEasy', style: Theme.of(context).textTheme.headlineSmall),
          const Text('Version 1.4.2', style: TextStyle(color: Colors.grey)),
          const SizedBox(height: 24),
          const Text(
            'ShopEasy est née de l’envie de rendre le commerce en ligne plus simple, '
            'plus rapide et plus humain. Notre équipe de 12 personnes travaille depuis '
            'Lyon pour vous proposer les meilleurs produits au meilleur prix.',
            textAlign: TextAlign.center,
            style: TextStyle(fontSize: 15, height: 1.6),
          ),
          const SizedBox(height: 32),
          Card(
            child: Column(
              children: [
                ListTile(
                  leading: const Icon(Icons.description_outlined),
                  title: const Text("Conditions d'utilisation"),
                  trailing: const Icon(Icons.open_in_new, size: 18),
                  onTap: () {},
                ),
                const Divider(height: 1),
                ListTile(
                  leading: const Icon(Icons.privacy_tip_outlined),
                  title: const Text('Politique de confidentialité'),
                  trailing: const Icon(Icons.open_in_new, size: 18),
                  onTap: () {},
                ),
                const Divider(height: 1),
                ListTile(
                  leading: const Icon(Icons.star_outline),
                  title: const Text("Noter l'application"),
                  onTap: () async {
                    await actions.trackEvent('rate_app');
                  },
                ),
              ],
            ),
          ),
          const SizedBox(height: 24),
          const Text(
            '© 2026 ShopEasy SAS',
            style: TextStyle(fontSize: 12, color: Colors.grey),
          ),
        ],
      ),
    ),
  ),
);
