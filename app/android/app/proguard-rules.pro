# O Rust (irondash) chama estes métodos por JNI e procura tipos pelo nome.
# Sem estas regras o R8 remove ou renomeia as classes no release e o app fecha.
-keep class dev.irondash.** { *; }
-keep class io.flutter.view.TextureRegistry** { *; }
-keep class io.flutter.plugin.common.BinaryMessenger** { *; }
