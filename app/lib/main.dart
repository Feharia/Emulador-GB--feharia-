import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:app/prototype_page.dart';
import 'package:app/src/rust/api/rom.dart';
import 'package:app/src/rust/frb_generated.dart';

Future<void> main() async {
  await RustLib.init();
  runApp(const MyApp());
}

/// ROM sintética de 32 KiB com título TESTE e checksum correto.
Uint8List syntheticRom() {
  final rom = Uint8List(32768);
  rom.setRange(0x134, 0x139, 'TESTE'.codeUnits);
  var sum = 0;
  for (var i = 0x134; i <= 0x14C; i++) {
    sum = (sum - rom[i] - 1) & 0xFF;
  }
  rom[0x14D] = sum;
  return rom;
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      home: Builder(
        builder: (context) => Scaffold(
          body: Center(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                const Text('Emulador', style: TextStyle(fontSize: 32)),
                FutureBuilder<String>(
                  future: romTitle(bytes: syntheticRom(), extension_: 'gb'),
                  builder: (context, snap) => Text(
                    snap.hasError
                        ? 'Erro: ${snap.error}'
                        : (snap.data ?? '...'),
                  ),
                ),
                ElevatedButton(
                  onPressed: () => Navigator.of(context).push(
                    MaterialPageRoute(builder: (_) => const PrototypePage()),
                  ),
                  child: const Text('Protótipo da fase 1'),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
