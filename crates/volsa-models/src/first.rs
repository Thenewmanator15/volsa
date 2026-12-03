//! The thread that draws a window, put before the work done behind it. (A model folder has nothing
//! to do with it: this crate is where Volsa's calls into the system live.)
//!
//! While a scan is built, read or lined up, every core can be busy with it, and the system then
//! shares the cores between that work and the window's own thread by turns of some
//! milliseconds: a frame of the window that waits for its turn is late. The window's thread is
//! asked for first, so that it takes a core whenever it has something to do; it sleeps between
//! frames, and so takes no more than it uses.
//!
//! The call into the system is marked unsafe, and carries a `SAFETY` comment. Elsewhere than on
//! Windows nothing is done.

/// Ask the system to run the calling thread before threads of usual priority. Whether it did.
pub fn put_this_thread_first() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
        };
        // SAFETY: `GetCurrentThread` gives a pseudo handle for the calling thread, which needs
        // no closing and is valid for as long as this call lasts; `SetThreadPriority` reads it
        // and the priority given, and touches nothing of this program's memory.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL).is_ok() }
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_thread_can_be_put_first_on_windows_and_nothing_is_done_elsewhere() {
        let put = std::thread::spawn(super::put_this_thread_first)
            .join()
            .expect("the thread did not panic");
        assert_eq!(put, cfg!(windows));
    }
}
