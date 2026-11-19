// FAQ : questions fréquentes dépliables et lien vers le support.
final faqPage = Page(
  name: 'SettingsPage',
  route: '/settings',
  root: Scaffold(
    appBar: AppBar(title: const Text('Questions fréquentes')),
    body: ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text('Comment pouvons-nous vous aider ?', style: Theme.of(context).textTheme.titleLarge),
        const SizedBox(height: 16),
        const Card(
          child: ExpansionTile(
            leading: Icon(Icons.local_shipping_outlined),
            title: Text('Quels sont les délais de livraison ?'),
            childrenPadding: EdgeInsets.fromLTRB(16, 0, 16, 16),
            children: [
              Text('La livraison standard prend 2 à 4 jours ouvrés. La livraison express arrive en 24 h.'),
            ],
          ),
        ),
        const Card(
          child: ExpansionTile(
            leading: Icon(Icons.assignment_return_outlined),
            title: Text('Comment retourner un article ?'),
            childrenPadding: EdgeInsets.fromLTRB(16, 0, 16, 16),
            children: [
              Text('Vous disposez de 30 jours pour retourner un article depuis la rubrique « Mes commandes ».'),
            ],
          ),
        ),
        const Card(
          child: ExpansionTile(
            leading: Icon(Icons.payment_outlined),
            title: Text('Quels moyens de paiement acceptez-vous ?'),
            childrenPadding: EdgeInsets.fromLTRB(16, 0, 16, 16),
            children: [
              Text('Carte bancaire, PayPal, Apple Pay et Google Pay.'),
            ],
          ),
        ),
        const Card(
          child: ExpansionTile(
            leading: Icon(Icons.lock_outline),
            title: Text('Mes données sont-elles protégées ?'),
            childrenPadding: EdgeInsets.fromLTRB(16, 0, 16, 16),
            children: [
              Text('Oui, toutes les transactions sont chiffrées et nous ne revendons jamais vos données.'),
            ],
          ),
        ),
        const SizedBox(height: 24),
        Center(
          child: OutlinedButton.icon(
            icon: const Icon(Icons.chat_bubble_outline),
            label: const Text('Contacter le support'),
            onPressed: () => Navigator.pushNamed(context, '/profile'),
          ),
        ),
      ],
    ),
  ),
);
