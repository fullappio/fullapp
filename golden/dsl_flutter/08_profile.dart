// Profil : avatar, informations et déconnexion.
final profilePage = Page(
  name: 'ProfilePage',
  route: '/profile',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Mon profil'),
      actions: [
        IconButton(
          icon: const Icon(Icons.settings),
          onPressed: () => context.pushNamed('SettingsPage'),
        ),
      ],
    ),
    body: ListView(
      children: [
        const SizedBox(height: 24),
        const Center(
          child: CircleAvatar(
            radius: 48,
            backgroundImage: NetworkImage('https://i.pravatar.cc/300?img=12'),
          ),
        ),
        const SizedBox(height: 12),
        const Center(
          child: Text(
            'Camille Martin',
            style: TextStyle(fontSize: 22, fontWeight: FontWeight.bold),
          ),
        ),
        const Center(
          child: Text('camille.martin@exemple.com', style: TextStyle(color: Colors.grey)),
        ),
        const SizedBox(height: 24),
        const Divider(),
        ListTile(
          leading: const Icon(Icons.shopping_bag_outlined),
          title: const Text('Mes commandes'),
          trailing: const Icon(Icons.chevron_right),
          onTap: () => context.pushNamed('DashboardPage'),
        ),
        ListTile(
          leading: const Icon(Icons.favorite_outline),
          title: const Text('Mes favoris'),
          trailing: const Icon(Icons.chevron_right),
          onTap: () => context.pushNamed('ProductsPage'),
        ),
        ListTile(
          leading: const Icon(Icons.location_on_outlined),
          title: const Text('Adresses'),
          trailing: const Icon(Icons.chevron_right),
          onTap: () {},
        ),
        ListTile(
          leading: const Icon(Icons.settings_outlined),
          title: const Text('Réglages'),
          trailing: const Icon(Icons.chevron_right),
          onTap: () => context.pushNamed('SettingsPage'),
        ),
        const Divider(),
        ListTile(
          leading: const Icon(Icons.logout, color: Colors.red),
          title: const Text('Se déconnecter', style: TextStyle(color: Colors.red)),
          onTap: () async {
            await actions.logout();
            context.read<AppState>().isLoggedIn = false;
            context.goNamed('LoginPage');
          },
        ),
      ],
    ),
  ),
);
