// Panier : articles, récapitulatif et paiement.
final cartPage = Page(
  name: 'CartPage',
  route: '/cart',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Mon panier'),
      actions: [
        TextButton(
          onPressed: () {
            context.read<AppState>().cartCount = 0;
            ScaffoldMessenger.of(context).showSnackBar(
              const SnackBar(content: Text('Panier vidé')),
            );
          },
          child: const Text('Vider'),
        ),
      ],
    ),
    body: Column(
      children: [
        Expanded(
          child: ListView(
            children: [
              ListTile(
                leading: const CircleAvatar(
                  backgroundImage: NetworkImage('https://picsum.photos/id/21/100/100'),
                ),
                title: const Text('Baskets Runner'),
                subtitle: const Text('Taille 42 · Qté 1'),
                trailing: const Text('89,90 €', style: TextStyle(fontWeight: FontWeight.bold)),
              ),
              const Divider(height: 1),
              ListTile(
                leading: const CircleAvatar(
                  backgroundImage: NetworkImage('https://picsum.photos/id/26/100/100'),
                ),
                title: const Text('Lunettes de soleil'),
                subtitle: const Text('Qté 2'),
                trailing: const Text('98,00 €', style: TextStyle(fontWeight: FontWeight.bold)),
              ),
              const Divider(height: 1),
            ],
          ),
        ),
        Container(
          padding: const EdgeInsets.all(16),
          decoration: BoxDecoration(
            color: Colors.white,
            boxShadow: [
              BoxShadow(
                color: Colors.black.withOpacity(0.08),
                blurRadius: 10,
                offset: const Offset(0, -2),
              ),
            ],
          ),
          child: SafeArea(
            top: false,
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                const Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text('Sous-total'),
                    Text('187,90 €'),
                  ],
                ),
                const SizedBox(height: 4),
                const Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text('Livraison'),
                    Text('Offerte', style: TextStyle(color: Colors.green)),
                  ],
                ),
                const Divider(height: 24),
                const Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text('Total', style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold)),
                    Text('187,90 €', style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold)),
                  ],
                ),
                const SizedBox(height: 16),
                SizedBox(
                  width: double.infinity,
                  child: ElevatedButton(
                    onPressed: () async {
                      await actions.trackEvent('checkout');
                      Navigator.pushNamed(context, '/home');
                    },
                    child: const Text('Passer la commande'),
                  ),
                ),
              ],
            ),
          ),
        ),
      ],
    ),
  ),
);
