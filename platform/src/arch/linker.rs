/// Whether the current architecture supports `java.lang.foreign.Linker`
pub fn supports_foreign_linker() -> bool {
	super::imp::linker::supports_foreign_linker()
}
