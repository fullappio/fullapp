// Formulaire de contact : sujet, e-mail, message, envoi.
final contactPage = Page(
  name: 'ProfilePage',
  route: '/profile',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Nous contacter'),
    ),
    body: SingleChildScrollView(
      padding: const EdgeInsets.all(20),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Container(
            padding: const EdgeInsets.all(16),
            decoration: BoxDecoration(
              color: Colors.blue.shade50,
              borderRadius: BorderRadius.circular(12),
              border: Border.all(color: Colors.blue.shade200),
            ),
            child: const Row(
              children: [
                Icon(Icons.support_agent, color: Colors.blue, size: 32),
                SizedBox(width: 12),
                Expanded(
                  child: Text(
                    'Notre équipe vous répond en moins de 24 h, du lundi au vendredi.',
                    style: TextStyle(color: Colors.black87),
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: 24),
          DropdownButtonFormField<String>(
            value: 'commande',
            decoration: const InputDecoration(
              labelText: 'Sujet',
              border: OutlineInputBorder(),
            ),
            items: const [
              DropdownMenuItem(value: 'commande', child: Text('Ma commande')),
              DropdownMenuItem(value: 'paiement', child: Text('Paiement')),
              DropdownMenuItem(value: 'compte', child: Text('Mon compte')),
              DropdownMenuItem(value: 'autre', child: Text('Autre')),
            ],
            onChanged: (value) {},
          ),
          const SizedBox(height: 16),
          const TextField(
            keyboardType: TextInputType.emailAddress,
            decoration: InputDecoration(
              labelText: 'Votre e-mail',
              prefixIcon: Icon(Icons.email_outlined),
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 16),
          const TextField(
            maxLines: 6,
            keyboardType: TextInputType.multiline,
            decoration: InputDecoration(
              labelText: 'Message',
              hintText: 'Décrivez votre demande…',
              alignLabelWithHint: true,
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 24),
          ElevatedButton.icon(
            icon: const Icon(Icons.send),
            label: const Text('Envoyer'),
            style: ElevatedButton.styleFrom(
              padding: const EdgeInsets.symmetric(vertical: 16),
              backgroundColor: Colors.blue,
              foregroundColor: Colors.white,
            ),
            onPressed: () async {
              await actions.trackEvent('contact_form_sent');
              ScaffoldMessenger.of(context).showSnackBar(
                const SnackBar(content: Text('Message envoyé, merci !')),
              );
              Navigator.pop(context);
            },
          ),
        ],
      ),
    ),
  ),
);
