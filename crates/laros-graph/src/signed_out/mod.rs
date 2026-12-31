//! What an item does and gives while nobody is signed in (Compiler → 14. Keys and the route graph → The signed-out
//! view). A value that says who's signed in is `null` then, like `Viewer`, and the code behind a test of it may never run.

mod gives;
mod runs;
mod told;

pub use gives::{GivenPii, Pii, SignedOut, signed_out};
pub use runs::{GuestRun, guest_run, run_without};
pub use told::given_to_everyone;
