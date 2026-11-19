// Liste de produits sous forme de cartes, avec un accès au panier.
final productsPage = Page(
  name: 'ProductsPage',
  route: '/products',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Produits'),
      actions: [
        IconButton(
          icon: const Icon(Icons.filter_list),
          onPressed: () {
            ScaffoldMessenger.of(context).showSnackBar(
              const SnackBar(content: Text('Filtres bientôt disponibles')),
            );
          },
        ),
        IconButton(
          icon: const Icon(Icons.shopping_cart_outlined),
          onPressed: () => Navigator.pushNamed(context, '/cart'),
        ),
      ],
    ),
    body: ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Card(
          child: ListTile(
            leading: ClipRRect(
              borderRadius: BorderRadius.circular(8),
              child: Image.network(
                'https://picsum.photos/id/21/200/200',
                width: 56,
                height: 56,
                fit: BoxFit.cover,
              ),
            ),
            title: const Text('Baskets Runner'),
            subtitle: const Text('89,90 €'),
            trailing: const Icon(Icons.chevron_right),
            onTap: () => Navigator.pushNamed(context, '/productDetail'),
          ),
        ),
        Card(
          child: ListTile(
            leading: ClipRRect(
              borderRadius: BorderRadius.circular(8),
              child: Image.network(
                'https://picsum.photos/id/26/200/200',
                width: 56,
                height: 56,
                fit: BoxFit.cover,
              ),
            ),
            title: const Text('Lunettes de soleil'),
            subtitle: const Text('49,00 €'),
            trailing: const Icon(Icons.chevron_right),
            onTap: () => Navigator.pushNamed(context, '/productDetail'),
          ),
        ),
        Card(
          child: ListTile(
            leading: ClipRRect(
              borderRadius: BorderRadius.circular(8),
              child: Image.network(
                'https://picsum.photos/id/30/200/200',
                width: 56,
                height: 56,
                fit: BoxFit.cover,
              ),
            ),
            title: const Text('Tasse en céramique'),
            subtitle: const Text('14,50 €'),
            trailing: const Icon(Icons.chevron_right),
            onTap: () => Navigator.pushNamed(context, '/productDetail'),
          ),
        ),
        Card(
          child: ListTile(
            leading: ClipRRect(
              borderRadius: BorderRadius.circular(8),
              child: Image.network(
                'https://picsum.photos/id/96/200/200',
                width: 56,
                height: 56,
                fit: BoxFit.cover,
              ),
            ),
            title: const Text('Sac à dos urbain'),
            subtitle: const Text('65,00 €'),
            trailing: const Icon(Icons.chevron_right),
            onTap: () => Navigator.pushNamed(context, '/productDetail'),
          ),
        ),
      ],
    ),
  ),
);
