import 'dart:async';

import 'package:flutter/material.dart';
import 'package:irondash_engine_context/irondash_engine_context.dart';
import 'package:app/src/rust/api/prototype.dart';

/// Protótipo da fase 1 (descartável): imagem gerada em Rust numa textura externa.
class PrototypePage extends StatefulWidget {
  const PrototypePage({super.key});

  @override
  State<PrototypePage> createState() => _PrototypePageState();
}

class _PrototypePageState extends State<PrototypePage> {
  int? _textureId;
  String? _error;
  PrototypeStats? _stats;
  Timer? _timer;

  @override
  void initState() {
    super.initState();
    _start();
  }

  Future<void> _start() async {
    try {
      final handle = await EngineContext.instance.getEngineHandle();
      final id = await prototypeStart(engineHandle: handle);
      if (!mounted) return;
      setState(() => _textureId = id);
      _timer = Timer.periodic(const Duration(seconds: 1), (_) {
        if (mounted) setState(() => _stats = prototypeStats());
      });
    } catch (e) {
      if (mounted) setState(() => _error = '$e');
    }
  }

  @override
  void dispose() {
    _timer?.cancel();
    prototypeStop();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final s = _stats;
    return Scaffold(
      appBar: AppBar(title: const Text('Protótipo da fase 1')),
      body: Column(
        children: [
          if (_error != null)
            Padding(
              padding: const EdgeInsets.all(16),
              child: Text('Erro: $_error'),
            ),
          if (_textureId != null)
            Expanded(
              child: Center(
                child: AspectRatio(
                  aspectRatio: 3 / 2,
                  child: Texture(
                    textureId: _textureId!,
                    filterQuality: FilterQuality.none,
                  ),
                ),
              ),
            ),
          if (s != null)
            Padding(
              padding: const EdgeInsets.all(16),
              child: Text(
                'quadros: ${s.frames}\n'
                'sub-execuções de áudio: ${s.underruns}\n'
                'pior quadro: ${s.worstFrameUs} µs\n'
                'amostras na fila: ${s.queuedSamples}',
              ),
            ),
        ],
      ),
    );
  }
}
