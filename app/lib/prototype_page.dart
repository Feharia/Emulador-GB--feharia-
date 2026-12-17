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

class _PrototypePageState extends State<PrototypePage>
    with WidgetsBindingObserver {
  int? _textureId;
  String? _error;
  PrototypeStats? _stats;
  Timer? _timer;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _start();
  }

  /// Em segundo plano: para a emulação e fecha o som. Ao voltar, retoma.
  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.paused) {
      _timer?.cancel();
      prototypeStop();
      if (mounted) setState(() => _textureId = null);
    } else if (state == AppLifecycleState.resumed && _textureId == null) {
      _start();
    }
  }

  Future<void> _start() async {
    try {
      _error = null;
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
    WidgetsBinding.instance.removeObserver(this);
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
          if (s != null)
            Padding(
              padding: const EdgeInsets.all(16),
              child: Text(
                'quadros: ${s.frames}\n'
                'sub-execuções de áudio: ${s.underruns}\n'
                'pior quadro: ${s.worstFrameUs} µs\n'
                'amostras na fila: ${s.queuedSamples}\n'
                'taxa/canais: ${s.sampleRate} Hz / ${s.channels}\n'
                'maior buffer do callback: ${s.maxCallbackFrames}\n'
                'fila mínima no callback: ${s.minQueueInCallback}\n'
                'maior intervalo do produtor: ${s.maxProducerGapUs} µs\n'
                'intervalos >20 ms / >40 ms: ${s.gapsOver20Ms} / ${s.gapsOver40Ms}'
                '\n'
                'regime: underruns ${s.steadyUnderruns}, fila mín ${s.steadyMinQueue}'
                '\n'
                'xruns ${s.xruns}, outros erros ${s.otherStreamErrors}\n'
                'vídeo: maior intervalo ${s.maxVideoGapUs} µs, >25 ms: ${s.videoGapsOver25Ms}, <5 ms: ${s.videoGapsUnder5Ms}',
              ),
            ),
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
          Listener(
            onPointerDown: (_) => prototypeSetPressed(pressed: true),
            onPointerUp: (_) => prototypeSetPressed(pressed: false),
            onPointerCancel: (_) => prototypeSetPressed(pressed: false),
            child: Container(
              width: 96,
              height: 96,
              margin: const EdgeInsets.only(top: 16),
              decoration: const BoxDecoration(
                color: Colors.blueGrey,
                shape: BoxShape.circle,
              ),
              alignment: Alignment.center,
              child: const Text('A'),
            ),
          ),
        ],
      ),
    );
  }
}
