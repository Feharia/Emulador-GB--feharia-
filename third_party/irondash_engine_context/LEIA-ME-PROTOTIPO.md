Cópia local do `irondash_engine_context` 0.5.5 (licença MIT, ver `LICENSE`), com duas mudanças:

- `cargokit/` trocado pelo do `app/rust_builder`: o original usa `project.exec`, removido no Gradle atual, e o build do Android falha.
- `android/build.gradle`: `compileSdkVersion` de 31 para 36, porque as dependências do AndroidX exigem 34 ou mais.

Sai daqui quando uma versão publicada corrigir os dois pontos.
