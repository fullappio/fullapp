// Mot de passe oublié : e-mail et envoi du lien de réinitialisation.
final forgotPasswordPage = Page(
  name: 'LoginPage',
  route: '/login',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Mot de passe oublié'),
      leading: IconButton(
        icon: const Icon(Icons.close),
        onPressed: () => context.pop(),
      ),
    ),
    body: Padding(
      padding: const EdgeInsets.symmetric(horizontal: 24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const SizedBox(height: 32),
          Icon(Icons.lock_reset, size: 72, color: Theme.of(context).colorScheme.primary),
          const SizedBox(height: 24),
          Text(
            'Réinitialiser le mot de passe',
            style: Theme.of(context).textTheme.headlineSmall?.copyWith(fontWeight: FontWeight.bold),
          ),
          const SizedBox(height: 8),
          Text(
            'Saisissez l’adresse e-mail de votre compte. Nous vous enverrons un lien pour choisir un nouveau mot de passe.',
            style: Theme.of(context).textTheme.bodyMedium,
          ),
          const SizedBox(height: 32),
          const TextField(
            keyboardType: TextInputType.emailAddress,
            decoration: InputDecoration(
              labelText: 'E-mail',
              prefixIcon: Icon(Icons.mail_outline),
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 24),
          SizedBox(
            width: double.infinity,
            height: 48,
            child: FilledButton(
              onPressed: () async {
                await actions.trackEvent('password_reset_requested');
                ScaffoldMessenger.of(context).showSnackBar(
                  const SnackBar(content: Text('E-mail envoyé ! Vérifiez votre boîte de réception.')),
                );
                context.pop();
              },
              child: const Text('Envoyer le lien'),
            ),
          ),
        ],
      ),
    ),
  ),
);
