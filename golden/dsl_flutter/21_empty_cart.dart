// Panier vide : illustration et invitation à découvrir les produits.
final emptyCartPage = Page(
  name: 'CartPage',
  route: '/cart',
  root: Scaffold(
    appBar: AppBar(title: const Text('Panier')),
    body: Center(
      child: Padding(
        padding: const EdgeInsets.all(32),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(Icons.remove_shopping_cart_outlined, size: 96, color: Colors.grey.shade400),
            const SizedBox(height: 24),
            const Text(
              'Votre panier est vide',
              style: TextStyle(fontSize: 20, fontWeight: FontWeight.w600),
            ),
            const SizedBox(height: 8),
            Text(
              'Ajoutez des articles pour les retrouver ici.',
              textAlign: TextAlign.center,
              style: TextStyle(color: Colors.grey.shade600),
            ),
            const SizedBox(height: 32),
            ElevatedButton(
              onPressed: () => Navigator.pushNamed(context, '/products'),
              child: const Text('Découvrir les produits'),
            ),
          ],
        ),
      ),
    ),
  ),
);
