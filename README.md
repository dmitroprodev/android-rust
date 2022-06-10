android-rust
============

JNI bindings and examples for Rust on Android
(2022). The "boring" layer krusty sits on:

* `jni/lib.rs`   the actual JNI glue (jni 0.20)
* `examples/`    a Gradle project with a NDK build
Build
-----

    cargo ndk -t arm64-v8a build
Then point CMakeLists.txt at target/arm64-v8a/
release/libandroid_rust.so.
