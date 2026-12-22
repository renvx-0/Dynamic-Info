use std::ffi::{CString, c_char, c_int, c_void};
use std::ptr::{null, null_mut};

#[link(name = "winsqlite3", kind = "raw-dylib")]
unsafe extern "C" {
    fn sqlite3_open_v2(path: *const c_char, db: *mut *mut c_void, flags: c_int, vfs: *const c_char) -> c_int;
    fn sqlite3_close(db: *mut c_void) -> c_int;
    fn sqlite3_prepare_v2(db: *mut c_void, sql: *const c_char, len: c_int, stmt: *mut *mut c_void, tail: *mut *const c_char) -> c_int;
    fn sqlite3_step(stmt: *mut c_void) -> c_int;
    fn sqlite3_column_int64(stmt: *mut c_void, column: c_int) -> i64;
    fn sqlite3_finalize(stmt: *mut c_void) -> c_int;
}

const OK: c_int = 0;
const ROW: c_int = 100;
const DONE: c_int = 101;
const READ_ONLY: c_int = 1;

pub struct ToastIds(*mut c_void);

impl ToastIds {
    pub fn open() -> Option<Self> {
        let folder = std::env::var("LOCALAPPDATA").ok()?;
        Self::open_file(&format!("{folder}\\Microsoft\\Windows\\Notifications\\wpndatabase.db"))
    }

    fn open_file(path: &str) -> Option<Self> {
        let path = CString::new(path).ok()?;
        let mut db = null_mut();
        let result = unsafe { sqlite3_open_v2(path.as_ptr(), &mut db, READ_ONLY, null()) };
        let ids = Self(db);
        (result == OK).then_some(ids)
    }

    pub fn read(&self) -> Option<Vec<u32>> {
        let mut ids = Vec::new();
        unsafe {
            let mut stmt = null_mut();
            let sql = c"SELECT Id FROM Notification WHERE Type = 'toast' ORDER BY Id";
            if sqlite3_prepare_v2(self.0, sql.as_ptr(), -1, &mut stmt, null_mut()) != OK {
                return None;
            }
            let mut result = sqlite3_step(stmt);
            while result == ROW {
                ids.push(sqlite3_column_int64(stmt, 0) as u32);
                result = sqlite3_step(stmt);
            }
            sqlite3_finalize(stmt);
            (result == DONE).then_some(ids)
        }
    }
}

impl Drop for ToastIds {
    fn drop(&mut self) {
        unsafe { sqlite3_close(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::ToastIds;

    #[test]
    fn missing_database_is_not_an_error() {
        assert!(ToastIds::open_file("Z:\\missing\\wpndatabase.db").is_none());
    }
}
