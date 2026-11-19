// Page de connexion : e-mail, mot de passe, bouton.
final loginPage = Page(
  name: 'LoginPage',
  route: '/login',
  root: Scaffold(
    appBar: AppBar(title: const Text('Connexion')),
    body: Padding(
      padding: const EdgeInsets.all(24),
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const Icon(Icons.lock_outline, size: 64, color: Colors.deepPurple),
          const SizedBox(height: 16),
          Text(
            'Bon retour !',
            textAlign: TextAlign.center,
            style: Theme.of(context).textTheme.headlineSmall,
          ),
          const SizedBox(height: 32),
          const TextField(
            keyboardType: TextInputType.emailAddress,
            decoration: InputDecoration(
              labelText: 'E-mail',
              hintText: 'vous@exemple.com',
              prefixIcon: Icon(Icons.email_outlined),
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 16),
          const TextField(
            obscureText: true,
            decoration: InputDecoration(
              labelText: 'Mot de passe',
              prefixIcon: Icon(Icons.lock),
              border: OutlineInputBorder(),
            ),
          ),
          Align(
            alignment: Alignment.centerRight,
            child: TextButton(
              onPressed: () {
                ScaffoldMessenger.of(context).showSnackBar(
                  const SnackBar(content: Text('Un lien de réinitialisation vous a été envoyé')),
                );
              },
              child: const Text('Mot de passe oublié ?'),
            ),
          ),
          const SizedBox(height: 8),
          FilledButton(
            onPressed: () {
              context.read<AppState>().isLoggedIn = true;
              context.goNamed('HomePage');
            },
            child: const Text('Se connecter'),
          ),
          const SizedBox(height: 16),
          Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              const Text('Pas encore de compte ?'),
              TextButton(
                onPressed: () => context.pushNamed('SignupPage'),
                child: const Text('Créer un compte'),
              ),
            ],
          ),
        ],
      ),
    ),
  ),
);
