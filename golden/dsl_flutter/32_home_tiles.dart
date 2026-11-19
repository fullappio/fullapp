// Accueil en tuiles colorées : accès rapide aux sections de l'app.
final homeTilesPage = Page(
  name: 'HomePage',
  route: '/home',
  root: Scaffold(
    backgroundColor: const Color(0xFFFAFAFA),
    appBar: AppBar(
      title: const Text('Mon espace'),
      actions: [
        IconButton(
          icon: const Icon(Icons.account_circle),
          onPressed: () => Navigator.pushNamed(context, '/profile'),
        ),
      ],
    ),
    body: Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        children: [
          Row(
            children: [
              Expanded(
                child: GestureDetector(
                  onTap: () => Navigator.pushNamed(context, '/products'),
                  child: Container(
                    height: 120,
                    decoration: BoxDecoration(
                      color: const Color(0xFF4F46E5),
                      borderRadius: BorderRadius.circular(16),
                    ),
                    child: const Column(
                      mainAxisAlignment: MainAxisAlignment.center,
                      children: [
                        Icon(Icons.storefront, color: Colors.white, size: 36),
                        SizedBox(height: 8),
                        Text('Boutique', style: TextStyle(color: Colors.white, fontWeight: FontWeight.bold)),
                      ],
                    ),
                  ),
                ),
              ),
              const SizedBox(width: 16),
              Expanded(
                child: GestureDetector(
                  onTap: () => Navigator.pushNamed(context, '/cart'),
                  child: Container(
                    height: 120,
                    decoration: BoxDecoration(
                      color: const Color(0xFFF59E0B),
                      borderRadius: BorderRadius.circular(16),
                    ),
                    child: const Column(
                      mainAxisAlignment: MainAxisAlignment.center,
                      children: [
                        Icon(Icons.shopping_cart, color: Colors.white, size: 36),
                        SizedBox(height: 8),
                        Text('Panier', style: TextStyle(color: Colors.white, fontWeight: FontWeight.bold)),
                      ],
                    ),
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 16),
          Row(
            children: [
              Expanded(
                child: GestureDetector(
                  onTap: () => Navigator.pushNamed(context, '/dashboard'),
                  child: Container(
                    height: 120,
                    decoration: BoxDecoration(
                      color: const Color(0xFF10B981),
                      borderRadius: BorderRadius.circular(16),
                    ),
                    child: const Column(
                      mainAxisAlignment: MainAxisAlignment.center,
                      children: [
                        Icon(Icons.bar_chart, color: Colors.white, size: 36),
                        SizedBox(height: 8),
                        Text('Statistiques', style: TextStyle(color: Colors.white, fontWeight: FontWeight.bold)),
                      ],
                    ),
                  ),
                ),
              ),
              const SizedBox(width: 16),
              Expanded(
                child: GestureDetector(
                  onTap: () => Navigator.pushNamed(context, '/settings'),
                  child: Container(
                    height: 120,
                    decoration: BoxDecoration(
                      color: const Color(0xFFEF4444),
                      borderRadius: BorderRadius.circular(16),
                    ),
                    child: const Column(
                      mainAxisAlignment: MainAxisAlignment.center,
                      children: [
                        Icon(Icons.settings, color: Colors.white, size: 36),
                        SizedBox(height: 8),
                        Text('Réglages', style: TextStyle(color: Colors.white, fontWeight: FontWeight.bold)),
                      ],
                    ),
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 24),
          Card(
            color: Colors.amber.shade100,
            child: const ListTile(
              leading: Icon(Icons.lightbulb_outline, color: Colors.amber),
              title: Text('Astuce du jour'),
              subtitle: Text('Ajoutez des produits à vos favoris pour être prévenu des baisses de prix.'),
            ),
          ),
        ],
      ),
    ),
  ),
);
