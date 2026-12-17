import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:app/main.dart';
import 'package:app/prototype_page.dart';
import 'package:app/src/rust/api/prototype.dart';
import 'package:app/src/rust/frb_generated.dart';
import 'package:integration_test/integration_test.dart';

void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  setUpAll(() async => await RustLib.init());

  testWidgets('textura externa gera quadros em ritmo de GBA', (tester) async {
    await tester.pumpWidget(const MyApp());
    await tester.tap(find.text('Protótipo da fase 1'));
    await tester.runAsync(() => Future.delayed(const Duration(seconds: 3)));
    await tester.pump();
    final erro = find.textContaining('Erro');
    expect(
      erro,
      findsNothing,
      reason: erro.evaluate().isEmpty
          ? ''
          : (erro.evaluate().first.widget as Text).data,
    );
    expect(find.byType(Texture), findsOneWidget);

    final u0 = prototypeStats().underruns;
    final f0 = prototypeStats().frames;
    final t0 = DateTime.now();
    await tester.runAsync(() => Future.delayed(const Duration(seconds: 5)));
    final f1 = prototypeStats().frames;
    final fps =
        (f1 - f0).toInt() /
        (DateTime.now().difference(t0).inMilliseconds / 1000);
    // ignore: avoid_print
    print('fps medido: $fps');
    expect(fps, inInclusiveRange(59.0, 60.5));
    final end = prototypeStats();
    // ignore: avoid_print
    print(
      'underruns: ${end.underruns} (no início da medida: $u0), fila: ${end.queuedSamples}',
    );
    expect(end.underruns, u0, reason: 'o som não pode falhar depois do início');
    expect(
      end.queuedSamples,
      greaterThan(0),
      reason: 'sem som aberto a fila fica vazia',
    );
  });

  stopAndRestartTest();
}

// Parar o protótipo libera a textura; no Android isso precisa acontecer na thread principal.
void stopAndRestartTest() {
  testWidgets('parar e iniciar de novo não derruba o app', (tester) async {
    // Descarta a página do teste anterior (o dispose também para o protótipo).
    await tester.pumpWidget(const SizedBox());
    await tester.pumpWidget(const MyApp());
    for (var i = 0; i < 3; i++) {
      await tester.tap(
        find.widgetWithText(ElevatedButton, 'Protótipo da fase 1'),
      );
      await tester.runAsync(() => Future.delayed(const Duration(seconds: 2)));
      await tester.pump();
      expect(find.byType(Texture), findsOneWidget);
      Navigator.of(tester.element(find.byType(PrototypePage))).pop();
      await tester.pump();
      await tester.runAsync(() => Future.delayed(const Duration(seconds: 1)));
    }
    await tester.tap(
      find.widgetWithText(ElevatedButton, 'Protótipo da fase 1'),
    );
    await tester.runAsync(() => Future.delayed(const Duration(seconds: 2)));
    expect(prototypeStats().frames.toInt(), greaterThan(0));
  });
}
