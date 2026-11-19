// Notifications : liste des dernières alertes, marquer tout comme lu.
final notificationsPage = Page(
  name: 'HomePage',
  route: '/home',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Notifications'),
      actions: [
        TextButton(
          onPressed: () {
            ScaffoldMessenger.of(context).showSnackBar(
              const SnackBar(content: Text('Toutes les notifications sont lues')),
            );
          },
          child: const Text('Tout lire'),
        ),
      ],
    ),
    body: ListView(
      children: [
        Container(
          color: Colors.indigo.shade50,
          child: ListTile(
            leading: const CircleAvatar(
              backgroundColor: Colors.indigo,
              child: Icon(Icons.local_shipping, color: Colors.white),
            ),
            title: const Text('Votre commande est en route', style: TextStyle(fontWeight: FontWeight.bold)),
            subtitle: const Text('Livraison prévue demain avant 13 h'),
            trailing: const Text('9:41', style: TextStyle(fontSize: 12, color: Colors.grey)),
            onTap: () => context.pushNamed('CartPage'),
          ),
        ),
        const Divider(height: 1),
        Container(
          color: Colors.indigo.shade50,
          child: ListTile(
            leading: const CircleAvatar(
              backgroundColor: Colors.orange,
              child: Icon(Icons.local_offer, color: Colors.white),
            ),
            title: const Text('-20 % sur les accessoires', style: TextStyle(fontWeight: FontWeight.bold)),
            subtitle: const Text("Offre valable jusqu'à dimanche"),
            trailing: const Text('Hier', style: TextStyle(fontSize: 12, color: Colors.grey)),
            onTap: () => context.pushNamed('ProductsPage'),
          ),
        ),
        const Divider(height: 1),
        ListTile(
          leading: CircleAvatar(
            backgroundColor: Colors.grey.shade300,
            child: const Icon(Icons.check, color: Colors.black54),
          ),
          title: const Text('Paiement confirmé'),
          subtitle: const Text('Commande #1038 · 187,90 €'),
          trailing: const Text('Lun.', style: TextStyle(fontSize: 12, color: Colors.grey)),
        ),
        const Divider(height: 1),
        ListTile(
          leading: CircleAvatar(
            backgroundColor: Colors.grey.shade300,
            child: const Icon(Icons.person, color: Colors.black54),
          ),
          title: const Text('Bienvenue sur ShopEasy !'),
          subtitle: const Text('Complétez votre profil pour gagner 5 €'),
          trailing: const Text('12 nov.', style: TextStyle(fontSize: 12, color: Colors.grey)),
          onTap: () => context.pushNamed('ProfilePage'),
        ),
      ],
    ),
  ),
);
