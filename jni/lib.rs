//! JNI glue for android-rust (2022, jni 0.20).
//!
//! Exposes `compute(bytes: ByteArray): ByteArray` to
//! Kotlin. The bytes path is the only thing that
//! matters in practice; strings go through it too.
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jbytearray, jstring};
use jni::JNIEnv;

/// Kotlin: external fun nativeCompute(b: ByteArray): ByteArray
#[no_mangle]
pub extern "system" fn Java_androidrust_Native_nativeCompute(
    mut env: JNIEnv,
    _class: JClass,
    input: JByteArray,
) -> jbytearray {
    let bytes: Vec<jni::sys::jbyte> =
        env.get_byte_array_elements(input).unwrap();
    let out = compute(&bytes);
    let result =
        env.byte_array_from_slice(&out).unwrap();
    env.release_byte_array_elements(
        input, bytes, jni::sys::JNI_ABORT
    ).unwrap();
    result
}

/// Kotlin: external fun nativeGreet(s: String): String
#[no_mangle]
pub extern "system" fn Java_androidrust_Native_nativeGreet(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
) -> jstring {
    let s: String = env
        .get_string(&name)
        .unwrap()
        .into();
    let out = format!("hello, {}", s);
    env.new_string(out).unwrap().into_raw()
}

/// The actual workload: reverse + checksum.
fn compute(b: &[jni::sys::jbyte]) -> Vec<jni::sys::jbyte> {
    let mut v: Vec<jni::sys::jbyte> = b.to_vec();
    v.reverse();
    let sum: usize = v.iter().map(|&x| x as usize).sum();
    v.push((sum % 256) as jni::sys::jbyte);
    v
}
