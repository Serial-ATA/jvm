use std::ffi::c_int;

#[repr(i32)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum LongAttribute {
    /// Total number of loaded classes
	ClassLoadedCount = 1,
    /// Total number of unloaded classes
	ClassUnloadedCount = 2,
    /// Total number of threads that have been started
	ThreadTotalCount = 3,
    /// Current number of live threads
	ThreadLiveCount = 4,
    /// Peak number of live threads
	ThreadPeakCount = 5,
    /// Current number of daemon threads
	ThreadDaemonCount = 6,
    /// Time when the JVM finished initialization
	JvmInitDoneTimeMs = 7,
    /// Total accumulated time spent in compilation
	CompileTotalTimeMs = 8,
    /// Total accumulated time spent in garbage collection
	GcTimeMs = 9,
    /// Total number of garbage collections
	GcCount = 10,
    /// The JVM uptime in milliseconds
	JvmUptimeMs = 11,
    /// Total accumulated garbage collection CPU time
	TotalGcCpuTime = 12,

    // == Internal attributes ==

    /// Number of bytes loaded for instance classes
	ClassLoadedBytes = 101,
    /// Number of bytes unloaded for instance classes
	ClassUnloadedBytes = 102,
    /// Accumulated VM class loader time
	TotalClassloadTimeMs = 103,
    /// Total number of VM internal flags
	VmGlobalCount = 104,
    /// Total number of safepoints
	SafepointCount = 105,
    /// Accumulated time spent getting to safepoints
	TotalSafepointSyncTimeMs = 106,
    /// Accumulated time spent at safepoints
	TotalStoppedTimeMs = 107,
    /// Accumulated time spent in Java application
	TotalAppTimeMs = 108,
    /// Current number of VM internal threads
	VmThreadCount = 109,
    /// Total number of class initializers run
	ClassInitTotalCount = 110,
    /// Accumulated time spent in class initializers
	ClassInitTotalTimeMs = 111,
    /// Total size of method data in memory
	MethodDataSizeBytes = 112,
    /// Accumulated time spent in class verification
	ClassVerifyTotalTimeMs = 113,
    /// Number of shared classes loaded
	SharedClassLoadedCount = 114,
    /// Number of shared classes unloaded
	SharedClassUnloadedCount = 115,
    /// Number of bytes loaded for shared classes
	SharedClassLoadedBytes = 116,
    /// Number of bytes unlaoded for shared classes
	SharedClassUnloadedBytes = 117,

    // == OS attributes ==

    // The JVM process ID
	OsProcessId = 201,
    /// The physical memory size
	OsMemTotalPhysicalBytes = 202,

    /// The size of the GC-specific attributes for a given GC memory manager
	GcExtAttributeInfoSize = 401,
}

impl TryFrom<c_int> for LongAttribute {
    type Error = ();

    fn try_from(value: c_int) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::ClassLoadedCount),
            2 => Ok(Self::ClassUnloadedCount),
            3 => Ok(Self::ThreadTotalCount),
            4 => Ok(Self::ThreadLiveCount),
            5 => Ok(Self::ThreadPeakCount),
            6 => Ok(Self::ThreadDaemonCount),
            7 => Ok(Self::JvmInitDoneTimeMs),
            8 => Ok(Self::CompileTotalTimeMs),
            9 => Ok(Self::GcTimeMs),
            10 => Ok(Self::GcCount),
            11 => Ok(Self::JvmUptimeMs),
            12 => Ok(Self::TotalGcCpuTime),
            101 => Ok(Self::ClassLoadedBytes),
            102 => Ok(Self::ClassUnloadedBytes),
            103 => Ok(Self::TotalClassloadTimeMs),
            104 => Ok(Self::VmGlobalCount),
            105 => Ok(Self::SafepointCount),
            106 => Ok(Self::TotalSafepointSyncTimeMs),
            107 => Ok(Self::TotalStoppedTimeMs),
            108 => Ok(Self::TotalAppTimeMs),
            109 => Ok(Self::VmThreadCount),
            110 => Ok(Self::ClassInitTotalCount),
            111 => Ok(Self::ClassInitTotalTimeMs),
            112 => Ok(Self::MethodDataSizeBytes),
            113 => Ok(Self::ClassVerifyTotalTimeMs),
            114 => Ok(Self::SharedClassLoadedCount),
            115 => Ok(Self::SharedClassUnloadedCount),
            116 => Ok(Self::SharedClassLoadedBytes),
            117 => Ok(Self::SharedClassUnloadedBytes),
            201 => Ok(Self::OsProcessId),
            202 => Ok(Self::OsMemTotalPhysicalBytes),
            401 => Ok(Self::GcExtAttributeInfoSize),
            _ => Err(())
        }
    }
}

#[repr(i32)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum BoolAttribute {
	VerboseGc = 21,
	VerboseClass = 22,
	ThreadContentionMonitoring = 23,
	ThreadCpuTime = 24,
	ThreadAllocatedMemory = 25,
}

#[repr(i32)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ThreadState {
	Suspended = 0x0010_0000,
	Native = 0x0040_0000,
}

#[repr(i32)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum StatisticType {
	PeakThreadCount = 801,
	ThreadContentionCount = 802,
	ThreadContentionTime = 803,
	ThreadContentionStat = 804,
	PeakPoolUsage = 805,
	GcStat = 806,
}

#[repr(i32)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ThresholdType {
	UsageThresholdHigh = 901,
	UsageThresholdLow = 902,
	CollectionUsageThresholdHigh = 903,
	CollectionUsageThresholdLow = 904,
}
