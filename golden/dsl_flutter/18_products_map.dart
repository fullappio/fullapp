// Variante de la liste de produits, générée à partir d'une liste.
final productsPageGenerated = Page(
  name: 'ProductsPage',
  route: '/products',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Nos produits'),
      actions: [
        IconButton(
          icon: const Icon(Icons.shopping_cart),
          onPressed: () => context.pushNamed('CartPage'),
        ),
      ],
    ),
    body: ListView(
      padding: const EdgeInsets.symmetric(vertical: 8),
      children: products
          .map(
            (p) => ListTile(
              leading: CircleAvatar(backgroundImage: NetworkImage(p.imageUrl)),
              title: Text(p.name),
              subtitle: Text(p.price),
              trailing: const Icon(Icons.chevron_right),
              onTap: () => context.pushNamed('ProductDetailPage'),
            ),
          )
          .toList(),
    ),
    floatingActionButton: FloatingActionButton(
      onPressed: () => context.pushNamed('CartPage'),
      child: const Icon(Icons.shopping_bag),
    ),
  ),
);
