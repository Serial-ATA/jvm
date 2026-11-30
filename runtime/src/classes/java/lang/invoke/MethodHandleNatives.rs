use jni::sys::jint;

// From java/lang/invoke/MethodHandleNatives.java
pub const MN_IS_METHOD: jint = 0x0001_0000; // method (not object constructor)
pub const MN_IS_CONSTRUCTOR: jint = 0x0002_0000; // object constructor
pub const MN_IS_FIELD: jint = 0x0004_0000; // field
pub const MN_CALLER_SENSITIVE: jint = 0x0010_0000; // @CallerSensitive annotation detected
pub const MN_TRUSTED_FINAL: jint = 0x0020_0000; // trusted final field
pub const MN_HIDDEN_MEMBER: jint = 0x0040_0000; // @Hidden annotation detected
pub const MN_REFERENCE_KIND_SHIFT: jint = 24; // refKind
pub const LM_TRUSTED: jint = -1;
