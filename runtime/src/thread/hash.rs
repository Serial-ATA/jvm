use super::JavaThread;

/// Thread-specific hashcode generator
#[derive(Copy, Clone, Debug)]
pub struct HashState {
	state_x: u32,
	state_y: u32,
	state_z: u32,
	state_w: u32,
}

impl HashState {
	const INIT_STATE_Y: u32 = 842_502_087;
	const INIT_STATE_Z: u32 = 0x8767; // (int)(3579807591LL & 0xffff);
	const INIT_STATE_W: u32 = 273_326_509;

	/// Create a new, randomly seeded `HashState`
	pub(super) fn new() -> Self {
		HashState {
			state_x: std::random::random(..),
			state_y: Self::INIT_STATE_Y,
			state_z: Self::INIT_STATE_Z,
			state_w: Self::INIT_STATE_W,
		}
	}
}

impl JavaThread {
	/// Generate a new hash
	///
	/// This is implemented using Marsaglia's shift-xor RNG scheme
	pub fn next_hash(&self) -> u32 {
		let hash_state = self.hash_state.get();
		let mut t = hash_state.state_x;
		t ^= t << 11;

		let mut v = hash_state.state_w;
		v = (v ^ (v >> 19)) ^ (t ^ (t >> 8));

		let new_state = HashState {
			state_x: hash_state.state_y,
			state_y: hash_state.state_z,
			state_z: hash_state.state_w,
			state_w: v,
		};
		self.hash_state.set(new_state);

		v
	}
}
