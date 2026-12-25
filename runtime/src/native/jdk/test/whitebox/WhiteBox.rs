use crate::classes;
use crate::native::jni::JniEnvExt;
use crate::native::jni::references::JObjectExt;
use crate::objects::boxing::Boxable;
use crate::objects::reference::Reference;
use crate::options::flags::{
	BooleanFlag, DoubleFlag, IntFlag, IsizeFlag, StringFlag, U64Flag, UintFlag, UsizeFlag,
};
use crate::thread::JavaThread;
use crate::thread::exceptions::{Throws, throw_with_ret};

use ::jni::env::{JniEnv, JniNativeMethod};
use ::jni::objects::{JClass, JObject, JObjectArray, JString};
use ::jni::sys::{jboolean, jchar, jint, jlong};
use native_macros::jni_call;

#[jni_call]
pub extern "C" fn getCompressedOopsMaxHeapSize(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getCompressedOopsMaxHeapSize")
}

#[jni_call]
pub extern "C" fn printHeapSizes(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#printHeapSizes")
}

#[jni_call]
pub extern "C" fn getObjectAddress0(_env: JniEnv, _whitebox: JObject, _o: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getObjectAddress0")
}

#[jni_call]
pub extern "C" fn getHeapOopSize(_env: JniEnv, _whitebox: JObject) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getHeapOopSize")
}

#[jni_call]
pub extern "C" fn getVMPageSize(_env: JniEnv, _whitebox: JObject) -> jint {
	platform::env::page_size() as jint
}

#[jni_call]
pub extern "C" fn getVMAllocationGranularity(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getVMAllocationGranularity")
}

#[jni_call]
pub extern "C" fn getVMLargePageSize(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getVMLargePageSize")
}

#[jni_call]
pub extern "C" fn getHeapSpaceAlignment(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getHeapSpaceAlignment")
}

#[jni_call]
pub extern "C" fn getHeapAlignment(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getHeapAlignment")
}

#[jni_call]
pub extern "C" fn getMinimumJavaStackSize(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMinimumJavaStackSize")
}

#[jni_call]
pub extern "C" fn shipsFullDebugInfo(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#shipsFullDebugInfo")
}

#[jni_call]
pub extern "C" fn shipsPublicDebugInfo(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#shipsPublicDebugInfo")
}

#[jni_call]
pub extern "C" fn isObjectInOldGen0(_env: JniEnv, _whitebox: JObject, _o: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isObjectInOldGen0")
}

#[jni_call(mangle)]
pub extern "C" fn getObjectSize0(_env: JniEnv, _whitebox: JObject, _o: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getObjectSize0")
}

// Runtime

#[jni_call]
pub extern "C" fn printString(
	_env: JniEnv,
	_whitebox: JObject,
	_str: JString,
	_max_length: jint,
) -> JString {
	unimplemented!("jdk.test.whitebox.WhiteBox#printString")
}

#[jni_call]
pub extern "C" fn printObject(_env: JniEnv, _whitebox: JObject, _obj: JObject) -> JString {
	unimplemented!("jdk.test.whitebox.WhiteBox#printObject")
}

#[jni_call]
pub extern "C" fn lockAndStuckInSafepoint(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#lockAndStuckInSafepoint")
}

#[jni_call]
pub extern "C" fn countAliveClasses0(_env: JniEnv, _whitebox: JObject, _name: JString) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#countAliveClasses0")
}

#[jni_call]
pub extern "C" fn getSymbolRefcount(_env: JniEnv, _whitebox: JObject, _name: JString) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getSymbolRefcount")
}

#[jni_call]
pub extern "C" fn deflateIdleMonitors(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#deflateIdleMonitors")
}

#[jni_call]
pub extern "C" fn isMonitorInflated0(_env: JniEnv, _whitebox: JObject, _obj: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isMonitorInflated0")
}

#[jni_call]
pub extern "C" fn getInUseMonitorCount(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getInUseMonitorCount")
}

#[jni_call]
pub extern "C" fn getLockStackCapacity(_env: JniEnv, _whitebox: JObject) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getLockStackCapacity")
}

#[jni_call]
pub extern "C" fn supportsRecursiveFastLocking(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#supportsRecursiveFastLocking")
}

#[jni_call]
pub extern "C" fn forceSafepoint(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#forceSafepoint")
}

#[jni_call]
pub extern "C" fn forceClassLoaderStatsSafepoint(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#forceClassLoaderStatsSafepoint")
}

#[jni_call]
pub extern "C" fn getConstantPool0(_env: JniEnv, _whitebox: JObject, _a_class: JClass) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getConstantPool0")
}

#[jni_call]
pub extern "C" fn getResolvedReferences0(
	_env: JniEnv,
	_whitebox: JObject,
	_a_class: JClass,
) -> JObjectArray {
	unimplemented!("jdk.test.whitebox.WhiteBox#getResolvedReferences0")
}

#[jni_call]
pub extern "C" fn remapInstructionOperandFromCPCache0(
	_env: JniEnv,
	_whitebox: JObject,
	_a_class: JClass,
	_index: jint,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#remapInstructionOperandFromCPCache0")
}

#[jni_call]
pub extern "C" fn encodeConstantPoolIndyIndex0(
	_env: JniEnv,
	_whitebox: JObject,
	_index: jint,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#encodeConstantPoolIndyIndex0")
}

#[jni_call]
pub extern "C" fn getObjectsViaKlassOopMaps0(
	_env: JniEnv,
	_whitebox: JObject,
	_thing: JObject,
) -> JObjectArray {
	unimplemented!("jdk.test.whitebox.WhiteBox#getObjectsViaKlassOopMaps0")
}

#[jni_call]
pub extern "C" fn getObjectsViaOopIterator0(
	_env: JniEnv,
	_whitebox: JObject,
	_thing: JObject,
) -> JObjectArray {
	unimplemented!("jdk.test.whitebox.WhiteBox#getObjectsViaOopIterator0")
}

#[jni_call]
pub extern "C" fn getObjectsViaFrameOopIterator(
	_env: JniEnv,
	_whitebox: JObject,
	_depth: jint,
) -> JObjectArray {
	unimplemented!("jdk.test.whitebox.WhiteBox#getObjectsViaFrameOopIterator")
}

#[jni_call]
pub extern "C" fn getFieldEntriesLength0(
	_env: JniEnv,
	_whitebox: JObject,
	_a_class: JClass,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getFieldEntriesLength0")
}

#[jni_call]
pub extern "C" fn getFieldCPIndex0(
	_env: JniEnv,
	_whitebox: JObject,
	_a_class: JClass,
	_index: jint,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getFieldCPIndex0")
}

#[jni_call]
pub extern "C" fn getMethodEntriesLength0(
	_env: JniEnv,
	_whitebox: JObject,
	_a_class: JClass,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMethodEntriesLength0")
}

#[jni_call]
pub extern "C" fn getMethodCPIndex0(
	_env: JniEnv,
	_whitebox: JObject,
	_a_class: JClass,
	_index: jint,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMethodCPIndex0")
}

#[jni_call]
pub extern "C" fn getIndyInfoLength0(_env: JniEnv, _whitebox: JObject, _a_class: JClass) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getIndyInfoLength0")
}

#[jni_call]
pub extern "C" fn getIndyCPIndex0(
	_env: JniEnv,
	_whitebox: JObject,
	_a_class: JClass,
	_index: jint,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getIndyCPIndex0")
}

#[jni_call]
pub extern "C" fn printClasses0(
	_env: JniEnv,
	_whitebox: JObject,
	_class_name_pattern: JString,
	_flags: jint,
) -> JString {
	unimplemented!("jdk.test.whitebox.WhiteBox#printClasses0")
}

#[jni_call]
pub extern "C" fn printMethods0(
	_env: JniEnv,
	_whitebox: JObject,
	_class_name_pattern: JString,
	_method_pattern: JString,
	_flags: jint,
) -> JString {
	unimplemented!("jdk.test.whitebox.WhiteBox#printMethods0")
}

#[jni_call]
pub extern "C" fn getMarkWordOffset(_env: JniEnv, _whitebox: JObject) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMarkWordOffset")
}

#[jni_call]
pub extern "C" fn getValueTypePattern(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getValueTypePattern")
}

#[jni_call]
pub extern "C" fn getNullFreeArrayBitInPlace(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getNullFreeArrayBitInPlace")
}

#[jni_call]
pub extern "C" fn getFlatArrayBitInPlace(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getFlatArrayBitInPlace")
}

// JVMTI

#[jni_call]
pub extern "C" fn addToBootstrapClassLoaderSearch0(
	_env: JniEnv,
	_whitebox: JObject,
	_segment: JString,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#addToBootstrapClassLoaderSearch0")
}

#[jni_call]
pub extern "C" fn addToSystemClassLoaderSearch0(
	_env: JniEnv,
	_whitebox: JObject,
	_segment: JString,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#addToSystemClassLoaderSearch0")
}

#[jni_call]
pub extern "C" fn parseCommandLine0(
	_env: JniEnv,
	_whitebox: JObject,
	_commandline: JString,
	_delim: jchar,
	_args: JObjectArray,
) -> JObjectArray {
	unimplemented!("jdk.test.whitebox.WhiteBox#parseCommandLine0")
}

// NMT

#[jni_call]
pub extern "C" fn NMTMalloc(_env: JniEnv, _whitebox: JObject, _size: jlong) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTMalloc")
}

#[jni_call]
pub extern "C" fn NMTFree(_env: JniEnv, _whitebox: JObject, _mem: jlong) {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTFree")
}

#[jni_call]
pub extern "C" fn NMTReserveMemory(_env: JniEnv, _whitebox: JObject, _size: jlong) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTReserveMemory")
}

#[jni_call]
pub extern "C" fn NMTAttemptReserveMemoryAt(
	_env: JniEnv,
	_whitebox: JObject,
	_addr: jlong,
	_size: jlong,
) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTAttemptReserveMemoryAt")
}

#[jni_call]
pub extern "C" fn NMTCommitMemory(_env: JniEnv, _whitebox: JObject, _addr: jlong, _size: jlong) {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTCommitMemory")
}

#[jni_call]
pub extern "C" fn NMTUncommitMemory(_env: JniEnv, _whitebox: JObject, _addr: jlong, _size: jlong) {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTUncommitMemory")
}

#[jni_call]
pub extern "C" fn NMTReleaseMemory(_env: JniEnv, _whitebox: JObject, _addr: jlong, _size: jlong) {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTReleaseMemory")
}

#[jni_call]
pub extern "C" fn NMTMallocWithPseudoStack(
	_env: JniEnv,
	_whitebox: JObject,
	_size: jlong,
	_index: jint,
) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTMallocWithPseudoStack")
}

#[jni_call]
pub extern "C" fn NMTMallocWithPseudoStackAndType(
	_env: JniEnv,
	_whitebox: JObject,
	_size: jlong,
	_index: jint,
	_type: jint,
) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTMallocWithPseudoStackAndType")
}

#[jni_call]
pub extern "C" fn NMTGetHashSize(_env: JniEnv, _whitebox: JObject) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTGetHashSize")
}

#[jni_call]
pub extern "C" fn NMTNewArena(_env: JniEnv, _whitebox: JObject, _init_size: jlong) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTNewArena")
}

#[jni_call]
pub extern "C" fn NMTFreeArena(_env: JniEnv, _whitebox: JObject, _arena: jlong) {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTFreeArena")
}

#[jni_call]
pub extern "C" fn NMTArenaMalloc(_env: JniEnv, _whitebox: JObject, _arena: jlong, _size: jlong) {
	unimplemented!("jdk.test.whitebox.WhiteBox#NMTArenaMalloc")
}

// Sanitizers

#[jni_call]
pub extern "C" fn isAsanEnabled(_env: JniEnv, _whitebox: JObject) -> jboolean {
	cfg!(asan)
}

#[jni_call]
pub extern "C" fn isUbsanEnabled(_env: JniEnv, _whitebox: JObject) -> jboolean {
	false
}

// Compiler

#[jni_call]
pub extern "C" fn isC2Included(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isC2Included")
}

#[jni_call]
pub extern "C" fn matchesMethod(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_pattern: JString,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#matchesMethod")
}

#[jni_call]
pub extern "C" fn matchesInline(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_pattern: JString,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#matchesInline")
}

#[jni_call]
pub extern "C" fn shouldPrintAssembly(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_comp_level: jint,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#shouldPrintAssembly")
}

#[jni_call]
pub extern "C" fn deoptimizeFrames(
	_env: JniEnv,
	_whitebox: JObject,
	_make_not_entrant: jboolean,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#deoptimizeFrames")
}

#[jni_call]
pub extern "C" fn isFrameDeoptimized(_env: JniEnv, _whitebox: JObject, _depth: jint) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isFrameDeoptimized")
}

#[jni_call]
pub extern "C" fn deoptimizeAll(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#deoptimizeAll")
}

#[jni_call]
pub extern "C" fn isMethodCompiled0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_is_osr: jboolean,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isMethodCompiled0")
}

#[jni_call]
pub extern "C" fn isMethodCompilable0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_comp_level: jint,
	_is_osr: jboolean,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isMethodCompilable0")
}

#[jni_call]
pub extern "C" fn isMethodQueuedForCompilation0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isMethodQueuedForCompilation0")
}

#[jni_call]
pub extern "C" fn isIntrinsicAvailable0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_compilation_context: JObject,
	_comp_level: jint,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isIntrinsicAvailable0")
}

#[jni_call]
pub extern "C" fn deoptimizeMethod0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_is_osr: jboolean,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#deoptimizeMethod0")
}

#[jni_call]
pub extern "C" fn makeMethodNotCompilable0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_comp_level: jint,
	_is_osr: jboolean,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#makeMethodNotCompilable0")
}

#[jni_call]
pub extern "C" fn getMethodCompilationLevel0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_is_osr: jboolean,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMethodCompilationLevel0")
}

#[jni_call]
pub extern "C" fn getMethodDecompileCount0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMethodDecompileCount0")
}

#[jni_call]
pub extern "C" fn getMethodTrapCount0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_reason: JString,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMethodTrapCount0")
}

#[jni_call]
pub extern "C" fn getDeoptCount0(
	_env: JniEnv,
	_whitebox: JObject,
	_reason: JString,
	_action: JString,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getDeoptCount0")
}

#[jni_call]
pub extern "C" fn testSetDontInlineMethod0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_value: jboolean,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#testSetDontInlineMethod0")
}

#[jni_call]
pub extern "C" fn getCompileQueueSize(_env: JniEnv, _whitebox: JObject, _comp_level: jint) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getCompileQueueSize")
}

#[jni_call]
pub extern "C" fn testSetForceInlineMethod0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_value: jboolean,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#testSetForceInlineMethod0")
}

#[jni_call]
pub extern "C" fn enqueueMethodForCompilation0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_comp_level: jint,
	_entry_bci: jint,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#enqueueMethodForCompilation0")
}

#[jni_call]
pub extern "C" fn enqueueInitializerForCompilation0(
	_env: JniEnv,
	_whitebox: JObject,
	_a_class: JClass,
	_comp_level: jint,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#enqueueInitializerForCompilation0")
}

#[jni_call]
pub extern "C" fn clearMethodState0(_env: JniEnv, _whitebox: JObject, _method: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#clearMethodState0")
}

#[jni_call]
pub extern "C" fn markMethodProfiled(_env: JniEnv, _whitebox: JObject, _method: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#markMethodProfiled")
}

#[jni_call]
pub extern "C" fn lockCompilation(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#lockCompilation")
}

#[jni_call]
pub extern "C" fn unlockCompilation(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#unlockCompilation")
}

#[jni_call]
pub extern "C" fn getMethodEntryBci0(_env: JniEnv, _whitebox: JObject, _method: JObject) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMethodEntryBci0")
}

#[jni_call]
pub extern "C" fn getNMethod0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_is_osr: jboolean,
) -> JObjectArray {
	unimplemented!("jdk.test.whitebox.WhiteBox#getNMethod0")
}

#[jni_call]
pub extern "C" fn relocateNMethodFromMethod0(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_type: jint,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#relocateNMethodFromMethod0")
}

#[jni_call]
pub extern "C" fn relocateNMethodFromAddr(
	_env: JniEnv,
	_whitebox: JObject,
	_address: jlong,
	_type: jint,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#relocateNMethodFromAddr")
}

#[jni_call]
pub extern "C" fn allocateCodeBlob(
	_env: JniEnv,
	_whitebox: JObject,
	_size: jint,
	_type: jint,
) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#allocateCodeBlob")
}

#[jni_call]
pub extern "C" fn freeCodeBlob(_env: JniEnv, _whitebox: JObject, _addr: jlong) {
	unimplemented!("jdk.test.whitebox.WhiteBox#freeCodeBlob")
}

#[jni_call]
pub extern "C" fn getCodeHeapEntries(
	_env: JniEnv,
	_whitebox: JObject,
	_type: jint,
) -> JObjectArray {
	unimplemented!("jdk.test.whitebox.WhiteBox#getCodeHeapEntries")
}

#[jni_call]
pub extern "C" fn getCompilationActivityMode(_env: JniEnv, _whitebox: JObject) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getCompilationActivityMode")
}

#[jni_call]
pub extern "C" fn getMethodData0(_env: JniEnv, _whitebox: JObject, _method: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMethodData0")
}

#[jni_call]
pub extern "C" fn getCodeBlob(_env: JniEnv, _whitebox: JObject, _addr: jlong) -> JObjectArray {
	unimplemented!("jdk.test.whitebox.WhiteBox#getCodeBlob")
}

#[jni_call]
pub extern "C" fn clearInlineCaches0(
	_env: JniEnv,
	_whitebox: JObject,
	_preserve_static_stubs: jboolean,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#clearInlineCaches0")
}

#[jni_call]
pub extern "C" fn isInStringTable(_env: JniEnv, _whitebox: JObject, _str: JString) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isInStringTable")
}

// Memory

#[jni_call]
pub extern "C" fn readReservedMemory(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#readReservedMemory")
}

#[jni_call]
pub extern "C" fn allocateMetaspace(
	_env: JniEnv,
	_whitebox: JObject,
	_class_loader: JObject,
	_size: jlong,
) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#allocateMetaspace")
}

#[jni_call]
pub extern "C" fn incMetaspaceCapacityUntilGC(
	_env: JniEnv,
	_whitebox: JObject,
	_increment: jlong,
) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#incMetaspaceCapacityUntilGC")
}

#[jni_call]
pub extern "C" fn metaspaceCapacityUntilGC(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#metaspaceCapacityUntilGC")
}

#[jni_call]
pub extern "C" fn metaspaceSharedRegionAlignment(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#metaspaceSharedRegionAlignment")
}

#[jni_call]
pub extern "C" fn cleanMetaspaces(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#cleanMetaspaces")
}

// Metaspace Arena Tests

#[jni_call]
pub extern "C" fn createMetaspaceTestContext(
	_env: JniEnv,
	_whitebox: JObject,
	_commit_limit: jlong,
	_reserve_limit: jlong,
) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#createMetaspaceTestContext")
}

#[jni_call]
pub extern "C" fn destroyMetaspaceTestContext(_env: JniEnv, _whitebox: JObject, _context: jlong) {
	unimplemented!("jdk.test.whitebox.WhiteBox#destroyMetaspaceTestContext")
}

#[jni_call]
pub extern "C" fn purgeMetaspaceTestContext(_env: JniEnv, _whitebox: JObject, _context: jlong) {
	unimplemented!("jdk.test.whitebox.WhiteBox#purgeMetaspaceTestContext")
}

#[jni_call]
pub extern "C" fn printMetaspaceTestContext(_env: JniEnv, _whitebox: JObject, _context: jlong) {
	unimplemented!("jdk.test.whitebox.WhiteBox#printMetaspaceTestContext")
}

#[jni_call]
pub extern "C" fn getTotalCommittedBytesInMetaspaceTestContext(
	_env: JniEnv,
	_whitebox: JObject,
	_context: jlong,
) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getTotalCommittedBytesInMetaspaceTestContext")
}

#[jni_call]
pub extern "C" fn getTotalUsedBytesInMetaspaceTestContext(
	_env: JniEnv,
	_whitebox: JObject,
	_context: jlong,
) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getTotalUsedBytesInMetaspaceTestContext")
}

#[jni_call]
pub extern "C" fn createArenaInTestContext(
	_env: JniEnv,
	_whitebox: JObject,
	_context: jlong,
	_is_micro: jboolean,
) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#createArenaInTestContext")
}

#[jni_call]
pub extern "C" fn destroyMetaspaceTestArena(_env: JniEnv, _whitebox: JObject, _arena: jlong) {
	unimplemented!("jdk.test.whitebox.WhiteBox#destroyMetaspaceTestArena")
}

#[jni_call]
pub extern "C" fn allocateFromMetaspaceTestArena(
	_env: JniEnv,
	_whitebox: JObject,
	_arena: jlong,
	_size: jlong,
) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#allocateFromMetaspaceTestArena")
}

#[jni_call]
pub extern "C" fn deallocateToMetaspaceTestArena(
	_env: JniEnv,
	_whitebox: JObject,
	_arena: jlong,
	_p: jlong,
	_size: jlong,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#deallocateToMetaspaceTestArena")
}

#[jni_call]
pub extern "C" fn maxMetaspaceAllocationSize(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#maxMetaspaceAllocationSize")
}

// Word size measured in bytes

#[jni_call]
pub extern "C" fn wordSize(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#wordSize")
}

#[jni_call]
pub extern "C" fn rootChunkWordSize(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#rootChunkWordSize")
}

// Don't use these methods directly
// Use jdk.test.whitebox.gc.GC class instead.

#[jni_call]
pub extern "C" fn isGCSupported(_env: JniEnv, _whitebox: JObject, _name: jint) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isGCSupported")
}

#[jni_call]
pub extern "C" fn isGCSelected(_env: JniEnv, _whitebox: JObject, _name: jint) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isGCSelected")
}

#[jni_call]
pub extern "C" fn isGCSelectedErgonomically(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isGCSelectedErgonomically")
}

// Force Young GC

#[jni_call]
pub extern "C" fn youngGC(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#youngGC")
}

// Force Full GC

#[jni_call]
pub extern "C" fn fullGC(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#fullGC")
}

// Returns true if the current GC supports concurrent collection control.

#[jni_call]
pub extern "C" fn supportsConcurrentGCBreakpoints(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#supportsConcurrentGCBreakpoints")
}

#[jni_call]
pub extern "C" fn concurrentGCAcquireControl0(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#concurrentGCAcquireControl0")
}

#[jni_call]
pub extern "C" fn concurrentGCReleaseControl0(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#concurrentGCReleaseControl0")
}

#[jni_call]
pub extern "C" fn concurrentGCRunToIdle0(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#concurrentGCRunToIdle0")
}

#[jni_call]
pub extern "C" fn concurrentGCRunTo0(
	_env: JniEnv,
	_whitebox: JObject,
	_breakpoint: JString,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#concurrentGCRunTo0")
}

// Tests on ReservedSpace/VirtualSpace classes

#[jni_call]
pub extern "C" fn stressVirtualSpaceResize(
	_env: JniEnv,
	_whitebox: JObject,
	_reserved_space_size: jlong,
	_magnitude: jlong,
	_iterations: jlong,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#stressVirtualSpaceResize")
}

#[jni_call]
pub extern "C" fn readFromNoaccessArea(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#readFromNoaccessArea")
}

#[jni_call]
pub extern "C" fn decodeNKlassAndAccessKlass(_env: JniEnv, _whitebox: JObject, _n_klass: jint) {
	unimplemented!("jdk.test.whitebox.WhiteBox#decodeNKlassAndAccessKlass")
}

#[jni_call]
pub extern "C" fn getThreadStackSize(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getThreadStackSize")
}

#[jni_call]
pub extern "C" fn getThreadRemainingStackSize(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#getThreadRemainingStackSize")
}

// CPU features

#[jni_call]
pub extern "C" fn getCPUFeatures(env: JniEnv, _whitebox: JObject) -> JString {
	let thread = unsafe { env.thread() };

	let string = classes::java::lang::String::new(platform::cpu_features());

	let ptr = thread.jni_refs().allocate(Reference::class(string));
	unsafe { JString::from_raw(ptr) }
}

// VM flags

#[jni_call]
pub extern "C" fn isConstantVMFlag(_env: JniEnv, _whitebox: JObject, _name: JString) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isConstantVMFlag")
}

#[jni_call]
pub extern "C" fn isDefaultVMFlag(_env: JniEnv, _whitebox: JObject, _name: JString) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isDefaultVMFlag")
}

#[jni_call]
pub extern "C" fn isLockedVMFlag(_env: JniEnv, _whitebox: JObject, _name: JString) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isLockedVMFlag")
}

/// Same as [`Boxable`], but will lossily cast values when needed
trait LossyBoxable {
	fn into_box_maybe_lossy(self, thread: &'static JavaThread) -> Throws<Reference>;
}

impl LossyBoxable for bool {
	fn into_box_maybe_lossy(self, thread: &'static JavaThread) -> Throws<Reference> {
		self.into_box(thread)
	}
}

impl LossyBoxable for i32 {
	fn into_box_maybe_lossy(self, thread: &'static JavaThread) -> Throws<Reference> {
		jlong::from(self).into_box(thread)
	}
}

impl LossyBoxable for u32 {
	fn into_box_maybe_lossy(self, thread: &'static JavaThread) -> Throws<Reference> {
		jlong::from(self).into_box(thread)
	}
}

impl LossyBoxable for u64 {
	fn into_box_maybe_lossy(self, thread: &'static JavaThread) -> Throws<Reference> {
		(self as jlong).into_box(thread)
	}
}

impl LossyBoxable for isize {
	fn into_box_maybe_lossy(self, thread: &'static JavaThread) -> Throws<Reference> {
		(self as jlong).into_box(thread)
	}
}

impl LossyBoxable for usize {
	fn into_box_maybe_lossy(self, thread: &'static JavaThread) -> Throws<Reference> {
		(self as jlong).into_box(thread)
	}
}

impl LossyBoxable for f64 {
	fn into_box_maybe_lossy(self, thread: &'static JavaThread) -> Throws<Reference> {
		self.into_box(thread)
	}
}

impl LossyBoxable for &'static str {
	fn into_box_maybe_lossy(self, _: &'static JavaThread) -> Throws<Reference> {
		Throws::Ok(Reference::class(classes::java::lang::String::new(self)))
	}
}

macro_rules! get_set_vm_flag {
    ($($ty:ident => $flag_enum:ident),+ $(,)?) => {
        paste::paste! {
            $(
                #[jni_call]
                pub extern "C" fn [<set $ty VMFlag>](
                    _env: JniEnv,
                    _whitebox: JObject,
                    _name: JString,
                    _value: jboolean,
                ) {
                    unimplemented!("jdk.test.whitebox.WhiteBox#{}", stringify!([<set $ty VMFlag>]))
                }

                #[jni_call]
                pub extern "C" fn [<get $ty VMFlag>](env: JniEnv, _whitebox: JObject, name: JString) -> JObject {
                    let thread = unsafe { env.thread() };

                    let Some(name_ref) = (unsafe { name.to_reference() }) else {
                        throw_with_ret!(JObject::null(), thread, NullPointerException);
                    };

                    let name = classes::java::lang::String::extract(name_ref);

                    match $flag_enum::for_name(&name) {
                        Some(flag) => match flag.get().into_box_maybe_lossy(thread) {
                            Throws::Ok(val) => thread.jni_refs().allocate_wrapped(val),
                            Throws::Exception(e) => {
                                e.throw(thread);
                                JObject::null()
                            },
                        },
                        None => JObject::null(),
                    }
                }
            )+
        }
    }
}

get_set_vm_flag!(
	Boolean => BooleanFlag,
	Int     => IntFlag,
	Uint    => UintFlag,
	Intx    => IsizeFlag,
	Uintx   => UsizeFlag,
	Uint64  => U64Flag,
	SizeT   => UsizeFlag,
	String  => StringFlag,
	Double  => DoubleFlag,
);

#[jni_call]
pub extern "C" fn DefineModule(
	_env: JniEnv,
	_whitebox: JObject,
	_module: JObject,
	_is_open: jboolean,
	_version: JString,
	_location: JString,
	_packages: JObjectArray,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#DefineModule")
}

#[jni_call]
pub extern "C" fn AddModuleExports(
	_env: JniEnv,
	_whitebox: JObject,
	_from_module: JObject,
	_pkg: JString,
	_to_module: JObject,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#AddModuleExports")
}

#[jni_call]
pub extern "C" fn AddReadsModule(
	_env: JniEnv,
	_whitebox: JObject,
	_from_module: JObject,
	_source_module: JObject,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#AddReadsModule")
}

#[jni_call]
pub extern "C" fn AddModuleExportsToAllUnnamed(
	_env: JniEnv,
	_whitebox: JObject,
	_module: JObject,
	_pkg: JString,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#AddModuleExportsToAllUnnamed")
}

#[jni_call]
pub extern "C" fn AddModuleExportsToAll(
	_env: JniEnv,
	_whitebox: JObject,
	_module: JObject,
	_pkg: JString,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#AddModuleExportsToAll")
}

#[jni_call]
pub extern "C" fn getCDSOffsetForName0(_env: JniEnv, _whitebox: JObject, _name: JString) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getCDSOffsetForName0")
}

#[jni_call]
pub extern "C" fn getCDSConstantForName0(_env: JniEnv, _whitebox: JObject, _name: JString) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getCDSConstantForName0")
}

#[jni_call]
pub extern "C" fn getMethodBooleanOption(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_name: JString,
) -> JObject {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMethodBooleanOption")
}

#[jni_call]
pub extern "C" fn getMethodIntxOption(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_name: JString,
) -> JObject {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMethodIntxOption")
}

#[jni_call]
pub extern "C" fn getMethodUintxOption(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_name: JString,
) -> JObject {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMethodUintxOption")
}

#[jni_call]
pub extern "C" fn getMethodDoubleOption(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_name: JString,
) -> JObject {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMethodDoubleOption")
}

#[jni_call]
pub extern "C" fn getMethodStringOption(
	_env: JniEnv,
	_whitebox: JObject,
	_method: JObject,
	_name: JString,
) -> JString {
	unimplemented!("jdk.test.whitebox.WhiteBox#getMethodStringOption")
}

#[jni_call]
pub extern "C" fn getCDSGenericHeaderMinVersion(_env: JniEnv, _whitebox: JObject) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getCDSGenericHeaderMinVersion")
}

#[jni_call]
pub extern "C" fn getCurrentCDSVersion(_env: JniEnv, _whitebox: JObject) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getCurrentCDSVersion")
}

#[jni_call]
pub extern "C" fn getDefaultArchivePath(_env: JniEnv, _whitebox: JObject) -> JString {
	unimplemented!("jdk.test.whitebox.WhiteBox#getDefaultArchivePath")
}

#[jni_call]
pub extern "C" fn cdsMemoryMappingFailed(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#cdsMemoryMappingFailed")
}

#[jni_call]
pub extern "C" fn isSharingEnabled(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isSharingEnabled")
}

#[jni_call]
pub extern "C" fn isSharedClass(_env: JniEnv, _whitebox: JObject, _c: JClass) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isSharedClass")
}

#[jni_call]
pub extern "C" fn isCDSIncluded(_env: JniEnv, _whitebox: JObject) -> jboolean {
	cfg!(feature = "cds")
}

#[jni_call]
pub extern "C" fn isJFRIncluded(_env: JniEnv, _whitebox: JObject) -> jboolean {
	cfg!(feature = "jfr")
}

// The action runs with an old-epoch buffer once rotation shifts. It must not wait for rotation to finish.

#[jni_call]
pub extern "C" fn withJfrStringPoolBuffer(_env: JniEnv, _whitebox: JObject, _action: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#withJfrStringPoolBuffer")
}

#[jni_call]
pub extern "C" fn getJfrKlassState(_env: JniEnv, _whitebox: JObject, _type: JClass) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getJfrKlassState")
}

#[jni_call]
pub extern "C" fn getJfrMethodState(_env: JniEnv, _whitebox: JObject, _method: JObject) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getJfrMethodState")
}

#[jni_call]
pub extern "C" fn isDTraceIncluded(_env: JniEnv, _whitebox: JObject) -> jboolean {
	cfg!(feature = "dtrace")
}

#[jni_call]
pub extern "C" fn canWriteJavaHeapArchive(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#canWriteJavaHeapArchive")
}

#[jni_call]
pub extern "C" fn canWriteMappedJavaHeapArchive(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#canWriteMappedJavaHeapArchive")
}

#[jni_call]
pub extern "C" fn canWriteStreamedJavaHeapArchive(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#canWriteStreamedJavaHeapArchive")
}

#[jni_call]
pub extern "C" fn linkClass(_env: JniEnv, _whitebox: JObject, _c: JClass) {
	unimplemented!("jdk.test.whitebox.WhiteBox#linkClass")
}

#[jni_call]
pub extern "C" fn areOpenArchiveHeapObjectsMapped(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#areOpenArchiveHeapObjectsMapped")
}

// Compiler Directive

#[jni_call]
pub extern "C" fn addCompilerDirective(
	_env: JniEnv,
	_whitebox: JObject,
	_comp_direct: JString,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#addCompilerDirective")
}

#[jni_call]
pub extern "C" fn removeCompilerDirective(_env: JniEnv, _whitebox: JObject, _count: jint) {
	unimplemented!("jdk.test.whitebox.WhiteBox#removeCompilerDirective")
}

// Handshakes

#[jni_call]
pub extern "C" fn handshakeWalkStack(
	_env: JniEnv,
	_whitebox: JObject,
	_t: JObject,
	_all_threads: jboolean,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#handshakeWalkStack")
}

#[jni_call]
pub extern "C" fn handshakeReadMonitors(_env: JniEnv, _whitebox: JObject, _t: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#handshakeReadMonitors")
}

#[jni_call]
pub extern "C" fn asyncHandshakeWalkStack(_env: JniEnv, _whitebox: JObject, _t: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#asyncHandshakeWalkStack")
}

#[jni_call]
pub extern "C" fn lockAndBlock(_env: JniEnv, _whitebox: JObject, _suspender: jboolean) {
	unimplemented!("jdk.test.whitebox.WhiteBox#lockAndBlock")
}

// Returns true on linux if library has the noexecstack flag set.

#[jni_call]
pub extern "C" fn checkLibSpecifiesNoexecstack(
	_env: JniEnv,
	_whitebox: JObject,
	_libfilename: JString,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#checkLibSpecifiesNoexecstack")
}

// Container testing

#[jni_call]
pub extern "C" fn isContainerized(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isContainerized")
}

#[jni_call]
pub extern "C" fn validateCgroup(
	_env: JniEnv,
	_whitebox: JObject,
	_cgroups_v2_enabled: jboolean,
	_controllers_file: JString,
	_proc_self_cgroup: JString,
	_proc_self_mountinfo: JString,
) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#validateCgroup")
}

#[jni_call]
pub extern "C" fn printOsInfo(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#printOsInfo")
}

// Total physical memory as seen by the VM, respecting container limits.

#[jni_call]
pub extern "C" fn physicalMemory(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#physicalMemory")
}

// Total physical memory as seen by the VM, deliberately ignoring container limits.

#[jni_call]
pub extern "C" fn hostPhysicalMemory(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#hostPhysicalMemory")
}

#[jni_call]
pub extern "C" fn hostAvailableMemory(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#hostAvailableMemory")
}

#[jni_call]
pub extern "C" fn hostPhysicalSwap(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#hostPhysicalSwap")
}

#[jni_call]
pub extern "C" fn hostCPUs(_env: JniEnv, _whitebox: JObject) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#hostCPUs")
}

// Decoder

#[jni_call]
pub extern "C" fn disableElfSectionCache(_env: JniEnv, _whitebox: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#disableElfSectionCache")
}

#[jni_call]
pub extern "C" fn resolvedMethodItemsCount(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#resolvedMethodItemsCount")
}

#[jni_call]
pub extern "C" fn getKlassMetadataSize(_env: JniEnv, _whitebox: JObject, _c: JClass) -> jint {
	unimplemented!("jdk.test.whitebox.WhiteBox#getKlassMetadataSize")
}

#[jni_call]
pub extern "C" fn checkThreadObjOfTerminatingThread(
	_env: JniEnv,
	_whitebox: JObject,
	_target: JObject,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#checkThreadObjOfTerminatingThread")
}

#[jni_call]
pub extern "C" fn getLibcName(env: JniEnv, _whitebox: JObject) -> JString {
	let libc;
	if cfg!(target_env = "") || cfg!(target_env = "gnu") {
		libc = "gnu";
	} else if cfg!(target_env = "musl") {
		libc = "musl";
	} else {
		libc = "gnu"; // fallback
	}

	env.new_string_utf(libc).unwrap_or_else(|_| JString::null())
}

#[jni_call]
pub extern "C" fn verifyFrames(
	_env: JniEnv,
	_whitebox: JObject,
	_log: jboolean,
	_update_register_map: jboolean,
) {
	unimplemented!("jdk.test.whitebox.WhiteBox#verifyFrames")
}

#[jni_call]
pub extern "C" fn isJVMTIIncluded(_env: JniEnv, _whitebox: JObject) -> jboolean {
	cfg!(feature = "jvmti")
}

#[jni_call]
pub extern "C" fn waitUnsafe(_env: JniEnv, _whitebox: JObject, _time_ms: jint) {
	unimplemented!("jdk.test.whitebox.WhiteBox#waitUnsafe")
}

#[jni_call]
pub extern "C" fn busyWaitCPUTime(_env: JniEnv, _whitebox: JObject, _cpu_time_ms: jint) {
	unimplemented!("jdk.test.whitebox.WhiteBox#busyWaitCPUTime")
}

#[jni_call]
pub extern "C" fn cpuSamplerSetOutOfStackWalking(
	_env: JniEnv,
	_whitebox: JObject,
	_enable: jboolean,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#cpuSamplerSetOutOfStackWalking")
}

#[jni_call]
pub extern "C" fn pinObject(_env: JniEnv, _whitebox: JObject, _o: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#pinObject")
}

#[jni_call]
pub extern "C" fn unpinObject(_env: JniEnv, _whitebox: JObject, _o: JObject) {
	unimplemented!("jdk.test.whitebox.WhiteBox#unpinObject")
}

#[jni_call]
pub extern "C" fn setVirtualThreadsNotifyJvmtiMode(
	_env: JniEnv,
	_whitebox: JObject,
	_enabled: jboolean,
) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#setVirtualThreadsNotifyJvmtiMode")
}

#[jni_call]
pub extern "C" fn preTouchMemory(_env: JniEnv, _whitebox: JObject, _addr: jlong, _size: jlong) {
	unimplemented!("jdk.test.whitebox.WhiteBox#preTouchMemory")
}

#[jni_call]
pub extern "C" fn rss(_env: JniEnv, _whitebox: JObject) -> jlong {
	unimplemented!("jdk.test.whitebox.WhiteBox#rss")
}

#[jni_call]
pub extern "C" fn isStatic(_env: JniEnv, _whitebox: JObject) -> jboolean {
	unimplemented!("jdk.test.whitebox.WhiteBox#isStatic")
}

#[jni_call]
pub extern "C" fn controlledCrash(_env: JniEnv, _whitebox: JObject, _how: jint) {
	unimplemented!("jdk.test.whitebox.WhiteBox#controlledCrash")
}

#[jni_call]
#[unsafe(export_name = "Java_jdk_test_whitebox_WhiteBox_registerNatives")]
pub extern "C" fn registerNatives(env: JniEnv, class: JClass) {
	if !BooleanFlag::WhiteBoxAPI.get() {
		return;
	}

	#[rustfmt::skip]
	#[allow(trivial_casts)]
	let methods = [
		JniNativeMethod::from("getObjectAddress0",                            "(Ljava/lang/Object;)J",                                                                 getObjectAddress0 as extern "C" fn(_, _, _) -> jlong),
		JniNativeMethod::from("getObjectSize0",                               "(Ljava/lang/Object;)J",                                                                 getObjectSize0 as extern "C" fn(_, _, _) -> jlong),
		JniNativeMethod::from("isObjectInOldGen0",                            "(Ljava/lang/Object;)Z",                                                                 isObjectInOldGen0 as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("getHeapOopSize",                               "()I",                                                                                   getHeapOopSize as extern "C" fn(_, _) -> jint),
		JniNativeMethod::from("getVMPageSize",                                "()I",                                                                                   getVMPageSize as extern "C" fn(_, _) -> jint),
		JniNativeMethod::from("getVMAllocationGranularity",                   "()J",                                                                                   getVMAllocationGranularity as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("getVMLargePageSize",                           "()J",                                                                                   getVMLargePageSize as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("getHeapSpaceAlignment",                        "()J",                                                                                   getHeapSpaceAlignment as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("getHeapAlignment",                             "()J",                                                                                   getHeapAlignment as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("shipsFullDebugInfo",                           "()Z",                                                                                   shipsFullDebugInfo as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("shipsPublicDebugInfo",                         "()Z",                                                                                   shipsPublicDebugInfo as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("countAliveClasses0",                           "(Ljava/lang/String;)I",                                                                 countAliveClasses0 as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("getSymbolRefcount",                            "(Ljava/lang/String;)I",                                                                 getSymbolRefcount as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("parseCommandLine0",                            "(Ljava/lang/String;C[Ljdk/test/whitebox/parser/DiagnosticCommand;)[Ljava/lang/Object;", parseCommandLine0 as extern "C" fn(_, _, _, _, _) -> JObjectArray),
		JniNativeMethod::from("addToBootstrapClassLoaderSearch0",             "(Ljava/lang/String;)V",                                                                 addToBootstrapClassLoaderSearch0 as extern "C" fn(_, _, _)),
		JniNativeMethod::from("addToSystemClassLoaderSearch0",                "(Ljava/lang/String;)V",                                                                 addToSystemClassLoaderSearch0 as extern "C" fn(_, _, _)),
		JniNativeMethod::from("getCompressedOopsMaxHeapSize",                 "()J",                                                                                   getCompressedOopsMaxHeapSize as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("printHeapSizes",                               "()V",                                                                                   printHeapSizes as extern "C" fn(_, _)),
		JniNativeMethod::from("readFromNoaccessArea",                         "()V",                                                                                   readFromNoaccessArea as extern "C" fn(_, _)),
		JniNativeMethod::from("decodeNKlassAndAccessKlass",                   "(I)V",                                                                                  decodeNKlassAndAccessKlass as extern "C" fn(_, _, _)),
		JniNativeMethod::from("stressVirtualSpaceResize",                     "(JJJ)I",                                                                                stressVirtualSpaceResize as extern "C" fn(_, _, _, _, _) -> jint),
		JniNativeMethod::from("getCDSOffsetForName0",                         "(Ljava/lang/String;)I",                                                                 getCDSOffsetForName0 as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("getCDSConstantForName0",                       "(Ljava/lang/String;)I",                                                                 getCDSConstantForName0 as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("NMTMalloc",                                    "(J)J",                                                                                  NMTMalloc as extern "C" fn(_, _, _) -> jlong),
		JniNativeMethod::from("NMTMallocWithPseudoStack",                     "(JI)J",                                                                                 NMTMallocWithPseudoStack as extern "C" fn(_, _, _, _) -> jlong),
		JniNativeMethod::from("NMTMallocWithPseudoStackAndType",              "(JII)J",                                                                                NMTMallocWithPseudoStackAndType as extern "C" fn(_, _, _, _, _) -> jlong),
		JniNativeMethod::from("NMTFree",                                      "(J)V",                                                                                  NMTFree as extern "C" fn(_, _, _)),
		JniNativeMethod::from("NMTReserveMemory",                             "(J)J",                                                                                  NMTReserveMemory as extern "C" fn(_, _, _) -> jlong),
		JniNativeMethod::from("NMTAttemptReserveMemoryAt",                    "(JJ)J",                                                                                 NMTAttemptReserveMemoryAt as extern "C" fn(_, _, _, _) -> jlong),
		JniNativeMethod::from("NMTCommitMemory",                              "(JJ)V",                                                                                 NMTCommitMemory as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("NMTUncommitMemory",                            "(JJ)V",                                                                                 NMTUncommitMemory as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("NMTReleaseMemory",                             "(JJ)V",                                                                                 NMTReleaseMemory as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("NMTGetHashSize",                               "()I",                                                                                   NMTGetHashSize as extern "C" fn(_, _) -> jint),
		JniNativeMethod::from("NMTNewArena",                                  "(J)J",                                                                                  NMTNewArena as extern "C" fn(_, _, _) -> jlong),
		JniNativeMethod::from("NMTFreeArena",                                 "(J)V",                                                                                  NMTFreeArena as extern "C" fn(_, _, _)),
		JniNativeMethod::from("NMTArenaMalloc",                               "(JJ)V",                                                                                 NMTArenaMalloc as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("isC2Included",                                 "()Z",                                                                                   isC2Included as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("deoptimizeFrames",                             "(Z)I",                                                                                  deoptimizeFrames as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("isFrameDeoptimized",                           "(I)Z",                                                                                  isFrameDeoptimized as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("deoptimizeAll",                                "()V",                                                                                   deoptimizeAll as extern "C" fn(_, _)),
		JniNativeMethod::from("deoptimizeMethod0",                            "(Ljava/lang/reflect/Executable;Z)I",                                                    deoptimizeMethod0 as extern "C" fn(_, _, _, _) -> jint),
		JniNativeMethod::from("isMethodCompiled0",                            "(Ljava/lang/reflect/Executable;Z)Z",                                                    isMethodCompiled0 as extern "C" fn(_, _, _, _) -> jboolean),
		JniNativeMethod::from("isMethodCompilable0",                          "(Ljava/lang/reflect/Executable;IZ)Z",                                                   isMethodCompilable0 as extern "C" fn(_, _, _, _, _) -> jboolean),
		JniNativeMethod::from("isMethodQueuedForCompilation0",                "(Ljava/lang/reflect/Executable;)Z",                                                     isMethodQueuedForCompilation0 as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("isIntrinsicAvailable0",                        "(Ljava/lang/reflect/Executable;Ljava/lang/reflect/Executable;I)Z",                      isIntrinsicAvailable0 as extern "C" fn(_, _, _, _, _) -> jboolean),
		JniNativeMethod::from("makeMethodNotCompilable0",                     "(Ljava/lang/reflect/Executable;IZ)V",                                                   makeMethodNotCompilable0 as extern "C" fn(_, _, _, _, _)),
		JniNativeMethod::from("testSetDontInlineMethod0",                     "(Ljava/lang/reflect/Executable;Z)Z",                                                    testSetDontInlineMethod0 as extern "C" fn(_, _, _, _) -> jboolean),
		JniNativeMethod::from("getMethodCompilationLevel0",                   "(Ljava/lang/reflect/Executable;Z)I",                                                    getMethodCompilationLevel0 as extern "C" fn(_, _, _, _) -> jint),
		JniNativeMethod::from("getMethodDecompileCount0",                     "(Ljava/lang/reflect/Executable;)I",                                                     getMethodDecompileCount0 as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("getMethodTrapCount0",                          "(Ljava/lang/reflect/Executable;Ljava/lang/String;)I",                                   getMethodTrapCount0 as extern "C" fn(_, _, _, _) -> jint),
		JniNativeMethod::from("getDeoptCount0",                               "(Ljava/lang/String;Ljava/lang/String;)I",                                               getDeoptCount0 as extern "C" fn(_, _, _, _) -> jint),
		JniNativeMethod::from("getMethodEntryBci0",                           "(Ljava/lang/reflect/Executable;)I",                                                     getMethodEntryBci0 as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("getCompileQueueSize",                          "(I)I",                                                                                  getCompileQueueSize as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("testSetForceInlineMethod0",                    "(Ljava/lang/reflect/Executable;Z)Z",                                                    testSetForceInlineMethod0 as extern "C" fn(_, _, _, _) -> jboolean),
		JniNativeMethod::from("enqueueMethodForCompilation0",                 "(Ljava/lang/reflect/Executable;II)Z",                                                   enqueueMethodForCompilation0 as extern "C" fn(_, _, _, _, _) -> jboolean),
		JniNativeMethod::from("enqueueInitializerForCompilation0",            "(Ljava/lang/Class;I)Z",                                                                 enqueueInitializerForCompilation0 as extern "C" fn(_, _, _, _) -> jboolean),
		JniNativeMethod::from("markMethodProfiled",                           "(Ljava/lang/reflect/Executable;)V",                                                     markMethodProfiled as extern "C" fn(_, _, _)),
		JniNativeMethod::from("clearMethodState0",                            "(Ljava/lang/reflect/Executable;)V",                                                     clearMethodState0 as extern "C" fn(_, _, _)),
		JniNativeMethod::from("lockCompilation",                              "()V",                                                                                   lockCompilation as extern "C" fn(_, _)),
		JniNativeMethod::from("unlockCompilation",                            "()V",                                                                                   unlockCompilation as extern "C" fn(_, _)),
		JniNativeMethod::from("matchesMethod",                                "(Ljava/lang/reflect/Executable;Ljava/lang/String;)I",                                   matchesMethod as extern "C" fn(_, _, _, _) -> jint),
		JniNativeMethod::from("matchesInline",                                "(Ljava/lang/reflect/Executable;Ljava/lang/String;)I",                                   matchesInline as extern "C" fn(_, _, _, _) -> jint),
		JniNativeMethod::from("shouldPrintAssembly",                          "(Ljava/lang/reflect/Executable;I)Z",                                                    shouldPrintAssembly as extern "C" fn(_, _, _, _) -> jboolean),
		JniNativeMethod::from("isConstantVMFlag",                             "(Ljava/lang/String;)Z",                                                                 isConstantVMFlag as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("isDefaultVMFlag",                              "(Ljava/lang/String;)Z",                                                                 isDefaultVMFlag as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("isLockedVMFlag",                               "(Ljava/lang/String;)Z",                                                                 isLockedVMFlag as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("setBooleanVMFlag",                             "(Ljava/lang/String;Z)V",                                                                setBooleanVMFlag as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("setIntVMFlag",                                 "(Ljava/lang/String;J)V",                                                                setIntVMFlag as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("setUintVMFlag",                                "(Ljava/lang/String;J)V",                                                                setUintVMFlag as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("setIntxVMFlag",                                "(Ljava/lang/String;J)V",                                                                setIntxVMFlag as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("setUintxVMFlag",                               "(Ljava/lang/String;J)V",                                                                setUintxVMFlag as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("setUint64VMFlag",                              "(Ljava/lang/String;J)V",                                                                setUint64VMFlag as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("setSizeTVMFlag",                               "(Ljava/lang/String;J)V",                                                                setSizeTVMFlag as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("setDoubleVMFlag",                              "(Ljava/lang/String;D)V",                                                                setDoubleVMFlag as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("setStringVMFlag",                              "(Ljava/lang/String;Ljava/lang/String;)V",                                               setStringVMFlag as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("getBooleanVMFlag",                             "(Ljava/lang/String;)Ljava/lang/Boolean;",                                               getBooleanVMFlag as extern "C" fn(_, _, _) -> JObject),
		JniNativeMethod::from("getIntVMFlag",                                 "(Ljava/lang/String;)Ljava/lang/Long;",                                                  getIntVMFlag as extern "C" fn(_, _, _) -> JObject),
		JniNativeMethod::from("getUintVMFlag",                                "(Ljava/lang/String;)Ljava/lang/Long;",                                                  getUintVMFlag as extern "C" fn(_, _, _) -> JObject),
		JniNativeMethod::from("getIntxVMFlag",                                "(Ljava/lang/String;)Ljava/lang/Long;",                                                  getIntxVMFlag as extern "C" fn(_, _, _) -> JObject),
		JniNativeMethod::from("getUintxVMFlag",                               "(Ljava/lang/String;)Ljava/lang/Long;",                                                  getUintxVMFlag as extern "C" fn(_, _, _) -> JObject),
		JniNativeMethod::from("getUint64VMFlag",                              "(Ljava/lang/String;)Ljava/lang/Long;",                                                  getUint64VMFlag as extern "C" fn(_, _, _) -> JObject),
		JniNativeMethod::from("getSizeTVMFlag",                               "(Ljava/lang/String;)Ljava/lang/Long;",                                                  getSizeTVMFlag as extern "C" fn(_, _, _) -> JObject),
		JniNativeMethod::from("getDoubleVMFlag",                              "(Ljava/lang/String;)Ljava/lang/Double;",                                                getDoubleVMFlag as extern "C" fn(_, _, _) -> JObject),
		JniNativeMethod::from("getStringVMFlag",                              "(Ljava/lang/String;)Ljava/lang/String;",                                                getStringVMFlag as extern "C" fn(_, _, _) -> JObject),
		JniNativeMethod::from("isInStringTable",                              "(Ljava/lang/String;)Z",                                                                 isInStringTable as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("fullGC",                                       "()V",                                                                                   fullGC as extern "C" fn(_, _)),
		JniNativeMethod::from("youngGC",                                      "()V",                                                                                   youngGC as extern "C" fn(_, _)),
		JniNativeMethod::from("readReservedMemory",                           "()V",                                                                                   readReservedMemory as extern "C" fn(_, _)),
		JniNativeMethod::from("allocateMetaspace",                            "(Ljava/lang/ClassLoader;J)J",                                                           allocateMetaspace as extern "C" fn(_, _, _, _) -> jlong),
		JniNativeMethod::from("incMetaspaceCapacityUntilGC",                  "(J)J",                                                                                  incMetaspaceCapacityUntilGC as extern "C" fn(_, _, _) -> jlong),
		JniNativeMethod::from("metaspaceCapacityUntilGC",                     "()J",                                                                                   metaspaceCapacityUntilGC as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("metaspaceSharedRegionAlignment",               "()J",                                                                                   metaspaceSharedRegionAlignment as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("getCPUFeatures",                               "()Ljava/lang/String;",                                                                  getCPUFeatures as extern "C" fn(_, _) -> JString),
		JniNativeMethod::from("getNMethod0",                                  "(Ljava/lang/reflect/Executable;Z)[Ljava/lang/Object;",                                  getNMethod0 as extern "C" fn(_, _, _, _) -> JObjectArray),
		JniNativeMethod::from("relocateNMethodFromMethod0",                   "(Ljava/lang/reflect/Executable;I)V",                                                    relocateNMethodFromMethod0 as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("relocateNMethodFromAddr",                      "(JI)V",                                                                                 relocateNMethodFromAddr as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("allocateCodeBlob",                             "(II)J",                                                                                 allocateCodeBlob as extern "C" fn(_, _, _, _) -> jlong),
		JniNativeMethod::from("freeCodeBlob",                                 "(J)V",                                                                                  freeCodeBlob as extern "C" fn(_, _, _)),
		JniNativeMethod::from("getCodeHeapEntries",                           "(I)[Ljava/lang/Object;",                                                                getCodeHeapEntries as extern "C" fn(_, _, _) -> JObjectArray),
		JniNativeMethod::from("getCompilationActivityMode",                   "()I",                                                                                   getCompilationActivityMode as extern "C" fn(_, _) -> jint),
		JniNativeMethod::from("getMethodData0",                               "(Ljava/lang/reflect/Executable;)J",                                                     getMethodData0 as extern "C" fn(_, _, _) -> jlong),
		JniNativeMethod::from("getCodeBlob",                                  "(J)[Ljava/lang/Object;",                                                                getCodeBlob as extern "C" fn(_, _, _) -> JObjectArray),
		JniNativeMethod::from("getThreadStackSize",                           "()J",                                                                                   getThreadStackSize as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("getThreadRemainingStackSize",                  "()J",                                                                                   getThreadRemainingStackSize as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("DefineModule",                                 "(Ljava/lang/Object;ZLjava/lang/String;Ljava/lang/String;[Ljava/lang/Object;)V",         DefineModule as extern "C" fn(_, _, _, _, _, _, _)),
		JniNativeMethod::from("AddModuleExports",                             "(Ljava/lang/Object;Ljava/lang/String;Ljava/lang/Object;)V",                             AddModuleExports as extern "C" fn(_, _, _, _, _)),
		JniNativeMethod::from("AddReadsModule",                               "(Ljava/lang/Object;Ljava/lang/Object;)V",                                               AddReadsModule as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("AddModuleExportsToAllUnnamed",                 "(Ljava/lang/Object;Ljava/lang/String;)V",                                               AddModuleExportsToAllUnnamed as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("AddModuleExportsToAll",                        "(Ljava/lang/Object;Ljava/lang/String;)V",                                               AddModuleExportsToAll as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("deflateIdleMonitors",                          "()Z",                                                                                   deflateIdleMonitors as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("isMonitorInflated0",                           "(Ljava/lang/Object;)Z",                                                                 isMonitorInflated0 as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("isAsanEnabled",                                "()Z",                                                                                   isAsanEnabled as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("isUbsanEnabled",                               "()Z",                                                                                   isUbsanEnabled as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("getInUseMonitorCount",                         "()J",                                                                                   getInUseMonitorCount as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("getLockStackCapacity",                         "()I",                                                                                   getLockStackCapacity as extern "C" fn(_, _) -> jint),
		JniNativeMethod::from("supportsRecursiveFastLocking",                 "()Z",                                                                                   supportsRecursiveFastLocking as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("forceSafepoint",                               "()V",                                                                                   forceSafepoint as extern "C" fn(_, _)),
		JniNativeMethod::from("forceClassLoaderStatsSafepoint",               "()V",                                                                                   forceClassLoaderStatsSafepoint as extern "C" fn(_, _)),
		JniNativeMethod::from("getConstantPool0",                             "(Ljava/lang/Class;)J",                                                                  getConstantPool0 as extern "C" fn(_, _, _) -> jlong),
		JniNativeMethod::from("getResolvedReferences0",                       "(Ljava/lang/Class;)[Ljava/lang/Object;",                                                getResolvedReferences0 as extern "C" fn(_, _, _) -> JObjectArray),
		JniNativeMethod::from("getObjectsViaKlassOopMaps0",                   "(Ljava/lang/Object;)[Ljava/lang/Object;",                                               getObjectsViaKlassOopMaps0 as extern "C" fn(_, _, _) -> JObjectArray),
		JniNativeMethod::from("getObjectsViaOopIterator0",                    "(Ljava/lang/Object;)[Ljava/lang/Object;",                                               getObjectsViaOopIterator0 as extern "C" fn(_, _, _) -> JObjectArray),
		JniNativeMethod::from("getObjectsViaFrameOopIterator",                "(I)[Ljava/lang/Object;",                                                                getObjectsViaFrameOopIterator as extern "C" fn(_, _, _) -> JObjectArray),
		JniNativeMethod::from("getFieldEntriesLength0",                       "(Ljava/lang/Class;)I",                                                                  getFieldEntriesLength0 as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("getFieldCPIndex0",                             "(Ljava/lang/Class;I)I",                                                                 getFieldCPIndex0 as extern "C" fn(_, _, _, _) -> jint),
		JniNativeMethod::from("getMethodEntriesLength0",                      "(Ljava/lang/Class;)I",                                                                  getMethodEntriesLength0 as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("getMethodCPIndex0",                            "(Ljava/lang/Class;I)I",                                                                 getMethodCPIndex0 as extern "C" fn(_, _, _, _) -> jint),
		JniNativeMethod::from("getIndyInfoLength0",                           "(Ljava/lang/Class;)I",                                                                  getIndyInfoLength0 as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("getIndyCPIndex0",                              "(Ljava/lang/Class;I)I",                                                                 getIndyCPIndex0 as extern "C" fn(_, _, _, _) -> jint),
		JniNativeMethod::from("printClasses0",                                "(Ljava/lang/String;I)Ljava/lang/String;",                                               printClasses0 as extern "C" fn(_, _, _, _) -> JString),
		JniNativeMethod::from("printMethods0",                                "(Ljava/lang/String;Ljava/lang/String;I)Ljava/lang/String;",                             printMethods0 as extern "C" fn(_, _, _, _, _) -> JString),
		JniNativeMethod::from("getMarkWordOffset",                            "()I",                                                                                   getMarkWordOffset as extern "C" fn(_, _) -> jint),
		JniNativeMethod::from("getValueTypePattern",                          "()J",                                                                                   getValueTypePattern as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("getNullFreeArrayBitInPlace",                   "()J",                                                                                   getNullFreeArrayBitInPlace as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("getFlatArrayBitInPlace",                       "()J",                                                                                   getFlatArrayBitInPlace as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("getMethodBooleanOption",                       "(Ljava/lang/reflect/Executable;Ljava/lang/String;)Ljava/lang/Boolean;",                 getMethodBooleanOption as extern "C" fn(_, _, _, _) -> JObject),
		JniNativeMethod::from("getMethodIntxOption",                          "(Ljava/lang/reflect/Executable;Ljava/lang/String;)Ljava/lang/Long;",                    getMethodIntxOption as extern "C" fn(_, _, _, _) -> JObject),
		JniNativeMethod::from("getMethodUintxOption",                         "(Ljava/lang/reflect/Executable;Ljava/lang/String;)Ljava/lang/Long;",                    getMethodUintxOption as extern "C" fn(_, _, _, _) -> JObject),
		JniNativeMethod::from("getMethodDoubleOption",                        "(Ljava/lang/reflect/Executable;Ljava/lang/String;)Ljava/lang/Double;",                  getMethodDoubleOption as extern "C" fn(_, _, _, _) -> JObject),
		JniNativeMethod::from("getMethodStringOption",                        "(Ljava/lang/reflect/Executable;Ljava/lang/String;)Ljava/lang/String;",                  getMethodStringOption as extern "C" fn(_, _, _, _) -> JString),
		JniNativeMethod::from("getDefaultArchivePath",                        "()Ljava/lang/String;",                                                                  getDefaultArchivePath as extern "C" fn(_, _) -> JString),
		JniNativeMethod::from("getCDSGenericHeaderMinVersion",                "()I",                                                                                   getCDSGenericHeaderMinVersion as extern "C" fn(_, _) -> jint),
		JniNativeMethod::from("getCurrentCDSVersion",                         "()I",                                                                                   getCurrentCDSVersion as extern "C" fn(_, _) -> jint),
		JniNativeMethod::from("isSharingEnabled",                             "()Z",                                                                                   isSharingEnabled as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("isSharedClass",                                "(Ljava/lang/Class;)Z",                                                                  isSharedClass as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("linkClass",                                    "(Ljava/lang/Class;)V",                                                                  linkClass as extern "C" fn(_, _, _)),
		JniNativeMethod::from("areOpenArchiveHeapObjectsMapped",              "()Z",                                                                                   areOpenArchiveHeapObjectsMapped as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("isCDSIncluded",                                "()Z",                                                                                   isCDSIncluded as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("isJFRIncluded",                                "()Z",                                                                                   isJFRIncluded as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("isDTraceIncluded",                             "()Z",                                                                                   isDTraceIncluded as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("canWriteJavaHeapArchive",                      "()Z",                                                                                   canWriteJavaHeapArchive as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("canWriteMappedJavaHeapArchive",                "()Z",                                                                                   canWriteMappedJavaHeapArchive as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("canWriteStreamedJavaHeapArchive",              "()Z",                                                                                   canWriteStreamedJavaHeapArchive as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("cdsMemoryMappingFailed",                       "()Z",                                                                                   cdsMemoryMappingFailed as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("clearInlineCaches0",                           "(Z)V",                                                                                  clearInlineCaches0 as extern "C" fn(_, _, _)),
		JniNativeMethod::from("handshakeReadMonitors",                        "(Ljava/lang/Thread;)Z",                                                                 handshakeReadMonitors as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("handshakeWalkStack",                           "(Ljava/lang/Thread;Z)I",                                                                handshakeWalkStack as extern "C" fn(_, _, _, _) -> jint),
		JniNativeMethod::from("asyncHandshakeWalkStack",                      "(Ljava/lang/Thread;)V",                                                                 asyncHandshakeWalkStack as extern "C" fn(_, _, _)),
		JniNativeMethod::from("lockAndBlock",                                 "(Z)V",                                                                                  lockAndBlock as extern "C" fn(_, _, _)),
		JniNativeMethod::from("checkThreadObjOfTerminatingThread",            "(Ljava/lang/Thread;)V",                                                                 checkThreadObjOfTerminatingThread as extern "C" fn(_, _, _)),
		JniNativeMethod::from("verifyFrames",                                 "(ZZ)V",                                                                                 verifyFrames as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("addCompilerDirective",                         "(Ljava/lang/String;)I",                                                                 addCompilerDirective as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("removeCompilerDirective",                      "(I)V",                                                                                  removeCompilerDirective as extern "C" fn(_, _, _)),
		JniNativeMethod::from("isGCSupported",                                "(I)Z",                                                                                  isGCSupported as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("isGCSelected",                                 "(I)Z",                                                                                  isGCSelected as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("isGCSelectedErgonomically",                    "()Z",                                                                                   isGCSelectedErgonomically as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("supportsConcurrentGCBreakpoints",              "()Z",                                                                                   supportsConcurrentGCBreakpoints as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("concurrentGCAcquireControl0",                  "()V",                                                                                   concurrentGCAcquireControl0 as extern "C" fn(_, _)),
		JniNativeMethod::from("concurrentGCReleaseControl0",                  "()V",                                                                                   concurrentGCReleaseControl0 as extern "C" fn(_, _)),
		JniNativeMethod::from("concurrentGCRunToIdle0",                       "()V",                                                                                   concurrentGCRunToIdle0 as extern "C" fn(_, _)),
		JniNativeMethod::from("concurrentGCRunTo0",                           "(Ljava/lang/String;)Z",                                                                 concurrentGCRunTo0 as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("checkLibSpecifiesNoexecstack",                 "(Ljava/lang/String;)Z",                                                                 checkLibSpecifiesNoexecstack as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("isContainerized",                              "()Z",                                                                                   isContainerized as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("validateCgroup",                               "(ZLjava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",                            validateCgroup as extern "C" fn(_, _, _, _, _, _) -> jint),
		JniNativeMethod::from("hostPhysicalMemory",                           "()J",                                                                                   hostPhysicalMemory as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("hostPhysicalSwap",                             "()J",                                                                                   hostPhysicalSwap as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("hostAvailableMemory",                          "()J",                                                                                   hostAvailableMemory as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("hostCPUs",                                     "()I",                                                                                   hostCPUs as extern "C" fn(_, _) -> jint),
		JniNativeMethod::from("physicalMemory",                               "()J",                                                                                   physicalMemory as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("printOsInfo",                                  "()V",                                                                                   printOsInfo as extern "C" fn(_, _)),
		JniNativeMethod::from("disableElfSectionCache",                       "()V",                                                                                   disableElfSectionCache as extern "C" fn(_, _)),
		JniNativeMethod::from("resolvedMethodItemsCount",                     "()J",                                                                                   resolvedMethodItemsCount as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("getKlassMetadataSize",                         "(Ljava/lang/Class;)I",                                                                  getKlassMetadataSize as extern "C" fn(_, _, _) -> jint),
		JniNativeMethod::from("createMetaspaceTestContext",                   "(JJ)J",                                                                                 createMetaspaceTestContext as extern "C" fn(_, _, _, _) -> jlong),
		JniNativeMethod::from("destroyMetaspaceTestContext",                  "(J)V",                                                                                  destroyMetaspaceTestContext as extern "C" fn(_, _, _)),
		JniNativeMethod::from("purgeMetaspaceTestContext",                    "(J)V",                                                                                  purgeMetaspaceTestContext as extern "C" fn(_, _, _)),
		JniNativeMethod::from("printMetaspaceTestContext",                    "(J)V",                                                                                  printMetaspaceTestContext as extern "C" fn(_, _, _)),
		JniNativeMethod::from("getTotalCommittedBytesInMetaspaceTestContext", "(J)J",                                                                                  getTotalCommittedBytesInMetaspaceTestContext as extern "C" fn(_, _, _) -> jlong),
		JniNativeMethod::from("getTotalUsedBytesInMetaspaceTestContext",      "(J)J",                                                                                  getTotalUsedBytesInMetaspaceTestContext as extern "C" fn(_, _, _) -> jlong),
		JniNativeMethod::from("createArenaInTestContext",                     "(JZ)J",                                                                                 createArenaInTestContext as extern "C" fn(_, _, _, _) -> jlong),
		JniNativeMethod::from("destroyMetaspaceTestArena",                    "(J)V",                                                                                  destroyMetaspaceTestArena as extern "C" fn(_, _, _)),
		JniNativeMethod::from("allocateFromMetaspaceTestArena",               "(JJ)J",                                                                                 allocateFromMetaspaceTestArena as extern "C" fn(_, _, _, _) -> jlong),
		JniNativeMethod::from("deallocateToMetaspaceTestArena",               "(JJJ)V",                                                                                deallocateToMetaspaceTestArena as extern "C" fn(_, _, _, _, _)),
		JniNativeMethod::from("maxMetaspaceAllocationSize",                   "()J",                                                                                   maxMetaspaceAllocationSize as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("isJVMTIIncluded",                              "()Z",                                                                                   isJVMTIIncluded as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("waitUnsafe",                                   "(I)V",                                                                                  waitUnsafe as extern "C" fn(_, _, _)),
		JniNativeMethod::from("busyWaitCPUTime",                              "(I)V",                                                                                  busyWaitCPUTime as extern "C" fn(_, _, _)),
		JniNativeMethod::from("cpuSamplerSetOutOfStackWalking",               "(Z)Z",                                                                                  cpuSamplerSetOutOfStackWalking as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("getLibcName",                                  "()Ljava/lang/String;",                                                                  getLibcName as extern "C" fn(_, _) -> JString),
		JniNativeMethod::from("pinObject",                                    "(Ljava/lang/Object;)V",                                                                 pinObject as extern "C" fn(_, _, _)),
		JniNativeMethod::from("unpinObject",                                  "(Ljava/lang/Object;)V",                                                                 unpinObject as extern "C" fn(_, _, _)),
		JniNativeMethod::from("setVirtualThreadsNotifyJvmtiMode",             "(Z)Z",                                                                                  setVirtualThreadsNotifyJvmtiMode as extern "C" fn(_, _, _) -> jboolean),
		JniNativeMethod::from("preTouchMemory",                               "(JJ)V",                                                                                 preTouchMemory as extern "C" fn(_, _, _, _)),
		JniNativeMethod::from("cleanMetaspaces",                              "()V",                                                                                   cleanMetaspaces as extern "C" fn(_, _)),
		JniNativeMethod::from("rss",                                          "()J",                                                                                   rss as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("printObject",                                  "(Ljava/lang/Object;)Ljava/lang/String;",                                                printObject as extern "C" fn(_, _, _) -> JString),
		JniNativeMethod::from("printString",                                  "(Ljava/lang/String;I)Ljava/lang/String;",                                               printString as extern "C" fn(_, _, _, _) -> JString),
		JniNativeMethod::from("lockAndStuckInSafepoint",                      "()V",                                                                                   lockAndStuckInSafepoint as extern "C" fn(_, _)),
		JniNativeMethod::from("getMinimumJavaStackSize",                      "()J",                                                                                   getMinimumJavaStackSize as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("wordSize",                                     "()J",                                                                                   wordSize as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("rootChunkWordSize",                            "()J",                                                                                   rootChunkWordSize as extern "C" fn(_, _) -> jlong),
		JniNativeMethod::from("isStatic",                                     "()Z",                                                                                   isStatic as extern "C" fn(_, _) -> jboolean),
		JniNativeMethod::from("controlledCrash",                              "(I)V",                                                                                  controlledCrash as extern "C" fn(_, _, _)),
	];

	env.register_natives(class, &methods)
		.expect("should register");
}
