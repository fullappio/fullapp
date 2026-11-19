// FlowCraft page "SupportPage" — edit it, then check it (see dsl/README.md).
final supportPage = Page(
  name: 'SupportPage',
  route: '/support',
  root: Scaffold(
    appBar: AppBar(title: Text('Support'), automaticallyImplyLeading: false),
    body: Column(
      padding: EdgeInsets.all(16.0),
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text('Contactez le support', fontSize: 22.0, fontWeight: FontWeight.bold),
        SizedBox(height: 16),
        TextField(
          name: 'emailField',
          decoration: InputDecoration(labelText: 'E-mail', hintText: 'vous@exemple.fr'),
          keyboardType: TextInputType.emailAddress,
        ),
        SizedBox(height: 12),
        TextField(
          name: 'messageField',
          decoration: InputDecoration(labelText: 'Message', hintText: 'Décrivez votre problème'),
          maxLines: 5,
        ),
        SizedBox(height: 16),
        Button(
          text: 'Envoyer',
          onPressed: () {
            context.read<AppState>().userName = '{{widget:emailField}}';
            ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Message envoyé')));
          },
        ),
        SizedBox(height: 24),
        Text(
          'Appeler le support : 01 23 45 67 89',
          color: 'Primary',
          onTap: () => launchUrl(Uri.parse('tel:0123456789')),
        ),
      ],
    ),
  ),
);
