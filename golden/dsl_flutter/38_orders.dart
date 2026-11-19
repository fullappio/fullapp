// FlowCraft page "OrdersPage" — edit it, then check it (see dsl/README.md).
final ordersPage = Page(
  name: 'OrdersPage',
  route: '/orders',
  root: Scaffold(
    appBar: AppBar(title: Text('Mes commandes'), centerTitle: true),
    backgroundColor: Theme.of(context).colorScheme.primaryBackground,
    body: Column(
      scrollable: true,
      padding: EdgeInsets.all(16.0),
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text('Historique des commandes', fontSize: 20.0, fontWeight: FontWeight.bold),
        SizedBox(height: 4.0),
        Text(
          'Touchez une commande pour voir le détail',
          fontSize: 14.0,
          color: Theme.of(context).colorScheme.secondaryText,
        ),
        SizedBox(height: 16.0),

        // Commande 1 — Livrée
        Card(
          elevation: 2.0,
          onTap: () => context.pushNamed('ProductDetailPage'),
          child: Column(
            padding: EdgeInsets.all(16.0),
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Commande #10234', fontSize: 16.0, fontWeight: FontWeight.w600),
                  Container(
                    padding: EdgeInsets.symmetric(horizontal: 10.0, vertical: 4.0),
                    decoration: BoxDecoration(
                      color: Colors.green.shade600,
                      borderRadius: BorderRadius.circular(12.0),
                    ),
                    child: Text('Livrée', fontSize: 12.0, fontWeight: FontWeight.w600, color: Colors.white),
                  ),
                ],
              ),
              SizedBox(height: 8.0),
              Text('12 novembre 2026', fontSize: 14.0, color: Theme.of(context).colorScheme.secondaryText),
              SizedBox(height: 4.0),
              Text(
                '89,90 €',
                fontSize: 18.0,
                fontWeight: FontWeight.bold,
                color: Theme.of(context).colorScheme.primary,
              ),
            ],
          ),
        ),
        SizedBox(height: 12.0),

        // Commande 2 — En cours
        Card(
          elevation: 2.0,
          onTap: () => context.pushNamed('ProductDetailPage'),
          child: Column(
            padding: EdgeInsets.all(16.0),
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Commande #10251', fontSize: 16.0, fontWeight: FontWeight.w600),
                  Container(
                    padding: EdgeInsets.symmetric(horizontal: 10.0, vertical: 4.0),
                    decoration: BoxDecoration(
                      color: Colors.orange.shade600,
                      borderRadius: BorderRadius.circular(12.0),
                    ),
                    child: Text('En cours', fontSize: 12.0, fontWeight: FontWeight.w600, color: Colors.white),
                  ),
                ],
              ),
              SizedBox(height: 8.0),
              Text('16 novembre 2026', fontSize: 14.0, color: Theme.of(context).colorScheme.secondaryText),
              SizedBox(height: 4.0),
              Text(
                '142,50 €',
                fontSize: 18.0,
                fontWeight: FontWeight.bold,
                color: Theme.of(context).colorScheme.primary,
              ),
            ],
          ),
        ),
        SizedBox(height: 12.0),

        // Commande 3 — Annulée
        Card(
          elevation: 2.0,
          onTap: () => context.pushNamed('ProductDetailPage'),
          child: Column(
            padding: EdgeInsets.all(16.0),
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Commande #10198', fontSize: 16.0, fontWeight: FontWeight.w600),
                  Container(
                    padding: EdgeInsets.symmetric(horizontal: 10.0, vertical: 4.0),
                    decoration: BoxDecoration(
                      color: Colors.red.shade600,
                      borderRadius: BorderRadius.circular(12.0),
                    ),
                    child: Text('Annulée', fontSize: 12.0, fontWeight: FontWeight.w600, color: Colors.white),
                  ),
                ],
              ),
              SizedBox(height: 8.0),
              Text('3 novembre 2026', fontSize: 14.0, color: Theme.of(context).colorScheme.secondaryText),
              SizedBox(height: 4.0),
              Text(
                '34,00 €',
                fontSize: 18.0,
                fontWeight: FontWeight.bold,
                color: Theme.of(context).colorScheme.primary,
              ),
            ],
          ),
        ),
        SizedBox(height: 12.0),

        // Commande 4 — Livrée
        Card(
          elevation: 2.0,
          onTap: () => context.pushNamed('ProductDetailPage'),
          child: Column(
            padding: EdgeInsets.all(16.0),
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Commande #10172', fontSize: 16.0, fontWeight: FontWeight.w600),
                  Container(
                    padding: EdgeInsets.symmetric(horizontal: 10.0, vertical: 4.0),
                    decoration: BoxDecoration(
                      color: Colors.green.shade600,
                      borderRadius: BorderRadius.circular(12.0),
                    ),
                    child: Text('Livrée', fontSize: 12.0, fontWeight: FontWeight.w600, color: Colors.white),
                  ),
                ],
              ),
              SizedBox(height: 8.0),
              Text('24 octobre 2026', fontSize: 14.0, color: Theme.of(context).colorScheme.secondaryText),
              SizedBox(height: 4.0),
              Text(
                '215,00 €',
                fontSize: 18.0,
                fontWeight: FontWeight.bold,
                color: Theme.of(context).colorScheme.primary,
              ),
            ],
          ),
        ),
      ],
    ),
  ),
);
