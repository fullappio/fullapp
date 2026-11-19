// Variante de la connexion avec un indicateur de chargement sur le bouton.
final loginPageLoading = Page(
  name: 'LoginPage',
  route: '/login',
  root: Scaffold(
    appBar: AppBar(title: const Text('Se connecter'), centerTitle: true),
    body: Padding(
      padding: const EdgeInsets.all(24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const SizedBox(height: 24),
          const TextField(
            decoration: InputDecoration(
              labelText: 'E-mail',
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 16),
          const TextField(
            obscureText: true,
            decoration: InputDecoration(
              labelText: 'Mot de passe',
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 24),
          SizedBox(
            height: 50,
            child: ElevatedButton(
              onPressed: () async {
                await actions.trackEvent('login');
                context.read<AppState>().isLoggedIn = true;
                context.goNamed('HomePage');
              },
              child: isLoading
                  ? const SizedBox(
                      width: 22,
                      height: 22,
                      child: CircularProgressIndicator(strokeWidth: 2),
                    )
                  : const Text('Connexion'),
            ),
          ),
          const SizedBox(height: 16),
          TextButton(
            onPressed: () => context.pushNamed('SignupPage'),
            child: const Text('Pas de compte ? Inscrivez-vous'),
          ),
        ],
      ),
    ),
  ),
);
