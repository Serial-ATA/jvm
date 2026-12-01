use common::sync::ForceSendSync;

mod attributes;
mod diagnostic;
mod gc;
mod heap;
mod stats;
mod thread;
mod version;
mod vm;

static RAW_JMM_INTERFACE: ForceSendSync<jmm::sys::jmmInterface_1_> =
	ForceSendSync::new(jmm::sys::jmmInterface_1_ {
		reserved1: core::ptr::null_mut(),
		reserved2: core::ptr::null_mut(),
		GetVersion: version::GetVersion,
		GetOptionalSupport: vm::GetOptionalSupport,
		GetThreadInfo: thread::GetThreadInfo,
		GetMemoryPools: gc::GetMemoryPools,
		GetMemoryManagers: gc::GetMemoryManagers,
		GetMemoryPoolUsage: gc::GetMemoryPoolUsage,
		GetPeakMemoryPoolUsage: gc::GetPeakMemoryPoolUsage,
		GetTotalThreadAllocatedMemory: thread::GetTotalThreadAllocatedMemory,
		GetOneThreadAllocatedMemory: thread::GetOneThreadAllocatedMemory,
		GetThreadAllocatedMemory: thread::GetThreadAllocatedMemory,
		GetMemoryUsage: heap::GetMemoryUsage,
		GetLongAttribute: attributes::GetLongAttribute,
		GetBoolAttribute: attributes::GetBoolAttribute,
		SetBoolAttribute: attributes::SetBoolAttribute,
		GetLongAttributes: attributes::GetLongAttributes,
		FindCircularBlockedThreads: thread::FindCircularBlockedThreads,
		GetThreadCpuTime: thread::GetThreadCpuTime,
		GetVMGlobalNames: vm::GetVMGlobalNames,
		GetVMGlobals: vm::GetVMGlobals,
		GetInternalThreadTimes: thread::GetInternalThreadTimes,
		ResetStatistic: stats::ResetStatistic,
		SetPoolSensor: gc::SetPoolSensor,
		SetPoolThreshold: gc::SetPoolThreshold,
		GetPoolCollectionUsage: gc::GetPoolCollectionUsage,
		GetGCExtAttributeInfo: gc::GetGCExtAttributeInfo,
		GetLastGCStat: gc::GetLastGCStat,
		GetThreadCpuTimeWithKind: thread::GetThreadCpuTimeWithKind,
		GetThreadCpuTimesWithKind: thread::GetThreadCpuTimesWithKind,
		DumpHeap0: heap::DumpHeap0,
		FindDeadlocks: thread::FindDeadlocks,
		SetVMGlobal: vm::SetVMGlobal,
		reserved6: core::ptr::null_mut(),
		DumpThreads: thread::DumpThreads,
		SetGCNotificationEnabled: gc::SetGCNotificationEnabled,
		GetDiagnosticCommands: diagnostic::GetDiagnosticCommands,
		GetDiagnosticCommandInfo: diagnostic::GetDiagnosticCommandInfo,
		GetDiagnosticCommandArgumentsInfo: diagnostic::GetDiagnosticCommandArgumentsInfo,
		ExecuteDiagnosticCommand: diagnostic::ExecuteDiagnosticCommand,
		SetDiagnosticFrameworkNotificationEnabled:
			diagnostic::SetDiagnosticFrameworkNotificationEnabled,
	});

pub fn interface() -> &'static jmm::sys::jmmInterface_1_ {
	&RAW_JMM_INTERFACE
}
