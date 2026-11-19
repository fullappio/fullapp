// FlowCraft page "BookingPage" — edit it, then check it (see dsl/README.md).
final bookingPage = Page(
  name: 'BookingPage',
  route: '/booking',
  root: Scaffold(
    appBar: AppBar(title: Text('Réserver une table'), centerTitle: true),
    body: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      padding: EdgeInsets.all(16.0),
      children: [
        Text('Nombre de personnes', fontSize: 16.0, fontWeight: FontWeight.w600),
        SizedBox(height: 8),
        DropdownButton(
          name: 'guestsDropDown',
          value: 2,
          items: [
            DropdownMenuItem(value: 1, child: Text('1')),
            DropdownMenuItem(value: 2, child: Text('2')),
            DropdownMenuItem(value: 3, child: Text('3')),
            DropdownMenuItem(value: 4, child: Text('4')),
            DropdownMenuItem(value: 5, child: Text('5')),
            DropdownMenuItem(value: 6, child: Text('6')),
          ],
          onChanged: (value) {},
        ),
        SizedBox(height: 24),
        Text('Remarque', fontSize: 16.0, fontWeight: FontWeight.w600),
        SizedBox(height: 8),
        TextField(
          name: 'remarkField',
          decoration: InputDecoration(
            labelText: 'Remarque',
            hintText: 'Allergies, anniversaire, chaise haute…',
            border: OutlineInputBorder(),
          ),
          maxLines: 3,
        ),
        SizedBox(height: 24),
        Row(
          mainAxisAlignment: MainAxisAlignment.start,
          children: [
            Checkbox(name: 'terraceCheckbox', value: false, onChanged: (value) {}),
            Text('Terrasse', fontSize: 16.0),
          ],
        ),
        SizedBox(height: 32),
        FilledButton(
          text: 'Réserver',
          onPressed: () async {
            ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('Réservation envoyée')));
            context.goNamed('HomePage');
          },
        ),
      ],
    ),
  ),
);
