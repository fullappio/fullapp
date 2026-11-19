// Variante du détail produit : image à 80 % de la largeur de l'écran.
final productDetailPageWide = Page(
  name: 'ProductDetailPage',
  route: '/productDetail',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Casque sans fil'),
      actions: [
        IconButton(
          icon: const Icon(Icons.share),
          onPressed: () async {
            await actions.trackEvent('share_product');
          },
        ),
      ],
    ),
    body: SingleChildScrollView(
      padding: const EdgeInsets.symmetric(vertical: 24),
      child: Column(
        children: [
          Center(
            child: ClipRRect(
              borderRadius: BorderRadius.circular(16),
              child: Image.network(
                'https://picsum.photos/id/119/800/800',
                width: MediaQuery.of(context).size.width * 0.8,
                fit: BoxFit.cover,
              ),
            ),
          ),
          const SizedBox(height: 24),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 24),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                const Text(
                  'Casque sans fil à réduction de bruit',
                  style: TextStyle(fontSize: 22, fontWeight: FontWeight.bold),
                ),
                const SizedBox(height: 8),
                const Text('149,00 €', style: TextStyle(fontSize: 20, color: Colors.teal)),
                const SizedBox(height: 16),
                const Text(
                  '30 heures d’autonomie, réduction de bruit active et coussinets à mémoire de forme.',
                  style: TextStyle(height: 1.5),
                ),
                const SizedBox(height: 24),
                Row(
                  children: [
                    Expanded(
                      child: OutlinedButton(
                        onPressed: () => context.pop(),
                        child: const Text('Retour'),
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: FilledButton(
                        onPressed: () {
                          context.read<AppState>().cartCount = 1;
                          context.pushNamed('CartPage');
                        },
                        child: const Text('Acheter'),
                      ),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ],
      ),
    ),
  ),
);
