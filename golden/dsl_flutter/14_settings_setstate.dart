// Variante des réglages : une case à cocher gérée avec setState.
final settingsPageLocal = Page(
  name: 'SettingsPage',
  route: '/settings',
  root: Scaffold(
    appBar: AppBar(title: const Text('Préférences')),
    body: Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('Confidentialité', style: Theme.of(context).textTheme.titleLarge),
          const SizedBox(height: 8),
          CheckboxListTile(
            title: const Text('Partager des statistiques anonymes'),
            subtitle: const Text("Aide-nous à améliorer l'application"),
            value: shareStats,
            onChanged: (value) => setState(() => shareStats = value ?? false),
          ),
          SwitchListTile(
            title: const Text('Notifications'),
            value: context.watch<AppState>().notificationsEnabled,
            onChanged: (value) {
              context.read<AppState>().notificationsEnabled = value;
            },
          ),
          const Spacer(),
          SizedBox(
            width: double.infinity,
            child: FilledButton(
              onPressed: () {
                ScaffoldMessenger.of(context).showSnackBar(
                  const SnackBar(content: Text('Préférences enregistrées')),
                );
                context.pop();
              },
              child: const Text('Enregistrer'),
            ),
          ),
        ],
      ),
    ),
  ),
);
