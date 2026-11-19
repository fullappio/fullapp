// Onboarding : illustration, accroche, points de progression et boutons.
final onboardingPage = Page(
  name: 'OnboardingPage',
  route: '/onboarding',
  root: Scaffold(
    backgroundColor: const Color(0xFFF5F3FF),
    body: SafeArea(
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 32, vertical: 24),
        child: Column(
          children: [
            Align(
              alignment: Alignment.topRight,
              child: TextButton(
                onPressed: () => context.goNamed('HomePage'),
                child: const Text('Passer'),
              ),
            ),
            const Spacer(),
            Image.asset(
              'assets/images/onboarding_shopping.png',
              height: 260,
              fit: BoxFit.contain,
            ),
            const SizedBox(height: 40),
            const Text(
              'Vos achats, simplement',
              textAlign: TextAlign.center,
              style: TextStyle(
                fontSize: 26,
                fontWeight: FontWeight.bold,
                color: Color(0xFF2E1065),
              ),
            ),
            const SizedBox(height: 12),
            const Text(
              'Découvrez des milliers de produits et faites-vous livrer en 24 h.',
              textAlign: TextAlign.center,
              style: TextStyle(fontSize: 16, color: Colors.black54),
            ),
            const Spacer(),
            Row(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                Container(
                  width: 24,
                  height: 8,
                  decoration: BoxDecoration(
                    color: const Color(0xFF6D28D9),
                    borderRadius: BorderRadius.circular(4),
                  ),
                ),
                const SizedBox(width: 6),
                Container(
                  width: 8,
                  height: 8,
                  decoration: BoxDecoration(
                    color: Colors.deepPurple.shade100,
                    borderRadius: BorderRadius.circular(4),
                  ),
                ),
                const SizedBox(width: 6),
                Container(
                  width: 8,
                  height: 8,
                  decoration: BoxDecoration(
                    color: Colors.deepPurple.shade100,
                    borderRadius: BorderRadius.circular(4),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 32),
            SizedBox(
              width: double.infinity,
              height: 54,
              child: FilledButton(
                style: FilledButton.styleFrom(
                  backgroundColor: const Color(0xFF6D28D9),
                ),
                onPressed: () => context.goNamed('SignupPage'),
                child: const Text('Commencer', style: TextStyle(fontSize: 16)),
              ),
            ),
            const SizedBox(height: 8),
            TextButton(
              onPressed: () => context.goNamed('LoginPage'),
              child: const Text("J'ai déjà un compte"),
            ),
          ],
        ),
      ),
    ),
  ),
);
