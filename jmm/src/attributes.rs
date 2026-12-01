#[repr(i32)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum LongAttribute {
	ClassLoadedCount = 1,
	ClassUnloadedCount = 2,
	ThreadTotalCount = 3,
	ThreadLiveCount = 4,
	ThreadPeakCount = 5,
	ThreadDaemonCount = 6,
	JvmInitDoneTimeMs = 7,
	CompileTotalTimeMs = 8,
	GcTimeMs = 9,
	GcCount = 10,
	JvmUptimeMs = 11,
	TotalGcCpuTime = 12,
	InternalAttributeIndex = 100,
	ClassLoadedBytes = 101,
	ClassUnloadedBytes = 102,
	TotalClassloadTimeMs = 103,
	VmGlobalCount = 104,
	SafepointCount = 105,
	TotalSafepointSyncTimeMs = 106,
	TotalStoppedTimeMs = 107,
	TotalAppTimeMs = 108,
	VmThreadCount = 109,
	ClassInitTotalCount = 110,
	ClassInitTotalTimeMs = 111,
	MethodDataSizeBytes = 112,
	ClassVerifyTotalTimeMs = 113,
	SharedClassLoadedCount = 114,
	SharedClassUnloadedCount = 115,
	SharedClassLoadedBytes = 116,
	SharedClassUnloadedBytes = 117,
	OsAttributeIndex = 200,
	OsProcessId = 201,
	OsMemTotalPhysicalBytes = 202,
	GcExtAttributeInfoSize = 401,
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
