use ::jmm::sys::{dcmdArgInfo, dcmdInfo};
use ::jni::sys::{JNIEnv, jboolean, jobjectArray, jstring};

pub unsafe extern "C" fn GetDiagnosticCommands(_env: *mut JNIEnv) -> jobjectArray {
	unimplemented!("jmm::GetDiagnosticCommands");
}

pub unsafe extern "C" fn GetDiagnosticCommandInfo(
	_env: *mut JNIEnv,
	_cmds: jobjectArray,
	_infoArray: *mut dcmdInfo,
) {
	unimplemented!("jmm::GetDiagnosticCommandInfo");
}

pub unsafe extern "C" fn GetDiagnosticCommandArgumentsInfo(
	_env: *mut JNIEnv,
	_command: jstring,
	_infoArray: *mut dcmdArgInfo,
) {
	unimplemented!("jmm::GetDiagnosticCommandArgumentsInfo");
}

pub unsafe extern "C" fn ExecuteDiagnosticCommand(_env: *mut JNIEnv, _command: jstring) -> jstring {
	unimplemented!("jmm::ExecuteDiagnosticCommand");
}

pub unsafe extern "C" fn SetDiagnosticFrameworkNotificationEnabled(
	_env: *mut JNIEnv,
	_enabled: jboolean,
) {
	unimplemented!("jmm::SetDiagnosticFrameworkNotificationEnabled");
}
