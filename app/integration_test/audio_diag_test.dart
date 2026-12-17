import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:app/main.dart';
import 'package:app/src/rust/api/prototype.dart';
import 'package:app/src/rust/frb_generated.dart';
import 'package:integration_test/integration_test.dart';

/// Diagnóstico dos estalos: compara alvos de fila (em quadros de áudio) e mede só o regime.
void main() {
  IntegrationTestWidgetsFlutterBinding.ensureInitialized();
  setUpAll(() async => await RustLib.init());

  testWidgets('compara alvos de fila', (tester) async {
    for (final alvo in [6, 10, 16]) {
      prototypeSetTargetFrames(frames: alvo);
      await tester.pumpWidget(const SizedBox());
      await tester.runAsync(() => Future.delayed(const Duration(seconds: 1)));
      await tester.pumpWidget(const MyApp());
      await tester.tap(
        find.widgetWithText(ElevatedButton, 'Protótipo da fase 1'),
      );
      await tester.runAsync(() => Future.delayed(const Duration(seconds: 36)));
      final s = prototypeStats();
      // ignore: avoid_print
      print(
        'DIAG alvo=$alvo quadros=${s.frames} '
        'REGIME underruns=${s.steadyUnderruns} filaMin=${s.steadyMinQueue} '
        'maxIntervaloProdutor=${s.maxProducerGapUs}us >20ms=${s.gapsOver20Ms} >40ms=${s.gapsOver40Ms} '
        'xruns=${s.xruns} outrosErros=${s.otherStreamErrors} maxBuffer=${s.maxCallbackFrames} '
        'VIDEO: maxIntervalo=${s.maxVideoGapUs}us >25ms=${s.videoGapsOver25Ms} <5ms=${s.videoGapsUnder5Ms}',
      );
    }
  });
}
