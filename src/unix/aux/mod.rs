//! A/UX, Apple's UNIX for 68k Macintoshes (System V release 2 with BSD additions).
//!
//! Written from the headers of A/UX 3.1.1. `int`, `long` and pointers are 32 bits,
//! and anything of two bytes or more is aligned to 2. The structure layouts below
//! are what `clang -fdump-record-layouts` reports for those headers with the feature
//! macros A/UX's own `cc` defines (`_SYSV_SOURCE`, `_BSD_SOURCE`, `_AUX_SOURCE`) plus
//! `_POSIX_SOURCE`; the constants in `consts.rs` are generated from the same headers.
//!
//! A/UX has no threads, no `mmap`, no `poll` and no IPv6. The few types of those
//! that this crate's shared UNIX module needs for its declarations are here; the
//! functions are not in A/UX's C library, so using one is a link error.

use crate::prelude::*;

mod consts;
pub use self::consts::*;

pub type blkcnt_t = c_long;
pub type blksize_t = c_long;
pub type clock_t = c_long;
pub type clockid_t = c_int;
pub type dev_t = c_ushort;
pub type fsblkcnt_t = c_ulong;
pub type fsfilcnt_t = c_ulong;
pub type ino_t = c_ulong;
pub type mode_t = c_ushort;
pub type nfds_t = c_ulong;
pub type nlink_t = c_short;
pub type off_t = c_long;
pub type rlim_t = c_int;
pub type sa_family_t = c_ushort;
pub type sigset_t = c_int;
pub type socklen_t = c_int;
pub type speed_t = c_ulong;
pub type suseconds_t = c_long;
pub type tcflag_t = c_ulong;
pub type time_t = c_long;
pub type wchar_t = c_uint;

// No threads: these exist only so that the shared declarations compile.
pub type pthread_t = c_ulong;
pub type pthread_key_t = c_uint;

s! {
    pub struct stat {
        pub st_dev: dev_t,
        st_spare0: Padding<c_short>,
        pub st_mode: mode_t,
        pub st_nlink: nlink_t,
        st_spare1: Padding<c_int>,
        pub st_rdev: dev_t,
        pub st_size: off_t,
        pub st_atime: time_t,
        pub st_ino: ino_t,
        pub st_mtime: time_t,
        st_spare2: Padding<c_int>,
        pub st_ctime: time_t,
        st_spare3: Padding<c_int>,
        pub st_blksize: blksize_t,
        pub st_blocks: blkcnt_t,
        pub st_uid: crate::uid_t,
        pub st_gid: crate::gid_t,
    }

    pub struct dirent {
        pub d_ino: c_ulong,
        pub d_reclen: c_ushort,
        pub d_namlen: c_ushort,
        pub d_name: [c_char; 256],
    }

    pub struct sockaddr {
        pub sa_family: sa_family_t,
        pub sa_data: [c_char; 14],
    }

    pub struct in_addr {
        pub s_addr: crate::in_addr_t,
    }

    pub struct sockaddr_in {
        pub sin_family: sa_family_t,
        pub sin_port: crate::in_port_t,
        pub sin_addr: in_addr,
        pub sin_zero: [c_char; 8],
    }

    pub struct sockaddr_un {
        pub sun_family: sa_family_t,
        pub sun_path: [c_char; 108],
    }

    // A/UX has no `sockaddr_storage`; this is big enough for any address it has.
    pub struct sockaddr_storage {
        pub ss_family: sa_family_t,
        __ss_pad: Padding<[c_char; 126]>,
    }


    // No IPv6 on A/UX. The types are here because portable code names them.
    pub struct sockaddr_in6 {
        pub sin6_family: sa_family_t,
        pub sin6_port: crate::in_port_t,
        pub sin6_flowinfo: u32,
        pub sin6_addr: crate::in6_addr,
        pub sin6_scope_id: u32,
    }

    pub struct ip_mreq {
        pub imr_multiaddr: in_addr,
        pub imr_interface: in_addr,
    }

    pub struct msghdr {
        pub msg_name: *mut c_void,
        pub msg_namelen: socklen_t,
        pub msg_iov: *mut crate::iovec,
        pub msg_iovlen: c_int,
        pub msg_accrights: *mut c_void,
        pub msg_accrightslen: c_int,
    }

    pub struct hostent {
        pub h_name: *mut c_char,
        pub h_aliases: *mut *mut c_char,
        pub h_addrtype: c_int,
        pub h_length: c_int,
        pub h_addr_list: *mut *mut c_char,
    }

    // A/UX has `gethostbyname`, not `getaddrinfo`; the type is for the shared declarations.
    pub struct addrinfo {
        pub ai_flags: c_int,
        pub ai_family: c_int,
        pub ai_socktype: c_int,
        pub ai_protocol: c_int,
        pub ai_addrlen: socklen_t,
        pub ai_canonname: *mut c_char,
        pub ai_addr: *mut sockaddr,
        pub ai_next: *mut addrinfo,
    }

    pub struct sigaction {
        pub sa_sigaction: crate::sighandler_t,
        pub sa_mask: sigset_t,
        pub sa_flags: c_int,
    }

    pub struct termios {
        pub c_iflag: tcflag_t,
        pub c_oflag: tcflag_t,
        pub c_cflag: tcflag_t,
        pub c_lflag: tcflag_t,
        pub c_line: c_char,
        pub c_cc: [crate::cc_t; NCCS],
    }

    pub struct passwd {
        pub pw_name: *mut c_char,
        pub pw_passwd: *mut c_char,
        pub pw_uid: crate::uid_t,
        pub pw_gid: crate::gid_t,
        pub pw_age: *mut c_char,
        pub pw_comment: *mut c_char,
        pub pw_gecos: *mut c_char,
        pub pw_dir: *mut c_char,
        pub pw_shell: *mut c_char,
    }

    pub struct tm {
        pub tm_sec: c_int,
        pub tm_min: c_int,
        pub tm_hour: c_int,
        pub tm_mday: c_int,
        pub tm_mon: c_int,
        pub tm_year: c_int,
        pub tm_wday: c_int,
        pub tm_yday: c_int,
        pub tm_isdst: c_int,
    }

    pub struct timezone {
        pub tz_minuteswest: c_int,
        pub tz_dsttime: c_int,
    }

    pub struct itimerval {
        pub it_interval: crate::timeval,
        pub it_value: crate::timeval,
    }

    pub struct utsname {
        pub sysname: [c_char; 9],
        pub nodename: [c_char; 9],
        pub release: [c_char; 9],
        pub version: [c_char; 9],
        pub machine: [c_char; 9],
    }

    pub struct flock {
        pub l_type: c_short,
        pub l_whence: c_short,
        pub l_start: off_t,
        pub l_len: off_t,
        pub l_pid: crate::pid_t,
    }

    pub struct fd_set {
        pub fds_bits: [c_long; 4],
    }

    pub struct lconv {
        pub decimal_point: *mut c_char,
        pub thousands_sep: *mut c_char,
        pub grouping: *mut c_char,
        pub int_curr_symbol: *mut c_char,
        pub currency_symbol: *mut c_char,
        pub mon_decimal_point: *mut c_char,
        pub mon_thousands_sep: *mut c_char,
        pub mon_grouping: *mut c_char,
        pub positive_sign: *mut c_char,
        pub negative_sign: *mut c_char,
        pub frac_digits: c_char,
        pub int_frac_digits: c_char,
        pub p_cs_precedes: c_char,
        pub p_sep_by_space: c_char,
        pub n_cs_precedes: c_char,
        pub n_sep_by_space: c_char,
        pub p_sign_posn: c_char,
        pub n_sign_posn: c_char,
    }

    pub struct Dl_info {
        pub dli_fname: *const c_char,
        pub dli_fbase: *mut c_void,
        pub dli_sname: *const c_char,
        pub dli_saddr: *mut c_void,
    }

    pub struct sem_t {
        __unused: Padding<c_int>,
    }

    pub struct pthread_attr_t {
        __unused: Padding<c_int>,
    }

    pub struct pthread_mutex_t {
        __unused: Padding<c_int>,
    }

    pub struct pthread_mutexattr_t {
        __unused: Padding<c_int>,
    }

    pub struct pthread_cond_t {
        __unused: Padding<c_int>,
    }

    pub struct pthread_condattr_t {
        __unused: Padding<c_int>,
    }

    pub struct pthread_rwlock_t {
        __unused: Padding<c_int>,
    }

    pub struct pthread_rwlockattr_t {
        __unused: Padding<c_int>,
    }

    pub struct statvfs {
        pub f_bsize: c_ulong,
        pub f_frsize: c_ulong,
        pub f_blocks: fsblkcnt_t,
        pub f_bfree: fsblkcnt_t,
        pub f_bavail: fsblkcnt_t,
        pub f_files: fsfilcnt_t,
        pub f_ffree: fsfilcnt_t,
        pub f_favail: fsfilcnt_t,
        pub f_fsid: c_ulong,
        pub f_flag: c_ulong,
        pub f_namemax: c_ulong,
    }
}

// Names A/UX's headers lack for values it has, and the usual ones for the standard descriptors.
pub const ENOTSUP: c_int = EOPNOTSUPP;
pub const SHUT_RD: c_int = 0;
pub const SHUT_WR: c_int = 1;
pub const SHUT_RDWR: c_int = 2;

// A/UX has no IPv6, and its IP has no option for the time to live. Portable code
// names these all the same, so they have the usual BSD numbers here: a `socket`
// of AF_INET6 fails, and so does a `setsockopt` of any of the options.
pub const AF_INET6: c_int = AF_MAX + 1;
pub const IPPROTO_IPV6: c_int = 41;
pub const IP_TTL: c_int = 4;
pub const IPV6_UNICAST_HOPS: c_int = 4;
pub const IPV6_MULTICAST_IF: c_int = 9;
pub const IPV6_MULTICAST_HOPS: c_int = 10;
pub const IPV6_MULTICAST_LOOP: c_int = 11;
pub const IPV6_ADD_MEMBERSHIP: c_int = 12;
pub const IPV6_DROP_MEMBERSHIP: c_int = 13;
pub const IPV6_V6ONLY: c_int = 27;
pub const PTHREAD_STACK_MIN: size_t = 0;

// The exit status as `wait` reports it (<sys/wait.h>).
f! {
    pub const safe fn WIFSTOPPED(status: c_int) -> bool {
        (status & 0xff) == 0x7f
    }

    pub const safe fn WSTOPSIG(status: c_int) -> c_int {
        (status >> 8) & 0xff
    }

    pub const safe fn WIFSIGNALED(status: c_int) -> bool {
        (status & 0xff) != 0x7f && (status & 0x7f) != 0
    }

    pub const safe fn WTERMSIG(status: c_int) -> c_int {
        status & 0x7f
    }

    pub const safe fn WIFEXITED(status: c_int) -> bool {
        (status & 0xff) == 0
    }

    pub const safe fn WEXITSTATUS(status: c_int) -> c_int {
        (status >> 8) & 0xff
    }

    pub const safe fn WCOREDUMP(status: c_int) -> bool {
        (status & 0x80) != 0
    }

    pub const safe fn WIFCONTINUED(_status: c_int) -> bool {
        false
    }
}

f! {
    pub unsafe fn FD_CLR(fd: c_int, set: *mut fd_set) -> () {
        (*set).fds_bits[fd as usize / 32] &= !(1 << (fd as usize % 32));
    }

    pub unsafe fn FD_ISSET(fd: c_int, set: *const fd_set) -> bool {
        (*set).fds_bits[fd as usize / 32] & (1 << (fd as usize % 32)) != 0
    }

    pub unsafe fn FD_SET(fd: c_int, set: *mut fd_set) -> () {
        (*set).fds_bits[fd as usize / 32] |= 1 << (fd as usize % 32);
    }

    pub unsafe fn FD_ZERO(set: *mut fd_set) -> () {
        (*set).fds_bits = [0; 4];
    }
}

extern "C" {
    pub static mut errno: c_int;
    pub static mut environ: *mut *mut c_char;
    pub static sys_nerr: c_int;
    pub static sys_errlist: [*const c_char; 0];
    pub static mut h_errno: c_int;

    pub fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    pub fn gettimeofday(tp: *mut crate::timeval, tz: *mut timezone) -> c_int;
    pub fn settimeofday(tp: *const crate::timeval, tz: *const timezone) -> c_int;
    pub fn setitimer(which: c_int, new: *const itimerval, old: *mut itimerval) -> c_int;
    pub fn getitimer(which: c_int, value: *mut itimerval) -> c_int;

    pub fn bind(socket: c_int, address: *const sockaddr, address_len: socklen_t) -> c_int;
    pub fn recvfrom(
        socket: c_int,
        buf: *mut c_void,
        len: size_t,
        flags: c_int,
        addr: *mut sockaddr,
        addrlen: *mut socklen_t,
    ) -> ssize_t;
    pub fn readv(fd: c_int, iov: *const crate::iovec, iovcnt: c_int) -> ssize_t;
    pub fn writev(fd: c_int, iov: *const crate::iovec, iovcnt: c_int) -> ssize_t;
    pub fn recvmsg(fd: c_int, msg: *mut msghdr, flags: c_int) -> ssize_t;
    pub fn sendmsg(fd: c_int, msg: *const msghdr, flags: c_int) -> ssize_t;
    pub fn gethostbyname(name: *const c_char) -> *mut hostent;
    pub fn gethostbyaddr(addr: *const c_char, len: c_int, kind: c_int) -> *mut hostent;
    pub fn inet_addr(cp: *const c_char) -> crate::in_addr_t;
    pub fn inet_ntoa(addr: in_addr) -> *mut c_char;

    pub fn setgroups(ngroups: c_int, gidset: *const crate::gid_t) -> c_int;
    pub fn getgroups(ngroups: c_int, gidset: *mut crate::gid_t) -> c_int;
    pub fn wait3(status: *mut c_int, options: c_int, rusage: *mut c_void) -> crate::pid_t;
    pub fn getwd(buf: *mut c_char) -> *mut c_char;
    pub fn getdtablesize() -> c_int;
    pub fn bcopy(src: *const c_void, dst: *mut c_void, len: c_int);
    pub fn bzero(dst: *mut c_void, len: c_int);
    pub fn uname(buf: *mut utsname) -> c_int;
    pub fn sigsetmask(mask: c_int) -> c_int;
    pub fn sigblock(mask: c_int) -> c_int;

    pub fn sigsuspend(mask: *const sigset_t) -> c_int;
}
