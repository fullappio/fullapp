// Modification du profil : photo, champs et enregistrement.
final editProfilePage = Page(
  name: 'ProfilePage',
  route: '/profile',
  root: Scaffold(
    appBar: AppBar(
      title: const Text('Modifier le profil'),
      actions: [
        TextButton(
          onPressed: () {
            ScaffoldMessenger.of(context).showSnackBar(
              const SnackBar(content: Text('Profil mis à jour')),
            );
            Navigator.pop(context);
          },
          child: const Text('Enregistrer'),
        ),
      ],
    ),
    body: SingleChildScrollView(
      padding: const EdgeInsets.all(24),
      child: Column(
        children: [
          GestureDetector(
            onTap: () {
              ScaffoldMessenger.of(context).showSnackBar(
                const SnackBar(content: Text('Choisir une photo')),
              );
            },
            child: const CircleAvatar(
              radius: 52,
              backgroundImage: NetworkImage('https://i.pravatar.cc/300?img=12'),
              child: Align(
                alignment: Alignment.bottomRight,
                child: CircleAvatar(
                  radius: 16,
                  backgroundColor: Colors.white,
                  child: Icon(Icons.camera_alt, size: 18, color: Colors.black87),
                ),
              ),
            ),
          ),
          const SizedBox(height: 32),
          const TextField(
            decoration: InputDecoration(
              labelText: 'Prénom et nom',
              prefixIcon: Icon(Icons.badge_outlined),
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 16),
          const TextField(
            keyboardType: TextInputType.phone,
            decoration: InputDecoration(
              labelText: 'Téléphone',
              hintText: '06 12 34 56 78',
              prefixIcon: Icon(Icons.phone_outlined),
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 16),
          const TextField(
            maxLines: 3,
            decoration: InputDecoration(
              labelText: 'Bio',
              border: OutlineInputBorder(),
            ),
          ),
          const SizedBox(height: 32),
          Row(
            children: [
              Flexible(
                child: OutlinedButton(
                  onPressed: () => Navigator.pop(context),
                  child: const Text('Annuler'),
                ),
              ),
              const SizedBox(width: 16),
              Flexible(
                child: TextButton(
                  style: TextButton.styleFrom(foregroundColor: Colors.red),
                  onPressed: () async {
                    await actions.logout();
                    Navigator.pushNamed(context, '/login');
                  },
                  child: const Text('Supprimer mon compte'),
                ),
              ),
            ],
          ),
        ],
      ),
    ),
  ),
);
