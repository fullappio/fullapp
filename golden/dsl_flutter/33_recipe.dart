// FlowCraft page "RecipePage" — edit it, then check it (see dsl/README.md).
final recipePage = Page(
  name: 'RecipePage',
  route: '/recipe',
  root: Scaffold(
    appBar: AppBar(title: Text('Recette'), centerTitle: true),
    backgroundColor: Theme.of(context).colorScheme.primaryBackground,
    body: Column(
      scrollable: true,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Image.network(
          'https://images.unsplash.com/photo-1568571780765-9276ac8b75a2?w=1200',
          width: double.infinity,
          height: 280.0,
          fit: BoxFit.cover,
        ),
        Column(
          padding: EdgeInsets.all(16.0),
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Tarte aux pommes',
              fontSize: 28.0,
              fontWeight: FontWeight.bold,
              color: Theme.of(context).colorScheme.primaryText,
            ),
            SizedBox(height: 12),
            Row(
              children: [
                Icon(Icons.schedule, size: 20.0, color: Theme.of(context).colorScheme.primary),
                SizedBox(width: 6),
                Text('45 min', fontSize: 16.0, color: Theme.of(context).colorScheme.secondaryText),
                SizedBox(width: 24),
                Icon(Icons.people, size: 20.0, color: Theme.of(context).colorScheme.primary),
                SizedBox(width: 6),
                Text('6 personnes', fontSize: 16.0, color: Theme.of(context).colorScheme.secondaryText),
              ],
            ),
            SizedBox(height: 24),
            Text(
              'Ingrédients',
              fontSize: 20.0,
              fontWeight: FontWeight.w600,
              color: Theme.of(context).colorScheme.primaryText,
            ),
            SizedBox(height: 12),
            Row(
              children: [
                Icon(Icons.check_circle, size: 18.0, color: Theme.of(context).colorScheme.secondary),
                SizedBox(width: 8),
                Text('1 pâte brisée', fontSize: 16.0, color: Theme.of(context).colorScheme.primaryText),
              ],
            ),
            SizedBox(height: 8),
            Row(
              children: [
                Icon(Icons.check_circle, size: 18.0, color: Theme.of(context).colorScheme.secondary),
                SizedBox(width: 8),
                Text('5 pommes', fontSize: 16.0, color: Theme.of(context).colorScheme.primaryText),
              ],
            ),
            SizedBox(height: 8),
            Row(
              children: [
                Icon(Icons.check_circle, size: 18.0, color: Theme.of(context).colorScheme.secondary),
                SizedBox(width: 8),
                Text('80 g de sucre', fontSize: 16.0, color: Theme.of(context).colorScheme.primaryText),
              ],
            ),
            SizedBox(height: 8),
            Row(
              children: [
                Icon(Icons.check_circle, size: 18.0, color: Theme.of(context).colorScheme.secondary),
                SizedBox(width: 8),
                Text('30 g de beurre', fontSize: 16.0, color: Theme.of(context).colorScheme.primaryText),
              ],
            ),
            SizedBox(height: 8),
            Row(
              children: [
                Icon(Icons.check_circle, size: 18.0, color: Theme.of(context).colorScheme.secondary),
                SizedBox(width: 8),
                Text('1 cuillère à café de cannelle', fontSize: 16.0, color: Theme.of(context).colorScheme.primaryText),
              ],
            ),
            SizedBox(height: 8),
            Row(
              children: [
                Icon(Icons.check_circle, size: 18.0, color: Theme.of(context).colorScheme.secondary),
                SizedBox(width: 8),
                Text('1 jaune d\'œuf', fontSize: 16.0, color: Theme.of(context).colorScheme.primaryText),
              ],
            ),
            SizedBox(height: 32),
            FilledButton(
              text: 'Ajouter aux favoris',
              width: double.infinity,
              height: 50.0,
              fillColor: Theme.of(context).colorScheme.primary,
              color: Colors.white,
              fontSize: 16.0,
              fontWeight: FontWeight.w600,
              borderRadius: BorderRadius.circular(12),
              onPressed: () {
                context.read<AppState>().favorites.add('Tarte aux pommes');
                ScaffoldMessenger.of(context).showSnackBar(
                  SnackBar(content: Text('Tarte aux pommes ajoutée aux favoris !')),
                );
              },
            ),
          ],
        ),
      ],
    ),
  ),
);
