// Tableau de bord : indicateurs clés et activité récente.
final dashboardPage = Page(
  name: 'DashboardPage',
  route: '/dashboard',
  root: Scaffold(
    backgroundColor: const Color(0xFFF7F8FA),
    appBar: AppBar(
      title: const Text('Tableau de bord'),
      backgroundColor: Colors.white,
      actions: [
        IconButton(
          icon: const Icon(Icons.refresh),
          onPressed: () {
            ScaffoldMessenger.of(context).showSnackBar(
              const SnackBar(content: Text('Données actualisées')),
            );
          },
        ),
      ],
    ),
    body: SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Expanded(
                child: Container(
                  padding: const EdgeInsets.all(16),
                  decoration: BoxDecoration(
                    color: Colors.white,
                    borderRadius: BorderRadius.circular(12),
                    boxShadow: [
                      BoxShadow(
                        color: Colors.black.withOpacity(0.05),
                        blurRadius: 8,
                        offset: const Offset(0, 2),
                      ),
                    ],
                  ),
                  child: const Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Icon(Icons.euro, color: Colors.green),
                      SizedBox(height: 8),
                      Text('12 480 €', style: TextStyle(fontSize: 22, fontWeight: FontWeight.bold)),
                      Text("Chiffre d'affaires", style: TextStyle(color: Colors.grey)),
                    ],
                  ),
                ),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Container(
                  padding: const EdgeInsets.all(16),
                  decoration: BoxDecoration(
                    color: Colors.white,
                    borderRadius: BorderRadius.circular(12),
                    boxShadow: [
                      BoxShadow(
                        color: Colors.black.withOpacity(0.05),
                        blurRadius: 8,
                        offset: const Offset(0, 2),
                      ),
                    ],
                  ),
                  child: const Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Icon(Icons.shopping_bag, color: Colors.blue),
                      SizedBox(height: 8),
                      Text('342', style: TextStyle(fontSize: 22, fontWeight: FontWeight.bold)),
                      Text('Commandes', style: TextStyle(color: Colors.grey)),
                    ],
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 24),
          Text('Activité récente', style: Theme.of(context).textTheme.titleLarge),
          const SizedBox(height: 12),
          Card(
            elevation: 0,
            shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(12),
              side: BorderSide(color: Colors.grey.shade200),
            ),
            child: Column(
              children: const [
                ListTile(
                  leading: CircleAvatar(child: Icon(Icons.person_add)),
                  title: Text('Nouveau client inscrit'),
                  subtitle: Text('Il y a 5 min'),
                ),
                Divider(height: 1),
                ListTile(
                  leading: CircleAvatar(child: Icon(Icons.receipt_long)),
                  title: Text('Commande #1042 payée'),
                  subtitle: Text('Il y a 12 min'),
                ),
                Divider(height: 1),
                ListTile(
                  leading: CircleAvatar(child: Icon(Icons.local_shipping)),
                  title: Text('Commande #1039 expédiée'),
                  subtitle: Text('Il y a 1 h'),
                ),
              ],
            ),
          ),
        ],
      ),
    ),
  ),
);
