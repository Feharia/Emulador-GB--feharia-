import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:app/main.dart';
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
  });
}
