// Recherche : champ de recherche, suggestions et résultats.
final searchPage = Page(
  name: 'ProductsPage',
  route: '/products',
  root: Scaffold(
    appBar: AppBar(
      title: const TextField(
        autofocus: true,
        decoration: InputDecoration(
          hintText: 'Rechercher un produit…',
          border: InputBorder.none,
          prefixIcon: Icon(Icons.search),
        ),
      ),
    ),
    body: ListView(
      padding: const EdgeInsets.symmetric(vertical: 8),
      children: [
        const Padding(
          padding: EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          child: Text('Recherches populaires', style: TextStyle(fontWeight: FontWeight.bold)),
        ),
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16),
          child: Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              ActionChip(label: const Text('Baskets'), onPressed: () {}),
              ActionChip(label: const Text('Casque audio'), onPressed: () {}),
              ActionChip(label: const Text('Montre'), onPressed: () {}),
              ActionChip(label: const Text('Sac à dos'), onPressed: () {}),
            ],
          ),
        ),
        const SizedBox(height: 16),
        const Divider(),
        const Padding(
          padding: EdgeInsets.symmetric(horizontal: 16, vertical: 8),
          child: Text('Résultats', style: TextStyle(fontWeight: FontWeight.bold)),
        ),
        ListTile(
          leading: Image.network('https://picsum.photos/id/21/120/120', width: 48, fit: BoxFit.cover),
          title: const Text('Baskets Runner'),
          subtitle: const Text('89,90 €'),
          onTap: () => context.pushNamed('ProductDetailPage'),
        ),
        ListTile(
          leading: Image.network('https://picsum.photos/id/103/120/120', width: 48, fit: BoxFit.cover),
          title: const Text('Baskets montantes cuir'),
          subtitle: const Text('119,00 €'),
          onTap: () => context.pushNamed('ProductDetailPage'),
        ),
        ListTile(
          leading: Image.network('https://picsum.photos/id/250/120/120', width: 48, fit: BoxFit.cover),
          title: const Text('Baskets enfant'),
          subtitle: const Text('39,90 €'),
          onTap: () => context.pushNamed('ProductDetailPage'),
        ),
      ],
    ),
  ),
);
