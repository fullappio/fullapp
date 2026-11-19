// Accueil boutique : bannière promotionnelle, catégories et nouveautés.
final homeFeedPage = Page(
  name: 'HomePage',
  route: '/home',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('ShopEasy', style: TextStyle(fontWeight: FontWeight.bold)),
      actions: [
        IconButton(
          icon: const Icon(Icons.search),
          onPressed: () => context.pushNamed('ProductsPage'),
        ),
        IconButton(
          icon: const Icon(Icons.shopping_cart_outlined),
          onPressed: () => context.pushNamed('CartPage'),
        ),
      ],
    ),
    body: SingleChildScrollView(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Container(
            margin: const EdgeInsets.all(16),
            height: 160,
            decoration: BoxDecoration(
              borderRadius: BorderRadius.circular(16),
              image: const DecorationImage(
                image: NetworkImage('https://picsum.photos/id/180/800/400'),
                fit: BoxFit.cover,
              ),
            ),
            child: Container(
              padding: const EdgeInsets.all(16),
              alignment: Alignment.bottomLeft,
              decoration: BoxDecoration(
                borderRadius: BorderRadius.circular(16),
                color: Colors.black.withOpacity(0.35),
              ),
              child: const Text(
                'Soldes d’hiver\njusqu’à -50 %',
                style: TextStyle(color: Colors.white, fontSize: 22, fontWeight: FontWeight.bold),
              ),
            ),
          ),
          const Padding(
            padding: EdgeInsets.symmetric(horizontal: 16),
            child: Text('Catégories', style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold)),
          ),
          const SizedBox(height: 12),
          SizedBox(
            height: 90,
            child: ListView(
              scrollDirection: Axis.horizontal,
              padding: const EdgeInsets.symmetric(horizontal: 12),
              children: const [
                Padding(
                  padding: EdgeInsets.symmetric(horizontal: 8),
                  child: Column(
                    children: [
                      CircleAvatar(radius: 28, child: Icon(Icons.checkroom)),
                      SizedBox(height: 6),
                      Text('Mode'),
                    ],
                  ),
                ),
                Padding(
                  padding: EdgeInsets.symmetric(horizontal: 8),
                  child: Column(
                    children: [
                      CircleAvatar(radius: 28, child: Icon(Icons.headphones)),
                      SizedBox(height: 6),
                      Text('Audio'),
                    ],
                  ),
                ),
                Padding(
                  padding: EdgeInsets.symmetric(horizontal: 8),
                  child: Column(
                    children: [
                      CircleAvatar(radius: 28, child: Icon(Icons.chair)),
                      SizedBox(height: 6),
                      Text('Maison'),
                    ],
                  ),
                ),
                Padding(
                  padding: EdgeInsets.symmetric(horizontal: 8),
                  child: Column(
                    children: [
                      CircleAvatar(radius: 28, child: Icon(Icons.sports_basketball)),
                      SizedBox(height: 6),
                      Text('Sport'),
                    ],
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: 16),
          const Padding(
            padding: EdgeInsets.symmetric(horizontal: 16),
            child: Text('Nouveautés', style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold)),
          ),
          ListTile(
            leading: Image.network('https://picsum.photos/id/225/100/100', width: 56, fit: BoxFit.cover),
            title: const Text('Thé vert bio'),
            subtitle: const Text('12,90 €'),
            onTap: () => context.pushNamed('ProductDetailPage'),
          ),
          ListTile(
            leading: Image.network('https://picsum.photos/id/312/100/100', width: 56, fit: BoxFit.cover),
            title: const Text('Miel de lavande'),
            subtitle: const Text('9,50 €'),
            onTap: () => context.pushNamed('ProductDetailPage'),
          ),
        ],
      ),
    ),
    floatingActionButton: FloatingActionButton(
      onPressed: () => context.pushNamed('CartPage'),
      child: const Icon(Icons.shopping_bag_outlined),
    ),
  ),
);
