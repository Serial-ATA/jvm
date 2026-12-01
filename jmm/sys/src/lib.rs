#![no_std]
#![allow(non_snake_case, non_camel_case_types)]
#![cfg_attr(rustfmt, rustfmt_skip)]

use core::ffi::{c_char, c_int, c_uint, c_void};
use jni_sys::{JNIEnv, jboolean, jint, jlong, jlongArray, jobject, jobjectArray, jstring, jvalue};

const _: () = {
    assert!(size_of::<c_uint>() == size_of::<u32>());
};

// enum {
pub const JMM_VERSION_1: c_int = 0x2001_0000;
pub const JMM_VERSION_1_0: c_int = 0x2001_0000;
pub const JMM_VERSION_1_1: c_int = 0x2001_0100; // JDK 6
pub const JMM_VERSION_1_2: c_int = 0x2001_0200; // JDK 7
pub const JMM_VERSION_1_2_1: c_int = 0x2001_0201; // JDK 7 GA
pub const JMM_VERSION_1_2_2: c_int = 0x2001_0202;
pub const JMM_VERSION_2: c_int = 0x2002_0000; // JDK 10
pub const JMM_VERSION_3: c_int = 0x2003_0000; // JDK 14
pub const JMM_VERSION_4: c_int = 0x2004_0000; // JDK 21
pub const JMM_VERSION_5: c_int = 0x2005_0000; // JDK 26
pub const JMM_VERSION: c_int = JMM_VERSION_5;
// }

#[repr(C)]
pub struct jmmOptionalSupport {
    //   unsigned int isLowMemoryDetectionSupported : 1;
    //   unsigned int isCompilationTimeMonitoringSupported : 1;
    //   unsigned int isThreadContentionMonitoringSupported : 1;
    //   unsigned int isCurrentThreadCpuTimeSupported : 1;
    //   unsigned int isOtherThreadCpuTimeSupported : 1;
    //   unsigned int isObjectMonitorUsageSupported : 1;
    //   unsigned int isSynchronizerUsageSupported : 1;
    //   unsigned int isThreadAllocatedMemorySupported : 1;
    //   unsigned int isRemoteDiagnosticCommandsSupported : 1;
    //   unsigned int : 22;
    pub bits: c_uint,
}

// typedef enum {
pub const JMM_CLASS_LOADED_COUNT: c_int = 1; // Total number of loaded classes
pub const JMM_CLASS_UNLOADED_COUNT: c_int = 2; // Total number of unloaded classes
pub const JMM_THREAD_TOTAL_COUNT: c_int = 3; // Total number of threads that have been started
pub const JMM_THREAD_LIVE_COUNT: c_int = 4; // Current number of live threads
pub const JMM_THREAD_PEAK_COUNT: c_int = 5; // Peak number of live threads
pub const JMM_THREAD_DAEMON_COUNT: c_int = 6; // Current number of daemon threads
pub const JMM_JVM_INIT_DONE_TIME_MS: c_int = 7; // Time when the JVM finished initialization
pub const JMM_COMPILE_TOTAL_TIME_MS: c_int = 8; // Total accumulated time spent in compilation
pub const JMM_GC_TIME_MS: c_int = 9; // Total accumulated time spent in collection
pub const JMM_GC_COUNT: c_int = 10; // Total number of collections
pub const JMM_JVM_UPTIME_MS: c_int = 11; // The JVM uptime in milliseconds
pub const JMM_TOTAL_GC_CPU_TIME: c_int = 12; // Total accumulated GC CPU time

pub const JMM_INTERNAL_ATTRIBUTE_INDEX: c_int = 100;
pub const JMM_CLASS_LOADED_BYTES: c_int = 101; // Number of bytes loaded instance classes
pub const JMM_CLASS_UNLOADED_BYTES: c_int = 102; // Number of bytes unloaded instance classes
pub const JMM_TOTAL_CLASSLOAD_TIME_MS: c_int = 103; // Accumulated VM class loader time
pub const JMM_VM_GLOBAL_COUNT: c_int = 104; // Number of VM internal flags
pub const JMM_SAFEPOINT_COUNT: c_int = 105; // Total number of safepoints
pub const JMM_TOTAL_SAFEPOINTSYNC_TIME_MS: c_int = 106; // Accumulated time spent getting to safepoints
pub const JMM_TOTAL_STOPPED_TIME_MS: c_int = 107; // Accumulated time spent at safepoints
pub const JMM_TOTAL_APP_TIME_MS: c_int = 108; // Accumulated time spent in Java application
pub const JMM_VM_THREAD_COUNT: c_int = 109; // Current number of VM internal threads
pub const JMM_CLASS_INIT_TOTAL_COUNT: c_int = 110; // Number of classes for which initializers were run
pub const JMM_CLASS_INIT_TOTAL_TIME_MS: c_int = 111; // Accumulated time spent in class initializers
pub const JMM_METHOD_DATA_SIZE_BYTES: c_int = 112; // Size of method data in memory
pub const JMM_CLASS_VERIFY_TOTAL_TIME_MS: c_int = 113; // Accumulated time spent in class verifier
pub const JMM_SHARED_CLASS_LOADED_COUNT: c_int = 114; // Number of shared classes loaded
pub const JMM_SHARED_CLASS_UNLOADED_COUNT: c_int = 115; // Number of shared classes unloaded
pub const JMM_SHARED_CLASS_LOADED_BYTES: c_int = 116; // Number of bytes loaded shared classes
pub const JMM_SHARED_CLASS_UNLOADED_BYTES: c_int = 117; // Number of bytes unloaded shared classes

pub const JMM_OS_ATTRIBUTE_INDEX: c_int = 200;
pub const JMM_OS_PROCESS_ID: c_int = 201; // Process id of the JVM
pub const JMM_OS_MEM_TOTAL_PHYSICAL_BYTES: c_int = 202; // Physical memory size

pub const JMM_GC_EXT_ATTRIBUTE_INFO_SIZE: c_int = 401; // the size of the GC specific attributes for a given GC memory manager
// } jmmLongAttribute;
pub type jmmLongAttribute = c_int;

// typedef enum {
pub const JMM_VERBOSE_GC: c_int = 21;
pub const JMM_VERBOSE_CLASS: c_int = 22;
pub const JMM_THREAD_CONTENTION_MONITORING: c_int = 23;
pub const JMM_THREAD_CPU_TIME: c_int = 24;
pub const JMM_THREAD_ALLOCATED_MEMORY: c_int = 25;
// } jmmBoolAttribute;
pub type jmmBoolAttribute = c_int;

// enum {
pub const JMM_THREAD_STATE_FLAG_SUSPENDED: c_int = 0x0010_0000;
pub const JMM_THREAD_STATE_FLAG_NATIVE: c_int = 0x0040_0000;
// };

pub const JMM_THREAD_STATE_FLAG_MASK: c_uint = 0xFFF0_0000;

// typedef enum {
pub const JMM_STAT_PEAK_THREAD_COUNT: c_int = 801;
pub const JMM_STAT_THREAD_CONTENTION_COUNT: c_int = 802;
pub const JMM_STAT_THREAD_CONTENTION_TIME: c_int = 803;
pub const JMM_STAT_THREAD_CONTENTION_STAT: c_int = 804;
pub const JMM_STAT_PEAK_POOL_USAGE: c_int = 805;
pub const JMM_STAT_GC_STAT: c_int = 806;
// } jmmStatisticType;
pub type jmmStatisticType = c_int;

// typedef enum {
pub const JMM_USAGE_THRESHOLD_HIGH: c_int = 901;
pub const JMM_USAGE_THRESHOLD_LOW: c_int = 902;
pub const JMM_COLLECTION_USAGE_THRESHOLD_HIGH: c_int = 903;
pub const JMM_COLLECTION_USAGE_THRESHOLD_LOW: c_int = 904;
// } jmmThresholdType;
pub type jmmThresholdType = c_int;

// typedef enum {
pub const JMM_VMGLOBAL_TYPE_UNKNOWN: c_int = 0;
pub const JMM_VMGLOBAL_TYPE_JBOOLEAN: c_int = 1;
pub const JMM_VMGLOBAL_TYPE_JSTRING: c_int = 2;
pub const JMM_VMGLOBAL_TYPE_JLONG: c_int = 3;
pub const JMM_VMGLOBAL_TYPE_JDOUBLE: c_int = 4;
// } jmmVMGlobalType;
pub type jmmVMGlobalType = c_int;

// typedef enum {
pub const JMM_VMGLOBAL_ORIGIN_DEFAULT: c_int = 1; // Default value
pub const JMM_VMGLOBAL_ORIGIN_COMMAND_LINE: c_int = 2; // Set at command line (or JNI invocation)
pub const JMM_VMGLOBAL_ORIGIN_MANAGEMENT: c_int = 3; // Set via management interface
pub const JMM_VMGLOBAL_ORIGIN_ENVIRON_VAR: c_int = 4; // Set via environment variables
pub const JMM_VMGLOBAL_ORIGIN_CONFIG_FILE: c_int = 5; // Set via config file (such as .hotspotrc)
pub const JMM_VMGLOBAL_ORIGIN_ERGONOMIC: c_int = 6; // Set via ergonomic
pub const JMM_VMGLOBAL_ORIGIN_ATTACH_ON_DEMAND: c_int = 7; // Set via attach
pub const JMM_VMGLOBAL_ORIGIN_OTHER: c_int = 99; // Set via some other mechanism
// } jmmVMGlobalOrigin;
pub type jmmVMGlobalOrigin = c_int;

#[repr(C)]
pub struct jmmVMGlobal {
	pub name: jstring,
	pub value: jvalue,
	pub type_: jmmVMGlobalType,    // Data type
	pub origin: jmmVMGlobalOrigin, // Default or non-default value
	pub flags: jmmVMGlobalFlags,
	pub reserved1: *mut c_void,
	pub reserved2: *mut c_void,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct jmmVMGlobalFlags {
	// TODO: getters/setters

	//     unsigned int      writeable: 1; /* dynamically writeable */
	//     unsigned int      external: 1;  /* external supported interface */
	//     unsigned int      reserved: 30;
	bits: c_uint,
}

#[repr(C)]
pub struct jmmExtAttributeInfo {
	pub name: *const c_char,
	pub type_: c_char,
	pub description: *const c_char,
}

// Caller has to set the following fields before calling GetLastGCStat
//   o usage_before_gc               - array of MemoryUsage objects
//   o usage_after_gc                - array of MemoryUsage objects
//   o gc_ext_attribute_values_size - size of gc_ext_atttribute_values array
//   o gc_ext_attribtue_values      - array of jvalues
#[repr(C)]
pub struct jmmGCStat {
	pub gc_index: jlong,                      // Index of the collections
	pub start_time: jlong,                    // Start time of the GC
	pub end_time: jlong,                      // End time of the GC
	pub usage_before_gc: jobjectArray,        // Memory usage array before GC
	pub usage_after_gc: jobjectArray,         // Memory usage array after GC
	pub gc_ext_attribute_values_size: jint,   // set by the caller of GetGCStat
	pub gc_ext_attribute_values: *mut jvalue, // Array of jvalue for GC extension attributes
	pub num_gc_ext_attributes: jint, /* number of GC extension attribute values s are filled */
                                     /* -1 indicates gc_ext_attribute_values is not big enough */
}

#[repr(C)]
pub struct dcmdInfo {
	pub name: *const c_char,              // Name of the diagnostic command
	pub description: *const c_char,       // Short description
	pub impact: *const c_char,            // Impact on the JVM
	pub permission_class: *const c_char,  // Class name of the required permission if any
	pub permission_name: *const c_char,   // Permission name of the required permission if any
	pub permission_action: *const c_char, // Action name of the required permission if any
	pub num_arguments: c_int,             // Number of supported options or arguments
	pub enabled: jboolean, // True if the diagnostic command can be invoked, false otherwise
}

#[repr(C)]
pub struct dcmdArgInfo {
	pub name: *const c_char,           // Option/Argument name
	pub description: *const c_char,    // Short description
	pub type_: *const c_char,          // Type: STRING, BOOLEAN, etc.
	pub default_string: *const c_char, // Default value in a parsable string
	pub mandatory: jboolean,           // True if the option/argument is mandatory
	pub option: jboolean,              // True if it is an option, false if it is an argument
	// (see diagnosticFramework.hpp for option/argument definitions)
	pub multiple: jboolean, // True is the option can be specified several time
	pub position: c_int,    /* Expected position for this argument (this field is meaningless for options) */
}

#[repr(C)]
pub struct jmmInterface_1_ {
	pub reserved1: *mut c_void,
	pub reserved2: *mut c_void,

	pub GetVersion: unsafe extern "C" fn(env: *mut JNIEnv) -> jint,
	pub GetOptionalSupport: unsafe extern "C" fn(env: *mut JNIEnv, support_ptr: *mut jmmOptionalSupport) -> jint,
	pub GetThreadInfo: unsafe extern "C" fn(
		env: *mut JNIEnv,
		ids: jlongArray,
		maxDepth: jint,
		infoArray: jobjectArray,
	) -> jint,
	pub GetMemoryPools: unsafe extern "C" fn(env: *mut JNIEnv, mgr: jobject) -> jobjectArray,
	pub GetMemoryManagers: unsafe extern "C" fn(env: *mut JNIEnv, pool: jobject) -> jobjectArray,
	pub GetMemoryPoolUsage: unsafe extern "C" fn(env: *mut JNIEnv, pool: jobject) -> jobject,
	pub GetPeakMemoryPoolUsage: unsafe extern "C" fn(env: *mut JNIEnv, pool: jobject) -> jobject,
	pub GetTotalThreadAllocatedMemory: unsafe extern "C" fn(env: *mut JNIEnv) -> jlong,
	pub GetOneThreadAllocatedMemory: unsafe extern "C" fn(env: *mut JNIEnv, thread_id: jlong) -> jlong,
	pub GetThreadAllocatedMemory: unsafe extern "C" fn(env: *mut JNIEnv, ids: jlongArray, sizeArray: jlongArray) -> jlong,
	pub GetMemoryUsage: unsafe extern "C" fn(env: *mut JNIEnv, heap: jboolean) -> jobject,

	pub GetLongAttribute: unsafe extern "C" fn(env: *mut JNIEnv, obj: jobject, att: jmmLongAttribute) -> jlong,
	pub GetBoolAttribute: unsafe extern "C" fn(env: *mut JNIEnv, att: jmmBoolAttribute) -> jboolean,
	pub SetBoolAttribute: unsafe extern "C" fn(env: *mut JNIEnv, att: jmmBoolAttribute, flag: jboolean) -> jboolean,

	pub GetLongAttributes: unsafe extern "C" fn(
		env: *mut JNIEnv,
		obj: jobject,
		atts: *mut jmmLongAttribute,
		count: jint,
		result: *mut jlong,
	) -> jint,
	pub FindCircularBlockedThreads: unsafe extern "C" fn(env: *mut JNIEnv) -> jobjectArray,

	// Not used in JDK 6 or JDK 7
	pub GetThreadCpuTime: unsafe extern "C" fn(env: *mut JNIEnv, thread_id: jlong) -> jlong,

	pub GetVMGlobalNames: unsafe extern "C" fn(env: *mut JNIEnv) -> jobjectArray,
	pub GetVMGlobals: unsafe extern "C" fn(
		env: *mut JNIEnv,
		names: jobjectArray,
		globals: *mut jmmVMGlobal,
		count: jint,
	) -> jint,

	pub GetInternalThreadTimes: unsafe extern "C" fn(env: *mut JNIEnv, names: jobjectArray, times: jlongArray) -> jint,

	pub ResetStatistic: unsafe extern "C" fn(env: *mut JNIEnv, obj: jvalue, type_: jmmStatisticType) -> jboolean,

	pub SetPoolSensor: unsafe extern "C" fn(
		env: *mut JNIEnv,
		pool: jobject,
		type_: jmmThresholdType,
		sensor: jobject,
	) -> jboolean,
	pub SetPoolThreshold: unsafe extern "C" fn(
		env: *mut JNIEnv,
		pool: jobject,
		type_: jmmThresholdType,
		threshold: jlong,
	) -> jlong,
	pub GetPoolCollectionUsage: unsafe extern "C" fn(env: *mut JNIEnv, pool: jobject) -> jobject,

	pub GetGCExtAttributeInfo: unsafe extern "C" fn(
		env: *mut JNIEnv,
		mgr: jobject,
		ext_info: *mut jmmExtAttributeInfo,
		count: jint,
	) -> jint,
	pub GetLastGCStat: unsafe extern "C" fn(env: *mut JNIEnv, mgr: jobject, gc_stat: *mut jmmGCStat),

	pub GetThreadCpuTimeWithKind: unsafe extern "C" fn(env: *mut JNIEnv, thread_id: jlong, user_sys_cpu_time: jboolean) -> jlong,
	pub GetThreadCpuTimesWithKind: unsafe extern "C" fn(
		env: *mut JNIEnv,
		ids: jlongArray,
		timeArray: jlongArray,
		user_sys_cpu_time: jboolean,
	),

	pub DumpHeap0: unsafe extern "C" fn(env: *mut JNIEnv, outputfile: jstring, live: jboolean) -> jint,
	pub FindDeadlocks: unsafe extern "C" fn(env: *mut JNIEnv, object_monitors_only: jboolean) -> jobjectArray,
	pub SetVMGlobal: unsafe extern "C" fn(env: *mut JNIEnv, flag_name: jstring, new_value: jvalue),
	pub reserved6: *mut c_void,
	pub DumpThreads: unsafe extern "C" fn(
		env: *mut JNIEnv,
		ids: jlongArray,
		lockedMonitors: jboolean,
		lockedSynchronizers: jboolean,
		maxDepth: jint,
	) -> jobjectArray,
	pub SetGCNotificationEnabled: unsafe extern "C" fn(env: *mut JNIEnv, mgs: jobject, enabled: jboolean),
	pub GetDiagnosticCommands: unsafe extern "C" fn(env: *mut JNIEnv) -> jobjectArray,
	pub GetDiagnosticCommandInfo: unsafe extern "C" fn(env: *mut JNIEnv, cmds: jobjectArray, infoArray: *mut dcmdInfo),
	pub GetDiagnosticCommandArgumentsInfo: unsafe extern "C" fn(env: *mut JNIEnv, command: jstring, infoArray: *mut dcmdArgInfo),
	pub ExecuteDiagnosticCommand: unsafe extern "C" fn(env: *mut JNIEnv, command: jstring) -> jstring,
	pub SetDiagnosticFrameworkNotificationEnabled: unsafe extern "C" fn(env: *mut JNIEnv, enabled: jboolean),
}
