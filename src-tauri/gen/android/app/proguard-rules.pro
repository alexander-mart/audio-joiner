-keep class com.audiojoiner.app.** { *; }
-keepclassmembers class * {
    @app.tauri.annotation.Command *;
}