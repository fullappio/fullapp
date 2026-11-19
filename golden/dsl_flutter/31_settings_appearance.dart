// Réglages d'apparence : interrupteurs en ligne, aperçu de la couleur, réinitialisation.
final appearanceSettingsPage = Page(
  name: 'SettingsPage',
  route: '/settings',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Apparence'),
      backgroundColor: Colors.teal,
      foregroundColor: Colors.white,
    ),
    body: Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        children: [
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
            decoration: BoxDecoration(
              color: Colors.white,
              borderRadius: BorderRadius.circular(12),
              border: Border.all(color: Colors.grey.shade300),
            ),
            child: Column(
              children: [
                Row(
                  children: [
                    const Icon(Icons.dark_mode, color: Colors.teal),
                    const SizedBox(width: 12),
                    const Expanded(child: Text('Thème sombre', style: TextStyle(fontSize: 16))),
                    Switch(
                      value: context.watch<AppState>().darkMode,
                      onChanged: (value) => context.read<AppState>().darkMode = value,
                    ),
                  ],
                ),
                const Divider(),
                Row(
                  children: [
                    const Icon(Icons.notifications_active, color: Colors.teal),
                    const SizedBox(width: 12),
                    const Expanded(child: Text('Notifications', style: TextStyle(fontSize: 16))),
                    Switch(
                      value: context.watch<AppState>().notificationsEnabled,
                      onChanged: (value) => context.read<AppState>().notificationsEnabled = value,
                    ),
                  ],
                ),
                const Divider(),
                Row(
                  children: [
                    const Icon(Icons.animation, color: Colors.teal),
                    const SizedBox(width: 12),
                    const Expanded(child: Text('Réduire les animations', style: TextStyle(fontSize: 16))),
                    Checkbox(value: false, onChanged: (value) {}),
                  ],
                ),
              ],
            ),
          ),
          const SizedBox(height: 24),
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceEvenly,
            children: [
              Container(width: 40, height: 40, decoration: const BoxDecoration(color: Colors.teal, shape: BoxShape.circle)),
              Container(width: 40, height: 40, decoration: const BoxDecoration(color: Color(0xFF6750A4), shape: BoxShape.circle)),
              Container(width: 40, height: 40, decoration: const BoxDecoration(color: Colors.orange, shape: BoxShape.circle)),
              Container(width: 40, height: 40, decoration: BoxDecoration(color: Colors.pink.shade300, shape: BoxShape.circle)),
            ],
          ),
          const Spacer(),
          TextButton.icon(
            onPressed: () {
              context.read<AppState>().darkMode = false;
              context.read<AppState>().notificationsEnabled = true;
              ScaffoldMessenger.of(context).showSnackBar(
                const SnackBar(content: Text('Réglages par défaut restaurés')),
              );
            },
            icon: const Icon(Icons.restore),
            label: const Text('Réinitialiser'),
          ),
        ],
      ),
    ),
  ),
);
