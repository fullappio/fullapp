// FlowCraft page "ChatPage" — edit it, then check it (see dsl/README.md).
final chatPage = Page(
  name: 'ChatPage',
  route: '/chat',
  root: Scaffold(
    appBar: AppBar(
      title: Text('Camille Durand'),
      backgroundColor: Theme.of(context).colorScheme.primary,
      foregroundColor: Colors.white,
      centerTitle: false,
    ),
    backgroundColor: Theme.of(context).colorScheme.primaryBackground,
    body: Column(
      width: double.infinity,
      height: double.infinity,
      mainAxisAlignment: MainAxisAlignment.start,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        // En-tête du contact (avatar + nom + statut), sous la barre d'application.
        Container(
          width: double.infinity,
          padding: EdgeInsets.symmetric(horizontal: 16.0, vertical: 10.0),
          color: Theme.of(context).colorScheme.secondaryBackground,
          child: Row(
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: [
              Container(
                width: 40.0,
                height: 40.0,
                decoration: BoxDecoration(
                  color: Theme.of(context).colorScheme.secondary,
                  borderRadius: BorderRadius.circular(20.0),
                ),
                child: Icon(Icons.person, color: Colors.white, size: 24.0),
              ),
              SizedBox(width: 12.0),
              Column(
                flex: 1,
                mainAxisAlignment: MainAxisAlignment.center,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'Camille Durand',
                    fontSize: 16.0,
                    fontWeight: FontWeight.w600,
                    color: Theme.of(context).colorScheme.primaryText,
                  ),
                  Text(
                    'En ligne',
                    fontSize: 12.0,
                    color: Theme.of(context).colorScheme.success,
                  ),
                ],
              ),
            ],
          ),
        ),
        Divider(height: 1.0, thickness: 1.0, color: Theme.of(context).colorScheme.alternate),
        // Liste des messages.
        ListView(
          flex: 1,
          padding: EdgeInsets.symmetric(horizontal: 12.0, vertical: 12.0),
          children: [
            // Message reçu
            Row(
              mainAxisAlignment: MainAxisAlignment.start,
              padding: EdgeInsets.only(bottom: 8.0),
              children: [
                Container(
                  padding: EdgeInsets.symmetric(horizontal: 14.0, vertical: 10.0),
                  decoration: BoxDecoration(
                    color: Theme.of(context).colorScheme.secondaryBackground,
                    borderRadius: BorderRadius.circular(16.0),
                  ),
                  child: Text(
                    'Salut ! Tu es dispo ce week-end ?',
                    fontSize: 14.0,
                    color: Theme.of(context).colorScheme.primaryText,
                  ),
                ),
              ],
            ),
            // Message envoyé
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              padding: EdgeInsets.only(bottom: 8.0),
              children: [
                Container(
                  padding: EdgeInsets.symmetric(horizontal: 14.0, vertical: 10.0),
                  decoration: BoxDecoration(
                    color: Theme.of(context).colorScheme.primary,
                    borderRadius: BorderRadius.circular(16.0),
                  ),
                  child: Text(
                    'Oui, samedi après-midi ça marche pour moi.',
                    fontSize: 14.0,
                    color: Colors.white,
                  ),
                ),
              ],
            ),
            // Message reçu
            Row(
              mainAxisAlignment: MainAxisAlignment.start,
              padding: EdgeInsets.only(bottom: 8.0),
              children: [
                Container(
                  padding: EdgeInsets.symmetric(horizontal: 14.0, vertical: 10.0),
                  decoration: BoxDecoration(
                    color: Theme.of(context).colorScheme.secondaryBackground,
                    borderRadius: BorderRadius.circular(16.0),
                  ),
                  child: Text(
                    'Parfait, on se retrouve au café habituel ?',
                    fontSize: 14.0,
                    color: Theme.of(context).colorScheme.primaryText,
                  ),
                ),
              ],
            ),
            // Message envoyé
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              padding: EdgeInsets.only(bottom: 8.0),
              children: [
                Container(
                  padding: EdgeInsets.symmetric(horizontal: 14.0, vertical: 10.0),
                  decoration: BoxDecoration(
                    color: Theme.of(context).colorScheme.primary,
                    borderRadius: BorderRadius.circular(16.0),
                  ),
                  child: Text(
                    'Ça me va. 15h ?',
                    fontSize: 14.0,
                    color: Colors.white,
                  ),
                ),
              ],
            ),
            // Message reçu
            Row(
              mainAxisAlignment: MainAxisAlignment.start,
              padding: EdgeInsets.only(bottom: 8.0),
              children: [
                Container(
                  padding: EdgeInsets.symmetric(horizontal: 14.0, vertical: 10.0),
                  decoration: BoxDecoration(
                    color: Theme.of(context).colorScheme.secondaryBackground,
                    borderRadius: BorderRadius.circular(16.0),
                  ),
                  child: Text(
                    '15h c\'est très bien. Je réserve une table.',
                    fontSize: 14.0,
                    color: Theme.of(context).colorScheme.primaryText,
                  ),
                ),
              ],
            ),
            // Message envoyé
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              padding: EdgeInsets.only(bottom: 8.0),
              children: [
                Container(
                  padding: EdgeInsets.symmetric(horizontal: 14.0, vertical: 10.0),
                  decoration: BoxDecoration(
                    color: Theme.of(context).colorScheme.primary,
                    borderRadius: BorderRadius.circular(16.0),
                  ),
                  child: Text(
                    'Super, merci ! À samedi.',
                    fontSize: 14.0,
                    color: Colors.white,
                  ),
                ),
              ],
            ),
          ],
        ),
        // Zone de saisie en bas.
        Container(
          width: double.infinity,
          padding: EdgeInsets.symmetric(horizontal: 12.0, vertical: 8.0),
          color: Theme.of(context).colorScheme.secondaryBackground,
          child: Row(
            mainAxisAlignment: MainAxisAlignment.start,
            crossAxisAlignment: CrossAxisAlignment.center,
            children: [
              TextField(
                flex: 1,
                name: 'messageField',
                decoration: InputDecoration(
                  hintText: 'Écrire un message…',
                  filled: true,
                  fillColor: Theme.of(context).colorScheme.primaryBackground,
                  border: OutlineInputBorder(
                    borderRadius: BorderRadius.circular(24.0),
                    borderSide: BorderSide(color: Theme.of(context).colorScheme.alternate),
                  ),
                ),
              ),
              SizedBox(width: 8.0),
              IconButton(
                icon: Icon(Icons.send, color: Colors.white),
                fillColor: Theme.of(context).colorScheme.primary,
                borderRadius: 24.0,
                onPressed: () {
                  ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Message envoyé')));
                },
              ),
            ],
          ),
        ),
      ],
    ),
  ),
);
