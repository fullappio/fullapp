// Onboarding, étape 2 : choix des centres d'intérêt et des notifications.
final onboardingInterestsPage = Page(
  name: 'OnboardingPage',
  route: '/onboarding',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Étape 2 sur 3'),
      centerTitle: true,
      leading: IconButton(
        icon: const Icon(Icons.arrow_back_ios_new),
        onPressed: () => Navigator.pop(context),
      ),
    ),
    body: SafeArea(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const Padding(
            padding: EdgeInsets.all(16),
            child: Text(
              "Qu'est-ce qui vous intéresse ?",
              style: TextStyle(fontSize: 24, fontWeight: FontWeight.bold),
            ),
          ),
          Expanded(
            child: ListView(
              children: [
                CheckboxListTile(
                  value: true,
                  onChanged: (value) {},
                  secondary: const Icon(Icons.checkroom),
                  title: const Text('Mode et vêtements'),
                ),
                CheckboxListTile(
                  value: false,
                  onChanged: (value) {},
                  secondary: const Icon(Icons.devices),
                  title: const Text('High-tech'),
                ),
                CheckboxListTile(
                  value: true,
                  onChanged: (value) {},
                  secondary: const Icon(Icons.kitchen),
                  title: const Text('Cuisine'),
                ),
                CheckboxListTile(
                  value: false,
                  onChanged: (value) {},
                  secondary: const Icon(Icons.spa),
                  title: const Text('Beauté et bien-être'),
                ),
                const Divider(),
                SwitchListTile(
                  title: const Text('Recevoir les bons plans'),
                  subtitle: const Text('Une notification par semaine, maximum'),
                  value: AppState.instance.notificationsEnabled,
                  onChanged: (value) {
                    AppState.instance.notificationsEnabled = value;
                  },
                ),
              ],
            ),
          ),
          Padding(
            padding: const EdgeInsets.all(16),
            child: Row(
              children: [
                Expanded(
                  child: OutlinedButton(
                    onPressed: () => Navigator.pushNamed(context, '/home'),
                    child: const Text('Plus tard'),
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: FilledButton(
                    onPressed: () async {
                      await actions.trackEvent('onboarding_interests');
                      Navigator.pushNamed(context, '/home');
                    },
                    child: const Text('Continuer'),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    ),
  ),
);
