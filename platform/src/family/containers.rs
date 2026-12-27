// Export family specific impls

use super::imp::containers as imp;

/// Whether the VM is (assumed) to be running in a container
pub fn is_containerized() -> bool {
	imp::is_containerized()
}
