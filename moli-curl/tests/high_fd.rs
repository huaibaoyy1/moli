//! 描述符编号超过 `FD_SETSIZE` 时 libcurl 必须用 `poll()` 等待；编译宏见 `.cargo/config.toml` 的 `HAVE_POLL`。
#![cfg(target_os = "linux")]

use std::{
    io::Write,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::net::UnixStream,
    },
    time::Duration,
};

use curl::multi::{Multi, WaitFd};

#[test]
fn readable_socket_above_select_limit_is_reported() {
    let (reader, mut writer) = UnixStream::pair().unwrap();
    // 只把一个套接字复制到 fd_set 表示不了的编号上，不必真的打开上千个文件。
    let fd = unsafe {
        libc::fcntl(
            reader.as_raw_fd(),
            libc::F_DUPFD_CLOEXEC,
            libc::FD_SETSIZE as libc::c_int,
        )
    };
    assert!(
        fd >= 0,
        "进程的描述符上限须大于 FD_SETSIZE：{}",
        std::io::Error::last_os_error()
    );
    // SAFETY: fcntl 返回的新描述符归本测试独占。
    let high = unsafe { UnixStream::from_raw_fd(fd) };
    writer.write_all(b"x").unwrap();

    let mut fds = [WaitFd::new()];
    fds[0].set_fd(high.as_raw_fd());
    fds[0].poll_on_read(true);
    let multi = Multi::new();
    assert_eq!(multi.poll(&mut fds, Duration::from_secs(1)).unwrap(), 1);
    assert!(fds[0].received_read());
}
