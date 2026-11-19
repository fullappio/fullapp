// Paiement : adresse de livraison, mode de livraison, carte et validation.
final checkoutPage = Page(
  name: 'CartPage',
  route: '/cart',
  root: Scaffold(
    appBar: AppBar(title: const Text('Paiement')),
    body: SingleChildScrollView(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const Text('Adresse de livraison', style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold)),
          const SizedBox(height: 12),
          const TextField(
            decoration: InputDecoration(labelText: 'Adresse', border: OutlineInputBorder()),
          ),
          const SizedBox(height: 12),
          const Row(
            children: [
              Flexible(
                flex: 1,
                child: TextField(
                  keyboardType: TextInputType.number,
                  decoration: InputDecoration(labelText: 'Code postal', border: OutlineInputBorder()),
                ),
              ),
              SizedBox(width: 12),
              Flexible(
                flex: 2,
                child: TextField(
                  decoration: InputDecoration(labelText: 'Ville', border: OutlineInputBorder()),
                ),
              ),
            ],
          ),
          const SizedBox(height: 24),
          const Text('Livraison', style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold)),
          const SizedBox(height: 8),
          DropdownButton<String>(
            value: 'standard',
            isExpanded: true,
            items: const [
              DropdownMenuItem(value: 'standard', child: Text('Standard (2-4 jours) · Offerte')),
              DropdownMenuItem(value: 'express', child: Text('Express (24 h) · 6,90 €')),
              DropdownMenuItem(value: 'relay', child: Text('Point relais · 2,90 €')),
            ],
            onChanged: (value) {},
          ),
          const SizedBox(height: 24),
          const Text('Carte bancaire', style: TextStyle(fontSize: 18, fontWeight: FontWeight.bold)),
          const SizedBox(height: 12),
          const TextField(
            keyboardType: TextInputType.number,
            decoration: InputDecoration(
              labelText: 'Numéro de carte',
              hintText: '1234 5678 9012 3456',
              prefixIcon: Icon(Icons.credit_card),
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 12),
          const Row(
            children: [
              Expanded(
                child: TextField(
                  decoration: InputDecoration(labelText: 'MM/AA', border: OutlineInputBorder()),
                ),
              ),
              SizedBox(width: 12),
              Expanded(
                child: TextField(
                  obscureText: true,
                  keyboardType: TextInputType.number,
                  decoration: InputDecoration(labelText: 'CVC', border: OutlineInputBorder()),
                ),
              ),
            ],
          ),
          const SizedBox(height: 8),
          Row(
            children: [
              Checkbox(value: true, onChanged: (value) {}),
              const Expanded(child: Text('Enregistrer cette carte pour mes prochains achats')),
            ],
          ),
          const SizedBox(height: 24),
          SizedBox(
            width: double.infinity,
            height: 52,
            child: ElevatedButton(
              style: ElevatedButton.styleFrom(
                backgroundColor: Colors.green.shade600,
                foregroundColor: Colors.white,
                textStyle: const TextStyle(fontSize: 16, fontWeight: FontWeight.bold),
              ),
              onPressed: () async {
                await actions.trackEvent('purchase');
                context.read<AppState>().cartCount = 0;
                Navigator.pushNamed(context, '/home');
              },
              child: const Text('Payer 187,90 €'),
            ),
          ),
        ],
      ),
    ),
  ),
);
