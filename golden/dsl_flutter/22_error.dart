// Page d'erreur réseau : message et bouton pour réessayer.
final errorPage = Page(
  name: 'HomePage',
  route: '/home',
  root: Scaffold(
    backgroundColor: Colors.white,
    body: SafeArea(
      child: Center(
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 40),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Container(
                padding: const EdgeInsets.all(24),
                decoration: BoxDecoration(
                  color: Colors.red.shade50,
                  shape: BoxShape.circle,
                ),
                child: Icon(Icons.wifi_off_rounded, size: 64, color: Colors.red.shade400),
              ),
              const SizedBox(height: 32),
              const Text(
                'Oups, pas de connexion',
                textAlign: TextAlign.center,
                style: TextStyle(fontSize: 22, fontWeight: FontWeight.bold),
              ),
              const SizedBox(height: 12),
              const Text(
                'Vérifiez votre connexion internet puis réessayez.',
                textAlign: TextAlign.center,
                style: TextStyle(fontSize: 15, color: Colors.black54),
              ),
              const SizedBox(height: 32),
              FilledButton.icon(
                onPressed: () => context.goNamed('HomePage'),
                icon: const Icon(Icons.refresh),
                label: const Text('Réessayer'),
              ),
              const SizedBox(height: 8),
              TextButton(
                onPressed: () => context.goNamed('SettingsPage'),
                child: const Text('Ouvrir les réglages'),
              ),
            ],
          ),
        ),
      ),
    ),
  ),
);
