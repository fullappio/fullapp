// Réglages : thème, notifications, taille du texte, langue.
final settingsPage = Page(
  name: 'SettingsPage',
  route: '/settings',
  root: Scaffold(
    appBar: AppBar(title: const Text('Réglages')),
    body: ListView(
      children: [
        const Padding(
          padding: EdgeInsets.fromLTRB(16, 16, 16, 8),
          child: Text(
            'APPARENCE',
            style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: Colors.grey),
          ),
        ),
        SwitchListTile(
          title: const Text('Mode sombre'),
          secondary: const Icon(Icons.dark_mode_outlined),
          value: context.watch<AppState>().darkMode,
          onChanged: (value) {
            context.read<AppState>().darkMode = value;
          },
        ),
        ListTile(
          leading: const Icon(Icons.text_fields),
          title: const Text('Taille du texte'),
          subtitle: Slider(
            value: 16,
            min: 12,
            max: 24,
            divisions: 6,
            label: 'Taille',
            onChanged: (value) {},
          ),
        ),
        const Divider(),
        const Padding(
          padding: EdgeInsets.fromLTRB(16, 16, 16, 8),
          child: Text(
            'NOTIFICATIONS',
            style: TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: Colors.grey),
          ),
        ),
        SwitchListTile(
          title: const Text('Notifications push'),
          subtitle: const Text('Promotions et suivi de commande'),
          secondary: const Icon(Icons.notifications_outlined),
          value: context.watch<AppState>().notificationsEnabled,
          onChanged: (value) => context.read<AppState>().notificationsEnabled = value,
        ),
        const Divider(),
        ListTile(
          leading: const Icon(Icons.language),
          title: const Text('Langue'),
          trailing: DropdownButton<String>(
            value: 'fr',
            underline: const SizedBox(),
            items: const [
              DropdownMenuItem(value: 'fr', child: Text('Français')),
              DropdownMenuItem(value: 'en', child: Text('English')),
              DropdownMenuItem(value: 'es', child: Text('Español')),
            ],
            onChanged: (value) {},
          ),
        ),
        const Divider(),
        ListTile(
          leading: const Icon(Icons.info_outline),
          title: const Text('Version'),
          trailing: const Text('1.4.2', style: TextStyle(color: Colors.grey)),
        ),
      ],
    ),
  ),
);
