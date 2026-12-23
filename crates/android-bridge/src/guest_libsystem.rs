//! Guest libSystem bridge: the C surface the Swift runtime
//! and guest Foundation bind against (malloc, pthread, file
//! IO, stdio, time, dlopen, dyld image APIs, dispatch extras,
//! math, CMTime). Indices continue the C_FN table after the
//! guest UIKit bridge (275-395) and the QuartzCore bridge (990-1019); libSystem sits between them at 396-989, with swift_once at 1023 past the QuartzCore table, the socket family at 1024-1053 (see guest_sockets), strtok at 1054-1055, the guest wall-clock setters at 1056-1058, cache maintenance at 1059-1060, and __cxa_rethrow at 1061.
//!
//! Honest limits: one guest thread (pthread_create returns
//! EAGAIN; cond waits return immediately), file IO is real
//! against the system image (read-only) and a per-launch
//! sandbox directory, sockets are real host sockets with
//! loopback-only listeners.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::rc::Rc;
use std::cell::{Cell, RefCell};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use objc_runtime::bridge::BridgeError;
use objc_runtime::direct::{BridgeCore, DirectGate};

use crate::hle_dispatch::{HleCell, HleState, StateCell};

pub mod libsys_fn {
    pub const MALLOC: u32 = 396;
    pub const CALLOC: u32 = 397;
    pub const REALLOC: u32 = 398;
    pub const FREE: u32 = 399;
    pub const POSIX_MEMALIGN: u32 = 400;
    pub const ALIGNED_ALLOC: u32 = 401;
    pub const MALLOC_SIZE: u32 = 402;
    pub const MALLOC_GOOD_SIZE: u32 = 403;
    pub const VALLOC: u32 = 404;
    pub const MALLOC_DEFAULT_ZONE: u32 = 405;
    pub const MALLOC_ZONE_MALLOC: u32 = 406;
    pub const MALLOC_ZONE_CALLOC: u32 = 407;
    pub const MALLOC_ZONE_REALLOC: u32 = 408;
    pub const MALLOC_ZONE_FREE: u32 = 409;
    pub const ERROR_FN: u32 = 410;
    pub const WRITE: u32 = 411;
    pub const READ: u32 = 412;
    pub const OPEN: u32 = 413;
    pub const CLOSE: u32 = 414;
    pub const LSEEK: u32 = 415;
    pub const FSTAT: u32 = 416;
    pub const STAT: u32 = 417;
    pub const LSTAT: u32 = 418;
    pub const ACCESS: u32 = 419;
    pub const FTRUNCATE: u32 = 420;
    pub const TRUNCATE: u32 = 421;
    pub const UNLINK: u32 = 422;
    pub const RENAME: u32 = 423;
    pub const MKDIR: u32 = 424;
    pub const RMDIR: u32 = 425;
    pub const GETCWD: u32 = 426;
    pub const CHDIR: u32 = 427;
    pub const REALPATH: u32 = 428;
    pub const PREAD: u32 = 429;
    pub const PWRITE: u32 = 430;
    pub const FCNTL: u32 = 431;
    pub const IOCTL: u32 = 432;
    pub const DUP: u32 = 433;
    pub const DUP2: u32 = 434;
    pub const PIPE: u32 = 435;
    pub const ISATTY: u32 = 436;
    pub const FSYNC: u32 = 437;
    pub const OPENDIR: u32 = 438;
    pub const READDIR: u32 = 439;
    pub const CLOSEDIR: u32 = 440;
    pub const READLINK: u32 = 441;
    pub const SYMLINK: u32 = 442;
    pub const LINK: u32 = 443;
    pub const CHMOD: u32 = 444;
    pub const FCHMOD: u32 = 445;
    pub const FLOCK: u32 = 446;
    pub const MMAP: u32 = 447;
    pub const MUNMAP: u32 = 448;
    pub const MPROTECT: u32 = 449;
    pub const MSYNC: u32 = 450;
    pub const GETENV: u32 = 451;
    pub const SETENV: u32 = 452;
    pub const UNSETENV: u32 = 453;
    pub const NS_GET_ENVIRON: u32 = 454;
    pub const GETPROGNAME: u32 = 455;
    pub const SETPROGNAME: u32 = 456;
    pub const ABORT: u32 = 457;
    pub const EXIT: u32 = 458;
    pub const _EXIT: u32 = 459;
    pub const ATEXIT: u32 = 460;
    pub const CXA_ATEXIT: u32 = 461;
    pub const CXA_FINALIZE: u32 = 462;
    pub const CXA_GUARD_ACQUIRE: u32 = 463;
    pub const CXA_GUARD_RELEASE: u32 = 464;
    pub const CXA_GUARD_ABORT: u32 = 465;
    pub const CXA_THROW: u32 = 466;
    pub const CLOCK_GETTIME: u32 = 467;
    pub const CLOCK_GETRES: u32 = 468;
    pub const GETTIMEOFDAY: u32 = 469;
    pub const TIME: u32 = 470;
    pub const MACH_ABSOLUTE_TIME: u32 = 471;
    pub const MACH_TIMEBASE_INFO: u32 = 472;
    pub const NANOSLEEP: u32 = 473;
    pub const USLEEP: u32 = 474;
    pub const SLEEP: u32 = 475;
    pub const ARC4RANDOM: u32 = 476;
    pub const ARC4RANDOM_BUF: u32 = 477;
    pub const GETENTROPY: u32 = 478;
    pub const SYSCONF: u32 = 479;
    pub const GETPAGESIZE: u32 = 480;
    pub const GETPID: u32 = 481;
    pub const GETPPID: u32 = 482;
    pub const GETUID: u32 = 483;
    pub const GETEUID: u32 = 484;
    pub const GETGID: u32 = 485;
    pub const GETEGID: u32 = 486;
    pub const GETHOSTNAME: u32 = 487;
    pub const UNAME: u32 = 488;
    pub const SYSCTL: u32 = 489;
    pub const SYSCTLBYNAME: u32 = 490;
    pub const ISSETUGID: u32 = 491;
    pub const DLOPEN: u32 = 492;
    pub const DLSYM: u32 = 493;
    pub const DLCLOSE: u32 = 494;
    pub const DLERROR: u32 = 495;
    pub const DLADDR: u32 = 496;
    pub const PTHREAD_SELF: u32 = 497;
    pub const PTHREAD_EQUAL: u32 = 498;
    pub const PTHREAD_KEY_CREATE: u32 = 499;
    pub const PTHREAD_KEY_DELETE: u32 = 500;
    pub const PTHREAD_GETSPECIFIC: u32 = 501;
    pub const PTHREAD_SETSPECIFIC: u32 = 502;
    pub const PTHREAD_KEY_INIT_NP: u32 = 503;
    pub const PTHREAD_ONCE: u32 = 504;
    pub const PTHREAD_MUTEX_INIT: u32 = 505;
    pub const PTHREAD_MUTEX_LOCK: u32 = 506;
    pub const PTHREAD_MUTEX_UNLOCK: u32 = 507;
    pub const PTHREAD_MUTEX_TRYLOCK: u32 = 508;
    pub const PTHREAD_MUTEX_DESTROY: u32 = 509;
    pub const PTHREAD_RWLOCK_INIT: u32 = 510;
    pub const PTHREAD_RWLOCK_RDLOCK: u32 = 511;
    pub const PTHREAD_RWLOCK_WRLOCK: u32 = 512;
    pub const PTHREAD_RWLOCK_UNLOCK: u32 = 513;
    pub const PTHREAD_RWLOCK_DESTROY: u32 = 514;
    pub const PTHREAD_COND_INIT: u32 = 515;
    pub const PTHREAD_COND_WAIT: u32 = 516;
    pub const PTHREAD_COND_TIMEDWAIT: u32 = 517;
    pub const PTHREAD_COND_SIGNAL: u32 = 518;
    pub const PTHREAD_COND_BROADCAST: u32 = 519;
    pub const PTHREAD_COND_DESTROY: u32 = 520;
    pub const PTHREAD_CREATE: u32 = 521;
    pub const PTHREAD_JOIN: u32 = 522;
    pub const PTHREAD_DETACH: u32 = 523;
    pub const PTHREAD_EXIT: u32 = 524;
    pub const PTHREAD_MAIN_NP: u32 = 525;
    pub const PTHREAD_THREADID_NP: u32 = 526;
    pub const PTHREAD_GET_STACKADDR_NP: u32 = 527;
    pub const PTHREAD_GET_STACKSIZE_NP: u32 = 528;
    pub const PTHREAD_SETNAME_NP: u32 = 529;
    pub const PTHREAD_GETNAME_NP: u32 = 530;
    pub const PTHREAD_ATTR: u32 = 531;
    pub const SCHED_YIELD: u32 = 532;
    pub const OS_UNFAIR_LOCK_LOCK: u32 = 533;
    pub const OS_UNFAIR_LOCK_UNLOCK: u32 = 534;
    pub const OS_UNFAIR_LOCK_TRYLOCK: u32 = 535;
    pub const OS_UNFAIR_LOCK_ASSERT: u32 = 536;
    pub const DYLD_IMAGE_COUNT: u32 = 537;
    pub const DYLD_GET_IMAGE_NAME: u32 = 538;
    pub const DYLD_GET_IMAGE_HEADER: u32 = 539;
    pub const DYLD_GET_IMAGE_VMADDR_SLIDE: u32 = 540;
    pub const DYLD_REGISTER_ADD_IMAGE: u32 = 541;
    pub const DYLD_REGISTER_REMOVE_IMAGE: u32 = 542;
    pub const DYLD_GET_IMAGE_UUID: u32 = 543;
    pub const DYLD_GET_PROGRAM_SDK_VERSION: u32 = 544;
    pub const DYLD_GET_SDK_VERSION: u32 = 545;
    pub const DYLD_GET_MIN_OS_VERSION: u32 = 546;
    pub const DYLD_IMAGE_PATH_CONTAINING_ADDRESS: u32 = 547;
    pub const DYLD_FIND_UNWIND_SECTIONS: u32 = 548;
    pub const DYLD_IS_OBJC_CONSTANT: u32 = 549;
    pub const FWRITE: u32 = 550;
    pub const FREAD: u32 = 551;
    pub const FPUTS: u32 = 552;
    pub const FPUTC: u32 = 553;
    pub const PUTCHAR: u32 = 554;
    pub const PUTS: u32 = 555;
    pub const FFLUSH: u32 = 556;
    pub const FOPEN: u32 = 557;
    pub const FCLOSE: u32 = 558;
    pub const FSEEK: u32 = 559;
    pub const FTELL: u32 = 560;
    pub const REWIND: u32 = 561;
    pub const FGETS: u32 = 562;
    pub const FGETC: u32 = 563;
    pub const UNGETC: u32 = 564;
    pub const FEOF: u32 = 565;
    pub const FERROR: u32 = 566;
    pub const CLEARERR: u32 = 567;
    pub const FILENO: u32 = 568;
    pub const PRINTF: u32 = 569;
    pub const VPRINTF: u32 = 570;
    pub const FPRINTF: u32 = 571;
    pub const VFPRINTF: u32 = 572;
    pub const SPRINTF: u32 = 573;
    pub const VSPRINTF: u32 = 574;
    pub const SNPRINTF: u32 = 575;
    pub const VSNPRINTF: u32 = 576;
    pub const ASPRINTF: u32 = 577;
    pub const VASPRINTF: u32 = 578;
    pub const DPRINTF: u32 = 579;
    pub const VDPRINTF: u32 = 580;
    pub const STRCMP: u32 = 581;
    pub const STRNCMP: u32 = 582;
    pub const STRCHR: u32 = 583;
    pub const STRRCHR: u32 = 584;
    pub const STRSTR: u32 = 585;
    pub const STRCPY: u32 = 586;
    pub const STRNCPY: u32 = 587;
    pub const STRCAT: u32 = 588;
    pub const STRNCAT: u32 = 589;
    pub const STRDUP: u32 = 590;
    pub const STRNDUP: u32 = 591;
    pub const STRLEN: u32 = 592;
    pub const MEMCHR: u32 = 593;
    pub const MEMCPY: u32 = 594;
    pub const MEMMOVE: u32 = 595;
    pub const MEMSET: u32 = 596;
    pub const MEMCMP: u32 = 597;
    pub const BZERO: u32 = 598;
    pub const STRERROR: u32 = 599;
    pub const STRERROR_R: u32 = 600;
    pub const STRTOL: u32 = 601;
    pub const STRTOLL: u32 = 602;
    pub const STRTOUL: u32 = 603;
    pub const STRTOD: u32 = 604;
    pub const ATOI: u32 = 605;
    pub const QSORT: u32 = 606;
    pub const BSEARCH: u32 = 607;
    pub const BLOCK_COPY: u32 = 608;
    pub const BLOCK_RELEASE: u32 = 609;
    pub const DISPATCH_APPLY: u32 = 610;
    pub const DISPATCH_BARRIER: u32 = 611;
    pub const DISPATCH_DATA_CREATE: u32 = 612;
    pub const DISPATCH_DATA_GET_SIZE: u32 = 613;
    pub const DISPATCH_DATA_COPY_REGION: u32 = 614;
    pub const DISPATCH_DATA_CREATE_CONCAT: u32 = 615;
    pub const DISPATCH_DATA_CREATE_MAP: u32 = 616;
    pub const DISPATCH_DATA_APPLY: u32 = 617;
    pub const DISPATCH_DATA_CREATE_SUBRANGE: u32 = 618;
    pub const DISPATCH_DATA_DESTRUCTOR_FREE: u32 = 619;
    pub const DISPATCH_DATA_DESTRUCTOR_MUNMAP: u32 = 620;
    pub const DISPATCH_IO_CREATE: u32 = 621;
    pub const DISPATCH_IO_CREATE_WITH_PATH: u32 = 622;
    pub const DISPATCH_IO_READ: u32 = 623;
    pub const DISPATCH_IO_WRITE: u32 = 624;
    pub const DISPATCH_IO_CLOSE: u32 = 625;
    pub const DISPATCH_IO_SET: u32 = 626;
    pub const DISPATCH_READ: u32 = 627;
    pub const DISPATCH_WRITE: u32 = 628;
    pub const DISPATCH_SOURCE_CREATE: u32 = 629;
    pub const DISPATCH_SOURCE_SET_EVENT_HANDLER: u32 = 630;
    pub const DISPATCH_SOURCE_SET_CANCEL_HANDLER: u32 = 631;
    pub const DISPATCH_SOURCE_SET_REGISTRATION_HANDLER: u32 = 632;
    pub const DISPATCH_SOURCE_SET_TIMER: u32 = 633;
    pub const DISPATCH_SOURCE_CANCEL: u32 = 634;
    pub const DISPATCH_SOURCE_GET_DATA: u32 = 635;
    pub const DISPATCH_SOURCE_GET_HANDLE: u32 = 636;
    pub const DISPATCH_SOURCE_GET_MASK: u32 = 637;
    pub const DISPATCH_SOURCE_TESTCANCEL: u32 = 638;
    pub const DISPATCH_RESUME: u32 = 639;
    pub const DISPATCH_SUSPEND: u32 = 640;
    pub const DISPATCH_SEMAPHORE_CREATE: u32 = 641;
    pub const DISPATCH_SEMAPHORE_SIGNAL: u32 = 642;
    pub const DISPATCH_SEMAPHORE_WAIT: u32 = 643;
    pub const DISPATCH_GROUP_ASYNC: u32 = 644;
    pub const DISPATCH_GROUP_WAIT: u32 = 645;
    pub const DISPATCH_QUEUE_GET_LABEL: u32 = 646;
    pub const DISPATCH_QUEUE_SET_SPECIFIC: u32 = 647;
    pub const DISPATCH_QUEUE_GET_SPECIFIC: u32 = 648;
    pub const DISPATCH_GET_SPECIFIC: u32 = 649;
    pub const DISPATCH_SET_TARGET_QUEUE: u32 = 650;
    pub const DISPATCH_WALLTIME: u32 = 651;
    pub const DISPATCH_SET_FINALIZER: u32 = 652;
    pub const CMTIME_MAKE: u32 = 653;
    pub const CMTIME_MAKE_WITH_SECONDS: u32 = 654;
    pub const CMTIME_GET_SECONDS: u32 = 655;
    pub const CMTIME_ADD: u32 = 656;
    pub const CMTIME_SUBTRACT: u32 = 657;
    pub const CMTIME_COMPARE: u32 = 658;
    pub const CMTIME_CONVERT_SCALE: u32 = 659;
    pub const CMTIME_MAKE_FROM_DICTIONARY: u32 = 660;
    pub const CMTIME_RANGE_CONTAINS_TIME: u32 = 661;
    pub const CMTIME_RANGE_CONTAINS_RANGE: u32 = 662;
    pub const CMTIME_RANGE_EQUAL: u32 = 663;
    pub const CMTIME_RANGE_FROM_TIME_TO_TIME: u32 = 664;
    pub const CMTIME_RANGE_GET_END: u32 = 665;
    pub const CMTIME_RANGE_GET_INTERSECTION: u32 = 666;
    pub const CMTIME_RANGE_GET_UNION: u32 = 667;
    // Darwin 27 additions (round 22), in the free slots
    // before the math kinds so no existing index moves.
    // 668 is the XPC bridge gate (guest_xpc::XPC_BRIDGE),
    // which call_c_fn checks before this table.
    pub const PIPE2: u32 = 669;
    pub const DUP3: u32 = 670;
    // setattrlist family (round 21) sits past MATH_BASE:
    // 668 is the XPC gate and 669/670 are pipe2/dup3, so
    // the original 668-670 assignment collided.
    pub const SETATTRLIST: u32 = 719;
    pub const FSETATTRLIST: u32 = 720;
    pub const SETATTRLISTAT: u32 = 721;
    // 668 is the XPC bridge (guest_xpc), routed before the
    // libSystem range check. 669/670 are pipe2/dup3 and 671 onward is
    // taken, so this family sits past the socket range
    // (1024-1053) in the 1536-slot C_FN table.
    pub const STRTOK: u32 = 1054;
    pub const STRTOK_R: u32 = 1055;
    // Guest wall-clock setters (round 83): the offset core
    // is darwin_kernel::guest_clock; these sit past strtok
    // in the same 1536-slot C_FN table.
    pub const SETTIMEOFDAY: u32 = 1056;
    pub const CLOCK_SETTIME: u32 = 1057;
    pub const ADJTIME: u32 = 1058;
    // Cache maintenance (round 84): real maintenance through
    // guest_memory::cache, never a no-op stub.
    pub const SYS_ICACHE_INVALIDATE: u32 = 1059;
    pub const SYS_DCACHE_FLUSH: u32 = 1060;
    pub const MATH_BASE: u32 = 718;
    pub const SINCOS_STRET: u32 = 672;
    pub const SINCOSF_STRET: u32 = 673;
    pub const INVERT_D2: u32 = 674;
    pub const INVERT_D3: u32 = 675;
    pub const INVERT_D4: u32 = 676;
    pub const INVERT_F2: u32 = 677;
    pub const INVERT_F3: u32 = 678;
    pub const INVERT_F4: u32 = 679;
    pub const CHKSTK: u32 = 680;
    pub const MEMSET_PATTERN16: u32 = 681;
    pub const GETADDRINFO: u32 = 682;
    pub const FREEADDRINFO: u32 = 683;
    pub const GETNAMEINFO: u32 = 684;
    pub const SEM_OPEN: u32 = 685;
    pub const SEM_CLOSE: u32 = 686;
    pub const SEM_WAIT: u32 = 687;
    pub const SEM_POST: u32 = 688;
    pub const SIGNAL: u32 = 689;
    pub const SIGACTION: u32 = 690;
    pub const RAISE: u32 = 691;
    pub const KILL: u32 = 692;
    pub const MACH_TASK_SELF: u32 = 693;
    pub const MACH_THREAD_SELF: u32 = 694;
    pub const VM_ALLOCATE: u32 = 695;
    pub const VM_DEALLOCATE: u32 = 696;
    pub const VM_PROTECT: u32 = 697;
    pub const OS_LOG: u32 = 698;
    pub const OS_LOG_CREATE: u32 = 699;
    pub const BACKTRACE: u32 = 700;
    pub const NS_GET_ARGV: u32 = 701;
    pub const NS_GET_ARGC: u32 = 702;
    pub const NS_GET_MACH_EXECUTE_HEADER: u32 = 703;
    pub const GETRUSAGE: u32 = 704;
    pub const CF_RETAIN: u32 = 705;
    pub const CF_RELEASE: u32 = 706;
    pub const CF_AUTORELEASE: u32 = 707;
    pub const ATOF: u32 = 708;
    pub const DISPATCH_SOURCE_MERGE_DATA: u32 = 709;
    pub const GETSECTIONDATA: u32 = 710;
    pub const GETSECTDATA: u32 = 711;
    pub const GETSECTIONBYNAME: u32 = 712;
    pub const GETSEGMENTDATA: u32 = 713;
    pub const GETSEGDATA: u32 = 714;
    pub const GETSECTBYNAMEFROMHEADER: u32 = 715;
    pub const GETSEGMENTBYNAMEFROMHEADER: u32 = 716;
    pub const DISPATCH_ONCE_F: u32 = 717;
    // Second range (820+): census-driven additions after the
    // math kinds (660..818).
    pub const DISPATCH_ASYNC_F: u32 = 878;
    pub const DISPATCH_SYNC_F: u32 = 879;
    pub const DISPATCH_AFTER_F: u32 = 880;
    pub const DISPATCH_GROUP_ASYNC_F: u32 = 881;
    pub const DISPATCH_ACTIVATE: u32 = 882;
    pub const DISPATCH_RELEASE: u32 = 883;
    pub const DISPATCH_SET_CONTEXT: u32 = 884;
    pub const DISPATCH_GET_CONTEXT: u32 = 885;
    pub const DISPATCH_SOURCE_SET_EVENT_HANDLER_F: u32 = 886;
    pub const OS_LOG_IMPL: u32 = 887;
    pub const OS_LOG_TYPE_ENABLED: u32 = 888;
    pub const OS_SIGNPOST: u32 = 889;
    pub const UUID_GENERATE: u32 = 890;
    pub const UUID_CLEAR: u32 = 891;
    pub const UUID_COMPARE: u32 = 892;
    pub const UUID_COPY: u32 = 893;
    pub const UUID_IS_NULL: u32 = 894;
    pub const UUID_PARSE: u32 = 895;
    pub const UUID_UNPARSE: u32 = 896;
    pub const GMTIME: u32 = 897;
    pub const LOCALTIME: u32 = 898;
    pub const MKTIME: u32 = 899;
    pub const STRFTIME: u32 = 900;
    pub const TZSET: u32 = 901;
    pub const TOUPPER: u32 = 902;
    pub const TOLOWER: u32 = 903;
    pub const MEMCPY_CHK: u32 = 904;
    pub const MEMMOVE_CHK: u32 = 905;
    pub const MEMSET_CHK: u32 = 906;
    pub const STRCAT_CHK: u32 = 907;
    pub const STRLCAT_CHK: u32 = 908;
    pub const STRLCPY: u32 = 909;
    pub const STRLCAT: u32 = 910;
    pub const STRNLEN: u32 = 911;
    pub const STRSPN: u32 = 912;
    pub const STRCSPN: u32 = 913;
    pub const STRNCASECMP: u32 = 914;
    pub const STRTOD_L: u32 = 915;
    pub const SSCANF: u32 = 916;
    pub const GETLINE: u32 = 917;
    pub const NS_GET_EXECUTABLE_PATH: u32 = 918;
    pub const CONFSTR: u32 = 919;
    pub const SYSDIR_ENUM: u32 = 920;
    pub const ENOSYS_FAIL: u32 = 921;
    pub const FTS_OPEN: u32 = 922;
    pub const NOOP_ZERO: u32 = 923;
    pub const GETPWNAM_R: u32 = 924;
    pub const GETPWUID_R: u32 = 925;
    pub const GETGRNAM_R: u32 = 926;
    pub const GETGRGID_R: u32 = 927;
    pub const MBRTWC: u32 = 928;
    pub const MBSTOWCS: u32 = 929;
    pub const WCRTOMB: u32 = 930;
    pub const WCSTOMBS: u32 = 931;
    pub const SETLOCALE: u32 = 932;
    pub const USELOCALE: u32 = 933;
    pub const NL_LANGINFO: u32 = 934;
    pub const MASKRUNE: u32 = 935;
    pub const MB_CUR_MAX: u32 = 936;
    pub const RANDOM_FN: u32 = 937;
    pub const DIV_FN: u32 = 938;
    pub const QOS_CLASS_SELF: u32 = 939;
    pub const PTHREAD_GETUGID_NP: u32 = 940;
    pub const VM_COPY: u32 = 941;
    pub const MALLOC_CREATE_ZONE: u32 = 942;
    pub const MALLOC_ZONE_FROM_PTR: u32 = 943;
    pub const STATFS: u32 = 944;
    pub const FSTATFS: u32 = 945;
    pub const UTIMES: u32 = 946;
    pub const CF_EQUAL: u32 = 947;
    pub const CF_HASH: u32 = 948;
    pub const CG_TRANSFORM_EQUAL: u32 = 949;
    pub const CG_COLORSPACE_CREATE_WITH_NAME: u32 = 950;
    pub const CG_RETURN_ARG0: u32 = 951;
    pub const CG_ZERO: u32 = 952;
    pub const CG_MAKE_WITH_DICT: u32 = 953;
    pub const CXX_NEW: u32 = 954;
    pub const CXX_NEW_ALIGN: u32 = 955;
    pub const CXX_DELETE: u32 = 956;
    pub const CXX_STRING_APPEND_CSTR: u32 = 957;
    pub const CXX_STRING_APPEND_CSTR_N: u32 = 958;
    pub const CXX_STRING_APPEND_NC: u32 = 959;
    pub const CXX_STRING_ASSIGN_CSTR: u32 = 960;
    pub const CXX_STRING_INSERT_CSTR: u32 = 961;
    pub const CXX_STRING_INSERT_CSTR_N: u32 = 962;
    pub const CXX_STRING_RESIZE: u32 = 963;
    pub const CXX_STRING_RESERVE: u32 = 964;
    pub const CXX_STRING_PUSH_BACK: u32 = 965;
    pub const CXX_STRING_ASSIGN: u32 = 966;
    pub const CXX_STRING_PLUS: u32 = 967;
    pub const CXX_STRING_CTOR_CSTR: u32 = 968;
    pub const CXX_MUTEX_LOCK: u32 = 969;
    pub const CXX_MUTEX_UNLOCK: u32 = 970;
    pub const CXX_COND_WAIT: u32 = 971;
    pub const CXX_HARDWARE_CONCURRENCY: u32 = 972;
    pub const CXX_TO_STRING: u32 = 973;
    pub const CXX_CALL_ONCE: u32 = 974;
    pub const CXX_NEXT_PRIME: u32 = 975;
    pub const CXA_ALLOCATE_EXCEPTION: u32 = 976;
    pub const CXA_FREE_EXCEPTION: u32 = 977;
    pub const CXA_BEGIN_CATCH: u32 = 978;
    pub const CXA_END_CATCH: u32 = 979;
    pub const CXA_DEMANGLE: u32 = 980;
    pub const DYNAMIC_CAST: u32 = 981;
    pub const GXX_PERSONALITY: u32 = 982;
    pub const TERMINATE: u32 = 983;
    pub const DIVTI3: u32 = 984;
    pub const MODTI3: u32 = 985;
    pub const UDIVTI3: u32 = 986;
    pub const UMODTI3: u32 = 987;
    pub const CXX_EXCEPTION_CTOR: u32 = 988;
    pub const WHAT_FN: u32 = 989;
    // 990-1019 belong to the QuartzCore bridge, which
    // dispatch checks first; swift_once sits past it so
    // the HLE path cannot misroute into a layer call.
    pub const SWIFT_ONCE: u32 = 1023;
    // Socket family (network-egress slice): real egress over
    // host sockets, loopback-only listeners, guest kqueue.
    pub const SOCKET: u32 = 1024;
    pub const CONNECT: u32 = 1025;
    pub const CONNECTX: u32 = 1026;
    pub const DISCONNECTX: u32 = 1027;
    pub const BIND: u32 = 1028;
    pub const LISTEN: u32 = 1029;
    pub const ACCEPT: u32 = 1030;
    pub const SEND: u32 = 1031;
    pub const RECV: u32 = 1032;
    pub const SENDTO: u32 = 1033;
    pub const RECVFROM: u32 = 1034;
    pub const SENDMSG: u32 = 1035;
    pub const RECVMSG: u32 = 1036;
    pub const SHUTDOWN: u32 = 1037;
    pub const GETSOCKNAME: u32 = 1038;
    pub const GETPEERNAME: u32 = 1039;
    pub const SETSOCKOPT: u32 = 1040;
    pub const GETSOCKOPT: u32 = 1041;
    pub const SOCKETPAIR: u32 = 1042;
    pub const KQUEUE: u32 = 1043;
    pub const KEVENT: u32 = 1044;
    pub const POLL: u32 = 1045;
    // __cxa_rethrow split out of TERMINATE for C++ exception
    // forwarding (cxx_eh); past the socket family so no
    // existing index moves.
    pub const CXA_RETHROW: u32 = 1061;
    // Guest-visible Mach IPC (darwin_kernel::mach_ipc),
    // adapted from iDroid ikernel semantics: ports, rights,
    // mach_msg send/receive, port sets. Past __cxa_rethrow
    // so no existing index moves.
    pub const MACH_PORT_ALLOCATE: u32 = 1062;
    pub const MACH_PORT_DEALLOCATE: u32 = 1063;
    pub const MACH_PORT_INSERT_RIGHT: u32 = 1064;
    pub const MACH_PORT_MOD_REFS: u32 = 1065;
    pub const MACH_PORT_DESTROY: u32 = 1066;
    pub const MACH_PORT_MOVE_MEMBER: u32 = 1067;
    pub const MACH_PORT_INSERT_MEMBER: u32 = 1068;
    pub const MACH_PORT_EXTRACT_MEMBER: u32 = 1069;
    pub const MACH_PORT_TYPE: u32 = 1070;
    pub const MACH_MSG: u32 = 1071;
    pub const MACH_MSG_SEND: u32 = 1072;
    pub const MACH_MSG_RECEIVE: u32 = 1073;
    pub const MACH_REPLY_PORT: u32 = 1074;
    pub const MACH_PORT_GET_REFS: u32 = 1075;
    pub const MACH_PORT_CONSTRUCT: u32 = 1076;
    pub const MACH_PORT_DESTRUCT: u32 = 1077;
    pub const MACH_HOST_SELF: u32 = 1078;
    pub const SELECT: u32 = 1046;
    pub const SC_REACH_CREATE_NAME: u32 = 1047;
    pub const SC_REACH_CREATE_ADDR: u32 = 1048;
    pub const SC_REACH_GET_FLAGS: u32 = 1049;
    pub const SC_REACH_SET_CALLBACK: u32 = 1050;
    pub const SC_REACH_SCHEDULE: u32 = 1051;
    pub const SC_REACH_UNSCHEDULE: u32 = 1052;
    pub const GAI_STRERROR: u32 = 1053;
    pub const FIRST: u32 = 396;
    // 1061, not 1053: strtok (1054-1055), the wall-clock
    // setters (1056-1058), cache maintenance (1059-1060),
    // and __cxa_rethrow (1061) dispatch through this range,
    // and a LAST below them leaves them unreachable.
        pub const CF_RUNTIME_REGISTER: u32 = 1079;
    pub const CF_RUNTIME_CREATE: u32 = 1080;
    pub const CF_GET_TYPE_ID: u32 = 1081;
    pub const CF_COPY_DESCRIPTION: u32 = 1082;
    pub const CF_RUNTIME_GET_CLASS: u32 = 1083;
    pub const CF_GET_RETAIN_COUNT: u32 = 1084;
    pub const CFSTRING_GET_LENGTH: u32 = 1085;
    pub const CFSTRING_GET_CSTRING: u32 = 1086;
    pub const CFSTRING_GET_TYPE_ID: u32 = 1087;
    pub const PTHREAD_MAIN_THREAD_NP: u32 = 1088;
    pub const KDEBUG_IS_ENABLED: u32 = 1089;
    pub const KDEBUG_TRACE: u32 = 1090;
    pub const CFSTRING_CREATE_WITH_CSTRING: u32 = 1093;
    pub const CFSTRING_CREATE_COPY: u32 = 1094;
    pub const OBJC_RETAIN_X_BASE: u32 = 1095;
    pub const OBJC_RELEASE_X_BASE: u32 = 1124;
    pub const OBJC_POOL_PUSH: u32 = 1153;
    pub const OBJC_POOL_POP: u32 = 1154;
    pub const OBJC_CLAIM_AUTORELEASED: u32 = 1155;
    pub const OBJC_RETAIN_AUTORELEASED: u32 = 1156;
    pub const OBJC_ROOT_AUTORELEASE: u32 = 1157;
    pub const OBJC_BEGIN_CATCH: u32 = 1158;
    pub const SWIFT_CAST_OBJC_CLASS: u32 = 1159;
    pub const OBJC_END_CATCH: u32 = 1162;
    pub const OBJC_EXCEPTION_RETHROW: u32 = 1160;
    pub const OBJC_TERMINATE: u32 = 1161;
    pub const BRIDGE_SET_FROM_OBJC: u32 = 1164;
    pub const BRIDGE_ARRAY_FROM_OBJC: u32 = 1165;
    pub const BRIDGE_DICT_FROM_OBJC: u32 = 1166;
    pub const BRIDGE_STRING_FROM_OBJC: u32 = 1167;
    pub const BRIDGE_SET_FROM_OBJC_OPT: u32 = 1168;
    pub const BRIDGE_ARRAY_FROM_OBJC_OPT: u32 = 1169;
    pub const BRIDGE_DICT_FROM_OBJC_OPT: u32 = 1170;
    pub const BRIDGE_STRING_FROM_OBJC_OPT: u32 = 1171;
    pub const DEMANGLE_SYMBOLIC_NAME_REF: u32 = 1172;
    pub const OS_SYSTEM_VERSION_GET_CURRENT_VERSION: u32 = 1173;
    pub const INIT_STRUCT_METADATA: u32 = 1174;
    pub const GET_GENERIC_METADATA: u32 = 1175;
    pub const CHECK_METADATA_STATE: u32 = 1176;
    pub const TLV_GET_ADDR: u32 = 1177;
    pub const ALLOCATE_UNINITIALIZED_ARRAY: u32 = 1178;
    pub const BRIDGE_STRING_TO_OBJC: u32 = 1179;
    pub const BRIDGE_DICT_TO_OBJC: u32 = 1180;
    pub const BRIDGE_ARRAY_TO_OBJC: u32 = 1181;
    pub const BRIDGE_SET_TO_OBJC: u32 = 1182;
    pub const SWIFT_OS_LOG: u32 = 1183;
    pub const DYLD_PROGRAM_SDK_AT_LEAST: u32 = 1184;
    pub const DYLD_PROGRAM_MINOS_AT_LEAST: u32 = 1185;
    pub const IS_PLATFORM_VERSION_AT_LEAST: u32 = 1186;
    pub const CF_RUNLOOP_GET_CURRENT: u32 = 1187;
    pub const CF_RUNLOOP_OBSERVER_CREATE: u32 = 1188;
    pub const CF_RUNLOOP_ADD_OBSERVER: u32 = 1189;
    pub const CF_RUNLOOP_CONTAINS_OBSERVER: u32 = 1190;
    pub const CF_RUNLOOP_COPY_CURRENT_MODE: u32 = 1191;
    pub const CF_RUNLOOP_PERFORM_BLOCK: u32 = 1192;
    pub const CF_RUNLOOP_RUN_IN_MODE: u32 = 1193;
    pub const CF_RUNLOOP_REMOVE_OBSERVER: u32 = 1194;
    pub const CF_RUNLOOP_OBSERVER_INVALIDATE: u32 = 1195;
    pub const SWIFT_IS_ESCAPING_CLOSURE: u32 = 1196;
    // Mach trap aliases past the escaping-closure index so
    // no existing index moves: the svc route names traps
    // mach_vm_*/semaphore_*_trap/mach_port_get_attributes/
    // mach_port_request_notification, which had no symbol
    // alias and answered ENOSYS despite real handlers
    // existing host-side.
    pub const MACH_PORT_GET_ATTRIBUTES: u32 = 1197;
    pub const MACH_PORT_REQUEST_NOTIFICATION: u32 = 1198;
    pub const SEMAPHORE_CREATE: u32 = 1199;
    pub const SEMAPHORE_DESTROY: u32 = 1200;
    pub const SEMAPHORE_SIGNAL: u32 = 1201;
    pub const SEMAPHORE_SIGNAL_ALL: u32 = 1202;
    pub const SEMAPHORE_SIGNAL_THREAD: u32 = 1203;
    pub const SEMAPHORE_WAIT: u32 = 1204;
    pub const SEMAPHORE_WAIT_SIGNAL: u32 = 1205;
    pub const SEMAPHORE_TIMEDWAIT: u32 = 1206;
    pub const SEMAPHORE_TIMEDWAIT_TRAP: u32 = 1207;
    // BSD *at family (syscalls.master 463-475) past the
    // Mach trap aliases so no existing index moves: the svc
    // route names openat/renameat/faccessat/fchmodat/
    // fchownat/fstatat/linkat/unlinkat/readlinkat/
    // symlinkat/mkdirat, which had no symbol alias and
    // answered ENOSYS. fstatat64 (470) and getattrlistat
    // (476) stay unmapped: the legacy 64-bit stat layout
    // is unverified and the attrlist surface is unmodelled
    // on this bridge, so both keep answering ENOSYS rather
    // than guessing.
    pub const OPENAT: u32 = 1208;
    pub const RENAMEAT: u32 = 1209;
    pub const FACCESSAT: u32 = 1210;
    pub const FCHMODAT: u32 = 1211;
    pub const FCHOWNAT: u32 = 1212;
    pub const FSTATAT: u32 = 1213;
    pub const LINKAT: u32 = 1214;
    pub const UNLINKAT: u32 = 1215;
    pub const READLINKAT: u32 = 1216;
    pub const SYMLINKAT: u32 = 1217;
    pub const MKDIRAT: u32 = 1218;
    // Vector IO (syscalls.master readv 120, writev 121,
    // preadv 540, pwritev 541) past the *at family so no
    // existing index moves: the svc route named all four
    // with no symbol alias, so they answered ENOSYS
    // despite DarwinLayer/GuestFdTable readv/writev, the
    // round4 preadv/pwritev batch, and the bridge
    // fd_read_errno/fd_write_errno + FileExt read_at/
    // write_at paths already existing host-side.
    pub const READV: u32 = 1219;
    pub const WRITEV: u32 = 1220;
    pub const PREADV: u32 = 1221;
    pub const PWRITEV: u32 = 1222;
    // Extended attributes (syscalls.master 234-241) past
    // vector IO so no existing index moves: getxattr,
    // fgetxattr, setxattr, fsetxattr, and listxattr were
    // aliased to ENOSYS_FAIL and removexattr,
    // fremovexattr, and flistxattr had no alias at all,
    // despite the round4 per-path xattr store existing
    // host-side in darwin-kernel.
    pub const GETXATTR: u32 = 1223;
    pub const FGETXATTR: u32 = 1224;
    pub const SETXATTR: u32 = 1225;
    pub const FSETXATTR: u32 = 1226;
    pub const REMOVEXATTR: u32 = 1227;
    pub const FREMOVEXATTR: u32 = 1228;
    pub const LISTXATTR: u32 = 1229;
    pub const FLISTXATTR: u32 = 1230;
    // POSIX named semaphores (syscalls.master 268-273)
    // past xattr so no existing index moves: sem_open,
    // sem_close, sem_wait, and sem_post held indices
    // 685-688 but answered ENOSYS, and sem_unlink /
    // sem_trywait had no alias at all, despite the round5
    // named-semaphore world existing host-side in
    // darwin-kernel.
    pub const SEM_UNLINK: u32 = 1231;
    pub const SEM_TRYWAIT: u32 = 1232;
    // Resource limits and path configuration
    // (syscalls.master getdtablesize 89, pathconf 191,
    // fpathconf 192, getrlimit 194, setrlimit 195) past
    // the named semaphores so no existing index moves:
    // all five had no symbol alias and answered ENOSYS
    // on the svc route, despite the round4 pathconf
    // table and the host-grounded RLIMIT_NOFILE state
    // existing host-side in darwin-kernel.
    pub const GETDTABLESIZE: u32 = 1233;
    pub const PATHCONF: u32 = 1234;
    pub const FPATHCONF: u32 = 1235;
    pub const GETRLIMIT: u32 = 1236;
    pub const SETRLIMIT: u32 = 1237;
    // Process groups, sessions, and supplementary groups
    // (syscalls.master getgroups 79, setgroups 80,
    // getpgrp 81, setpgid 82, setsid 147, getpgid 151,
    // getsid 310) past the resource limits so no
    // existing index moves: all seven had no symbol
    // alias and answered ENOSYS on the svc route,
    // despite the round2 identity groups and the
    // round10 session table existing host-side in
    // darwin-kernel.
    pub const GETGROUPS: u32 = 1238;
    pub const SETGROUPS: u32 = 1239;
    pub const GETPGRP: u32 = 1240;
    pub const SETPGID: u32 = 1241;
    pub const SETSID: u32 = 1242;
    pub const GETPGID: u32 = 1243;
    pub const GETSID: u32 = 1244;
    // Interval timers (syscalls.master setitimer 83,
    // getitimer 86) past the process groups so no
    // existing index moves: both had no symbol alias
    // and answered ENOSYS on the svc route, despite
    // the clock-injected ItimerCore existing host-side
    // in darwin-kernel.
    pub const SETITIMER: u32 = 1245;
    pub const GETITIMER: u32 = 1246;
    // Audit identity (syscalls.master getauid 353,
    // setauid 354, getaudit_addr 357, setaudit_addr
    // 358) past the interval timers so no existing
    // index moves: all four had no symbol alias and
    // answered ENOSYS on the svc route, despite the
    // ProcessAuditState core existing host-side in
    // darwin-kernel. The legacy getaudit/setaudit
    // slots (355/356) are enosys in the master file
    // and stay unmapped, as do audit/auditon/auditctl:
    // there is no audit daemon or record sink here.
    pub const GETAUID: u32 = 1247;
    pub const SETAUID: u32 = 1248;
    pub const GETAUDIT_ADDR: u32 = 1249;
    pub const SETAUDIT_ADDR: u32 = 1250;
    // Mount table (syscalls.master getfsstat 18,
    // getfsstat64 347; libSystem getmntinfo,
    // getmntinfo64, getmntinfo_r_np ride on
    // getfsstat) past the audit identity so no
    // existing index moves: all five had no symbol
    // alias and answered ENOSYS, while statfs/
    // fstatfs were already wired. mount/unmount
    // stay unmapped: the guest cannot mount.
    pub const GETFSSTAT: u32 = 1251;
    pub const GETFSSTAT64: u32 = 1252;
    pub const GETMNTINFO: u32 = 1253;
    pub const GETMNTINFO64: u32 = 1254;
    pub const GETMNTINFO_R_NP: u32 = 1255;
    // Filesystem control (syscalls.master fsctl 242,
    // quotactl 165) past the mount table so no
    // existing index moves: both were aliased to
    // ENOSYS_FAIL. Neither controls anything here:
    // the guest volume is the host sandbox, there is
    // no APFS fsctl surface and no quota system, so
    // the handlers validate pointers and the path,
    // then answer ENOTSUP/EINVAL honestly instead of
    // faking filesystem control. mount/unmount and
    // getfh/fsgetpath stay unmapped.
    pub const FSCTL: u32 = 1256;
    pub const QUOTACTL: u32 = 1257;
    // kevent64 (syscalls.master 369) past fsctl/
    // quotactl so no existing index moves: it had no
    // symbol alias and answered ENOSYS. Its seven
    // arguments are (kq, changelist, nchanges,
    // eventlist, nevents, flags, timeout): the svc
    // gate's six carry everything except timeout,
    // which this tick-driven runtime accepts and
    // never waits on (exactly like kevent's), so
    // nothing is guessed. kevent_qos (374) and
    // kevent_id (375) stay unmapped: flags is the
    // eighth argument, past the svc gate, and the
    // kevent_qos_s layout is unverified on this
    // bridge.
    pub const KEVENT64: u32 = 1258;
    // proc_pidinfo (libproc, over __proc_info 336)
    // past kevent64 so no existing index moves: it
    // had no symbol alias and answered ENOSYS,
    // despite the darwin-kernel proc_info core
    // (PROC_PIDTBSDINFO / PROC_PIDTASKINFO /
    // PROC_PIDTASKALLINFO) existing host-side with
    // guest dispatch explicitly unwired. The other
    // libproc entry points (proc_name, proc_pidpath,
    // proc_listpids, proc_pidfdinfo) stay unmapped:
    // their flavors (short bsdinfo, path info, fd
    // info) are unmodelled in the core, so they keep
    // answering ENOSYS rather than guessing layouts.
    pub const PROC_PIDINFO: u32 = 1259;
    // memorystatus_get_level (syscalls.master 453)
    // past proc_pidinfo so no existing index moves:
    // it had no symbol alias and answered ENOSYS,
    // despite the darwin-kernel jetsam core owning
    // the shared memorystatus level host-side.
    // memorystatus_control (440) stays unmapped:
    // its command flavors set jetsam priority and
    // limits on other processes, which this bridge
    // does not model, so it keeps answering ENOSYS
    // rather than faking jetsam control.
    pub const MEMORYSTATUS_GET_LEVEL: u32 = 1260;
    // Scheduling priority (syscalls.master
    // setpriority 96, getpriority 100; nice rides
    // on both) past memorystatus so no existing
    // index moves: all three had no symbol alias
    // and answered ENOSYS. The guest is one
    // process, so its nice value is modelled
    // state seeded from the host process; other
    // processes/groups/users answer ESRCH and
    // ledger (373) stays unmapped: its real
    // command flavors take pointer arguments the
    // darwin-kernel credit/debit core does not
    // model, so it keeps answering ENOSYS rather
    // than guessing the ledger ABI.
    pub const GETPRIORITY: u32 = 1261;
    pub const SETPRIORITY: u32 = 1262;
    pub const NICE: u32 = 1263;
    // Login name (syscalls.master getlogin 49,
    // setlogin 50; getlogin_r is the libSystem
    // reentrant form) past scheduling priority so
    // no existing index moves: all three had no
    // symbol alias and answered ENOSYS. The guest
    // identity is mobile (uid 501, USER/LOGNAME
    // already mobile), so that is the login name;
    // setlogin needs the superuser, so it answers
    // EPERM and the name never moves.
    pub const GETLOGIN: u32 = 1264;
    pub const GETLOGIN_R: u32 = 1265;
    pub const SETLOGIN: u32 = 1266;
    // Host identity completion past login name so
    // no existing index moves: sethostname,
    // getdomainname/setdomainname and
    // gethostid/sethostid had no symbol alias and
    // answered ENOSYS, while gethostname/uname/
    // kern.hostname already named the guest
    // iphone. That name is now modelled state
    // shared by all three readers; there is no
    // NIS domain, so the domain name is empty,
    // and the host id is a stable value derived
    // from the hostname. Every setter needs the
    // superuser, so each answers EPERM for guest
    // uid 501 and nothing moves.
    pub const SETHOSTNAME: u32 = 1267;
    pub const GETDOMAINNAME: u32 = 1268;
    pub const SETDOMAINNAME: u32 = 1269;
    pub const GETHOSTID: u32 = 1270;
    pub const SETHOSTID: u32 = 1271;
    // Load and process-time accounting past host
    // identity so no existing index moves:
    // getloadavg and times had no symbol alias and
    // answered ENOSYS, left unmapped for want of a
    // model. The model is the host itself, the
    // same grounding as memorystatus: the guest
    // runs in the host process on the host
    // machine, so /proc/loadavg is its load and
    // /proc/self/stat utime/stime/cutime/cstime
    // are its process times. Where /proc is
    // unreadable both answer ENOSYS rather than
    // inventing numbers.
    pub const GETLOADAVG: u32 = 1272;
    pub const TIMES: u32 = 1273;
    // POSIX filesystem status past load/times so
    // no existing index moves: statvfs/fstatvfs
    // had no symbol alias and answered ENOSYS,
    // while statfs/fstatfs already answered from
    // the host sandbox filesystem. Both now share
    // that one host_statfs answer, written in the
    // 88-byte Darwin struct statvfs layout.
    pub const STATVFS: u32 = 1274;
    pub const FSTATVFS: u32 = 1275;
    // libproc process listing past statvfs so no
    // existing index moves: proc_name and
    // proc_listpids had no symbol alias and
    // answered ENOSYS, while proc_pidinfo already
    // answered for the one guest process. Both
    // now share that model: the guest pid is the
    // host pid getpid/proc_pidinfo report, its
    // name is the progname, and it is the only
    // process any list type can match.
    // proc_pidpath stays unmapped: the bridge
    // holds no guest executable path, so it keeps
    // answering ENOSYS rather than inventing one,
    // as does proc_pidfdinfo (fd flavors
    // unmodelled in the core).
    pub const PROC_NAME: u32 = 1276;
    pub const PROC_LISTPIDS: u32 = 1277;
    // Credential setters past proc listing so no
    // existing index moves: setuid/seteuid/setreuid
    // and setgid/setegid/setregid had no symbol
    // alias and answered ENOSYS, while getuid/
    // geteuid/getgid/getegid already answer the
    // one guest identity (uid/euid 501, gid/egid
    // 20, saved ids the same). The guest is not
    // the superuser, so a setter naming that same
    // identity succeeds as a no-op and any other
    // id is EPERM, the same honest shape as
    // setgroups/setauid. initgroups and chroot
    // stay unmapped ENOSYS: no group database or
    // root-directory model exists to answer from,
    // and setresuid/setresgid are not Darwin calls.
    pub const SETUID: u32 = 1278;
    pub const SETEUID: u32 = 1279;
    pub const SETREUID: u32 = 1280;
    pub const SETGID: u32 = 1281;
    pub const SETEGID: u32 = 1282;
    pub const SETREGID: u32 = 1283;
    // Signal mask and alarm past credential setters
    // so no existing index moves: the sigset ops,
    // sigprocmask/pthread_sigmask/sigpending, and
    // alarm/ualarm had no symbol alias and answered
    // ENOSYS, while signal/sigaction/raise/kill and
    // setitimer/getitimer were already wired. The
    // mask is modelled state (Darwin sigset_t is one
    // u32, bit signo-1; SIGKILL/SIGSTOP bits are
    // silently cleared, as the kernel does), pending
    // is honestly empty because no signal is ever
    // posted on this bridge, and alarm/ualarm ride
    // the same ITIMER_REAL the itimer core owns, so
    // getitimer sees what alarm armed. sigsuspend
    // and sigwait stay unmapped: nothing here can
    // wait for a delivery that never happens.
    pub const SIGEMPTYSET: u32 = 1284;
    pub const SIGFILLSET: u32 = 1285;
    pub const SIGADDSET: u32 = 1286;
    pub const SIGDELSET: u32 = 1287;
    pub const SIGISMEMBER: u32 = 1288;
    pub const SIGPROCMASK: u32 = 1289;
    pub const PTHREAD_SIGMASK: u32 = 1290;
    pub const SIGPENDING: u32 = 1291;
    pub const ALARM: u32 = 1292;
    pub const UALARM: u32 = 1293;
    // Terminal control past alarm so no existing
    // index moves: the tc* family had no symbol
    // alias and answered ENOSYS, while isatty
    // already answers 0 for every fd. No fd on
    // this bridge is a terminal (stdio, files,
    // pipes, sockets only), so the honest model
    // is the one isatty states: an unknown or
    // closed fd is EBADF and every open fd is
    // ENOTTY, with the termios buffer untouched.
    // A fake termios would let guests believe
    // raw mode or echo control took effect.
    pub const TCGETATTR: u32 = 1294;
    pub const TCSETATTR: u32 = 1295;
    pub const TCDRAIN: u32 = 1296;
    pub const TCFLUSH: u32 = 1297;
    pub const TCFLOW: u32 = 1298;
    pub const TCSENDBREAK: u32 = 1299;
    pub const TCGETPGRP: u32 = 1300;
    pub const TCSETPGRP: u32 = 1301;
    pub const TCGETSID: u32 = 1302;
    // wait family past tc* so no existing index
    // moves: wait/waitpid/wait3/wait4 had no
    // symbol alias and answered ENOSYS. The guest
    // is one process and nothing on this bridge
    // creates a child (no fork, vfork,
    // posix_spawn, system, or popen is wired), so
    // the honest answer is the kernel's own for a
    // childless process: -1 with ECHILD, status
    // and rusage untouched, WNOHANG included (0
    // would claim a living child exists). waitid
    // stays unmapped ENOSYS.
    pub const WAIT: u32 = 1303;
    pub const WAITPID: u32 = 1304;
    pub const WAIT3: u32 = 1305;
    pub const WAIT4: u32 = 1306;
    // Session completion past wait so no existing
    // index moves: getpgid/getsid/setpgid/setsid
    // and getpgrp were already wired (1240-1244)
    // over the round10 session table, but the BSD
    // forms setpgrp (== setpgid(0, 0)) and killpg
    // had no symbol alias and answered ENOSYS, and
    // kill ignored its group selectors. Both now
    // ride the same one-guest session model: the
    // only groups that exist are pid 1's and the
    // guest's own, signalling pid 1's group is
    // EPERM (not the guest's to signal), an unknown
    // group is ESRCH, and a signal to the guest's
    // own group posts nothing, exactly like kill
    // to self on this bridge (no delivery model).
    pub const SETPGRP: u32 = 1307;
    pub const KILLPG: u32 = 1308;
    // Temporary names past session completion so no
    // existing index moves: mkstemp/mkdtemp/mkstemps
    // had no symbol alias and answered ENOSYS, and
    // mktemp was aliased to ENOSYS_FAIL, while open
    // with O_CREAT|O_EXCL and mkdir already create
    // real entries in the guest sandbox. All four
    // now share that filesystem: the six trailing X
    // characters (before mkstemps' suffix) are
    // replaced from the same random source as
    // arc4random, creation is exclusive (0600 file,
    // 0700 directory), and mktemp only checks the
    // generated name is unused, creating nothing,
    // exactly its documented race. mkostemp and the
    // _np at-variants stay unmapped.
    pub const MKSTEMP: u32 = 1309;
    pub const MKDTEMP: u32 = 1310;
    pub const MKSTEMPS: u32 = 1311;
    pub const MKTEMP: u32 = 1312;
    // stdio temporary files past mktemp so no
    // existing index moves: tmpfile/tmpnam/tempnam
    // had no symbol alias and answered ENOSYS,
    // while mkstemp and the FILE table already
    // create real sandbox files. tmpfile is an
    // exclusive 0600 file in the guest TMPDIR,
    // unlinked before it returns so only the
    // FILE owns it; tmpnam/tempnam only mint an
    // unused name there (tempnam in a caller
    // directory), creating nothing, exactly
    // their documented race. tmpnam_r is not a
    // Darwin symbol and stays unmapped.
    pub const TMPFILE: u32 = 1313;
    pub const TMPNAM: u32 = 1314;
    pub const TEMPNAM: u32 = 1315;
    // Terminal names and cwd-by-fd past tmpfile so
    // no existing index moves: ttyname/ttyname_r,
    // ctermid/ctermid_r, fchdir, and getwd had no
    // symbol alias and answered ENOSYS. No fd on
    // this bridge is a terminal and the guest has
    // no controlling terminal, so ttyname is NULL
    // with ENOTTY (EBADF unknown/closed, the tc*
    // verdict), ttyname_r returns that error number
    // itself, and ctermid is NULL with ENOTTY
    // rather than inventing /dev/tty. fchdir rides
    // the chdir model (validate the directory,
    // getcwd keeps reporting the sandbox root):
    // a directory fd succeeds, any other open fd
    // is ENOTDIR, unknown/closed is EBADF. getwd
    // is getcwd into a caller buffer.
    pub const TTYNAME: u32 = 1316;
    pub const TTYNAME_R: u32 = 1317;
    pub const CTERMID: u32 = 1318;
    pub const CTERMID_R: u32 = 1319;
    pub const FCHDIR: u32 = 1320;
    pub const GETWD: u32 = 1321;
    // PRNG completion past ttyname so no existing
    // index moves: arc4random_uniform, the rand48
    // family, and rand_r had no symbol alias and
    // answered ENOSYS, while arc4random/
    // arc4random_buf/getentropy/random already
    // answer. arc4random_uniform is unbiased
    // rejection sampling over the arc4random
    // source (upper_bound < 2 answers 0, the
    // OpenBSD/Darwin shape). rand48 is the exact
    // POSIX 48-bit LCG (a=0x5DEECE66D, c=0xB,
    // srand48 seeds (seed<<16)|0x330E), so a
    // seeded guest sees the same sequence Darwin
    // gives it; lcong48/seed48 move the modelled
    // state, the xsubi forms step caller state
    // with the default a/c. rand_r steps the
    // caller seed (1103515245/12345, 31-bit out).
    // arc4random_addrandom/stir stay unmapped:
    // no guest entropy pool to stir.
    pub const ARC4RANDOM_UNIFORM: u32 = 1322;
    pub const DRAND48: u32 = 1323;
    pub const ERAND48: u32 = 1324;
    pub const LRAND48: u32 = 1325;
    pub const MRAND48: u32 = 1326;
    pub const NRAND48: u32 = 1327;
    pub const JRAND48: u32 = 1328;
    pub const SRAND48: u32 = 1329;
    pub const SEED48: u32 = 1330;
    pub const LCONG48: u32 = 1331;
    pub const RAND_R: u32 = 1332;
    // CPU-clock and page-size leftovers past
    // rand48 so no existing index moves: clock,
    // host_page_size, clock_getcpuclockid, and
    // pthread_getcpuclockid had no symbol alias
    // and answered ENOSYS, while times,
    // clock_gettime, getpagesize, and the
    // vm_page_size data symbol already answer.
    // clock() is utime+stime from the same
    // /proc/self/stat source times reads, scaled
    // to CLOCKS_PER_SEC (1000000); host_page_size
    // writes the 16384 the page model reports
    // everywhere; the cpuclockid calls hand back
    // Darwin CLOCK_PROCESS_CPUTIME_ID (12) /
    // CLOCK_THREAD_CPUTIME_ID (16), which
    // clock_gettime already serves from the
    // monotonic source. Errors return the error
    // number itself (POSIX cpuclockid shape) or
    // KERN_INVALID_ARGUMENT for host_page_size.
    pub const CLOCK_FN: u32 = 1333;
    pub const HOST_PAGE_SIZE: u32 = 1334;
    pub const CLOCK_GETCPUCLOCKID: u32 = 1335;
    pub const PTHREAD_GETCPUCLOCKID: u32 = 1336;
    // Scheduling policy/priority past cpuclockid so
    // no existing index moves: the sched_* family
    // had no symbol alias and answered ENOSYS,
    // while sched_yield already answers. Darwin
    // policies are SCHED_OTHER 1, SCHED_RR 2, and
    // SCHED_FIFO 4; the POSIX priority band is
    // 15..=47 with 31 the normal user priority
    // (the proc_info model), and Darwin's
    // sched_get_priority_max/min answer that band
    // without validating the policy argument.
    // Policy and priority are guest-owned state
    // starting at OTHER/31: setscheduler returns
    // the previous policy, realtime policies need
    // privilege uid 501 does not hold (EPERM),
    // and no host scheduler is touched, so the
    // stored pair is the contract guest code
    // reads back, like the nice value.
    pub const SCHED_GET_PRIORITY_MAX: u32 = 1337;
    pub const SCHED_GET_PRIORITY_MIN: u32 = 1338;
    pub const SCHED_GETSCHEDULER: u32 = 1339;
    pub const SCHED_SETSCHEDULER: u32 = 1340;
    pub const SCHED_GETPARAM: u32 = 1341;
    pub const SCHED_SETPARAM: u32 = 1342;
    // Group access list past sched so no existing
    // index moves: getgrouplist/initgroups had no
    // symbol alias and answered ENOSYS, while
    // getgroups answers the round2 identity set
    // (20 staff, 12 everyone, 61 localaccounts)
    // and setgroups answers EPERM for uid 501.
    // getgrouplist puts basegid first, then the
    // supplementary set for the guest login name
    // (mobile) without repeating basegid; an
    // unknown name has no group-database entries,
    // so its list is basegid alone. *ngroups
    // always receives the full count, the array
    // fills as far as it fits, and a short array
    // returns -1 with errno untouched (the BSD
    // shape). initgroups validates its name then
    // answers EPERM, the setgroups rule: the
    // supplementary set never moves for uid 501.
    pub const GETGROUPLIST: u32 = 1343;
    pub const INITGROUPS: u32 = 1344;
    // pthread scheduling past grouplist so no
    // existing index moves: pthread_getschedparam/
    // setschedparam had no symbol alias and
    // answered ENOSYS, while the sched_* family
    // above already owns the guest policy/priority
    // state (OTHER/31 start, band 15..=47, RR/FIFO
    // EPERM for uid 501). The pthread pair reads
    // and moves that same state, so sched_getparam
    // and pthread_getschedparam never disagree.
    // pthread shape: the error number is the
    // return value, errno untouched; a null
    // thread is ESRCH (the pthread_getcpuclockid
    // rule), null out/param pointers EINVAL.
    // sched_rr_get_interval stays ENOSYS: the
    // guest runs SCHED_OTHER and no Darwin RR
    // quantum is modeled, so none is invented.
    pub const PTHREAD_GETSCHEDPARAM: u32 = 1345;
    pub const PTHREAD_SETSCHEDPARAM: u32 = 1346;
    // Mach host/task info past pthread sched so
    // no existing index moves: host_info/task_info
    // had no symbol alias and answered ENOSYS,
    // while mach_host_self/mach_task_self already
    // answer ports 3/1. Only flavors whose values
    // the guest model already fixes are served.
    // HOST_BASIC_INFO (1) reads the sysctl model:
    // 4 cpus (hw.ncpu), max_mem 8 GiB
    // (hw.memsize), cpu_type ARM64, subtype
    // ARM64E (the processor_info model);
    // memory_size is the 32-bit truncation of
    // 8 GiB, i.e. 0, the XNU natural_t shape
    // max_mem exists to replace. Count under the
    // old 5-word form is KERN_FAILURE, 5..12
    // writes the old form, 12+ the full form.
    // MACH_TASK_BASIC_INFO (20) sizes/times are
    // the host process's own /proc values (the
    // clock/times source), policy timeshare,
    // suspend 0; unreadable /proc is
    // KERN_FAILURE, never invented sizes.
    // TASK_AUDIT_TOKEN (15) serves the audit
    // model guest code already reads through
    // getauid/getaudit_addr: 8 words auid, euid,
    // egid, ruid, rgid, pid, asid, pidversion,
    // auid AU_DEFAUDITID while unset; capacity
    // under 8 writes nothing, reports count 0,
    // KERN_SUCCESS, the darwin-kernel model's
    // rule. Every other flavor is
    // KERN_INVALID_ARGUMENT.
    pub const HOST_INFO: u32 = 1347;
    pub const TASK_INFO: u32 = 1348;
    // thread_info past host/task info so no
    // existing index moves: it had no symbol
    // alias and answered ENOSYS, while
    // mach_thread_self already answers port 2.
    // Layouts/flavors are XNU mach/thread_info.h:
    // THREAD_BASIC_INFO (3, 10 words),
    // THREAD_IDENTIFIER_INFO (4, 6 words),
    // THREAD_EXTENDED_INFO (5, 28 words).
    // User/system times are the host process's
    // /proc/self/stat ticks (the task_info
    // source; one guest thread, so process time
    // is thread time), cpu_usage the lifetime
    // average (utime+stime over elapsed since
    // starttime, TH_USAGE_SCALE 1000, capped),
    // policy POLICY_TIMESHARE (1, the sched
    // model's SCHED_OTHER), run_state
    // TH_STATE_RUNNING (1), flags/suspend/sleep
    // 0. Identifier thread_id 1 is the
    // pthread_threadid_np model; handle and
    // dispatch_qaddr are 0, none is modeled.
    // Extended priorities are the sched model
    // (31, max 47), name "main" (the
    // pthread_getname_np model), times in ns.
    // Short capacity or a non-self port is
    // KERN_INVALID_ARGUMENT, unreadable /proc
    // KERN_FAILURE.
    pub const THREAD_INFO: u32 = 1349;
    // host_statistics past thread_info so no
    // existing index moves: it had no symbol
    // alias and answered ENOSYS. Only
    // HOST_CPU_LOAD_INFO (3, 4 words) is served:
    // cpu_ticks user/system/idle/nice from the
    // aggregate /proc/stat cpu line of the
    // machine the guest runs on (the getloadavg
    // grounding), USER_HZ ticks like Darwin hz
    // ticks, truncated to natural_t as XNU
    // casts. Linux splits what Darwin does not,
    // so user+nice is USER (XNU never increments
    // NICE, it stays 0), system+irq+softirq is
    // SYSTEM, idle+iowait is IDLE; steal/guest
    // have no Darwin state and are dropped
    // (guest is already inside user/nice).
    // Short capacity is KERN_FAILURE and a null
    // or non-host port KERN_INVALID_HOST, the
    // XNU host_statistics shape. HOST_LOAD_INFO
    // stays unserved: avenrun has a /proc/loadavg
    // source but mach_factor's averaging has no
    // verified formula here, and HOST_VM_INFO
    // page classes (wire/speculative/purgeable,
    // lookups/hits) have no verified source, so
    // neither is invented; both, like every
    // other flavor, are KERN_INVALID_ARGUMENT.
    // Unreadable /proc/stat is KERN_FAILURE.
    pub const HOST_STATISTICS: u32 = 1350;
    // task_threads past host_statistics so no
    // existing index moves: it had no symbol
    // alias and answered ENOSYS, while
    // mach_task_self/mach_thread_self already
    // answer ports 1/2 and thread_info serves
    // port 2. The guest task has the one thread
    // every other model names (thread_id 1,
    // name "main"), so the out array holds that
    // one send right: a fresh send reference is
    // taken on port 2, as task_threads hands
    // the caller its own rights. The array is
    // heap_alloc at vm_allocate alignment, the
    // allocation vm_deallocate frees, so the
    // caller's vm_deallocate(task, array,
    // count * 4) releases it exactly as Mach
    // requires. Null outs are
    // KERN_INVALID_ARGUMENT, a null task the
    // same, a non-self task KERN_INVALID_TASK
    // (the task_info rule), allocation failure
    // KERN_RESOURCE_SHORTAGE.
    pub const TASK_THREADS: u32 = 1351;
    // host_processor_info past task_threads so no
    // existing index moves: it had no symbol alias
    // and answered ENOSYS, while the darwin-kernel
    // processor_info core (MIG 204) was never wired
    // to the guest. Processor count is the guest
    // model host_info/sysctl already publish (4,
    // hw.ncpu), never the host count, so the three
    // surfaces agree. PROCESSOR_BASIC_INFO (1, 5
    // words/cpu: cpu_type ARM64, subtype ARM64E,
    // running 1, slot_num, is_master on slot 0) and
    // PROCESSOR_CPU_LOAD_INFO (2, 4 words/cpu) are
    // served; load ticks are the cpu0..cpu3 lines
    // of /proc/stat folded exactly as
    // host_statistics folds the aggregate (user+nice
    // USER, system+irq+softirq SYSTEM, idle+iowait
    // IDLE, NICE 0), so per-cpu sums track the
    // aggregate. A missing cpuN line is
    // KERN_FAILURE, never invented zeros. The out
    // array is heap_alloc at vm_allocate alignment
    // for the caller's vm_deallocate; null outs and
    // unknown flavors KERN_INVALID_ARGUMENT, a
    // null/non-host port KERN_INVALID_HOST (the
    // host_statistics rule).
    pub const HOST_PROCESSOR_INFO: u32 = 1352;
    // host_processors/processor_info past
    // host_processor_info so no existing index
    // moves: neither had a symbol alias and both
    // answered ENOSYS. processor_info is reachable
    // only through processor ports, so the pair
    // lands together: host_processors hands out
    // the 4 guest-model processor ports (allocated
    // once in the Mach namespace, a fresh send
    // reference per call like task_threads, array
    // heap_alloc at vm_allocate alignment for the
    // caller's vm_deallocate), and processor_info
    // serves that slot's BASIC/CPU_LOAD words (the
    // host_processor_info source) into the caller's
    // buffer with the host port written back. A
    // port host_processors never handed out
    // (including 0) and unknown flavors are
    // KERN_INVALID_ARGUMENT (the darwin-kernel
    // core's invalid-slot rule; kern_return.h has
    // no invalid-processor code), short capacity
    // KERN_FAILURE (the host-family rule), null
    // outs KERN_INVALID_ARGUMENT, null/non-host
    // host_processors port KERN_INVALID_HOST.
    pub const HOST_PROCESSORS: u32 = 1353;
    pub const PROCESSOR_INFO: u32 = 1354;
    // Processor-set family past processor_info so no
    // existing index moves: none had a symbol alias
    // and all answered ENOSYS. XNU keeps one set
    // (pset0): host_processor_sets lists that one
    // name port, processor_set_default returns it,
    // and host_processor_set_priv returns the same
    // port as the control port (the XNU neutering;
    // the host port serves as host_priv here, the
    // host_processors rule). The port is allocated
    // once in the Mach namespace, a fresh send
    // reference per handout, arrays heap_alloc at
    // vm_allocate alignment for vm_deallocate.
    // processor_set_tasks/threads list the one
    // guest task/thread (ports 1/2, fresh send
    // references, the task_threads rule).
    // processor_set_info serves only
    // PROCESSOR_SET_SCHED_INFO (2, 2 words:
    // policies POLICY_TIMESHARE (1, the sched
    // model's only policy), max_priority 47 (the
    // sched band top thread_info publishes)).
    // PROCESSOR_SET_BASIC_INFO (1) stays
    // KERN_INVALID_ARGUMENT: its load_average and
    // mach_factor words have no verified
    // mach_factor averaging formula here (the
    // HOST_LOAD_INFO rule), so neither is invented,
    // like every other flavor. A port never handed
    // out is KERN_INVALID_ARGUMENT, short capacity
    // KERN_FAILURE (host-family rule), null outs
    // KERN_INVALID_ARGUMENT, null/non-host host
    // port KERN_INVALID_HOST; host_processor_set_priv
    // with a null host or set writes 0 to the out
    // port and answers KERN_INVALID_ARGUMENT, the
    // XNU shape.
    pub const PROCESSOR_SET_DEFAULT: u32 = 1355;
    pub const HOST_PROCESSOR_SETS: u32 = 1356;
    pub const HOST_PROCESSOR_SET_PRIV: u32 = 1357;
    pub const PROCESSOR_SET_INFO: u32 = 1358;
    pub const PROCESSOR_SET_TASKS: u32 = 1359;
    pub const PROCESSOR_SET_THREADS: u32 = 1360;
    // Mach policy/priority past processor-set so no
    // existing index moves: task_policy/thread_policy
    // and task_priority/thread_priority had no symbol
    // alias and answered ENOSYS, while the sched_*/
    // pthread sched family already owns the guest
    // policy/priority state (timeshare, band 15..=47,
    // start 31) and processor_set_info publishes
    // POLICY_TIMESHARE (1) as the only policy. The
    // Mach pair moves that same state, so
    // sched_getparam reads back what task_policy set.
    // policy_base is one word for timeshare
    // (base_priority, count 1); POLICY_RR (2) and
    // POLICY_FIFO (3) are not in the set's policies,
    // so KERN_FAILURE, the XNU task_policy shape for
    // a policy the processor set does not offer; any
    // other policy, a null/short base, or a priority
    // outside the band is KERN_INVALID_ARGUMENT. A
    // non-self task is KERN_INVALID_TASK, a non-self
    // thread KERN_INVALID_ARGUMENT (thread_info
    // rule). set_limit/change/set_max have no
    // separate limit state to move: the band top 47
    // is already the published max_priority.
    pub const TASK_POLICY: u32 = 1361;
    pub const THREAD_POLICY: u32 = 1362;
    pub const TASK_PRIORITY: u32 = 1363;
    pub const THREAD_PRIORITY: u32 = 1364;
    // Mach clock service + port-space listing past
    // policy/priority so no existing index moves:
    // host_get_clock_service/clock_get_time and
    // mach_port_names/mach_port_get_set_status had
    // no symbol alias and answered ENOSYS.
    // SYSTEM_CLOCK (0, REALTIME_CLOCK alias) is
    // the session mach clock clock_gettime
    // (CLOCK_MONOTONIC) already reads;
    // CALENDAR_CLOCK (1) is guest wall time
    // (host + offset, the CLOCK_REALTIME source).
    // Each clock port is allocated once in the
    // Mach namespace, a fresh send reference per
    // handout (the processor-set rule), and
    // clock_get_time writes mach_timespec_t (two
    // u32: tv_sec, tv_nsec). Unknown clock id or
    // a port never handed out is
    // KERN_INVALID_ARGUMENT, null outs the same,
    // null/non-host host KERN_INVALID_HOST.
    // mach_port_names lists the registry's live
    // names sorted with each name's port_type
    // bits (the mach_port_type source);
    // mach_port_get_set_status lists a set's
    // members in service order. Both arrays are
    // heap_alloc at vm_allocate alignment for
    // the caller's vm_deallocate; names are
    // PORT_NAME words, no rights move. Non-self
    // task KERN_INVALID_TASK, a name that is not
    // a set KERN_INVALID_NAME (15), null outs
    // KERN_INVALID_ARGUMENT.
    pub const HOST_GET_CLOCK_SERVICE: u32 = 1365;
    pub const CLOCK_GET_TIME: u32 = 1366;
    pub const MACH_PORT_NAMES: u32 = 1367;
    pub const MACH_PORT_GET_SET_STATUS: u32 = 1368;
    pub const LAST: u32 = 1368;
}

/// Map a libSystem symbol to its bridge index. Math
/// functions share four indices (double/float, one/two
/// arguments) and dispatch on the symbol through
/// `math_kind`; the index alone cannot name them, so math
/// symbols resolve through `math_fn_for_symbol` into a
/// packed (index, kind) the caller stores... C_FN stubs
/// carry only the index, so each math symbol gets its own
/// index in a second range.
pub fn libsys_fn_for_symbol(name: &str) -> Option<u32> {
    use libsys_fn as f;
    if let Some(kind) = math_kind(name) {
        return Some(f::MATH_BASE + kind);
    }
    if let Some(rest) = name.strip_prefix("_objc_retain_x") {
        if let Ok(n) = rest.parse::<u32>() {
            if n <= 28 {
                return Some(f::OBJC_RETAIN_X_BASE + n);
            }
        }
    }
    if let Some(rest) = name.strip_prefix("_objc_release_x") {
        if let Ok(n) = rest.parse::<u32>() {
            if n <= 28 {
                return Some(f::OBJC_RELEASE_X_BASE + n);
            }
        }
    }
    Some(match name {
        "_malloc" | "_malloc_type_malloc" => f::MALLOC,
        "_calloc" | "_malloc_type_calloc" => f::CALLOC,
        "_realloc" | "_malloc_type_realloc" => f::REALLOC,
        "_free" | "_malloc_type_free" => f::FREE,
        "_posix_memalign" => f::POSIX_MEMALIGN,
        "_aligned_alloc" => f::ALIGNED_ALLOC,
        "_malloc_size" => f::MALLOC_SIZE,
        "_malloc_good_size" => f::MALLOC_GOOD_SIZE,
        "_valloc" => f::VALLOC,
        "_malloc_default_zone" => f::MALLOC_DEFAULT_ZONE,
        "_malloc_zone_malloc" => f::MALLOC_ZONE_MALLOC,
        "_malloc_zone_calloc" => f::MALLOC_ZONE_CALLOC,
        "_malloc_zone_realloc" => f::MALLOC_ZONE_REALLOC,
        "_malloc_zone_free" => f::MALLOC_ZONE_FREE,
        "___error" => f::ERROR_FN,
        "_write" => f::WRITE,
        "_read" => f::READ,
        "_open" => f::OPEN,
        "_openat" => f::OPENAT,
        "_renameat" => f::RENAMEAT,
        "_faccessat" => f::FACCESSAT,
        "_fchmodat" => f::FCHMODAT,
        "_fchownat" => f::FCHOWNAT,
        "_fstatat" => f::FSTATAT,
        "_linkat" => f::LINKAT,
        "_unlinkat" => f::UNLINKAT,
        "_readlinkat" => f::READLINKAT,
        "_symlinkat" => f::SYMLINKAT,
        "_mkdirat" => f::MKDIRAT,
        "_readv" => f::READV,
        "_writev" => f::WRITEV,
        "_preadv" => f::PREADV,
        "_pwritev" => f::PWRITEV,
        "_getxattr" => f::GETXATTR,
        "_fgetxattr" => f::FGETXATTR,
        "_setxattr" => f::SETXATTR,
        "_fsetxattr" => f::FSETXATTR,
        "_removexattr" => f::REMOVEXATTR,
        "_fremovexattr" => f::FREMOVEXATTR,
        "_listxattr" => f::LISTXATTR,
        "_flistxattr" => f::FLISTXATTR,
        "_close" => f::CLOSE,
        "_lseek" => f::LSEEK,
        "_fstat" => f::FSTAT,
        "_stat" => f::STAT,
        "_lstat" => f::LSTAT,
        "_access" => f::ACCESS,
        "_ftruncate" => f::FTRUNCATE,
        "_truncate" => f::TRUNCATE,
        "_unlink" => f::UNLINK,
        "_rename" => f::RENAME,
        "_mkdir" => f::MKDIR,
        "_rmdir" => f::RMDIR,
        "_getcwd" => f::GETCWD,
        "_chdir" => f::CHDIR,
        "_realpath" => f::REALPATH,
        "_pread" => f::PREAD,
        "_pwrite" => f::PWRITE,
        "_fcntl" => f::FCNTL,
        "_ioctl" => f::IOCTL,
        "_dup" => f::DUP,
        "_dup2" => f::DUP2,
        "_dup3" => f::DUP3,
        "_pipe" => f::PIPE,
        "_pipe2" => f::PIPE2,
        "_isatty" => f::ISATTY,
        "_fsync" => f::FSYNC,
        "_getdtablesize" => f::GETDTABLESIZE,
        "_pathconf" => f::PATHCONF,
        "_fpathconf" => f::FPATHCONF,
        "_getrlimit" => f::GETRLIMIT,
        "_setrlimit" => f::SETRLIMIT,
        "_getgroups" => f::GETGROUPS,
        "_setgroups" => f::SETGROUPS,
        "_getpgrp" => f::GETPGRP,
        "_setpgid" => f::SETPGID,
        "_setsid" => f::SETSID,
        "_getpgid" => f::GETPGID,
        "_getsid" => f::GETSID,
        "_setitimer" => f::SETITIMER,
        "_getitimer" => f::GETITIMER,
        "_getauid" => f::GETAUID,
        "_setauid" => f::SETAUID,
        "_getaudit_addr" => f::GETAUDIT_ADDR,
        "_setaudit_addr" => f::SETAUDIT_ADDR,
        "_getfsstat" => f::GETFSSTAT,
        "_getfsstat64" => f::GETFSSTAT64,
        "_getmntinfo" => f::GETMNTINFO,
        "_getmntinfo64" => f::GETMNTINFO64,
        "_getmntinfo_r_np" => f::GETMNTINFO_R_NP,
        "_fsctl" => f::FSCTL,
        "_quotactl" => f::QUOTACTL,
        "_opendir" => f::OPENDIR,
        "_readdir" => f::READDIR,
        "_closedir" => f::CLOSEDIR,
        "_readlink" => f::READLINK,
        "_symlink" => f::SYMLINK,
        "_link" => f::LINK,
        "_chmod" => f::CHMOD,
        "_fchmod" => f::FCHMOD,
        "_flock" => f::FLOCK,
        "_mmap" => f::MMAP,
        "_munmap" => f::MUNMAP,
        "_mprotect" => f::MPROTECT,
        "_msync" => f::MSYNC,
        "_getenv" => f::GETENV,
        "_setenv" => f::SETENV,
        "_unsetenv" => f::UNSETENV,
        "__NSGetEnviron" | "___NSGetEnviron" => f::NS_GET_ENVIRON,
        "_getprogname" => f::GETPROGNAME,
        "_setprogname" => f::SETPROGNAME,
        "_abort" => f::ABORT,
        "_exit" => f::EXIT,
        "__exit" => f::EXIT,
        "__Exit" => f::_EXIT,
        "_atexit" => f::ATEXIT,
        "___cxa_atexit" => f::CXA_ATEXIT,
        "___cxa_finalize" => f::CXA_FINALIZE,
        "___cxa_guard_acquire" => f::CXA_GUARD_ACQUIRE,
        "___cxa_guard_release" => f::CXA_GUARD_RELEASE,
        "___cxa_guard_abort" => f::CXA_GUARD_ABORT,
        "___cxa_throw" => f::CXA_THROW,
        "_clock_gettime" => f::CLOCK_GETTIME,
        "_clock_getres" => f::CLOCK_GETRES,
        "_gettimeofday" => f::GETTIMEOFDAY,
        "_time" => f::TIME,
        "_settimeofday" => f::SETTIMEOFDAY,
        "_clock_settime" => f::CLOCK_SETTIME,
        "_adjtime" => f::ADJTIME,
        "_mach_absolute_time" => f::MACH_ABSOLUTE_TIME,
        // No sleep model: continuous time (which counts
        // sleep on hardware) coincides with absolute time.
        "_mach_continuous_time" | "_mach_continuous_approximate_time"
        | "_mach_approximate_time" => f::MACH_ABSOLUTE_TIME,
        "_mach_timebase_info" => f::MACH_TIMEBASE_INFO,
        "_nanosleep" => f::NANOSLEEP,
        "_usleep" => f::USLEEP,
        "_sleep" => f::SLEEP,
        "_arc4random" => f::ARC4RANDOM,
        "_arc4random_buf" => f::ARC4RANDOM_BUF,
        "_getentropy" => f::GETENTROPY,
        "_sysconf" => f::SYSCONF,
        "_getpagesize" => f::GETPAGESIZE,
        "_getpid" => f::GETPID,
        "_getppid" => f::GETPPID,
        "_getuid" => f::GETUID,
        "_geteuid" => f::GETEUID,
        "_getgid" => f::GETGID,
        "_getegid" => f::GETEGID,
        "_gethostname" => f::GETHOSTNAME,
        "_uname" => f::UNAME,
        "_sysctl" => f::SYSCTL,
        "_sysctlbyname" => f::SYSCTLBYNAME,
        "_issetugid" => f::ISSETUGID,
        "_dlopen" => f::DLOPEN,
        "_dlsym" => f::DLSYM,
        "_dlclose" => f::DLCLOSE,
        "_dlerror" => f::DLERROR,
        "_dladdr" => f::DLADDR,
        "_pthread_self" => f::PTHREAD_SELF,
        "_pthread_equal" => f::PTHREAD_EQUAL,
        "_pthread_key_create" => f::PTHREAD_KEY_CREATE,
        "_pthread_key_delete" => f::PTHREAD_KEY_DELETE,
        "_pthread_getspecific" => f::PTHREAD_GETSPECIFIC,
        "_pthread_setspecific" => f::PTHREAD_SETSPECIFIC,
        "_pthread_key_init_np" | "___pthread_key_init_np" => f::PTHREAD_KEY_INIT_NP,
        "_pthread_once" => f::PTHREAD_ONCE,
        "_pthread_mutex_init" => f::PTHREAD_MUTEX_INIT,
        "_pthread_mutex_lock" => f::PTHREAD_MUTEX_LOCK,
        "_pthread_mutex_unlock" => f::PTHREAD_MUTEX_UNLOCK,
        "_pthread_mutex_trylock" => f::PTHREAD_MUTEX_TRYLOCK,
        "_pthread_mutex_destroy" => f::PTHREAD_MUTEX_DESTROY,
        "_pthread_mutexattr_init" | "_pthread_mutexattr_destroy"
        | "_pthread_mutexattr_settype" => f::PTHREAD_ATTR,
        "_pthread_rwlock_init" => f::PTHREAD_RWLOCK_INIT,
        "_pthread_rwlock_rdlock" => f::PTHREAD_RWLOCK_RDLOCK,
        "_pthread_rwlock_wrlock" => f::PTHREAD_RWLOCK_WRLOCK,
        "_pthread_rwlock_unlock" => f::PTHREAD_RWLOCK_UNLOCK,
        "_pthread_rwlock_destroy" => f::PTHREAD_RWLOCK_DESTROY,
        "_pthread_cond_init" => f::PTHREAD_COND_INIT,
        "_pthread_cond_wait" => f::PTHREAD_COND_WAIT,
        "_pthread_cond_timedwait" => f::PTHREAD_COND_TIMEDWAIT,
        "_pthread_cond_signal" => f::PTHREAD_COND_SIGNAL,
        "_pthread_cond_broadcast" => f::PTHREAD_COND_BROADCAST,
        "_pthread_cond_destroy" => f::PTHREAD_COND_DESTROY,
        "_pthread_create" => f::PTHREAD_CREATE,
        "_pthread_join" => f::PTHREAD_JOIN,
        "_pthread_detach" => f::PTHREAD_DETACH,
        "_pthread_exit" => f::PTHREAD_EXIT,
        "_pthread_main_np" => f::PTHREAD_MAIN_NP,
        "_pthread_threadid_np" => f::PTHREAD_THREADID_NP,
        "_pthread_get_stackaddr_np" => f::PTHREAD_GET_STACKADDR_NP,
        "_pthread_get_stacksize_np" => f::PTHREAD_GET_STACKSIZE_NP,
        "_pthread_setname_np" => f::PTHREAD_SETNAME_NP,
        "_pthread_getname_np" => f::PTHREAD_GETNAME_NP,
        "_pthread_attr_init" | "_pthread_attr_destroy" | "_pthread_attr_setdetachstate"
        | "_pthread_attr_setstacksize" | "_pthread_attr_setguardsize"
        | "_pthread_attr_setinheritsched" | "_pthread_condattr_init"
        | "_pthread_condattr_destroy" | "_pthread_rwlockattr_init"
        | "_pthread_rwlockattr_destroy" => f::PTHREAD_ATTR,
        "_sched_yield" => f::SCHED_YIELD,
        "_os_unfair_lock_lock" | "_os_unfair_recursive_lock_lock" => f::OS_UNFAIR_LOCK_LOCK,
        "_os_unfair_lock_unlock" | "_os_unfair_recursive_lock_unlock" => {
            f::OS_UNFAIR_LOCK_UNLOCK
        }
        "_os_unfair_lock_trylock" | "_os_unfair_recursive_lock_trylock" => {
            f::OS_UNFAIR_LOCK_TRYLOCK
        }
        "_os_unfair_lock_assert_owner" | "_os_unfair_lock_assert_not_owner"
        | "_os_unfair_recursive_lock_assert_owner" => f::OS_UNFAIR_LOCK_ASSERT,
        "__dyld_image_count" => f::DYLD_IMAGE_COUNT,
        "__dyld_get_image_name" => f::DYLD_GET_IMAGE_NAME,
        "__dyld_get_image_header" => f::DYLD_GET_IMAGE_HEADER,
        "__dyld_get_image_vmaddr_slide" => f::DYLD_GET_IMAGE_VMADDR_SLIDE,
        "__dyld_register_func_for_add_image" => f::DYLD_REGISTER_ADD_IMAGE,
        "__dyld_register_func_for_remove_image" => f::DYLD_REGISTER_REMOVE_IMAGE,
        "__dyld_get_image_uuid" => f::DYLD_GET_IMAGE_UUID,
        "__dyld_get_program_sdk_version" => f::DYLD_GET_PROGRAM_SDK_VERSION,
        "__dyld_get_sdk_version" => f::DYLD_GET_SDK_VERSION,
        "__dyld_get_min_os_version" => f::DYLD_GET_MIN_OS_VERSION,
        "__dyld_image_path_containing_address" => f::DYLD_IMAGE_PATH_CONTAINING_ADDRESS,
        "__dyld_find_unwind_sections" => f::DYLD_FIND_UNWIND_SECTIONS,
        "__dyld_is_objc_constant" => f::DYLD_IS_OBJC_CONSTANT,
        "_dyld_program_sdk_at_least" => f::DYLD_PROGRAM_SDK_AT_LEAST,
        "_dyld_program_minos_at_least" => f::DYLD_PROGRAM_MINOS_AT_LEAST,
        "__isPlatformVersionAtLeast" => f::IS_PLATFORM_VERSION_AT_LEAST,
        "_fwrite" => f::FWRITE,
        "_fread" => f::FREAD,
        "_fputs" => f::FPUTS,
        "_fputc" => f::FPUTC,
        "_putchar" => f::PUTCHAR,
        "_puts" => f::PUTS,
        "_fflush" => f::FFLUSH,
        "_fopen" => f::FOPEN,
        "_fclose" => f::FCLOSE,
        "_fseek" => f::FSEEK,
        "_ftell" => f::FTELL,
        "_rewind" => f::REWIND,
        "_fgets" => f::FGETS,
        "_fgetc" | "_getc" => f::FGETC,
        "_ungetc" => f::UNGETC,
        "_feof" => f::FEOF,
        "_ferror" => f::FERROR,
        "_clearerr" => f::CLEARERR,
        "_fileno" => f::FILENO,
        "_printf" => f::PRINTF,
        "_vprintf" => f::VPRINTF,
        "_fprintf" => f::FPRINTF,
        "_vfprintf" => f::VFPRINTF,
        "_sprintf" => f::SPRINTF,
        "_vsprintf" => f::VSPRINTF,
        "_snprintf" => f::SNPRINTF,
        "_vsnprintf" => f::VSNPRINTF,
        "_asprintf" => f::ASPRINTF,
        "_vasprintf" => f::VASPRINTF,
        "_dprintf" => f::DPRINTF,
        "_vdprintf" => f::VDPRINTF,
        "_strcmp" => f::STRCMP,
        "_strtok" => f::STRTOK,
        "_strtok_r" => f::STRTOK_R,
        "_sys_icache_invalidate" => f::SYS_ICACHE_INVALIDATE,
        "_sys_dcache_flush" => f::SYS_DCACHE_FLUSH,
        "_SCNetworkReachabilityCreateWithAddressPair"
        | "_SCNetworkReachabilitySetDispatchQueue"
        | "_SCNetworkReachabilityGetTypeID" => f::NOOP_ZERO,
        "_strncmp" => f::STRNCMP,
        "_strchr" => f::STRCHR,
        "_strrchr" => f::STRRCHR,
        "_strstr" => f::STRSTR,
        "_strcpy" => f::STRCPY,
        "_strncpy" => f::STRNCPY,
        "_strcat" => f::STRCAT,
        "_strncat" => f::STRNCAT,
        "_strdup" => f::STRDUP,
        "_strndup" => f::STRNDUP,
        "_strlen" => f::STRLEN,
        "_memchr" => f::MEMCHR,
        "_memcpy" => f::MEMCPY,
        "_memmove" => f::MEMMOVE,
        "_memset" => f::MEMSET,
        "_memcmp" => f::MEMCMP,
        "_bzero" => f::BZERO,
        "_strerror" => f::STRERROR,
        "_strerror_r" => f::STRERROR_R,
        "_strtol" => f::STRTOL,
        "_strtoll" => f::STRTOLL,
        "_strtoul" | "_strtoull" => f::STRTOUL,
        "_strtod" => f::STRTOD,
        "_atoi" | "_atol" => f::ATOI,
        "_atof" => f::ATOF,
        "_qsort" => f::QSORT,
        "_bsearch" => f::BSEARCH,
        "__Block_copy" | "___Block_copy" => f::BLOCK_COPY,
        "__Block_release" | "___Block_release" => f::BLOCK_RELEASE,
        "_dispatch_apply" => f::DISPATCH_APPLY,
        "_dispatch_barrier_async" | "_dispatch_barrier_sync" => f::DISPATCH_BARRIER,
        "_dispatch_data_create" => f::DISPATCH_DATA_CREATE,
        "_dispatch_data_get_size" => f::DISPATCH_DATA_GET_SIZE,
        "_dispatch_data_copy_region" => f::DISPATCH_DATA_COPY_REGION,
        "_dispatch_data_create_concat" => f::DISPATCH_DATA_CREATE_CONCAT,
        "_dispatch_data_create_map" => f::DISPATCH_DATA_CREATE_MAP,
        "_dispatch_data_apply" => f::DISPATCH_DATA_APPLY,
        "_dispatch_data_create_subrange" => f::DISPATCH_DATA_CREATE_SUBRANGE,
        "_dispatch_io_create" => f::DISPATCH_IO_CREATE,
        "_dispatch_io_create_with_path" => f::DISPATCH_IO_CREATE_WITH_PATH,
        "_dispatch_io_create_with_io" => f::DISPATCH_IO_CREATE,
        "_dispatch_io_read" => f::DISPATCH_IO_READ,
        "_dispatch_io_write" => f::DISPATCH_IO_WRITE,
        "_dispatch_io_close" => f::DISPATCH_IO_CLOSE,
        "_dispatch_io_set_interval" | "_dispatch_io_set_high_water"
        | "_dispatch_io_set_low_water" => f::DISPATCH_IO_SET,
        "_dispatch_read" => f::DISPATCH_READ,
        "_dispatch_write" => f::DISPATCH_WRITE,
        "_dispatch_source_create" => f::DISPATCH_SOURCE_CREATE,
        "_dispatch_source_set_event_handler" => f::DISPATCH_SOURCE_SET_EVENT_HANDLER,
        "_dispatch_source_set_cancel_handler" => f::DISPATCH_SOURCE_SET_CANCEL_HANDLER,
        "_dispatch_source_set_registration_handler" => {
            f::DISPATCH_SOURCE_SET_REGISTRATION_HANDLER
        }
        "_dispatch_source_set_timer" => f::DISPATCH_SOURCE_SET_TIMER,
        "_dispatch_source_cancel" => f::DISPATCH_SOURCE_CANCEL,
        "_dispatch_source_get_data" => f::DISPATCH_SOURCE_GET_DATA,
        "_dispatch_source_get_handle" => f::DISPATCH_SOURCE_GET_HANDLE,
        "_dispatch_source_get_mask" => f::DISPATCH_SOURCE_GET_MASK,
        "_dispatch_source_testcancel" => f::DISPATCH_SOURCE_TESTCANCEL,
        "_dispatch_resume" => f::DISPATCH_RESUME,
        "_dispatch_suspend" => f::DISPATCH_SUSPEND,
        "_dispatch_semaphore_create" => f::DISPATCH_SEMAPHORE_CREATE,
        "_dispatch_semaphore_signal" => f::DISPATCH_SEMAPHORE_SIGNAL,
        "_dispatch_semaphore_wait" => f::DISPATCH_SEMAPHORE_WAIT,
        "_dispatch_group_async" => f::DISPATCH_GROUP_ASYNC,
        "_dispatch_group_wait" => f::DISPATCH_GROUP_WAIT,
        "_dispatch_queue_get_label" => f::DISPATCH_QUEUE_GET_LABEL,
        "_dispatch_queue_set_specific" => f::DISPATCH_QUEUE_SET_SPECIFIC,
        "_dispatch_queue_get_specific" => f::DISPATCH_QUEUE_GET_SPECIFIC,
        "_dispatch_get_specific" => f::DISPATCH_GET_SPECIFIC,
        "_dispatch_set_target_queue" => f::DISPATCH_SET_TARGET_QUEUE,
        "_dispatch_walltime" => f::DISPATCH_WALLTIME,
        "_dispatch_set_finalizer_f" => f::DISPATCH_SET_FINALIZER,
        "_CMTimeMake" => f::CMTIME_MAKE,
        "_CMTimeMakeWithSeconds" => f::CMTIME_MAKE_WITH_SECONDS,
        "_CMTimeGetSeconds" => f::CMTIME_GET_SECONDS,
        "_CMTimeAdd" => f::CMTIME_ADD,
        "_CMTimeSubtract" => f::CMTIME_SUBTRACT,
        "_CMTimeCompare" => f::CMTIME_COMPARE,
        "_CMTimeConvertScale" => f::CMTIME_CONVERT_SCALE,
        "_CMTimeMakeFromDictionary" => f::CMTIME_MAKE_FROM_DICTIONARY,
        "_CMTimeRangeContainsTime" => f::CMTIME_RANGE_CONTAINS_TIME,
        "_CMTimeRangeContainsTimeRange" => f::CMTIME_RANGE_CONTAINS_RANGE,
        "_CMTimeRangeEqual" => f::CMTIME_RANGE_EQUAL,
        "_CMTimeRangeFromTimeToTime" => f::CMTIME_RANGE_FROM_TIME_TO_TIME,
        "_CMTimeRangeGetEnd" => f::CMTIME_RANGE_GET_END,
        "_CMTimeRangeGetIntersection" => f::CMTIME_RANGE_GET_INTERSECTION,
        "_CMTimeRangeGetUnion" => f::CMTIME_RANGE_GET_UNION,
        "___sincos_stret" => f::SINCOS_STRET,
        "___sincosf_stret" => f::SINCOSF_STRET,
        "___invert_d2" => f::INVERT_D2,
        "___invert_d3" => f::INVERT_D3,
        "___invert_d4" => f::INVERT_D4,
        "___invert_f2" => f::INVERT_F2,
        "___invert_f3" => f::INVERT_F3,
        "___invert_f4" => f::INVERT_F4,
        "_dispatch_source_merge_data" => f::DISPATCH_SOURCE_MERGE_DATA,
        "_getsectiondata" => f::GETSECTIONDATA,
        "_getsectdata" => f::GETSECTDATA,
        "_getsectionbyname" => f::GETSECTIONBYNAME,
        "_getsegmentdata" => f::GETSEGMENTDATA,
        "_getsegdata" => f::GETSEGDATA,
        "_getsectbynamefromheader" => f::GETSECTBYNAMEFROMHEADER,
        "_getsegmentbynamefromheader" => f::GETSEGMENTBYNAMEFROMHEADER,
        "___chkstk_darwin" => f::CHKSTK,
        "_memset_pattern16" => f::MEMSET_PATTERN16,
        "_getaddrinfo" => f::GETADDRINFO,
        "_freeaddrinfo" => f::FREEADDRINFO,
        "_getnameinfo" => f::GETNAMEINFO,
        "_gai_strerror" => f::GAI_STRERROR,
        "_socket" => f::SOCKET,
        "_connect" | "_connect$NOCANCEL" => f::CONNECT,
        "_connectx" => f::CONNECTX,
        "_disconnectx" => f::DISCONNECTX,
        "_bind" => f::BIND,
        "_listen" => f::LISTEN,
        "_accept" | "_accept$NOCANCEL" => f::ACCEPT,
        "_send" | "_send$NOCANCEL" => f::SEND,
        "_recv" | "_recv$NOCANCEL" => f::RECV,
        "_sendto" | "_sendto$NOCANCEL" => f::SENDTO,
        "_recvfrom" | "_recvfrom$NOCANCEL" => f::RECVFROM,
        "_sendmsg" | "_sendmsg$NOCANCEL" => f::SENDMSG,
        "_recvmsg" | "_recvmsg$NOCANCEL" => f::RECVMSG,
        "_shutdown" => f::SHUTDOWN,
        "_getsockname" => f::GETSOCKNAME,
        "_getpeername" => f::GETPEERNAME,
        "_setsockopt" => f::SETSOCKOPT,
        "_getsockopt" => f::GETSOCKOPT,
        "_socketpair" => f::SOCKETPAIR,
        "_kqueue" => f::KQUEUE,
        "_kevent" => f::KEVENT,
        "_kevent64" => f::KEVENT64,
        "_proc_pidinfo" => f::PROC_PIDINFO,
        "_memorystatus_get_level" => f::MEMORYSTATUS_GET_LEVEL,
        "_getpriority" => f::GETPRIORITY,
        "_setpriority" => f::SETPRIORITY,
        "_nice" => f::NICE,
        "_getlogin" => f::GETLOGIN,
        "_getlogin_r" => f::GETLOGIN_R,
        "_setlogin" => f::SETLOGIN,
        "_sethostname" => f::SETHOSTNAME,
        "_getdomainname" => f::GETDOMAINNAME,
        "_setdomainname" => f::SETDOMAINNAME,
        "_gethostid" => f::GETHOSTID,
        "_sethostid" => f::SETHOSTID,
        "_getloadavg" => f::GETLOADAVG,
        "_times" => f::TIMES,
        "_statvfs" => f::STATVFS,
        "_fstatvfs" => f::FSTATVFS,
        "_proc_name" => f::PROC_NAME,
        "_proc_listpids" => f::PROC_LISTPIDS,
        "_setuid" => f::SETUID,
        "_seteuid" => f::SETEUID,
        "_setreuid" => f::SETREUID,
        "_setgid" => f::SETGID,
        "_setegid" => f::SETEGID,
        "_setregid" => f::SETREGID,
        "_sigemptyset" => f::SIGEMPTYSET,
        "_sigfillset" => f::SIGFILLSET,
        "_sigaddset" => f::SIGADDSET,
        "_sigdelset" => f::SIGDELSET,
        "_sigismember" => f::SIGISMEMBER,
        "_sigprocmask" => f::SIGPROCMASK,
        "_pthread_sigmask" => f::PTHREAD_SIGMASK,
        "_sigpending" => f::SIGPENDING,
        "_alarm" => f::ALARM,
        "_ualarm" => f::UALARM,
        "_tcgetattr" => f::TCGETATTR,
        "_tcsetattr" => f::TCSETATTR,
        "_tcdrain" => f::TCDRAIN,
        "_tcflush" => f::TCFLUSH,
        "_tcflow" => f::TCFLOW,
        "_tcsendbreak" => f::TCSENDBREAK,
        "_tcgetpgrp" => f::TCGETPGRP,
        "_tcsetpgrp" => f::TCSETPGRP,
        "_tcgetsid" => f::TCGETSID,
        "_wait" => f::WAIT,
        "_waitpid" => f::WAITPID,
        "_wait3" => f::WAIT3,
        "_wait4" => f::WAIT4,
        "_setpgrp" => f::SETPGRP,
        "_killpg" => f::KILLPG,
        "_mkstemp" => f::MKSTEMP,
        "_mkdtemp" => f::MKDTEMP,
        "_mkstemps" => f::MKSTEMPS,
        "_mktemp" => f::MKTEMP,
        "_tmpfile" => f::TMPFILE,
        "_tmpnam" => f::TMPNAM,
        "_tempnam" => f::TEMPNAM,
        "_ttyname" => f::TTYNAME,
        "_ttyname_r" => f::TTYNAME_R,
        "_ctermid" => f::CTERMID,
        "_ctermid_r" => f::CTERMID_R,
        "_fchdir" => f::FCHDIR,
        "_getwd" => f::GETWD,
        "_arc4random_uniform" => f::ARC4RANDOM_UNIFORM,
        "_drand48" => f::DRAND48,
        "_erand48" => f::ERAND48,
        "_lrand48" => f::LRAND48,
        "_mrand48" => f::MRAND48,
        "_nrand48" => f::NRAND48,
        "_jrand48" => f::JRAND48,
        "_srand48" => f::SRAND48,
        "_seed48" => f::SEED48,
        "_lcong48" => f::LCONG48,
        "_rand_r" => f::RAND_R,
        "_clock" => f::CLOCK_FN,
        "_host_page_size" => f::HOST_PAGE_SIZE,
        "_clock_getcpuclockid" => f::CLOCK_GETCPUCLOCKID,
        "_pthread_getcpuclockid" => f::PTHREAD_GETCPUCLOCKID,
        "_sched_get_priority_max" => f::SCHED_GET_PRIORITY_MAX,
        "_sched_get_priority_min" => f::SCHED_GET_PRIORITY_MIN,
        "_sched_getscheduler" => f::SCHED_GETSCHEDULER,
        "_sched_setscheduler" => f::SCHED_SETSCHEDULER,
        "_sched_getparam" => f::SCHED_GETPARAM,
        "_sched_setparam" => f::SCHED_SETPARAM,
        "_getgrouplist" => f::GETGROUPLIST,
        "_initgroups" => f::INITGROUPS,
        "_pthread_getschedparam" => f::PTHREAD_GETSCHEDPARAM,
        "_pthread_setschedparam" => f::PTHREAD_SETSCHEDPARAM,
        "_host_info" => f::HOST_INFO,
        "_task_info" => f::TASK_INFO,
        "_thread_info" => f::THREAD_INFO,
        "_host_statistics" => f::HOST_STATISTICS,
        "_task_threads" => f::TASK_THREADS,
        "_host_processor_info" => f::HOST_PROCESSOR_INFO,
        "_host_processors" => f::HOST_PROCESSORS,
        "_processor_info" => f::PROCESSOR_INFO,
        "_processor_set_default" => f::PROCESSOR_SET_DEFAULT,
        "_host_processor_sets" => f::HOST_PROCESSOR_SETS,
        "_host_processor_set_priv" => f::HOST_PROCESSOR_SET_PRIV,
        "_processor_set_info" => f::PROCESSOR_SET_INFO,
        "_processor_set_tasks" => f::PROCESSOR_SET_TASKS,
        "_processor_set_threads" => f::PROCESSOR_SET_THREADS,
        "_task_policy" => f::TASK_POLICY,
        "_thread_policy" => f::THREAD_POLICY,
        "_task_priority" => f::TASK_PRIORITY,
        "_thread_priority" => f::THREAD_PRIORITY,
        "_host_get_clock_service" => f::HOST_GET_CLOCK_SERVICE,
        "_clock_get_time" => f::CLOCK_GET_TIME,
        "_mach_port_names" => f::MACH_PORT_NAMES,
        "_mach_port_get_set_status" => f::MACH_PORT_GET_SET_STATUS,
        "_poll" => f::POLL,
        "_select" => f::SELECT,
        "_SCNetworkReachabilityCreateWithName" => f::SC_REACH_CREATE_NAME,
        "_SCNetworkReachabilityCreateWithAddress" => f::SC_REACH_CREATE_ADDR,
        "_SCNetworkReachabilityGetFlags" => f::SC_REACH_GET_FLAGS,
        "_SCNetworkReachabilitySetCallback" => f::SC_REACH_SET_CALLBACK,
        "_SCNetworkReachabilityScheduleWithRunLoop" => f::SC_REACH_SCHEDULE,
        "_SCNetworkReachabilityUnscheduleFromRunLoop" => f::SC_REACH_UNSCHEDULE,
        "_sem_open" => f::SEM_OPEN,
        "_sem_close" => f::SEM_CLOSE,
        "_sem_unlink" => f::SEM_UNLINK,
        "_sem_wait" => f::SEM_WAIT,
        "_sem_trywait" => f::SEM_TRYWAIT,
        "_sem_post" => f::SEM_POST,
        "_signal" => f::SIGNAL,
        "_sigaction" => f::SIGACTION,
        "_raise" => f::RAISE,
        "_kill" => f::KILL,
        "_mach_task_self" | "_task_self_trap" => f::MACH_TASK_SELF,
        "_mach_thread_self" | "_thread_self_trap" => f::MACH_THREAD_SELF,
        "_mach_host_self" | "_host_self_trap" => f::MACH_HOST_SELF,
        "_mach_port_allocate" => f::MACH_PORT_ALLOCATE,
        "_mach_port_deallocate" => f::MACH_PORT_DEALLOCATE,
        "_mach_port_insert_right" => f::MACH_PORT_INSERT_RIGHT,
        "_mach_port_mod_refs" => f::MACH_PORT_MOD_REFS,
        "_mach_port_destroy" => f::MACH_PORT_DESTROY,
        "_mach_port_move_member" => f::MACH_PORT_MOVE_MEMBER,
        "_mach_port_insert_member" => f::MACH_PORT_INSERT_MEMBER,
        "_mach_port_extract_member" => f::MACH_PORT_EXTRACT_MEMBER,
        "_mach_port_type" => f::MACH_PORT_TYPE,
        "_mach_port_get_refs" => f::MACH_PORT_GET_REFS,
        "_mach_port_construct" => f::MACH_PORT_CONSTRUCT,
        "_mach_port_destruct" => f::MACH_PORT_DESTRUCT,
        "_mach_reply_port" => f::MACH_REPLY_PORT,
        "_mach_port_get_attributes" => f::MACH_PORT_GET_ATTRIBUTES,
        "_mach_port_request_notification" => f::MACH_PORT_REQUEST_NOTIFICATION,
        // semaphore_create(task, &semaphore, policy, value)
        // and semaphore_destroy(task, semaphore) are MIG
        // routines; the rest are traps whose svc names carry
        // the _trap suffix. Both spellings land here.
        "_semaphore_create" => f::SEMAPHORE_CREATE,
        "_semaphore_destroy" => f::SEMAPHORE_DESTROY,
        "_semaphore_signal" | "_semaphore_signal_trap" => f::SEMAPHORE_SIGNAL,
        "_semaphore_signal_all" | "_semaphore_signal_all_trap" => {
            f::SEMAPHORE_SIGNAL_ALL
        }
        "_semaphore_signal_thread" | "_semaphore_signal_thread_trap" => {
            f::SEMAPHORE_SIGNAL_THREAD
        }
        "_semaphore_wait" | "_semaphore_wait_trap" => f::SEMAPHORE_WAIT,
        "_semaphore_wait_signal" | "_semaphore_wait_signal_trap" => {
            f::SEMAPHORE_WAIT_SIGNAL
        }
        // The symbol takes mach_timespec_t by value (sec and
        // nsec packed in one register); the trap takes sec
        // and nsec as separate arguments. Separate indices
        // so the handler never guesses which shape arrived.
        "_semaphore_timedwait" => f::SEMAPHORE_TIMEDWAIT,
        "_semaphore_timedwait_trap" => f::SEMAPHORE_TIMEDWAIT_TRAP,
        // The svc trap route names these mach_msg_trap /
        // mach_msg_overwrite_trap; same handler, the
        // overwrite buffer arguments are ignored (receive
        // lands in the send buffer, as with mach_msg).
        "_mach_msg" | "_mach_msg_trap" | "_mach_msg_overwrite_trap" => f::MACH_MSG,
        "_mach_msg_send" => f::MACH_MSG_SEND,
        "_mach_msg_receive" => f::MACH_MSG_RECEIVE,
        // mach_vm_* share the vm_* argument shapes
        // (task, &addr, size, flags / task, addr, size /
        // task, addr, size, set_max, prot), so the svc
        // traps alias the same handlers. mach_vm_map takes
        // eleven arguments, five of them stack-passed past
        // the svc gate's six, so it stays ENOSYS rather
        // than guessing the missing half.
        "_vm_allocate" | "_mach_vm_allocate" => f::VM_ALLOCATE,
        "_vm_deallocate" | "_mach_vm_deallocate" => f::VM_DEALLOCATE,
        "_vm_protect" | "_mach_vm_protect" => f::VM_PROTECT,
        "_os_log" | "_os_log_error" | "_os_log_debug" | "_os_log_info" | "_os_log_fault" => {
            f::OS_LOG
        }
        "_os_log_create" => f::OS_LOG_CREATE,
        "_backtrace" => f::BACKTRACE,
        "__NSGetArgv" => f::NS_GET_ARGV,
        "__NSGetArgc" => f::NS_GET_ARGC,
        "__NSGetMachExecuteHeader" => f::NS_GET_MACH_EXECUTE_HEADER,
        "_getrusage" => f::GETRUSAGE,
        "_CFRetain" => f::CF_RETAIN,
        "_CFRelease" => f::CF_RELEASE,
        "_CFAutorelease" => f::CF_AUTORELEASE,
        "_dispatch_once_f" => f::DISPATCH_ONCE_F,
        "_dispatch_async_f" => f::DISPATCH_ASYNC_F,
        "_dispatch_sync_f" => f::DISPATCH_SYNC_F,
        "_dispatch_after_f" => f::DISPATCH_AFTER_F,
        "_dispatch_group_async_f" => f::DISPATCH_GROUP_ASYNC_F,
        "_dispatch_activate" => f::DISPATCH_ACTIVATE,
        "_dispatch_release" => f::DISPATCH_RELEASE,
        "_dispatch_set_context" => f::DISPATCH_SET_CONTEXT,
        "_dispatch_get_context" => f::DISPATCH_GET_CONTEXT,
        "_dispatch_source_set_event_handler_f" => f::DISPATCH_SOURCE_SET_EVENT_HANDLER_F,
        "_dispatch_assert_queue$V2" => f::NOOP_ZERO,
        "_os_system_version_get_current_version" => f::OS_SYSTEM_VERSION_GET_CURRENT_VERSION,
        "__os_log_impl" | "__os_log_error_impl" | "__os_log_fault_impl" | "__os_log_debug_impl"
        | "__os_log_info_impl" => f::OS_LOG_IMPL,
        "__CFRuntimeRegisterClass" => f::CF_RUNTIME_REGISTER,
        "__CFRuntimeCreateInstance" => f::CF_RUNTIME_CREATE,
        "__CFRuntimeGetClassWithTypeID" => f::CF_RUNTIME_GET_CLASS,
        "_CFGetTypeID" => f::CF_GET_TYPE_ID,
        "_CFCopyDescription" => f::CF_COPY_DESCRIPTION,
        "_CFGetRetainCount" => f::CF_GET_RETAIN_COUNT,
        "_CFStringGetLength" => f::CFSTRING_GET_LENGTH,
        "_CFStringGetCString" => f::CFSTRING_GET_CSTRING,
        "_CFStringGetTypeID" => f::CFSTRING_GET_TYPE_ID,
        "_CFStringCreateWithCString" => f::CFSTRING_CREATE_WITH_CSTRING,
        "_CFStringCreateCopy" => f::CFSTRING_CREATE_COPY,
        "_CFRunLoopGetCurrent" | "_CFRunLoopGetMain" => f::CF_RUNLOOP_GET_CURRENT,
        "_CFRunLoopObserverCreate" => f::CF_RUNLOOP_OBSERVER_CREATE,
        "_CFRunLoopAddObserver" => f::CF_RUNLOOP_ADD_OBSERVER,
        "_CFRunLoopContainsObserver" => f::CF_RUNLOOP_CONTAINS_OBSERVER,
        "_CFRunLoopCopyCurrentMode" => f::CF_RUNLOOP_COPY_CURRENT_MODE,
        "_CFRunLoopPerformBlock" => f::CF_RUNLOOP_PERFORM_BLOCK,
        "_CFRunLoopRunInMode" => f::CF_RUNLOOP_RUN_IN_MODE,
        "_CFRunLoopRemoveObserver" => f::CF_RUNLOOP_REMOVE_OBSERVER,
        "_CFRunLoopObserverInvalidate" => f::CF_RUNLOOP_OBSERVER_INVALIDATE,
        "_CFRunLoopWakeUp" => f::NOOP_ZERO,
        "_pthread_main_thread_np" => f::PTHREAD_MAIN_THREAD_NP,
        "_swift_dynamicCastObjCClass" | "_swift_dynamicCastObjCClassConditional" => {
            f::SWIFT_CAST_OBJC_CLASS
        }
        "_kdebug_is_enabled" => f::KDEBUG_IS_ENABLED,
        "_kdebug_trace" | "_kdebug_trace_string" => f::KDEBUG_TRACE,
        "__objc_autoreleasePoolPush" => f::OBJC_POOL_PUSH,
        "__objc_autoreleasePoolPop" => f::OBJC_POOL_POP,
        "_objc_claimAutoreleasedReturnValue" => f::OBJC_CLAIM_AUTORELEASED,
        "_objc_retainAutoreleasedReturnValue" => f::OBJC_RETAIN_AUTORELEASED,
        "__objc_rootAutorelease" => f::OBJC_ROOT_AUTORELEASE,
        "_objc_begin_catch" => f::OBJC_BEGIN_CATCH,
        "_objc_end_catch" => f::OBJC_END_CATCH,
        "_objc_exception_rethrow" => f::OBJC_EXCEPTION_RETHROW,
        "_objc_terminate" => f::OBJC_TERMINATE,
        "_$sSh10FoundationE36_unconditionallyBridgeFromObjectiveCyShyxGSo5NSSetCSgFZ" => {
            f::BRIDGE_SET_FROM_OBJC
        }
        "_$sSh10FoundationE26_forceBridgeFromObjectiveCyShyxGSo5NSSetCSgFZ" => {
            f::BRIDGE_SET_FROM_OBJC
        }
        "_$sSa10FoundationE36_unconditionallyBridgeFromObjectiveCySayxGSo7NSArrayCSgFZ" => {
            f::BRIDGE_ARRAY_FROM_OBJC
        }
        "_$sSa10FoundationE26_forceBridgeFromObjectiveCySayxGSo7NSArrayCSgFZ" => {
            f::BRIDGE_ARRAY_FROM_OBJC
        }
        "_$sSD10FoundationE36_unconditionallyBridgeFromObjectiveCySDyxq_GSo12NSDictionaryCSgFZ" => {
            f::BRIDGE_DICT_FROM_OBJC
        }
        "_$sSD10FoundationE26_forceBridgeFromObjectiveCySDyxq_GSo12NSDictionaryCSgFZ" => {
            f::BRIDGE_DICT_FROM_OBJC
        }
        "_$sSS10FoundationE36_unconditionallyBridgeFromObjectiveCySSSo8NSStringCSgFZ" => {
            f::BRIDGE_STRING_FROM_OBJC
        }
        "_$sSS10FoundationE26_forceBridgeFromObjectiveCySSSo8NSStringCSgFZ" => {
            f::BRIDGE_STRING_FROM_OBJC
        }
        "_$sSh10FoundationE21_bridgeFromObjectiveCyShyxGSgSo5NSSetCSgFZ" => {
            f::BRIDGE_SET_FROM_OBJC_OPT
        }
        "_$sSa10FoundationE21_bridgeFromObjectiveCySayxGSgSo7NSArrayCSgFZ" => {
            f::BRIDGE_ARRAY_FROM_OBJC_OPT
        }
        "_$sSD10FoundationE21_bridgeFromObjectiveCySDyxq_GSgSo12NSDictionaryCSgFZ" => {
            f::BRIDGE_DICT_FROM_OBJC_OPT
        }
        "_$sSS10FoundationE21_bridgeFromObjectiveCySSSgSo8NSStringCSgFZ" => {
            f::BRIDGE_STRING_FROM_OBJC_OPT
        }
        "_$sSS10FoundationE19_bridgeToObjectiveCSo8NSStringCyF" => f::BRIDGE_STRING_TO_OBJC,
        "_$sSD10FoundationE19_bridgeToObjectiveCSo12NSDictionaryCyF" => f::BRIDGE_DICT_TO_OBJC,
        "_$sSa10FoundationE19_bridgeToObjectiveCSo7NSArrayCyF" => f::BRIDGE_ARRAY_TO_OBJC,
        "_$sSh10FoundationE19_bridgeToObjectiveCSo5NSSetCyF" => f::BRIDGE_SET_TO_OBJC,
        "_os_log_type_enabled" => f::OS_LOG_TYPE_ENABLED,
        "_os_signpost_enabled" | "_os_signpost_id_generate" | "_os_signpost_id_make_with_pointer"
        | "__os_signpost_emit_with_name_impl" => f::OS_SIGNPOST,
        "_os_release" => f::NOOP_ZERO,
        "_uuid_generate" | "_uuid_generate_random" | "_uuid_generate_time" => f::UUID_GENERATE,
        "_uuid_clear" => f::UUID_CLEAR,
        "_uuid_compare" => f::UUID_COMPARE,
        "_uuid_copy" => f::UUID_COPY,
        "_uuid_is_null" => f::UUID_IS_NULL,
        "_uuid_parse" => f::UUID_PARSE,
        "_uuid_unparse" | "_uuid_unparse_upper" | "_uuid_unparse_lower" => f::UUID_UNPARSE,
        "_gmtime" | "_gmtime_r" => f::GMTIME,
        "_localtime" | "_localtime_r" => f::LOCALTIME,
        "_mktime" => f::MKTIME,
        "_strftime" => f::STRFTIME,
        "_tzset" => f::TZSET,
        "___toupper" => f::TOUPPER,
        "___tolower" => f::TOLOWER,
        "___memcpy_chk" => f::MEMCPY_CHK,
        "___memmove_chk" => f::MEMMOVE_CHK,
        "___memset_chk" => f::MEMSET_CHK,
        "___strcat_chk" => f::STRCAT_CHK,
        "___strlcat_chk" => f::STRLCAT_CHK,
        "___strlcpy_chk" => f::STRLCPY,
        "_strlcpy" => f::STRLCPY,
        "_strlcat" => f::STRLCAT,
        "_strnlen" => f::STRNLEN,
        "_strspn" => f::STRSPN,
        "_strcspn" => f::STRCSPN,
        "_strncasecmp_l" | "_strncasecmp" => f::STRNCASECMP,
        "_strtod_l" | "_strtof_l" | "_strtold_l" => f::STRTOD_L,
        "_sscanf" => f::SSCANF,
        "_getline" => f::GETLINE,
        "_putc" => f::FPUTC,
        "__NSGetExecutablePath" => f::NS_GET_EXECUTABLE_PATH,
        "_confstr" => f::CONFSTR,
        "_sysdir_start_search_path_enumeration" | "_sysdir_get_next_search_path_enumeration" => {
            f::SYSDIR_ENUM
        }
        "_getattrlist" | "_copyfile" | "_fcopyfile" | "_removefile" | "_removefile_state_alloc"
        | "_removefile_state_free" | "_removefile_state_get" | "_removefile_state_set" => {
            f::ENOSYS_FAIL
        }
        "_fts_open" => f::FTS_OPEN,
        "_fts_close" | "_fts_read" | "_fts_set" => f::NOOP_ZERO,
        "_chflags" | "_chown" | "_fchown" | "_flockfile" | "_funlockfile" => f::NOOP_ZERO,
        "_getpwnam_r" => f::GETPWNAM_R,
        "_getpwuid_r" => f::GETPWUID_R,
        "_getgrnam_r" => f::GETGRNAM_R,
        "_getgrgid_r" => f::GETGRGID_R,
        "_mbrtowc" => f::MBRTWC,
        "_mbstowcs" => f::MBSTOWCS,
        "_wcrtomb" => f::WCRTOMB,
        "_wcstombs" => f::WCSTOMBS,
        "_setlocale" => f::SETLOCALE,
        "_uselocale" => f::USELOCALE,
        "_nl_langinfo" => f::NL_LANGINFO,
        "___maskrune" => f::MASKRUNE,
        "____mb_cur_max_l" => f::MB_CUR_MAX,
        "_random" => f::RANDOM_FN,
        "_srandomdev" | "_srandom" => f::NOOP_ZERO,
        "_div" => f::DIV_FN,
        "_qos_class_self" => f::QOS_CLASS_SELF,
        "_pthread_getugid_np" => f::PTHREAD_GETUGID_NP,
        "_voucher_adopt" | "_voucher_copy" => f::NOOP_ZERO,
        "_vm_copy" => f::VM_COPY,
        "_malloc_create_zone" => f::MALLOC_CREATE_ZONE,
        "_malloc_set_zone_name" => f::NOOP_ZERO,
        "_malloc_zone_from_ptr" => f::MALLOC_ZONE_FROM_PTR,
        "_statfs" => f::STATFS,
        "_fstatfs" => f::FSTATFS,
        "_utimes" | "_futimes" => f::UTIMES,
        "_setattrlist" => f::SETATTRLIST,
        "_fsetattrlist" => f::FSETATTRLIST,
        "_setattrlistat" => f::SETATTRLISTAT,
        "_CFEqual" => f::CF_EQUAL,
        "_CFHash" => f::CF_HASH,
        "_CFNumberIsFloatType" => f::CG_ZERO,
        "_CGAffineTransformEqualToTransform" => f::CG_TRANSFORM_EQUAL,
        "_CGColorSpaceCreateWithName" => f::CG_COLORSPACE_CREATE_WITH_NAME,
        "_CGColorSpaceGetBaseColorSpace" | "_CGImageCreateWithMaskingColors"
        | "_CGPathCreateCopyByDashingPath" | "_CGPathCreateCopyByStrokingPath" => {
            f::CG_RETURN_ARG0
        }
        "_CGColorSpaceGetColorTable" | "_CGColorSpaceGetColorTableCount"
        | "_CGContextDrawLayerAtPoint" | "_CGContextDrawLayerInRect" | "_CGContextEOClip"
        | "_CGContextEOFillPath" | "_CGContextShowGlyphsAtPositions" | "_CGPathAddEllipseInRect"
        | "_CGPathAddRelativeArc" => f::CG_ZERO,
        "_CGPointMakeWithDictionaryRepresentation" | "_CGSizeMakeWithDictionaryRepresentation"
        | "_CGRectMakeWithDictionaryRepresentation" => f::CG_MAKE_WITH_DICT,
        "__Znwm" | "__Znam" => f::CXX_NEW,
        "__ZnwmSt11align_val_t" | "__ZnamSt11align_val_t" => f::CXX_NEW_ALIGN,
        "__ZdlPv" | "__ZdaPv" | "__ZdlPvm" | "__ZdlPvmSt11align_val_t" | "__ZdaPvm"
        | "__ZdaPvmSt11align_val_t" => f::CXX_DELETE,
        "__ZNSt3__112basic_stringIcNS_11char_traitsIcEENS_9allocatorIcEEE6appendEPKc" => {
            f::CXX_STRING_APPEND_CSTR
        }
        "__ZNSt3__112basic_stringIcNS_11char_traitsIcEENS_9allocatorIcEEE6appendEPKcm" => {
            f::CXX_STRING_APPEND_CSTR_N
        }
        "__ZNSt3__112basic_stringIcNS_11char_traitsIcEENS_9allocatorIcEEE6appendEmc" => {
            f::CXX_STRING_APPEND_NC
        }
        "__ZNSt3__112basic_stringIcNS_11char_traitsIcEENS_9allocatorIcEEE6assignEPKc" => {
            f::CXX_STRING_ASSIGN_CSTR
        }
        "__ZNSt3__112basic_stringIcNS_11char_traitsIcEENS_9allocatorIcEEE6insertEmPKc" => {
            f::CXX_STRING_INSERT_CSTR
        }
        "__ZNSt3__112basic_stringIcNS_11char_traitsIcEENS_9allocatorIcEEE6insertEmPKcm" => {
            f::CXX_STRING_INSERT_CSTR_N
        }
        "__ZNSt3__112basic_stringIcNS_11char_traitsIcEENS_9allocatorIcEEE6resizeEmc" => {
            f::CXX_STRING_RESIZE
        }
        "__ZNSt3__112basic_stringIcNS_11char_traitsIcEENS_9allocatorIcEEE7reserveEm" => {
            f::CXX_STRING_RESERVE
        }
        "__ZNSt3__112basic_stringIcNS_11char_traitsIcEENS_9allocatorIcEEE9push_backEc" => {
            f::CXX_STRING_PUSH_BACK
        }
        "__ZNSt3__112basic_stringIcNS_11char_traitsIcEENS_9allocatorIcEEEaSERKS5_" => {
            f::CXX_STRING_ASSIGN
        }
        "__ZSt3__1plIcNS_11char_traitsIcEENS_9allocatorIcEEEENS_12basic_stringIT_T0_T1_EEPKS6_RKS9_" => {
            f::CXX_STRING_PLUS
        }
        "__ZNSt3__15mutex4lockEv" => f::CXX_MUTEX_LOCK,
        "__ZNSt3__15mutex6unlockEv" => f::CXX_MUTEX_UNLOCK,
        "__ZNSt3__15mutexC1Ev" | "__ZNSt3__15mutexD1Ev" | "__ZNSt3__118condition_variableC1Ev"
        | "__ZNSt3__118condition_variableD1Ev" | "__ZNSt3__118condition_variable10notify_allEv"
        | "__ZNSt3__118condition_variable10notify_oneEv" => f::NOOP_ZERO,
        "__ZNSt3__118condition_variable4waitERNS_11unique_lockINS_5mutexEEE" => {
            f::CXX_COND_WAIT
        }
        "__ZNSt3__16thread20hardware_concurrencyEv" => f::CXX_HARDWARE_CONCURRENCY,
        "__ZNSt3__19to_stringEi" | "__ZNSt3__19to_stringEj" | "__ZNSt3__19to_stringEm"
        | "__ZNSt3__19to_stringEy" => f::CXX_TO_STRING,
        "__ZNSt3__111__call_onceERVmPvPFvS2_E" => f::CXX_CALL_ONCE,
        "__ZNSt3__112__next_primeEm" => f::CXX_NEXT_PRIME,
        "__ZNSt11logic_errorC2EPKc" | "__ZNSt12length_errorC2EPKc"
        | "__ZNSt20bad_array_new_lengthC1Ev" => f::CXX_EXCEPTION_CTOR,
        "__ZNSt12length_errorD1Ev" | "__ZNSt20bad_array_new_lengthD1Ev"
        | "__ZNSt11logic_errorD1Ev" => f::NOOP_ZERO,
        "___cxa_allocate_exception" => f::CXA_ALLOCATE_EXCEPTION,
        "___cxa_free_exception" => f::CXA_FREE_EXCEPTION,
        "___cxa_begin_catch" => f::CXA_BEGIN_CATCH,
        "___cxa_end_catch" => f::CXA_END_CATCH,
        "___cxa_demangle" => f::CXA_DEMANGLE,
        "___cxa_rethrow" => f::CXA_RETHROW,
        "___cxa_pure_virtual" | "___cxa_bad_typeid" => f::TERMINATE,
        "___dynamic_cast" => f::DYNAMIC_CAST,
        "___gxx_personality_v0" => f::GXX_PERSONALITY,
        "__ZSt9terminatev" => f::TERMINATE,
        "___divti3" => f::DIVTI3,
        "___modti3" => f::MODTI3,
        "___udivti3" => f::UDIVTI3,
        "___umodti3" => f::UMODTI3,
        "_swift_once" => f::SWIFT_ONCE,
        "_swift_isEscapingClosureAtFileLocation" => f::SWIFT_IS_ESCAPING_CLOSURE,
        "_$s2os0A4_log_3dso0B0__ySo0a1_B7_type_ta_SVSo03OS_a1_B0Cs12StaticStringVs7CVarArg_pdtF"
        | "_$s2os0A9_signpost_3dso3log4name0B2ID__ySo0a1_B7_type_ta_SVSo03OS_a1_D0Cs12StaticStringVAA010OSSignpostF0VALs7CVarArg_pdtF"
        | "_$s2os0A9_signpost_3dso3log4name0B2IDySo0a1_B7_type_ta_SVSo03OS_a1_D0Cs12StaticStringVAA010OSSignpostF0VtF" => {
            f::SWIFT_OS_LOG
        }
        "_swift_initStructMetadata" => f::INIT_STRUCT_METADATA,
        "_swift_getGenericMetadata" => f::GET_GENERIC_METADATA,
        "_swift_checkMetadataState" => f::CHECK_METADATA_STATE,
        "__tlv_get_addr" | "_tlv_get_addr" | "__tlv_bootstrap" => f::TLV_GET_ADDR,
        "_$ss27_allocateUninitializedArrayySayxG_BptBwlF"
        | "_$ss27_allocateUninitializedArrayySayxG_BptBwlFyp_Tg5" => {
            f::ALLOCATE_UNINITIALIZED_ARRAY
        }
        // OpenSwiftUI imports the libswiftDemangle spelling;
        // the guest libswiftCore only carries the __runtime
        // spelling as a local symbol, so the import used to
        // bulk-trap to an empty StringRef and every mangled
        // name lookup failed.
        "__ZN5swift8Demangle32makeSymbolicMangledNameStringRefEPKc"
        | "__ZN5swift8Demangle9__runtime32makeSymbolicMangledNameStringRefEPKc" => {
            f::DEMANGLE_SYMBOLIC_NAME_REF
        }
        _ => return None,
    })
}

/// Math symbol to kind id (index = MATH_BASE + kind).
/// Double kinds 0-59, float kinds mirror at +100.
fn math_kind(name: &str) -> Option<u32> {
    let kind = match name {
        "_sin" => 0,
        "_cos" => 1,
        "_tan" => 2,
        "_asin" => 3,
        "_acos" => 4,
        "_atan" => 5,
        "_sinh" => 6,
        "_cosh" => 7,
        "_tanh" => 8,
        "_asinh" => 9,
        "_acosh" => 10,
        "_atanh" => 11,
        "_exp" => 12,
        "_exp2" => 13,
        "_expm1" => 14,
        "_log" => 15,
        "_log2" => 16,
        "_log10" => 17,
        "_log1p" => 18,
        "_sqrt" => 19,
        "_cbrt" => 20,
        "_erf" => 21,
        "_erfc" => 22,
        "_tgamma" => 23,
        "_j0" => 24,
        "_j1" => 25,
        "_y0" => 26,
        "_y1" => 27,
        "_fabs" => 28,
        "_floor" => 29,
        "_ceil" => 30,
        "_round" => 31,
        "_trunc" => 32,
        "_rint" | "_nearbyint" => 33,
        "_logb" => 34,
        "___exp10" => 35,
        "_atan2" => 40,
        "_pow" => 41,
        "_hypot" => 42,
        "_fmod" => 43,
        "_remainder" => 44,
        "_fdim" => 45,
        "_nextafter" => 46,
        "_copysign" => 47,
        "_fmax" => 48,
        "_fmin" => 49,
        "_scalbn" | "_ldexp" => 50,
        "_jn" => 51,
        "_yn" => 52,
        "_lgamma_r" => 53,
        "_nan" => 54,
        "_frexp" => 55,
        "_modf" => 56,
        "_fma" => 57,
        "_remquo" => 58,
        "_sinf" => 100,
        "_cosf" => 101,
        "_tanf" => 102,
        "_asinf" => 103,
        "_acosf" => 104,
        "_atanf" => 105,
        "_sinhf" => 106,
        "_coshf" => 107,
        "_tanhf" => 108,
        "_asinhf" => 109,
        "_acoshf" => 110,
        "_atanhf" => 111,
        "_expf" => 112,
        "_exp2f" => 113,
        "_expm1f" => 114,
        "_logf" => 115,
        "_log2f" => 116,
        "_log10f" => 117,
        "_log1pf" => 118,
        "_sqrtf" => 119,
        "_cbrtf" => 120,
        "_erff" => 121,
        "_erfcf" => 122,
        "_tgammaf" => 123,
        "_fabsf" => 128,
        "_floorf" => 129,
        "_ceilf" => 130,
        "_roundf" => 131,
        "_truncf" => 132,
        "_rintf" | "_nearbyintf" => 133,
        "_logbf" => 134,
        "_atan2f" => 140,
        "_powf" => 141,
        "_hypotf" => 142,
        "_fmodf" => 143,
        "_remainderf" => 144,
        "_fdimf" => 145,
        "_nextafterf" => 146,
        "_copysignf" => 147,
        "_fmaxf" => 148,
        "_fminf" => 149,
        "_scalbnf" | "_ldexpf" => 150,
        "_lgammaf_r" => 153,
        "_nanf" => 154,
        "_frexpf" => 155,
        "_modff" => 156,
        "_fmaf" => 157,
        "_remquof" => 158,
        _ => return None,
    };
    Some(kind)
}

enum Fd {
    Stdout,
    Stderr,
    Stdin,
    File(std::fs::File),
    Dir(PathBuf),
    PipeRead(u64),
    PipeWrite(u64),
    /// Real egress socket (guest_sockets). Shared so dup
    /// keeps one file description, O_NONBLOCK included.
    Socket(Rc<std::cell::RefCell<crate::guest_sockets::GuestSocket>>),
    /// Guest kqueue (darwin-kernel events). Shared so dup
    /// keeps one registration set.
    Kqueue(Rc<std::cell::RefCell<darwin_kernel::events::Kqueue>>),
}

/// One pipe's queue plus how many descriptors hold each
/// end, so EOF (last writer gone) and EPIPE (last reader
/// gone) are observable instead of every empty read
/// looking like EOF.
struct PipeBuf {
    buf: VecDeque<u8>,
    readers: usize,
    writers: usize,
}

impl PipeBuf {
    fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    fn len(&self) -> usize {
        self.buf.len()
    }
}

/// Per-descriptor flags: `FD_CLOEXEC`/`FD_CLOFORK` plus the
/// `O_NONBLOCK` status a `pipe2`/`fcntl` set. Kept beside
/// the fd table so the `Fd` kinds stay plain.
#[derive(Clone, Copy, Default)]
struct FdFlags {
    cloexec: bool,
    clofork: bool,
    nonblock: bool,
}

/// Darwin flag values for the pipe2/dup3/fcntl paths
/// (`sys/fcntl.h`).
const O_NONBLOCK: i32 = 0x0004;
const O_CLOEXEC: i32 = 0x0100_0000;
const O_CLOFORK: i32 = 0x0800_0000;
const FD_CLOEXEC: i32 = 1;
const FD_CLOFORK: i32 = 2;

struct DirState {
    entries: Vec<(String, u8)>,
    index: usize,
    dirent_addr: u64,
}

struct SourceState {
    source_type: u64,
    handle: u64,
    mask: u64,
    queue: u64,
    event_handler: u64,
    cancel_handler: u64,
    registration_handler: u64,
    timer: Option<(u64, u64, u64)>,
    resumed: bool,
    cancelled: bool,
    data: u64,
}

struct IoState {
    fd: i32,
    path: Option<PathBuf>,
}

/// One SCNetworkReachability object: the single-path flags
/// for its target plus the guest callback, fired once when
/// scheduled (the path never changes in this runtime).
struct ReachState {
    target: Option<crate::guest_sockets::GuestAddr>,
    callback: u64,
    context: u64,
}

/// libSystem bridge state, held in HleState.
/// Guest mach counter rate: every iPhone counter runs at
/// 24 MHz, and Apple audio libraries convert
/// `mach_absolute_time` with a hardcoded 1/24000000
/// constant instead of asking `mach_timebase_info`. The
/// guest therefore sees a virtual 24 MHz counter so both
/// conversion styles agree (research round 28, iDroid
/// #447; semantics only, our own code).
pub const MACH_TICKS_PER_SECOND: u64 = 24_000_000;
/// `mach_timebase_info` numer: nanoseconds per tick is
/// 125/3, i.e. one tick every 41.67 ns at 24 MHz.
pub const MACH_TIMEBASE_NUMER: u32 = 125;
/// `mach_timebase_info` denom.
pub const MACH_TIMEBASE_DENOM: u32 = 3;

/// 24 MHz ticks for an elapsed nanosecond count.
pub fn mach_ticks_from_ns(ns: u64) -> u64 {
    ((ns as u128 * 24) / 1000) as u64
}

/// Elapsed nanoseconds for a 24 MHz tick count, through
/// the 125/3 timebase.
pub fn mach_ns_from_ticks(ticks: u64) -> u64 {
    ((ticks as u128 * MACH_TIMEBASE_NUMER as u128) / MACH_TIMEBASE_DENOM as u128) as u64
}

/// The session mach clock: the single elapsed source
/// behind `mach_absolute_time`, `mach_continuous_time`,
/// `clock_gettime(CLOCK_MONOTONIC)`, `CACurrentMediaTime`,
/// display-link timestamps, and the frame pacer. Ticks
/// are `elapsed_ns * 24 / 1000` from the session start
/// instant, guarded monotonic non-decreasing. There is
/// no sleep model, so continuous time (sleep-inclusive
/// on hardware) equals absolute time here.
pub struct MachClock {
    start: Instant,
    /// Probe hook component: nanoseconds added to the
    /// wall elapsed so probes can advance the clock by a
    /// known amount. Guest code cannot reach this.
    virtual_ns: Cell<u64>,
    last_ns: Cell<u64>,
    last_ticks: Cell<u64>,
}

impl MachClock {
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
            virtual_ns: Cell::new(0),
            last_ns: Cell::new(0),
            last_ticks: Cell::new(0),
        }
    }

    /// Monotonic elapsed nanoseconds since session start.
    pub fn elapsed_ns(&self) -> u64 {
        let raw = (self.start.elapsed().as_nanos().min(u64::MAX as u128) as u64)
            .saturating_add(self.virtual_ns.get());
        let value = raw.max(self.last_ns.get());
        self.last_ns.set(value);
        value
    }

    /// Current 24 MHz tick count, non-decreasing.
    pub fn ticks(&self) -> u64 {
        let value = mach_ticks_from_ns(self.elapsed_ns()).max(self.last_ticks.get());
        self.last_ticks.set(value);
        value
    }

    /// `mach_timebase_info` (numer, denom).
    pub fn timebase(&self) -> (u32, u32) {
        (MACH_TIMEBASE_NUMER, MACH_TIMEBASE_DENOM)
    }

    /// `clock_gettime(CLOCK_MONOTONIC)` (sec, nsec) from
    /// the same elapsed source as the tick counter.
    pub fn monotonic_timespec(&self) -> (i64, i64) {
        let ns = self.elapsed_ns();
        ((ns / 1_000_000_000) as i64, (ns % 1_000_000_000) as i64)
    }

    /// `CACurrentMediaTime` seconds, derived from the
    /// tick count through the timebase so media time and
    /// mach conversions agree to one tick.
    pub fn media_time_secs(&self) -> f64 {
        mach_ns_from_ticks(self.ticks()) as f64 / 1_000_000_000.0
    }

    /// Advance the virtual component by `ns` (probe hook).
    pub fn advance_virtual_ns(&self, ns: u64) {
        self.virtual_ns
            .set(self.virtual_ns.get().saturating_add(ns));
    }
}

impl Default for MachClock {
    fn default() -> Self {
        Self::new()
    }
}

/// The guest wall-clock offset core (round 83), re-exported
/// for the probe the way `MachClock` is exposed.
pub use darwin_kernel::guest_clock::GuestClockOffset;

/// One live guest `mmap` region: a real host mapping (guest
/// address == host address) plus the subranges registered in
/// the guest RX range table on its behalf. Whole-mapping exec
/// registration is owned by `RealMapping` itself; subrange
/// exec spans (the reserve-then-`mprotect` JIT pattern) are
/// registered here and forgotten before any overlapping
/// protect or unmap, so no stale range survives reuse.
struct GuestMapping {
    mapping: guest_memory::RealMapping,
    rx_subranges: Vec<(u64, u64)>,
}

pub struct LibSysState {
    /// Live guest mmap regions by base address.
    mappings: HashMap<u64, GuestMapping>,
    heap_free: Vec<(u64, u64)>,
    heap_used: HashMap<u64, (u64, u64, u64)>,
    heap_next: u64,
    errno_cell: u64,
    pthread_keys: HashMap<u64, u64>,
    pthread_values: HashMap<u64, u64>,
    next_pthread_key: u64,
    once_done: HashSet<u64>,
    once_running: HashSet<u64>,
    mutex_counts: HashMap<u64, u32>,
    semaphores: HashMap<u64, i64>,
    /// POSIX named semaphores: the round5 shared world
    /// (name map and objects) plus this process's open
    /// handles, guest `sem_t` address -> semaphore id.
    posix_sem_world: Rc<RefCell<darwin_kernel::round5::NamedSemWorld5>>,
    posix_sem_handles: HashMap<u64, u64>,
    /// Resource limits (`sys/resource.h` RLIMIT_* 0-8):
    /// RLIMIT_NOFILE is the host-grounded pair, the rest
    /// start at RLIM_INFINITY like the round4 batch and
    /// move only through guest setrlimit. Lowering a
    /// limit records it; nothing here kills or truncates
    /// the guest for crossing one (no SIGXCPU/SIGXFSZ
    /// model), so the pair is the contract guest code
    /// reads back, not an enforcement wall.
    nofile_limit: darwin_kernel::fileport::NofileState,
    rlimits: HashMap<i32, (u64, u64)>,
    /// Process group / session state (round10) for the
    /// single guest process: seeded under pid 1 in
    /// pid 1's group and session, matching getpid
    /// (host pid) and getppid (1), so the guest starts
    /// as neither group nor session leader and both
    /// setpgid(0, 0) and setsid() can succeed once,
    /// after which the POSIX leader rules bite.
    /// Supplementary groups are the round2 identity
    /// set; setgroups cannot move them (EPERM, the
    /// guest identity 501 is not the superuser).
    session_table: darwin_kernel::round10::SessionTable10,
    guest_groups: Vec<u32>,
    /// Interval timers (setitimer/getitimer): the
    /// darwin-kernel ItimerCore driven by the session
    /// mach clock, so all three selectors track the
    /// same monotonic elapsed time the guest reads
    /// through clock_gettime(CLOCK_MONOTONIC). Expiry
    /// is polled at each itimer call and reschedules
    /// or disarms truthfully, but the due signal
    /// (SIGALRM/SIGVTALRM/SIGPROF) is not delivered:
    /// signal/sigaction on this bridge record no
    /// handler to run, so there is no delivery model
    /// to fire into. A guest polling getitimer sees
    /// the real countdown; a guest waiting only for
    /// the signal waits forever, stated plainly.
    itimers: darwin_kernel::itimer::ItimerCore,
    /// Blocked-signal mask (sigprocmask /
    /// pthread_sigmask): one Darwin `sigset_t`
    /// word, bit signo-1, SIGKILL/SIGSTOP bits
    /// never set. One mask for the guest: signal
    /// delivery is not modelled on this bridge
    /// (signal/sigaction record no handler, raise/
    /// kill post nothing), so the mask is the state
    /// guest code sets and reads back, and
    /// sigpending is always the empty set.
    sigmask: u32,
    /// Audit identity (getauid/setauid,
    /// getaudit_addr/setaudit_addr): the
    /// darwin-kernel ProcessAuditState with the
    /// guest credentials (euid/ruid 501, egid/rgid
    /// 20) and the audit uid unset, so it reads
    /// AU_DEFAUDITID (-1) and zero masks/terminal/
    /// asid/flags. The guest is not the superuser,
    /// so both setters answer EPERM after pointer
    /// validation and the state never moves, the
    /// same honest shape as setgroups. No audit
    /// daemon, record sink, or session is faked:
    /// audit/auditon/auditctl and the legacy
    /// getaudit/setaudit stay ENOSYS.
    audit: darwin_kernel::audit_auid::ProcessAuditState,
    /// Memorystatus level (memorystatus_get_level,
    /// kern.memorystatus_level): the darwin-kernel
    /// jetsam SharedLevel, sampled from host
    /// /proc/meminfo at each read so the guest sees
    /// live available-memory percent, never a
    /// constant. No jetsam shedding runs on this
    /// bridge and memorystatus_control stays
    /// ENOSYS; only the level read is wired.
    memorystatus_level: darwin_kernel::jetsam::SharedLevel,
    /// Guest nice value (getpriority/setpriority/
    /// nice): seeded from the host process at
    /// startup, then guest-owned state. Raising
    /// priority (lowering the value) needs
    /// privilege the guest uid 501 does not hold,
    /// so that direction answers EACCES.
    nice_value: i32,
    /// Login name (getlogin/getlogin_r/setlogin):
    /// the guest identity mobile, matching the
    /// USER/LOGNAME environment and the passwd
    /// name for uid 501. setlogin needs the
    /// superuser, so it answers EPERM and this
    /// never moves. The guest address caches the
    /// static buffer getlogin returns, allocated
    /// once; 0 until first use.
    login_name: String,
    login_name_addr: u64,
    /// Static buffer tmpnam(NULL) returns,
    /// allocated once (L_tmpnam bytes) and
    /// overwritten by each call, like libSystem;
    /// 0 until first use.
    tmpnam_addr: u64,
    /// Host identity: hostname iphone, shared by
    /// gethostname, uname and kern.hostname; no
    /// NIS domain, so domain_name is empty;
    /// host_id is a stable nonzero value derived
    /// from the hostname. Setters need the
    /// superuser and answer EPERM, so none of
    /// these ever moves for guest uid 501.
    hostname: String,
    domain_name: String,
    host_id: i64,
    fds: HashMap<i32, Fd>,
    fd_flags: HashMap<i32, FdFlags>,
    closed_fds: HashSet<i32>,
    next_fd: i32,
    /// getaddrinfo results: list head -> every heap block
    /// the list owns, freed together by freeaddrinfo.
    addrinfo_allocs: HashMap<u64, Vec<u64>>,
    /// SCNetworkReachability objects by guest handle.
    reachability: HashMap<u64, ReachState>,
    pipes: HashMap<u64, PipeBuf>,
    next_pipe: u64,
    files: HashMap<u64, i32>,
    file_pushback: HashMap<u64, Vec<u8>>,
    file_eof: HashSet<u64>,
    stdout_file: u64,
    stderr_file: u64,
    stdin_file: u64,
    stdout_partial: String,
    stderr_partial: String,
    env: HashMap<String, String>,
    envp_addr: u64,
    environ_slot: u64,
    atexit_handlers: Vec<(u64, u64)>,
    pub exit_code: Option<u64>,
    pub exit_skip_atexit: bool,
    pub system_root: Option<PathBuf>,
    sandbox_dir: Option<PathBuf>,
    pub open_paths: Vec<String>,
    dir_handles: HashMap<u64, DirState>,
    next_dir: u64,
    dl_flat: HashMap<String, u64>,
    dl_by_image: HashMap<String, HashMap<String, u64>>,
    /// (header, segment, section) -> (guest addr, size).
    sections: HashMap<(u64, String, String), (u64, u64)>,
    /// (header, segment) -> (guest addr, size, fileoff, initprot, nsects).
    segments: HashMap<(u64, String), (u64, u64, u64, u32, u32)>,
    section_structs: HashMap<(u64, String, String), u64>,
    segment_structs: HashMap<(u64, String), u64>,
    dl_handles: HashMap<u64, String>,
    next_dl: u64,
    dl_error_addr: u64,
    dl_error: String,
    dispatch_data: HashMap<u64, Vec<u8>>,
    dispatch_data_empty: u64,
    dispatch_sources: HashMap<u64, SourceState>,
    /// Sources whose event handler is a C function
    /// (dispatch_source_set_event_handler_f): called with
    /// the source as context.
    source_f_handlers: HashSet<u64>,
    tm_buf: u64,
    source_types: HashMap<u64, &'static str>,
    queue_specifics: HashMap<(u64, u64), u64>,
    queue_labels: HashMap<u64, String>,
    io_objects: HashMap<u64, IoState>,
    /// Session mach clock (24 MHz virtual counter).
    pub clock: MachClock,
    /// Guest Mach namespace: ports, rights, queued
    /// messages (darwin_kernel::mach_ipc).
    pub mach_ipc: darwin_kernel::mach_ipc::MachIpc,
    /// Guest wall-clock offset from the host (round 83):
    /// `settimeofday`/`clock_settime`/`adjtime` move this,
    /// wall-clock reads follow host + offset, the host
    /// clock and the monotonic family are untouched.
    pub wall_clock: GuestClockOffset,
    pub stack_base: u64,
    pub stack_size: u64,
    pub progname: String,
    pub argc: u64,
    pub argv: u64,
    pub mach_header: u64,
    rng: u64,
    /// rand48 modelled state: 48-bit X plus the
    /// lcong48 multiplier/addend (POSIX defaults
    /// until lcong48 moves them).
    rand48_x: u64,
    rand48_a: u64,
    rand48_c: u64,
    /// seed48's static old-seed return buffer.
    rand48_seed_buf: u64,
    /// Guest scheduling policy/priority (sched_*):
    /// SCHED_OTHER (1) at the normal user priority
    /// 31 until setscheduler/setparam move them.
    sched_policy: i32,
    sched_priority: i32,
    /// Guest-model processor ports by slot, 0 until
    /// host_processors first allocates them.
    processor_ports: [u32; 4],
    /// Default processor-set port (pset0), 0 until
    /// a processor-set call first allocates it.
    processor_set_port: u32,
    /// Clock service ports by clock id (0 system,
    /// 1 calendar), 0 until first handed out.
    clock_ports: [u32; 2],
    strerror_buf: u64,
    /// strtok continuation (guest address, 0 = none).
    strtok_save: u64,
    /// Live SCNetworkReachability references: guest
    /// address -> target is local/loopback.
    reachability_refs: HashMap<u64, bool>,
    /// Networking override for reachability; None reads
    /// IOS_RUNTIME_NETWORK, defaulting to online.
    network_online: Option<bool>,
    progname_addr: u64,
    main_queue_specifics: HashMap<u64, u64>,
    cxx_class_typeinfo_vtable: u64,
    cxx_si_typeinfo_vtable: u64,
    cxx_vmi_typeinfo_vtable: u64,
    cxx_length_error_vtable: u64,
    /// setattrlist state the host filesystem cannot hold:
    /// (uid, gid, flags) by (device, inode). Mode and
    /// times live on the host file itself.
    attr_overrides: HashMap<(u64, u64), (u32, u32, u32)>,
    cf_runloop_addr: u64,
    cf_runloop_observers: Vec<(u64, u64, u64, bool, u64)>,
    cf_runloop_blocks: Vec<u64>,
    cf_runloop_generation: u64,
    cf_classes: Vec<CfClass>,
    cf_instances: HashMap<u64, CfInstance>,
    cf_string_type_id: u64,
}

#[derive(Clone)]
struct CfClass {
    name: String,
    class_addr: u64,
    version: u64,
    init: u64,
    copy: u64,
    finalize: u64,
    equal: u64,
    hash: u64,
    fmt_desc: u64,
    debug_desc: u64,
    reclaim: u64,
    refcount_cb: u64,
}

#[derive(Clone, Copy)]
struct CfInstance {
    type_id: u64,
    rc: u32,
}

#[derive(Clone, Copy)]
enum CxxVtableKind {
    ClassTypeInfo,
    SiTypeInfo,
    VmiTypeInfo,
    LengthError,
}

/// Host directory holding the guest sandbox tree. The
/// launcher sets a per-app directory (its files dir) so app
/// state survives across processes and can be snapshotted;
/// probes set `IOS_RUNTIME_SANDBOX_DIR`; otherwise the
/// per-process temp directory used since the first launch.
pub fn sandbox_base() -> PathBuf {
    if let Some(dir) = SANDBOX_OVERRIDE
        .get_or_init(|| std::sync::Mutex::new(None))
        .lock()
        .unwrap()
        .clone()
    {
        return dir;
    }
    if let Some(dir) = std::env::var_os("IOS_RUNTIME_SANDBOX_DIR") {
        return PathBuf::from(dir);
    }
    // Android's temp_dir falls back to /data/local/tmp,
    // which does not exist off-device; the sandbox must
    // land somewhere writable on every host.
    let tmp = std::env::var_os("TMPDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    tmp.join(format!("ios-runtime-guest-{}", std::process::id()))
}

static SANDBOX_OVERRIDE: std::sync::OnceLock<std::sync::Mutex<Option<PathBuf>>> =
    std::sync::OnceLock::new();

/// Point the sandbox at `dir` for later launches in this
/// process. `None` restores the default resolution.
pub fn set_sandbox_override(dir: Option<PathBuf>) {
    *SANDBOX_OVERRIDE
        .get_or_init(|| std::sync::Mutex::new(None))
        .lock()
        .unwrap() = dir;
}

/// Build the guest process environment. `CA_DISABLE_ASYNCHRONOUS`
/// follows the driver verdict: `1` when rendering falls back
/// to the CPU (Core Animation's asynchronous layers can abort
/// the compositor on a Home transition there), unset on a GPU
/// verdict. An explicit same-name override wins over the
/// verdict default in both directions.
fn build_guest_env(
    driver: metal_compat::EffectiveDriver,
    ca_override: Option<&str>,
) -> HashMap<String, String> {
    let mut env = HashMap::new();
    env.insert("ICU_DATA".to_string(), "/usr/share/icu".to_string());
    env.insert(
        "HOME".to_string(),
        "/var/mobile/Containers/Data/Application/GuestApp".to_string(),
    );
    env.insert("TMPDIR".to_string(), "/tmp/".to_string());
    env.insert("PATH".to_string(), "/usr/bin:/bin:/usr/sbin:/sbin".to_string());
    env.insert("LANG".to_string(), "en_US.UTF-8".to_string());
    env.insert("TZ".to_string(), "UTC".to_string());
    env.insert("USER".to_string(), "mobile".to_string());
    env.insert("LOGNAME".to_string(), "mobile".to_string());
    env.insert("SHELL".to_string(), "/bin/sh".to_string());
    if let Some(value) = metal_compat::resolve_ca_async_env(driver, ca_override) {
        env.insert(metal_compat::CA_DISABLE_ASYNCHRONOUS.to_string(), value);
    }
    env
}

impl LibSysState {
    /// Spawn state for a guest process: the environment is
    /// keyed to the process-wide driver verdict, and a
    /// host-set `CA_DISABLE_ASYNCHRONOUS` (the launcher's
    /// guest-environment configuration) overrides the
    /// verdict default. XPC helper processes exec this
    /// binary with the host environment inherited, so they
    /// resolve the same verdict and override.
    pub fn new() -> Self {
        let ca_override = std::env::var(metal_compat::CA_DISABLE_ASYNCHRONOUS).ok();
        Self::with_guest_env(metal_compat::effective_driver(), ca_override.as_deref())
    }

    /// Spawn state with an explicit driver verdict and
    /// `CA_DISABLE_ASYNCHRONOUS` override, for probes and
    /// callers that already hold the verdict.
    pub fn with_guest_env(
        driver: metal_compat::EffectiveDriver,
        ca_override: Option<&str>,
    ) -> Self {
        let mut env = build_guest_env(driver, ca_override);
        for key in ["OpenSWIFTUI_EVENT_DEBUG", "OPENSWIFTUI_GESTURE_CONTAINER"] {
            if let Ok(value) = std::env::var(key) {
                env.insert(key.to_string(), value);
            }
        }
        Self {
            mappings: HashMap::new(),
            heap_free: Vec::new(),
            heap_used: HashMap::new(),
            heap_next: 0,
            errno_cell: 0,
            pthread_keys: HashMap::new(),
            pthread_values: HashMap::new(),
            next_pthread_key: 1,
            once_done: HashSet::new(),
            once_running: HashSet::new(),
            mutex_counts: HashMap::new(),
            semaphores: HashMap::new(),
            posix_sem_world: Rc::new(RefCell::new(
                darwin_kernel::round5::NamedSemWorld5::new(),
            )),
            posix_sem_handles: HashMap::new(),
            nofile_limit: darwin_kernel::fileport::NofileState::grounded(),
            rlimits: HashMap::new(),
            session_table: {
                let mut table = darwin_kernel::round10::SessionTable10::new();
                table.add_init10();
                let pid = std::process::id() as i32;
                if pid != 1 {
                    table.add_process10(pid, 1, 1, 1);
                }
                table
            },
            guest_groups: darwin_kernel::round2::Identity::default()
                .groups
                .to_vec(),
            itimers: darwin_kernel::itimer::ItimerCore::new(),
            sigmask: 0,
            audit: darwin_kernel::audit_auid::ProcessAuditState::new(),
            memorystatus_level: darwin_kernel::jetsam::SharedLevel::default(),
            nice_value: {
                // SAFETY: plain libc query on self.
                let host = unsafe { libc::getpriority(0, 0) };
                if (-20..=20).contains(&host) { host } else { 0 }
            },
            login_name: "mobile".to_string(),
            login_name_addr: 0,
            tmpnam_addr: 0,
            hostname: "iphone".to_string(),
            domain_name: String::new(),
            host_id: {
                // FNV-1a over the hostname, kept
                // positive and nonzero: stable across
                // runs for the one guest host.
                let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
                for byte in b"iphone" {
                    hash ^= u64::from(*byte);
                    hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
                }
                ((hash & 0x7fff_ffff) as i64).max(1)
            },
            fds: HashMap::new(),
            fd_flags: HashMap::new(),
            closed_fds: HashSet::new(),
            next_fd: 3,
            addrinfo_allocs: HashMap::new(),
            reachability: HashMap::new(),
            pipes: HashMap::new(),
            next_pipe: 1,
            files: HashMap::new(),
            file_pushback: HashMap::new(),
            file_eof: HashSet::new(),
            stdout_file: 0,
            stderr_file: 0,
            stdin_file: 0,
            stdout_partial: String::new(),
            stderr_partial: String::new(),
            env,
            envp_addr: 0,
            environ_slot: 0,
            atexit_handlers: Vec::new(),
            exit_code: None,
            exit_skip_atexit: false,
            system_root: None,
            sandbox_dir: None,
            open_paths: Vec::new(),
            dir_handles: HashMap::new(),
            next_dir: 1,
            dl_flat: HashMap::new(),
            dl_by_image: HashMap::new(),
            sections: HashMap::new(),
            segments: HashMap::new(),
            section_structs: HashMap::new(),
            segment_structs: HashMap::new(),
            dl_handles: HashMap::new(),
            next_dl: 2,
            dl_error_addr: 0,
            dl_error: String::new(),
            dispatch_data: HashMap::new(),
            dispatch_data_empty: 0,
            dispatch_sources: HashMap::new(),
            source_f_handlers: HashSet::new(),
            tm_buf: 0,
            source_types: HashMap::new(),
            queue_specifics: HashMap::new(),
            queue_labels: HashMap::new(),
            io_objects: HashMap::new(),
            clock: MachClock::new(),
            mach_ipc: darwin_kernel::mach_ipc::MachIpc::new(),
            wall_clock: GuestClockOffset::new(),
            stack_base: 0,
            stack_size: 0,
            progname: String::new(),
            argc: 0,
            argv: 0,
            mach_header: 0,
            rng: 0x2545_f491_4f6c_dd1d,
            rand48_x: (1 << 16) | 0x330e,
            rand48_a: 0x5deece66d,
            rand48_c: 0xb,
            rand48_seed_buf: 0,
            sched_policy: 1,
            sched_priority: 31,
            processor_ports: [0; 4],
            processor_set_port: 0,
            clock_ports: [0; 2],
            strerror_buf: 0,
            strtok_save: 0,
            reachability_refs: HashMap::new(),
            network_online: None,
            progname_addr: 0,
            main_queue_specifics: HashMap::new(),
            cxx_class_typeinfo_vtable: 0,
            cxx_si_typeinfo_vtable: 0,
            cxx_vmi_typeinfo_vtable: 0,
            cxx_length_error_vtable: 0,
            attr_overrides: HashMap::new(),
            cf_runloop_addr: 0,
            cf_runloop_observers: Vec::new(),
            cf_runloop_blocks: Vec::new(),
            cf_runloop_generation: 0,
            cf_classes: Vec::new(),
            cf_instances: HashMap::new(),
            cf_string_type_id: 0,
        }
    }

    /// Force the networking state reachability reports
    /// (`None` restores the environment/default reading).
    /// The launcher calls this when networking is switched
    /// off so guests fail fast instead of retrying.
    pub fn set_network_online(&mut self, online: Option<bool>) {
        self.network_online = online;
    }

    /// Current networking state: the override when set,
    /// else `IOS_RUNTIME_NETWORK=off|0|offline` is off and
    /// anything else (including unset) is on.
    fn network_is_online(&self) -> bool {
        if let Some(online) = self.network_online {
            return online;
        }
        !matches!(
            std::env::var("IOS_RUNTIME_NETWORK").as_deref(),
            Ok("off") | Ok("0") | Ok("offline")
        )
    }

    /// SCNetworkReachability flags for a target locality,
    /// answered instantly from state: offline reports
    /// unreachable with no probing or waiting.
    fn reachability_flags(&self, local: bool) -> u32 {
        let target = if local {
            networking::ReachabilityTarget::Local
        } else {
            networking::ReachabilityTarget::Internet
        };
        networking::reachability_flags(self.network_is_online(), target)
    }

    /// Record image section/segment tables for the
    /// getsectiondata family.
    pub fn set_image_layout(
        &mut self,
        sections: HashMap<(u64, String, String), (u64, u64)>,
        segments: HashMap<(u64, String), (u64, u64, u64, u32, u32)>,
    ) {
        self.sections = sections;
        self.segments = segments;
    }

    /// Record the flat + per-image export maps dlsym reads.
    pub fn set_dl_maps(
        &mut self,
        flat: HashMap<String, u64>,
        by_image: HashMap<String, HashMap<String, u64>>,
    ) {
        self.dl_flat = flat;
        self.dl_by_image = by_image;
    }

    /// Address of a bridge-owned C++ vtable symbol. The
    /// same symbol must resolve to the same address at
    /// every bind site: typeinfo identity (and therefore
    /// `__dynamic_cast`) compares vtable pointers. The
    /// returned address is the vtable symbol address
    /// (offset-to-top slot); fixup addends (+16) produce
    /// the address point stored in objects/typeinfos.
    fn cxx_vtable(&mut self, core: &mut BridgeCore, kind: CxxVtableKind) -> u64 {
        let slot = match kind {
            CxxVtableKind::ClassTypeInfo => &mut self.cxx_class_typeinfo_vtable,
            CxxVtableKind::SiTypeInfo => &mut self.cxx_si_typeinfo_vtable,
            CxxVtableKind::VmiTypeInfo => &mut self.cxx_vmi_typeinfo_vtable,
            CxxVtableKind::LengthError => &mut self.cxx_length_error_vtable,
        };
        if *slot != 0 {
            return *slot;
        }
        let noop = core.stub_addr(
            objc_runtime::direct::kind::C_FN,
            libsys_fn::NOOP_ZERO as u64,
        );
        let what = core.stub_addr(
            objc_runtime::direct::kind::C_FN,
            libsys_fn::WHAT_FN as u64,
        );
        let addr = core.data_alloc(128, 8);
        for i in 0..8u64 {
            core.write_u64(addr + 16 + i * 8, noop);
        }
        if matches!(kind, CxxVtableKind::LengthError) {
            // std::exception vtable: complete dtor, deleting
            // dtor, what().
            core.write_u64(addr + 32, what);
        }
        *slot = addr;
        addr
    }

    /// Address points of the three Itanium typeinfo
    /// vtables, allocating them on first use.
    fn cxx_typeinfo_address_points(&mut self, core: &mut BridgeCore) -> (u64, u64, u64) {
        (
            self.cxx_vtable(core, CxxVtableKind::ClassTypeInfo) + 16,
            self.cxx_vtable(core, CxxVtableKind::SiTypeInfo) + 16,
            self.cxx_vtable(core, CxxVtableKind::VmiTypeInfo) + 16,
        )
    }

    fn next_rand(&mut self) -> u64 {
        // xorshift64*; /dev/urandom seeds the first call.
        if self.rng == 0x2545_f491_4f6c_dd1d {
            if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
                let mut buf = [0u8; 8];
                if f.read_exact(&mut buf).is_ok() {
                    self.rng = u64::from_le_bytes(buf) | 1;
                }
            }
        }
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn fill_random(&mut self, out: &mut [u8]) {
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            if f.read_exact(out).is_ok() {
                return;
            }
        }
        for chunk in out.chunks_mut(8) {
            let v = self.next_rand().to_le_bytes();
            chunk.copy_from_slice(&v[..chunk.len()]);
        }
    }

    /// One rand48 step over modelled state,
    /// returning the new 48-bit X.
    fn rand48_step(&mut self) -> u64 {
        self.rand48_x = self
            .rand48_a
            .wrapping_mul(self.rand48_x)
            .wrapping_add(self.rand48_c)
            & ((1u64 << 48) - 1);
        self.rand48_x
    }

    // --- heap ---

    fn heap_alloc(&mut self, core: &BridgeCore, size: u64, align: u64) -> u64 {
        let size = size.max(16);
        let align = align.max(16).next_power_of_two();
        // Zero the block before handing it out. Real malloc
        // does not guarantee this, but guest code in the
        // wild (OpenSwiftUI's Compute Subgraph constructor
        // leaves its parents vector word to the allocator)
        // relies on fresh-page zeroes; recycled dirty blocks
        // turn that into wild pointers. Zeroing is always
        // safe for correct programs.
        let zero = |addr: u64| {
            let zeros = [0u8; 4096];
            let mut done = 0u64;
            while done < size {
                let chunk = (size - done).min(4096) as usize;
                let _ = core.write_bytes(addr + done, &zeros[..chunk]);
                done += chunk as u64;
            }
        };
        // First fit over free blocks.
        let mut best: Option<usize> = None;
        for (i, &(addr, block_size)) in self.heap_free.iter().enumerate() {
            let aligned = addr.div_ceil(align) * align;
            let front = aligned - addr;
            if front + size <= block_size {
                best = Some(i);
                break;
            }
        }
        if let Some(i) = best {
            let (addr, block_size) = self.heap_free.remove(i);
            let aligned = addr.div_ceil(align) * align;
            let front = aligned - addr;
            let used_total = front + size;
            let tail = block_size - used_total;
            if front >= 32 {
                self.heap_free.push((addr, front));
                self.heap_used.insert(aligned, (size, aligned, size));
            } else {
                self.heap_used.insert(aligned, (size, addr, used_total));
            }
            if tail >= 32 {
                self.heap_free.push((aligned + size, tail));
            } else if tail > 0 {
                let entry = self.heap_used.get_mut(&aligned).unwrap();
                entry.2 += tail;
            }
            if (0xf10102f00..0xf10103000).contains(&aligned) || (aligned < 0xf10103000 && aligned + size > 0xf10102f00) {
                eprintln!("HEAPALLOC size={size:#x} align={align:#x} -> {aligned:#x} from_free=({addr:#x},{block_size:#x})");
            }
            zero(aligned);
            return aligned;
        }
        let offset = self.heap_next.div_ceil(align) * align;
        let total = offset + size;
        if total > 256 * 1024 * 1024 {
            return 0;
        }
        self.heap_next = total.div_ceil(16) * 16;
        let addr = core.heap_base + offset;
        self.heap_used.insert(addr, (size, addr, size));
        if (0xf10102f00..0xf10103000).contains(&addr) || (addr < 0xf10103000 && addr + size > 0xf10102f00) {
            eprintln!("HEAPALLOC-BUMP size={size:#x} align={align:#x} -> {addr:#x}");
        }
        zero(addr);
        addr
    }

    fn heap_free_block(&mut self, addr: u64) {
        if (0xf10102f00..0xf10103000).contains(&addr) {
            eprintln!("HEAPFREE addr={addr:#x} entry={:?}", self.heap_used.get(&addr));
        }
        if let Some((_, base, total)) = self.heap_used.remove(&addr) {
            self.heap_free.push((base, total));
            self.heap_free.sort();
            // Coalesce adjacent blocks.
            let mut merged: Vec<(u64, u64)> = Vec::with_capacity(self.heap_free.len());
            for (a, s) in self.heap_free.drain(..) {
                if let Some(last) = merged.last_mut() {
                    if last.0 + last.1 == a {
                        last.1 += s;
                        continue;
                    }
                }
                merged.push((a, s));
            }
            self.heap_free = merged;
        }
    }

    fn heap_size_of(&self, addr: u64) -> u64 {
        self.heap_used.get(&addr).map(|(size, _, _)| *size).unwrap_or(0)
    }

    // --- guest mmap / mprotect / munmap / msync ---
    //
    // Real host mappings, not heap blocks: protections are
    // honoured by the host, an exec span registers in the
    // guest RX range table (whole-mapping via `RealMapping`,
    // subranges via `rx_subranges`), and the core resolver /
    // writable / executable spans track the same transitions
    // so host-side reads and writes refuse a span the guest
    // made PROT_NONE or RX instead of faulting the host.
    // Honest limits: MAP_FIXED is refused (a fixed guest
    // address could clobber host mappings), W+X is refused
    // (MAP_JIT guests included), file mappings are a private
    // snapshot (MAP_SHARED writes do not write back), and
    // partial munmap is refused rather than faked.

    fn check_guest_prot(prot: u64) -> Result<u32, i32> {
        const KNOWN: u64 =
            (guest_memory::PROT_READ | guest_memory::PROT_WRITE | guest_memory::PROT_EXEC) as u64;
        if prot & !KNOWN != 0 {
            return Err(EINVAL);
        }
        let prot = prot as u32;
        if prot & guest_memory::PROT_WRITE != 0 && prot & guest_memory::PROT_EXEC != 0 {
            return Err(EACCES);
        }
        Ok(prot)
    }

    fn memory_errno(err: &guest_memory::MemoryError) -> i32 {
        use guest_memory::MemoryError;
        match err {
            MemoryError::WritableExecutable { .. } => EACCES,
            MemoryError::SystemCall { errno, .. } if *errno > 0 => *errno,
            MemoryError::NotMapped { .. } | MemoryError::OutOfBounds { .. } => ENOMEM,
            _ => EINVAL,
        }
    }

    /// Sync core spans for `[addr, addr + len)` to `prot`
    /// after a successful host protection change.
    fn sync_core_spans(core: &mut BridgeCore, addr: u64, len: u64, prot: u32) {
        if prot & guest_memory::PROT_READ != 0 {
            core.add_range(addr, addr, len);
        } else {
            core.remove_range_span(addr, len);
        }
        if prot & guest_memory::PROT_WRITE != 0 {
            core.add_writable_range(addr, len);
        } else {
            core.remove_writable_span(addr, len);
        }
        if prot & guest_memory::PROT_EXEC != 0 {
            core.add_executable_range(addr, len);
        } else {
            core.remove_executable_span(addr, len);
        }
    }

    fn guest_mmap(
        &mut self,
        core: &mut BridgeCore,
        len: u64,
        prot: u64,
        flags: u64,
        fd: i32,
        offset: i64,
    ) -> Result<u64, i32> {
        const MAP_SHARED: u64 = 0x0001;
        const MAP_PRIVATE: u64 = 0x0002;
        const MAP_FIXED: u64 = 0x0010;
        const MAP_ANON: u64 = 0x1000;
        // Darwin flag bits this bridge accepts and either
        // honours or safely ignores in a single process:
        // SHARED/PRIVATE, RENAMED, NORESERVE, RESERVED,
        // NOEXTEND, HASSEMAPHORE, NOCACHE, JIT (prot still
        // W^X-checked), ANON.
        const KNOWN_FLAGS: u64 = 0x1ff3;
        if len == 0 {
            return Err(EINVAL);
        }
        let prot = Self::check_guest_prot(prot)?;
        if flags & !KNOWN_FLAGS != 0 {
            return Err(EINVAL);
        }
        if flags & MAP_FIXED != 0 {
            return Err(EINVAL);
        }
        if flags & (MAP_SHARED | MAP_PRIVATE) == 0 {
            return Err(EINVAL);
        }
        let size = usize::try_from(len).map_err(|_| ENOMEM)?;
        let anon = flags & MAP_ANON != 0;
        let mapping = if anon {
            guest_memory::RealMapping::new_anonymous(size, prot)
                .map_err(|e| Self::memory_errno(&e))?
        } else {
            if offset < 0 {
                return Err(EINVAL);
            }
            // File snapshot: fill while RW, then protect to
            // the requested prot. Bytes past EOF stay zero,
            // as a file mapping's tail page does.
            let mut mapping = guest_memory::RealMapping::new_anonymous(
                size,
                guest_memory::PROT_READ | guest_memory::PROT_WRITE,
            )
            .map_err(|e| Self::memory_errno(&e))?;
            match self.fds.get(&fd) {
                Some(Fd::File(file)) => {
                    use std::os::unix::fs::FileExt;
                    let want = size.min(mapping.len());
                    let mut buf = vec![0u8; want];
                    match file.read_at(&mut buf, offset as u64) {
                        Ok(n) => mapping.as_mut_slice()[..n].copy_from_slice(&buf[..n]),
                        Err(e) => return Err(errno_of(&e)),
                    }
                }
                Some(_) => return Err(EINVAL),
                None => return Err(EBADF),
            }
            if prot != (guest_memory::PROT_READ | guest_memory::PROT_WRITE) {
                mapping.protect(prot).map_err(|e| Self::memory_errno(&e))?;
            }
            mapping
        };
        let addr = mapping.as_ptr() as u64;
        let mapped_len = mapping.len() as u64;
        Self::sync_core_spans(core, addr, mapped_len, prot);
        self.mappings.insert(
            addr,
            GuestMapping {
                mapping,
                rx_subranges: Vec::new(),
            },
        );
        Ok(addr)
    }

    /// Base of the live mapping containing `[addr, addr+len)`,
    /// if the whole span sits inside one mapping.
    fn mapping_containing(&self, addr: u64, len: u64) -> Option<u64> {
        let end = addr.checked_add(len)?;
        self.mappings.iter().find_map(|(&base, guest)| {
            let map_end = base.saturating_add(guest.mapping.len() as u64);
            (addr >= base && end <= map_end).then_some(base)
        })
    }

    fn guest_mprotect(
        &mut self,
        core: &mut BridgeCore,
        addr: u64,
        len: u64,
        prot: u64,
    ) -> Result<(), i32> {
        let prot = Self::check_guest_prot(prot)?;
        if len == 0 || addr % guest_memory::PAGE_SIZE != 0 {
            return Err(EINVAL);
        }
        let rounded = len
            .checked_add(guest_memory::PAGE_SIZE - 1)
            .map(|v| v / guest_memory::PAGE_SIZE * guest_memory::PAGE_SIZE)
            .ok_or(ENOMEM)?;
        let base = self.mapping_containing(addr, rounded).ok_or(ENOMEM)?;
        let guest = self.mappings.get_mut(&base).expect("containing mapping");
        let whole = addr == base && rounded == guest.mapping.len() as u64;
        // Forget registered exec subranges overlapping the
        // span before the host change: if the protect then
        // fails, coverage is lost, never stale.
        let span_end = addr + rounded;
        guest.rx_subranges.retain(|&(start, end)| {
            let overlaps = start < span_end && addr < end;
            if overlaps {
                guest_memory::rx_ranges::forget_rx_range(start as usize, end as usize);
            }
            !overlaps
        });
        if whole {
            guest
                .mapping
                .protect(prot)
                .map_err(|e| Self::memory_errno(&e))?;
        } else {
            guest
                .mapping
                .protect_range((addr - base) as usize, rounded as usize, prot)
                .map_err(|e| Self::memory_errno(&e))?;
            if prot & guest_memory::PROT_EXEC != 0 {
                // protect_range forgets the whole-mapping
                // registration (inexact after a subrange
                // change); register the exact exec subrange
                // so the JIT pattern stays covered.
                guest_memory::rx_ranges::register_rx_range(addr as usize, span_end as usize);
                guest.rx_subranges.push((addr, span_end));
            }
        }
        Self::sync_core_spans(core, addr, rounded, prot);
        Ok(())
    }

    fn guest_munmap(&mut self, core: &mut BridgeCore, addr: u64, len: u64) -> Result<(), i32> {
        if len == 0 || addr % guest_memory::PAGE_SIZE != 0 {
            return Err(EINVAL);
        }
        let rounded = len
            .checked_add(guest_memory::PAGE_SIZE - 1)
            .map(|v| v / guest_memory::PAGE_SIZE * guest_memory::PAGE_SIZE)
            .ok_or(EINVAL)?;
        let Some(guest) = self.mappings.get(&addr) else {
            // Unmapped (or interior) address: Darwin munmap
            // of an unmapped range succeeds; nothing is
            // registered to forget. A span starting inside a
            // live mapping is a partial unmap, refused below
            // via the containing check.
            if self.mapping_containing(addr, rounded).is_some() {
                return Err(EINVAL);
            }
            return Ok(());
        };
        if rounded != guest.mapping.len() as u64 {
            // Partial unmap would need mapping splitting;
            // refuse honestly instead of reporting success
            // while the pages stay mapped.
            return Err(EINVAL);
        }
        let guest = self.mappings.remove(&addr).expect("live mapping");
        for (start, end) in &guest.rx_subranges {
            guest_memory::rx_ranges::forget_rx_range(*start as usize, *end as usize);
        }
        let mapped_len = guest.mapping.len() as u64;
        core.remove_range_span(addr, mapped_len);
        core.remove_writable_span(addr, mapped_len);
        core.remove_executable_span(addr, mapped_len);
        // Drop forgets the whole-mapping RX registration
        // before the host munmap.
        drop(guest);
        Ok(())
    }

    fn guest_msync(&self, addr: u64, len: u64, flags: u64) -> Result<(), i32> {
        const MS_ASYNC: u64 = 0x0001;
        const MS_INVALIDATE: u64 = 0x0002;
        const MS_SYNC: u64 = 0x0010;
        if flags & !(MS_ASYNC | MS_INVALIDATE | MS_SYNC) != 0 {
            return Err(EINVAL);
        }
        if len == 0 || addr % guest_memory::PAGE_SIZE != 0 {
            return Err(EINVAL);
        }
        let rounded = len
            .checked_add(guest_memory::PAGE_SIZE - 1)
            .map(|v| v / guest_memory::PAGE_SIZE * guest_memory::PAGE_SIZE)
            .ok_or(ENOMEM)?;
        if self.mapping_containing(addr, rounded).is_none() {
            return Err(ENOMEM);
        }
        // Anonymous and private-snapshot mappings have no
        // file to flush to; a validated range is synced by
        // construction.
        Ok(())
    }

    pub(crate) fn errno_value(&mut self, core: &mut BridgeCore) -> i32 {
        let addr = self.errno_addr(core);
        core.read_bytes(addr, 4)
            .map(|b| i32::from_le_bytes(b.try_into().unwrap()))
            .unwrap_or(0)
    }

    pub(crate) fn clear_errno(&mut self, core: &mut BridgeCore) {
        self.set_errno(core, 0);
    }

    fn set_errno(&mut self, core: &mut BridgeCore, errno: i32) {
        if self.errno_cell == 0 {
            self.errno_cell = core.data_alloc(8, 8);
        }
        core.write_bytes(self.errno_cell, &errno.to_le_bytes()).ok();
    }

    fn errno_addr(&mut self, core: &mut BridgeCore) -> u64 {
        if self.errno_cell == 0 {
            self.errno_cell = core.data_alloc(8, 8);
        }
        self.errno_cell
    }

    // --- environment ---

    fn ensure_environ(&mut self, core: &mut BridgeCore) -> u64 {
        if self.environ_slot != 0 {
            return self.environ_slot;
        }
        let mut entries: Vec<(String, String)> =
            self.env.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        entries.sort();
        let array = core.data_alloc((entries.len() + 1) * 8, 8);
        for (i, (k, v)) in entries.iter().enumerate() {
            let text = format!("{k}={v}");
            let addr = core.data_alloc(text.len() + 1, 1);
            let mut bytes = text.as_bytes().to_vec();
            bytes.push(0);
            core.write_bytes(addr, &bytes).ok();
            core.write_u64(array + (i as u64) * 8, addr);
        }
        core.write_u64(array + (entries.len() as u64) * 8, 0);
        self.envp_addr = array;
        self.environ_slot = core.data_alloc(8, 8);
        core.write_u64(self.environ_slot, array);
        self.environ_slot
    }

    /// Host-side read of one guest environment variable:
    /// the value `getenv` would return, or `None` when
    /// unset.
    pub fn env_value(&self, name: &str) -> Option<&str> {
        self.env.get(name).map(String::as_str)
    }

    fn env_value_addr(&mut self, core: &mut BridgeCore, name: &str) -> u64 {
        match self.env.get(name) {
            Some(value) => {
                let value = value.clone();
                let addr = core.data_alloc(value.len() + 1, 1);
                let mut bytes = value.as_bytes().to_vec();
                bytes.push(0);
                core.write_bytes(addr, &bytes).ok();
                addr
            }
            None => 0,
        }
    }

    // --- paths ---

    fn sandbox(&mut self) -> PathBuf {
        if let Some(dir) = &self.sandbox_dir {
            return dir.clone();
        }
        let base = sandbox_base();
        let _ = std::fs::create_dir_all(&base);
        // App container skeleton, as installd creates it:
        // HOME/Documents, Library/Preferences, tmp.
        for sub in [
            "var/mobile/Containers/Data/Application/GuestApp/Documents",
            "var/mobile/Containers/Data/Application/GuestApp/Library/Preferences",
            "var/mobile/Containers/Data/Application/GuestApp/tmp",
            "tmp",
        ] {
            let _ = std::fs::create_dir_all(base.join(sub));
        }
        self.sandbox_dir = Some(base.clone());
        base
    }

    /// Map resolved guest components to a host path:
    /// `/usr/...` and `/System/...` read from the guest
    /// system image when one is mounted (the image root
    /// holds `usr/` and `System/`), everything else lands
    /// in the sandbox. Returns (host path, under_system).
    fn host_for_components(
        sandbox: &PathBuf,
        system_root: &Option<PathBuf>,
        components: &[String],
    ) -> (PathBuf, bool) {
        if let Some(root) = system_root {
            if matches!(
                components.first().map(String::as_str),
                Some("usr" | "System")
            ) {
                let mut host = root.clone();
                for part in components {
                    host.push(part);
                }
                return (host, true);
            }
        }
        let mut host = sandbox.clone();
        for part in components {
            host.push(part);
        }
        (host, false)
    }

    /// Physically resolve a guest path against the guest
    /// filesystem view (sandbox + system image) with the
    /// darwin-kernel namei walk: `.` and `..` check their
    /// prefix (missing -> ENOENT, file -> ENOTDIR) and
    /// `..` after a symlink resolves against the target's
    /// directory. `..` at the guest root stays at the
    /// root, so resolution never escapes the sandbox or
    /// the system image. Relative paths root at the guest
    /// root (the process cwd this bridge reports).
    /// Returns (host path, under_system) or a Darwin errno.
    /// Infallible path resolution for callers that create
    /// or read best-effort (unix sockets, media assets):
    /// the checked symlink-aware resolution when it
    /// succeeds, else the lexical host mapping.
    pub(crate) fn resolve_path(&mut self, guest: &str) -> (PathBuf, bool) {
        if let Ok(resolved) = self.resolve_path_checked(guest, true) {
            return resolved;
        }
        let sandbox = self.sandbox();
        let components: Vec<String> = guest
            .split('/')
            .filter(|c| !c.is_empty() && *c != ".")
            .map(str::to_string)
            .collect();
        Self::host_for_components(&sandbox, &self.system_root.clone(), &components)
    }

    pub(crate) fn resolve_path_checked(
        &mut self,
        guest: &str,
        follow_final: bool,
    ) -> Result<(PathBuf, bool), i32> {
        use darwin_kernel::round5::{resolve_path5, PathNode5, ResolveOptions5};
        if guest.is_empty() {
            return Err(ENOENT);
        }
        let sandbox = self.sandbox();
        let system_root = self.system_root.clone();
        let absolute = if guest.starts_with('/') {
            guest.to_string()
        } else {
            format!("/{guest}")
        };
        let lookup = |guest_path: &str| -> Option<PathNode5> {
            let components: Vec<String> = guest_path
                .split('/')
                .filter(|c| !c.is_empty())
                .map(str::to_string)
                .collect();
            let (host, _) = Self::host_for_components(&sandbox, &system_root, &components);
            let meta = std::fs::symlink_metadata(&host).ok()?;
            if meta.file_type().is_symlink() {
                let target = std::fs::read_link(&host).ok()?;
                // A host-absolute target inside a guest root
                // names that guest path; any other target is
                // guest path text as stored.
                let text = if let Ok(rel) = target.strip_prefix(&sandbox) {
                    format!("/{}", rel.to_string_lossy())
                } else if let Some(root) = &system_root {
                    match target.strip_prefix(root) {
                        Ok(rel) => format!("/{}", rel.to_string_lossy()),
                        Err(_) => target.to_string_lossy().to_string(),
                    }
                } else {
                    target.to_string_lossy().to_string()
                };
                Some(PathNode5::Symlink(text))
            } else if meta.is_dir() {
                Some(PathNode5::Directory)
            } else {
                Some(PathNode5::File)
            }
        };
        let options = if follow_final {
            ResolveOptions5::lookup()
        } else {
            ResolveOptions5::no_follow_final()
        };
        let resolved = resolve_path5(&absolute, options, &lookup).map_err(|err| match err {
            darwin_kernel::DarwinError::SystemCall { errno, .. } => errno,
            _ => EIO,
        })?;
        let components: Vec<String> = resolved
            .split('/')
            .filter(|c| !c.is_empty())
            .map(str::to_string)
            .collect();
        Ok(Self::host_for_components(
            &sandbox,
            &system_root,
            &components,
        ))
    }

    /// Guest path for a resolved host path (realpath):
    /// system paths strip the image root, sandbox paths
    /// strip the sandbox root, so the result names the
    /// same file in the guest view.
    fn guest_path_for(&self, host: &PathBuf, under_system: bool) -> String {
        if under_system {
            if let Some(root) = &self.system_root {
                if let Ok(rel) = host.strip_prefix(root) {
                    return format!("/{}", rel.to_string_lossy());
                }
            }
        }
        let sandbox = self.sandbox_dir.clone().unwrap_or_else(sandbox_base);
        if let Ok(rel) = host.strip_prefix(&sandbox) {
            let rel = rel.to_string_lossy();
            return if rel.is_empty() {
                "/".to_string()
            } else {
                format!("/{rel}")
            };
        }
        host.to_string_lossy().to_string()
    }

    // --- stdio files ---

    fn ensure_files(&mut self, core: &mut BridgeCore) {
        if self.stdout_file != 0 {
            return;
        }
        let make = |core: &mut BridgeCore, fd: i32| {
            let addr = core.data_alloc(64, 8);
            core.write_bytes(addr, &fd.to_le_bytes()).ok();
            core.write_u64(addr + 8, 0x4649_4c45); // "FILE"
            addr
        };
        self.stdout_file = make(core, 1);
        self.stderr_file = make(core, 2);
        self.stdin_file = make(core, 0);
        self.files.insert(self.stdout_file, 1);
        self.files.insert(self.stderr_file, 2);
        self.files.insert(self.stdin_file, 0);
        self.fds.insert(0, Fd::Stdin);
        self.fds.insert(1, Fd::Stdout);
        self.fds.insert(2, Fd::Stderr);
    }

    fn file_for_fd(&mut self, core: &mut BridgeCore, fd: i32) -> u64 {
        self.ensure_files(core);
        if let Some((&addr, _)) = self.files.iter().find(|(_, &f)| f == fd) {
            return addr;
        }
        let addr = core.data_alloc(64, 8);
        core.write_bytes(addr, &fd.to_le_bytes()).ok();
        core.write_u64(addr + 8, 0x4649_4c45);
        self.files.insert(addr, fd);
        addr
    }

    fn write_stdout(&mut self, log_lines: &mut Vec<String>, bytes: &[u8], stderr: bool) {
        let text = String::from_utf8_lossy(bytes);
        let partial = if stderr {
            &mut self.stderr_partial
        } else {
            &mut self.stdout_partial
        };
        partial.push_str(&text);
        while let Some(pos) = partial.find('\n') {
            let line: String = partial.drain(..=pos).collect();
            let line = line.trim_end_matches('\n').to_string();
            // GD01 guest diagnostic markers: tap-time guest
            // stderr only lands in log_lines (launch snapshot),
            // so mirror GD lines to logcat + startup trail.
            if line.starts_with("GD") {
                eprintln!("IosRuntime {line}");
                crate::startup_trail::append_line(&line);
            }
            log_lines.push(line);
        }
    }

    pub(crate) fn flush_partials(&mut self, log_lines: &mut Vec<String>) {
        if !self.stdout_partial.is_empty() {
            let line = std::mem::take(&mut self.stdout_partial);
            log_lines.push(line);
        }
        if !self.stderr_partial.is_empty() {
            let line = std::mem::take(&mut self.stderr_partial);
            log_lines.push(line);
        }
    }

    // --- fd IO ---

    fn fd_write(&mut self, log_lines: &mut Vec<String>, fd: i32, bytes: &[u8]) -> i64 {
        match self.fd_write_errno(log_lines, fd, bytes) {
            Ok(n) => n as i64,
            Err(_) => -1,
        }
    }

    /// `fd_write` with the errno kept: a pipe write with no
    /// readers left is EPIPE, not a plain failure.
    fn fd_write_errno(
        &mut self,
        log_lines: &mut Vec<String>,
        fd: i32,
        bytes: &[u8],
    ) -> Result<usize, i32> {
        if self.closed_fds.contains(&fd) {
            return Err(EBADF);
        }
        if let Some(Fd::Socket(sock)) = self.fds.get(&fd) {
            let sock = Rc::clone(sock);
            return sock.borrow_mut().send(bytes, 0);
        }
        match self.fds.get_mut(&fd) {
            Some(Fd::Stdout) => {
                self.write_stdout(log_lines, bytes, false);
                Ok(bytes.len())
            }
            Some(Fd::Stderr) => {
                self.write_stdout(log_lines, bytes, true);
                Ok(bytes.len())
            }
            Some(Fd::File(file)) => file.write(bytes).map_err(|e| errno_of(&e)),
            Some(Fd::PipeWrite(id)) => {
                let id = *id;
                match self.pipes.get_mut(&id) {
                    Some(pipe) => {
                        if pipe.readers == 0 && !bytes.is_empty() {
                            return Err(EPIPE);
                        }
                        pipe.buf.extend(bytes.iter().copied());
                        Ok(bytes.len())
                    }
                    None => Err(EBADF),
                }
            }
            _ => Err(EBADF),
        }
    }

    fn fd_read(&mut self, fd: i32, out: &mut [u8]) -> i64 {
        match self.fd_read_errno(fd, out) {
            Ok(n) => n as i64,
            Err(_) => -1,
        }
    }

    /// `fd_read` with the errno kept: an empty nonblocking
    /// pipe read with a writer still open is EAGAIN; with
    /// no writer left it is EOF, like a blocking read.
    fn fd_read_errno(&mut self, fd: i32, out: &mut [u8]) -> Result<usize, i32> {
        if self.closed_fds.contains(&fd) {
            return Err(EBADF);
        }
        if let Some(Fd::Socket(sock)) = self.fds.get(&fd) {
            let sock = Rc::clone(sock);
            return sock.borrow_mut().recv(out, 0).map(|(n, _)| n);
        }
        match self.fds.get_mut(&fd) {
            Some(Fd::Stdin) => Ok(0),
            Some(Fd::File(file)) => file.read(out).map_err(|e| errno_of(&e)),
            Some(Fd::PipeRead(id)) => {
                let id = *id;
                let nonblock =
                    self.fd_flags.get(&fd).map(|f| f.nonblock).unwrap_or(false);
                match self.pipes.get_mut(&id) {
                    Some(pipe) => {
                        if pipe.buf.is_empty() && !out.is_empty() {
                            if pipe.writers == 0 {
                                return Ok(0);
                            }
                            if nonblock {
                                return Err(EAGAIN);
                            }
                            return Ok(0);
                        }
                        let n = pipe.buf.len().min(out.len());
                        for slot in out.iter_mut().take(n) {
                            *slot = pipe.buf.pop_front().unwrap();
                        }
                        Ok(n)
                    }
                    None => Err(EBADF),
                }
            }
            _ => Err(EBADF),
        }
    }

    fn alloc_fd(&mut self, fd: Fd) -> i32 {
        // Skip numbers a dup2/dup3 claimed ahead of the
        // counter, so an allocation never overwrites a live
        // descriptor.
        while self.fds.contains_key(&self.next_fd) {
            self.next_fd += 1;
        }
        let id = self.next_fd;
        self.next_fd += 1;
        self.fds.insert(id, fd);
        id
    }

    /// Clone the kind behind `fd` for a dup-family call,
    /// counting the new holder of a pipe end. None when
    /// `fd` is not open or a file cannot be cloned.
    fn clone_fd_kind(&mut self, fd: i32) -> Option<Fd> {
        let cloned = match self.fds.get(&fd) {
            Some(Fd::File(file)) => file.try_clone().ok().map(Fd::File),
            Some(Fd::Dir(p)) => Some(Fd::Dir(p.clone())),
            Some(Fd::Stdout) => Some(Fd::Stdout),
            Some(Fd::Stderr) => Some(Fd::Stderr),
            Some(Fd::Stdin) => Some(Fd::Stdin),
            Some(Fd::PipeRead(id)) => Some(Fd::PipeRead(*id)),
            Some(Fd::PipeWrite(id)) => Some(Fd::PipeWrite(*id)),
            Some(Fd::Socket(sock)) => Some(Fd::Socket(Rc::clone(sock))),
            Some(Fd::Kqueue(kq)) => Some(Fd::Kqueue(Rc::clone(kq))),
            None => None,
        }?;
        self.retain_fd_kind(&cloned);
        Some(cloned)
    }

    fn retain_fd_kind(&mut self, kind: &Fd) {
        match kind {
            Fd::PipeRead(id) => {
                if let Some(pipe) = self.pipes.get_mut(id) {
                    pipe.readers += 1;
                }
            }
            Fd::PipeWrite(id) => {
                if let Some(pipe) = self.pipes.get_mut(id) {
                    pipe.writers += 1;
                }
            }
            _ => {}
        }
    }

    /// Drop descriptor `fd`'s hold: its pipe-end count and
    /// its flags. The caller removes the table entry.
    fn release_fd(&mut self, fd: i32) {
        if let Some(kind) = self.fds.get(&fd) {
            match kind {
                Fd::PipeRead(id) => {
                    let id = *id;
                    if let Some(pipe) = self.pipes.get_mut(&id) {
                        pipe.readers = pipe.readers.saturating_sub(1);
                    }
                }
                Fd::PipeWrite(id) => {
                    let id = *id;
                    if let Some(pipe) = self.pipes.get_mut(&id) {
                        pipe.writers = pipe.writers.saturating_sub(1);
                    }
                }
                _ => {}
            }
        }
        self.fd_flags.remove(&fd);
    }

    /// Install `kind` at `to`, closing whatever `to` held.
    /// Flags for the new descriptor come from `flags`; the
    /// caller composes them (dup clears the descriptor
    /// flags, dup3 takes them from its argument).
    fn install_fd(&mut self, to: i32, kind: Fd, flags: FdFlags) {
        self.release_fd(to);
        self.fds.insert(to, kind);
        self.fd_flags.insert(to, flags);
        self.closed_fds.remove(&to);
    }
}

const ENOENT: i32 = 2;
const EFAULT: i32 = 14;
const ENOTSUP: i32 = 45;
const ENAMETOOLONG: i32 = 63;
const EIO: i32 = 5;
const EBADF: i32 = 9;
const ENOMEM: i32 = 12;
const EACCES: i32 = 13;
const EEXIST: i32 = 17;
const ENOTDIR: i32 = 20;
const EISDIR: i32 = 21;
const EINVAL: i32 = 22;
const ENOTTY: i32 = 25;
const EROFS: i32 = 30;
const EPIPE: i32 = 32;
const EAGAIN: i32 = 35;
const ENOSYS: i32 = 78;
const ENOTEMPTY: i32 = 66;
const ELOOP: i32 = 62;
const ESPIPE: i32 = 29;
const ERANGE: i32 = 34;
const ENOATTR: i32 = 93;
const EOVERFLOW: i32 = 75;
const EPERM: i32 = 1;
const ESRCH: i32 = 3;
const ECHILD: i32 = 10;

fn read_cstr_lossy(core: &BridgeCore, addr: u64) -> String {
    if addr == 0 {
        return String::new();
    }
    core.read_cstr(addr).unwrap_or_default()
}

/// Read raw bytes up to `limit` or a NUL byte, whichever
/// comes first. Unlike `read_cstr_lossy` this never reads
/// past `limit` and never validates UTF-8: `strncmp`
/// callers pass non-terminated StringRef buffers (the
/// Swift demangler compares module names this way), and
/// reading past the limit into arena garbage made equal
/// strings compare unequal.
fn read_cstr_bytes(core: &BridgeCore, addr: u64, limit: usize) -> Vec<u8> {
    let mut out = Vec::new();
    if addr == 0 {
        return out;
    }
    while out.len() < limit {
        let want = (limit - out.len()).min(64);
        let chunk = match core.read_bytes(addr + out.len() as u64, want) {
            Ok(chunk) => chunk,
            Err(_) => break,
        };
        for &b in &chunk {
            if b == 0 {
                return out;
            }
            out.push(b);
        }
        if chunk.len() < want {
            break;
        }
    }
    out
}

/// strcmp/strncmp/strncasecmp over raw guest memory,
/// in place: no allocation, no UTF-8 requirement, bytes
/// compared unsigned (0xff sorts after 0x01). Stops at a
/// NUL, at `limit` bytes (strncmp buffers may be
/// non-terminated StringRefs, so never read past it), or
/// at the end of the mapped ranges: a null or unreadable
/// address reads as the empty string, and a string that
/// runs off its mapping compares as if NUL-terminated
/// there. No length cap beyond the mappings themselves,
/// which are finite. `fold_case` folds ASCII only, the
/// C-locale strncasecmp rule.
fn guest_strcmp(
    core: &BridgeCore,
    a: u64,
    b: u64,
    limit: usize,
    fold_case: bool,
) -> i64 {
    let fold = |c: u8| {
        if fold_case {
            c.to_ascii_lowercase()
        } else {
            c
        }
    };
    let (mut aa, mut bb, mut done) = (a, b, 0usize);
    loop {
        if done >= limit {
            return 0;
        }
        let sa: &[u8] = if aa == 0 {
            &[]
        } else {
            core.guest_span(aa).unwrap_or(&[])
        };
        let sb: &[u8] = if bb == 0 {
            &[]
        } else {
            core.guest_span(bb).unwrap_or(&[])
        };
        if sa.is_empty() || sb.is_empty() {
            // One side ended (NUL/unreadable/empty): the
            // other side's next byte decides, prefix rule.
            let ca = fold(sa.first().copied().unwrap_or(0));
            let cb = fold(sb.first().copied().unwrap_or(0));
            return ca as i64 - cb as i64;
        }
        let n = sa.len().min(sb.len()).min(limit - done);
        for i in 0..n {
            let (ca, cb) = (fold(sa[i]), fold(sb[i]));
            if ca != cb {
                return ca as i64 - cb as i64;
            }
            if ca == 0 {
                return 0;
            }
        }
        done += n;
        aa = aa.wrapping_add(n as u64);
        bb = bb.wrapping_add(n as u64);
    }
}

fn write_cstr(core: &mut BridgeCore, addr: u64, text: &str, max: usize) -> usize {
    let bytes = text.as_bytes();
    let n = bytes.len().min(max.saturating_sub(1));
    if max > 0 {
        core.write_bytes(addr, &bytes[..n]).ok();
        core.write_bytes(addr + n as u64, &[0]).ok();
    }
    bytes.len()
}

fn guest_byte(core: &BridgeCore, addr: u64) -> u8 {
    guest_bytes(core, addr, 1).first().copied().unwrap_or(0)
}

fn guest_bytes(core: &BridgeCore, addr: u64, len: usize) -> Vec<u8> {
    if addr == 0 || len == 0 {
        return Vec::new();
    }
    core.read_bytes(addr, len).unwrap_or_default()
}

fn put_bytes(core: &mut BridgeCore, addr: u64, bytes: &[u8]) {
    if addr != 0 && !bytes.is_empty() {
        core.write_bytes(addr, bytes).ok();
    }
}

/// One `strtok`/`strtok_r` step over raw guest bytes.
/// Delimiters are a byte set and the input is never
/// decoded as UTF-8: high-byte strings tokenize exactly
/// like ASCII ones (a lossy decode here crashed a guest
/// whose strings carried bytes >= 0x80). `input` 0 resumes
/// at `*save`; the delimiter ending a token is overwritten
/// with NUL in guest memory and `*save` advances past it.
/// Returns the token address, or 0 when no token remains
/// (`*save` then points at the terminating NUL, so later
/// calls keep returning 0).
fn strtok_step(core: &mut BridgeCore, input: u64, delims: &[u8], save: &mut u64) -> u64 {
    let mut pos = if input != 0 { input } else { *save };
    if pos == 0 {
        return 0;
    }
    // Skip leading delimiters.
    loop {
        let b = guest_byte(core, pos);
        if b == 0 {
            *save = pos;
            return 0;
        }
        if !delims.contains(&b) {
            break;
        }
        pos += 1;
    }
    let token = pos;
    loop {
        let b = guest_byte(core, pos);
        if b == 0 {
            *save = pos;
            return token;
        }
        if delims.contains(&b) {
            core.write_bytes(pos, &[0]).ok();
            *save = pos + 1;
            return token;
        }
        pos += 1;
    }
}

/// `strtok_r(str, delims, saveptr)` with the continuation
/// in guest memory at `saveptr`, so independent saveptrs
/// tokenize independent strings. A null saveptr is UB in
/// C; it returns 0 instead of writing through it.
fn strtok_r_impl(core: &mut BridgeCore, input: u64, delims_addr: u64, saveptr: u64) -> u64 {
    if saveptr == 0 {
        return 0;
    }
    let delims = read_cstr_bytes(core, delims_addr, 4096);
    let mut save = rd_u64(core, saveptr).unwrap_or(0);
    let token = strtok_step(core, input, &delims, &mut save);
    core.write_u64(saveptr, save);
    token
}

/// Is a reachability create target local/loopback? The
/// argument is a hostname (`CreateWithName`) or a Darwin
/// sockaddr (`CreateWithAddress`: sa_len, sa_family, then
/// port/address; AF_INET=2, AF_INET6=30). A sockaddr is
/// told from a hostname by its non-printable family byte.
/// 0.0.0.0 / :: is the default-route target, not local.
fn reachability_target_is_local(core: &BridgeCore, addr: u64) -> bool {
    if addr == 0 {
        return false;
    }
    let head = guest_bytes(core, addr, 28);
    if head.len() >= 2 && (head[1] == 2 || head[1] == 30) && head[0] >= 16 {
        if head[1] == 2 {
            // sockaddr_in: addr at bytes 4..8.
            return head.get(4) == Some(&127);
        }
        // sockaddr_in6: addr at bytes 8..24; ::1 is local.
        return head.len() >= 24
            && head[8..23].iter().all(|&b| b == 0)
            && head[23] == 1;
    }
    let name = read_cstr_bytes(core, addr, 256);
    name == b"localhost"
        || name.starts_with(b"127.")
        || name == b"::1"
}

fn rd_u64(core: &BridgeCore, addr: u64) -> Option<u64> {
    if addr == 0 {
        None
    } else {
        core.read_u64(addr).ok()
    }
}

fn rd_i64(core: &BridgeCore, addr: u64) -> Option<i64> {
    rd_u64(core, addr).map(|v| v as i64)
}

fn rd_u32(core: &BridgeCore, addr: u64) -> Option<u32> {
    if addr == 0 {
        return None;
    }
    let b = core.read_bytes(addr, 4).ok()?;
    let arr: [u8; 4] = b.try_into().ok()?;
    Some(u32::from_le_bytes(arr))
}

fn typeinfo_name(core: &BridgeCore, ti: u64) -> Option<String> {
    let name_ptr = rd_u64(core, ti.wrapping_add(8))?;
    if name_ptr == 0 {
        return None;
    }
    let name = core.read_cstr(name_ptr).ok()?;
    let name = name.strip_prefix('*').unwrap_or(&name).to_string();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

fn typeinfo_equal(core: &BridgeCore, a: u64, b: u64) -> bool {
    if a == b {
        return a != 0;
    }
    if a == 0 || b == 0 {
        return false;
    }
    match (typeinfo_name(core, a), typeinfo_name(core, b)) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TypeInfoKind {
    Plain,
    Si,
    Vmi,
}

fn typeinfo_kind(
    core: &BridgeCore,
    ti: u64,
    class_ap: u64,
    si_ap: u64,
    vmi_ap: u64,
) -> TypeInfoKind {
    let Some(vptr) = rd_u64(core, ti) else {
        return TypeInfoKind::Plain;
    };
    if vptr == si_ap {
        return TypeInfoKind::Si;
    }
    if vptr == vmi_ap {
        return TypeInfoKind::Vmi;
    }
    if vptr == class_ap {
        return TypeInfoKind::Plain;
    }
    if let Some(word) = rd_u64(core, ti.wrapping_add(16)) {
        let flags = (word & 0xffff_ffff) as u32;
        let count = (word >> 32) as u32;
        if flags <= 3
            && (1..=512).contains(&count)
            && rd_u64(core, ti.wrapping_add(24))
                .map(|b| b != 0)
                .unwrap_or(false)
        {
            return TypeInfoKind::Vmi;
        }
        if word != 0 && rd_u64(core, word).is_some() && typeinfo_name(core, word).is_some() {
            return TypeInfoKind::Si;
        }
    }
    TypeInfoKind::Plain
}

struct CastSearch {
    found: Vec<(i64, bool)>,
    visited_virtual: HashMap<u64, i64>,
    steps: usize,
}

#[allow(clippy::too_many_arguments)]
fn search_cast(
    core: &BridgeCore,
    ti: u64,
    offset: i64,
    public: bool,
    dynamic_vptr: u64,
    dst: u64,
    class_ap: u64,
    si_ap: u64,
    vmi_ap: u64,
    search: &mut CastSearch,
) {
    if search.steps >= 4096 {
        return;
    }
    search.steps += 1;
    if typeinfo_equal(core, ti, dst) {
        search.found.push((offset, public));
    }
    match typeinfo_kind(core, ti, class_ap, si_ap, vmi_ap) {
        TypeInfoKind::Plain => {}
        TypeInfoKind::Si => {
            if let Some(base) = rd_u64(core, ti.wrapping_add(16)) {
                if base != 0 {
                    search_cast(
                        core,
                        base,
                        offset,
                        public,
                        dynamic_vptr,
                        dst,
                        class_ap,
                        si_ap,
                        vmi_ap,
                        search,
                    );
                }
            }
        }
        TypeInfoKind::Vmi => {
            let count = rd_u32(core, ti.wrapping_add(20)).unwrap_or(0).min(512);
            for i in 0..count {
                let entry = ti.wrapping_add(24 + (i as u64) * 16);
                let Some(base) = rd_u64(core, entry) else {
                    continue;
                };
                if base == 0 {
                    continue;
                }
                let of = rd_i64(core, entry.wrapping_add(8)).unwrap_or(0);
                let flags = (of & 0xff) as u64;
                let is_virtual = flags & 1 != 0;
                let is_public = flags & 2 != 0;
                let raw_offset = of >> 8;
                let sub_offset = if is_virtual {
                    if let Some(&existing) = search.visited_virtual.get(&base) {
                        existing
                    } else {
                        let vbase = rd_i64(
                            core,
                            dynamic_vptr.wrapping_add(raw_offset as u64),
                        )
                        .unwrap_or(0);
                        search.visited_virtual.insert(base, vbase);
                        vbase
                    }
                } else {
                    offset.wrapping_add(raw_offset)
                };
                search_cast(
                    core,
                    base,
                    sub_offset,
                    public && is_public,
                    dynamic_vptr,
                    dst,
                    class_ap,
                    si_ap,
                    vmi_ap,
                    search,
                );
                if search.steps >= 4096 {
                    return;
                }
            }
        }
    }
}

/// Itanium `__dynamic_cast`: return the `dst_type`
/// subobject of the most-derived object containing
/// `static_ptr`, or 0 when the cast is invalid. The
/// dynamic type comes from the vtable RTTI, so a cast
/// issued during base-class construction (construction
/// vtable RTTI = the base type) correctly fails for a
/// derived destination.
fn dynamic_cast(
    core: &BridgeCore,
    static_ptr: u64,
    src_type: u64,
    dst_type: u64,
    _src2dst_offset: i64,
    class_ap: u64,
    si_ap: u64,
    vmi_ap: u64,
) -> u64 {
    if static_ptr == 0 || src_type == 0 || dst_type == 0 {
        return 0;
    }
    let Some(vptr) = rd_u64(core, static_ptr) else {
        return 0;
    };
    if vptr == 0 {
        return 0;
    }
    let offset_to_top = rd_i64(core, vptr.wrapping_sub(16)).unwrap_or(0);
    let dynamic_ptr = static_ptr.wrapping_add(offset_to_top as u64);
    let Some(dynamic_type) = rd_u64(core, vptr.wrapping_sub(8)) else {
        return 0;
    };
    if dynamic_type == 0 {
        return 0;
    }
    if typeinfo_equal(core, dynamic_type, dst_type) {
        return dynamic_ptr;
    }
    let dynamic_vptr = rd_u64(core, dynamic_ptr).unwrap_or(vptr);
    let mut search = CastSearch {
        found: Vec::new(),
        visited_virtual: HashMap::new(),
        steps: 0,
    };
    search_cast(
        core,
        dynamic_type,
        0,
        true,
        dynamic_vptr,
        dst_type,
        class_ap,
        si_ap,
        vmi_ap,
        &mut search,
    );
    let mut offsets: Vec<i64> = Vec::new();
    for (off, public) in search.found {
        if public && !offsets.contains(&off) {
            offsets.push(off);
        }
    }
    if offsets.len() == 1 {
        dynamic_ptr.wrapping_add(offsets[0] as u64)
    } else {
        0
    }
}

/// Data symbols the bridge owns (FILE* slots, dispatch
/// constants, address constants). Called from
/// resolve_hle_symbol before the bulk fallback.
pub fn data_symbol(core: &mut BridgeCore, state: &mut HleState, name: &str) -> Option<u64> {
    let libsys = &mut state.libsys;
    match name {
        "___stdoutp" => {
            libsys.ensure_files(core);
            let slot = core.data_alloc(8, 8);
            core.write_u64(slot, libsys.stdout_file);
            Some(slot)
        }
        "___stderrp" => {
            libsys.ensure_files(core);
            let slot = core.data_alloc(8, 8);
            core.write_u64(slot, libsys.stderr_file);
            Some(slot)
        }
        "___stdinp" => {
            libsys.ensure_files(core);
            let slot = core.data_alloc(8, 8);
            core.write_u64(slot, libsys.stdin_file);
            Some(slot)
        }
        "_environ" => Some(libsys.ensure_environ(core)),
        "__dispatch_data_empty" => {
            if libsys.dispatch_data_empty == 0 {
                let addr = core.data_alloc(32, 8);
                libsys.dispatch_data.insert(addr, Vec::new());
                libsys.dispatch_data_empty = addr;
            }
            Some(libsys.dispatch_data_empty)
        }
        "__dispatch_queue_attr_concurrent" => {
            let addr = core.data_alloc(8, 8);
            core.write_u64(addr, 1);
            Some(addr)
        }
        "__dispatch_data_destructor_free" => Some(core.stub_addr(
            objc_runtime::direct::kind::C_FN,
            libsys_fn::DISPATCH_DATA_DESTRUCTOR_FREE as u64,
        )),
        "__dispatch_data_destructor_munmap" => Some(core.stub_addr(
            objc_runtime::direct::kind::C_FN,
            libsys_fn::DISPATCH_DATA_DESTRUCTOR_MUNMAP as u64,
        )),
        "__dispatch_source_type_data_add"
        | "__dispatch_source_type_data_or"
        | "__dispatch_source_type_mach_recv"
        | "__dispatch_source_type_mach_send"
        | "__dispatch_source_type_proc"
        | "__dispatch_source_type_read"
        | "__dispatch_source_type_signal"
        | "__dispatch_source_type_timer"
        | "__dispatch_source_type_vnode"
        | "__dispatch_source_type_write"
        | "__dispatch_source_type_memorypressure" => {
            let addr = core.data_alloc(8, 8);
            let kind_name: &'static str = match name {
                "__dispatch_source_type_timer" => "timer",
                "__dispatch_source_type_read" => "read",
                "__dispatch_source_type_write" => "write",
                "__dispatch_source_type_signal" => "signal",
                "__dispatch_source_type_proc" => "proc",
                "__dispatch_source_type_vnode" => "vnode",
                "__dispatch_source_type_data_add" => "data_add",
                "__dispatch_source_type_data_or" => "data_or",
                "__dispatch_source_type_mach_recv" => "mach_recv",
                "__dispatch_source_type_mach_send" => "mach_send",
                _ => "memorypressure",
            };
            libsys.source_types.insert(addr, kind_name);
            Some(addr)
        }
        "_in6addr_any" => Some(core.data_slot(&[0u8; 16])),
        "_in6addr_loopback" => {
            let mut b = [0u8; 16];
            b[15] = 1;
            Some(core.data_slot(&b))
        }
        "_in6addr_linklocal_allnodes" => {
            let mut b = [0u8; 16];
            b[0] = 0xff;
            b[1] = 0x02;
            b[15] = 1;
            Some(core.data_slot(&b))
        }
        "_in6addr_linklocal_allrouters" => {
            let mut b = [0u8; 16];
            b[0] = 0xff;
            b[1] = 0x02;
            b[15] = 2;
            Some(core.data_slot(&b))
        }
        "_in6addr_nodelocal_allnodes" => {
            let mut b = [0u8; 16];
            b[0] = 0xff;
            b[1] = 0x01;
            b[15] = 1;
            Some(core.data_slot(&b))
        }
        "_kCMTimeZero" => Some(core.data_slot(&cmtime_bytes(0, 0, 1, 0))),
        "_kCMTimeInvalid" => Some(core.data_slot(&cmtime_bytes(0, 0, 0, 0))),
        "_kCMTimePositiveInfinity" => Some(core.data_slot(&cmtime_bytes(0, 0, 5, 0))),
        "_kCMTimeNegativeInfinity" => Some(core.data_slot(&cmtime_bytes(0, 0, 9, 0))),
        "_kCMTimeIndefinite" => Some(core.data_slot(&cmtime_bytes(0, 0, 17, 0))),
        "_kCMTimeRangeZero" => {
            let mut b = cmtime_bytes(0, 0, 1, 0).to_vec();
            b.extend_from_slice(&cmtime_bytes(0, 0, 1, 0));
            Some(core.data_slot(&b))
        }
        "_kCMTimeRangeInvalid" => Some(core.data_slot(&[0u8; 48])),
        "__swift_FORCE_LOAD_$_swiftFoundation" | "__swift_FORCE_LOAD_$_swiftContacts" => {
            Some(core.data_slot(&[1u8]))
        }
        "__mh_execute_header" => {
            if libsys.mach_header != 0 {
                Some(libsys.mach_header)
            } else {
                None
            }
        }
        "_mach_task_self_" => Some(core.data_slot(&1u64.to_le_bytes())),
        "_vm_page_size" => Some(core.data_slot(&16384u64.to_le_bytes())),
        "_timezone" => Some(core.data_slot(&0u64.to_le_bytes())),
        "_tzname" => {
            let utc = core.data_alloc(4, 1);
            write_cstr(core, utc, "UTC", 4);
            let array = core.data_alloc(16, 8);
            core.write_u64(array, utc);
            core.write_u64(array + 8, utc);
            Some(array)
        }
        "___progname" => {
            let name = if libsys.progname.is_empty() {
                "GuestApp".to_string()
            } else {
                libsys.progname.clone()
            };
            let cstr = core.data_alloc(name.len() + 1, 1);
            write_cstr(core, cstr, &name, name.len() + 1);
            let slot = core.data_alloc(8, 8);
            core.write_u64(slot, cstr);
            Some(slot)
        }
        "__DefaultRuneLocale" => Some(core.data_alloc(256, 8)),
        "___mb_cur_max" => Some(core.data_slot(&4u32.to_le_bytes())),
        "__ZTVN10__cxxabiv117__class_type_infoE" => {
            Some(libsys.cxx_vtable(core, CxxVtableKind::ClassTypeInfo))
        }
        "__ZTVN10__cxxabiv120__si_class_type_infoE" => {
            Some(libsys.cxx_vtable(core, CxxVtableKind::SiTypeInfo))
        }
        "__ZTVN10__cxxabiv121__vmi_class_type_infoE" => {
            Some(libsys.cxx_vtable(core, CxxVtableKind::VmiTypeInfo))
        }
        "__ZTVSt12length_error" => {
            Some(libsys.cxx_vtable(core, CxxVtableKind::LengthError))
        }
        "__ZTISt12length_error" | "__ZTISt20bad_array_new_length" => {
            Some(core.data_alloc(64, 8))
        }
        _ => None,
    }
}

fn cmtime_bytes(value: i64, timescale: i32, flags: u32, epoch: i64) -> [u8; 24] {
    let mut b = [0u8; 24];
    b[0..8].copy_from_slice(&value.to_le_bytes());
    b[8..12].copy_from_slice(&timescale.to_le_bytes());
    b[12..16].copy_from_slice(&flags.to_le_bytes());
    b[16..24].copy_from_slice(&epoch.to_le_bytes());
    b
}

impl LibSysState {
    /// Drain atexit handlers in LIFO order for the launch
    /// exit path.
    pub(crate) fn take_atexit(&mut self) -> Vec<(u64, u64)> {
        let mut handlers = std::mem::take(&mut self.atexit_handlers);
        handlers.reverse();
        handlers
    }
}

/// Guest export lookup by symbol name.
fn dl_export(cell: &HleCell, name: &str) -> Option<u64> {
    let state = cell.borrow();
    state
        .libsys
        .dl_flat
        .get(name)
        .copied()
        .or_else(|| state.libsys.dl_flat.get(&format!("_{name}")).copied())
}

/// Allocate a native _ContiguousArrayStorage buffer for
/// `count` elements of `metadata`: returns (buffer,
/// elementsPtr). Header: isa, refcount, count, capacity.
fn alloc_native_array(
    core: &mut BridgeCore,
    cell: &HleCell,
    count: u64,
    metadata: u64,
) -> (u64, u64) {
    // The storage metadata accessor can re-enter array
    // allocation through generic metadata completion; a
    // nested call falls back instead of recursing.
    thread_local! {
        static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }
    let depth = DEPTH.with(|d| d.get());
    if depth > 0 {
        return (0, 0);
    }
    DEPTH.with(|d| d.set(depth + 1));
    let result = alloc_native_array_inner(core, cell, count, metadata);
    DEPTH.with(|d| d.set(depth));
    result
}

fn alloc_native_array_inner(
    core: &mut BridgeCore,
    cell: &HleCell,
    count: u64,
    metadata: u64,
) -> (u64, u64) {
    // Allocate with the non-generic storage base metadata:
    // completing _ContiguousArrayStorage<Element> metadata
    // faults in the guest runtime's generic-argument state
    // check (null generic argument metadata). The base isa
    // keeps header/count/capacity semantics; element
    // destruction on deinit is skipped (leak only).
    eprintln!("ALLOCARR-ACCESSOR meta={metadata:#x}");
    let storage_meta = dl_export(cell, "_$ss28__ContiguousArrayStorageBaseCMa")
        .and_then(|addr| core.call_guest_fn(addr, &[], &[]).ok())
        .filter(|m| *m != 0)
        .or_else(|| {
            dl_export(cell, "_$ss18_emptyArrayStorages07__EmptybC0Cvg")
                .and_then(|addr| core.call_guest_fn(addr, &[], &[]).ok())
                .and_then(|empty| core.read_u64(empty).ok())
        })
        .unwrap_or(0);
    eprintln!("ALLOCARR-STORAGEMETA {storage_meta:#x}");
    let alloc_object = dl_export(cell, "_swift_allocObject").unwrap_or(0);
    if storage_meta == 0 || alloc_object == 0 || metadata == 0 {
        return (0, 0);
    }
    let vwt = core.read_u64(metadata - 8).unwrap_or(0);
    let stride = if vwt != 0 {
        core.read_u64(vwt + 0x48).unwrap_or(8).max(1)
    } else {
        8
    };
    // Placeholder stub metadata can carry a garbage stride;
    // refuse absurd allocations instead of spinning the
    // guest allocator.
    if stride > 4096 || count > 1_000_000 || count * stride > 64 * 1024 * 1024 {
        return (0, 0);
    }
    let size = 32 + count * stride;
    let buf = core
        .call_guest_fn(alloc_object, &[storage_meta, size, 15], &[])
        .unwrap_or(0);
    if buf == 0 {
        return (0, 0);
    }
    core.write_u64(buf + 16, count);
    core.write_u64(buf + 24, count);
    (buf, buf + 32)
}

/// Send a guest ObjC message to a guest object through its
/// class IMP table. Returns x0.
fn guest_send(
    core: &mut BridgeCore,
    obj: u64,
    selector: &str,
    int_args: &[u64],
) -> u64 {
    let Some(class) = core.object_class_name(obj) else {
        return 0;
    };
    let Some(found) = core.guest_imp(&class, selector, false) else {
        return 0;
    };
    let imp = found.imp;
    let sel = core.intern_selector(selector);
    let mut args = objc_runtime::bridge::MsgSendArgs {
        ints: [0; 6],
        floats: [0; 8],
        stack: [0; 32],
    };
    for (i, a) in int_args.iter().enumerate().take(6) {
        args.ints[i] = *a;
    }
    match core.call_guest_method(imp, obj, sel, &args, 0) {
        Ok(ret) => ret.x0,
        Err(_) => 0,
    }
}

/// The default processor-set port, allocated once
/// in the Mach namespace (receive + send right,
/// the host_processors shape); each handout takes
/// a fresh send reference. 0 is allocation failure.
fn default_processor_set_port(state: &mut LibSysState) -> u32 {
    if state.processor_set_port == 0 {
        if let Ok(name) = state.mach_ipc.allocate(1) {
            let _ = state.mach_ipc.insert_right(name, 0);
            state.processor_set_port = name;
        }
    }
    let name = state.processor_set_port;
    if name != 0 {
        let _ = state.mach_ipc.mod_refs(name, 0, 1);
    }
    name
}

/// Clock service port for clock id 0/1, allocated
/// once in the Mach namespace; every handout takes
/// a fresh send reference (the processor-set
/// rule). 0 is allocation failure.
fn clock_service_port(state: &mut LibSysState, id: usize) -> u32 {
    if state.clock_ports[id] == 0 {
        if let Ok(name) = state.mach_ipc.allocate(1) {
            let _ = state.mach_ipc.insert_right(name, 0);
            state.clock_ports[id] = name;
        }
    }
    let name = state.clock_ports[id];
    if name != 0 {
        let _ = state.mach_ipc.mod_refs(name, 0, 1);
    }
    name
}

/// Per-processor info words for the 4-cpu guest model
/// (hw.ncpu / HOST_BASIC_INFO), flavor 1 or 2 already
/// validated by the caller. `None` is a source failure
/// (unreadable /proc/stat, a missing cpuN line, short
/// fields): the caller answers KERN_FAILURE and writes
/// nothing, never invented zeros.
fn processor_info_words(flavor: u32) -> Option<Vec<u32>> {
    if flavor == 1 {
        // PROCESSOR_BASIC_INFO: cpu_type, cpu_subtype,
        // running, slot_num, is_master.
        let mut words = Vec::with_capacity(20);
        for slot in 0..4u32 {
            words.extend_from_slice(&[
                0x0100_000c, // CPU_TYPE_ARM64
                2,           // CPU_SUBTYPE_ARM64E
                1,           // running
                slot,
                u32::from(slot == 0),
            ]);
        }
        return Some(words);
    }
    // PROCESSOR_CPU_LOAD_INFO from /proc/stat cpuN
    // lines, folded as host_statistics folds the
    // aggregate line.
    let text = std::fs::read_to_string("/proc/stat").ok()?;
    let mut words = Vec::with_capacity(16);
    for cpu in 0..4 {
        let label = format!("cpu{cpu} ");
        let fields: Vec<u64> = text
            .lines()
            .find(|line| line.starts_with(&label))?
            .split_whitespace()
            .skip(1)
            .filter_map(|v| v.parse().ok())
            .collect();
        if fields.len() < 7 {
            return None;
        }
        words.extend_from_slice(&[
            (fields[0] + fields[1]) as u32,
            (fields[2] + fields[5] + fields[6]) as u32,
            (fields[3] + fields[4]) as u32,
            0, // XNU never increments NICE
        ]);
    }
    Some(words)
}

fn ret(gate: &mut DirectGate, value: u64) {
    gate.x[0] = value;
}

fn ret_i64(gate: &mut DirectGate, value: i64) {
    gate.x[0] = value as u64;
}

fn ret_f64(gate: &mut DirectGate, value: f64) {
    gate.v[0] = value.to_bits() as u128;
}

fn ret_f32(gate: &mut DirectGate, value: f32) {
    gate.v[0] = value.to_bits() as u128;
}

fn arg_f64(gate: &DirectGate, i: usize) -> f64 {
    f64::from_bits(gate.v[i] as u64)
}

fn arg_f32(gate: &DirectGate, i: usize) -> f32 {
    f32::from_bits(gate.v[i] as u32)
}

fn fail(core: &mut BridgeCore, state: &mut HleState, gate: &mut DirectGate, errno: i32) {
    state.libsys.set_errno(core, errno);
    gate.x[0] = u64::MAX;
}

fn exit_guest(
    state: &mut HleState,
    core: &BridgeCore,
    gate: &mut DirectGate,
    code: u64,
    skip_atexit: bool,
) {
    state.libsys.exit_code = Some(code);
    state.libsys.exit_skip_atexit = skip_atexit;
    gate.x[0] = code;
    if core.abort_lr != 0 {
        gate.lr = core.abort_lr;
    }
}

fn now_realtime() -> (i64, i64) {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => (d.as_secs() as i64, d.subsec_nanos() as i64),
        Err(_) => (0, 0),
    }
}

/// Host wall time in nanoseconds since the epoch, the
/// injected instant the guest-clock core computes against.
fn host_now_ns() -> i64 {
    let (sec, nsec) = now_realtime();
    sec.saturating_mul(1_000_000_000).saturating_add(nsec)
}

/// Guest wall time `(sec, nsec)`: host + the saved offset.
/// Every libSystem wall-clock read goes through here; the
/// monotonic family reads the mach clock instead and never
/// sees the offset.
fn guest_wall_now(state: &LibSysState) -> (i64, i64) {
    let (sec, nsec) = now_realtime();
    state.wall_clock.wall_now(sec, nsec)
}

fn fill_stat(core: &mut BridgeCore, addr: u64, meta: &std::fs::Metadata) {
    use std::os::unix::fs::MetadataExt;
    let mut b = [0u8; 144];
    b[0..4].copy_from_slice(&(meta.dev() as u32).to_le_bytes());
    b[4..6].copy_from_slice(&(meta.mode() as u16).to_le_bytes());
    b[6..8].copy_from_slice(&(meta.nlink() as u16).to_le_bytes());
    b[8..16].copy_from_slice(&meta.ino().to_le_bytes());
    b[16..20].copy_from_slice(&meta.uid().to_le_bytes());
    b[20..24].copy_from_slice(&meta.gid().to_le_bytes());
    b[24..28].copy_from_slice(&(meta.rdev() as u32).to_le_bytes());
    let times = [
        (meta.atime(), meta.atime_nsec()),
        (meta.mtime(), meta.mtime_nsec()),
        (meta.ctime(), meta.ctime_nsec()),
        (meta.mtime(), meta.mtime_nsec()),
    ];
    for (i, (sec, nsec)) in times.iter().enumerate() {
        let off = 32 + i * 16;
        b[off..off + 8].copy_from_slice(&sec.to_le_bytes());
        b[off + 8..off + 16].copy_from_slice(&nsec.to_le_bytes());
    }
    b[96..104].copy_from_slice(&(meta.len() as i64).to_le_bytes());
    b[104..112].copy_from_slice(&(meta.blocks() as i64).to_le_bytes());
    b[112..116].copy_from_slice(&4096i32.to_le_bytes());
    put_bytes(core, addr, &b);
}

fn errno_of(err: &std::io::Error) -> i32 {
    use std::io::ErrorKind;
    match err.kind() {
        ErrorKind::NotFound => ENOENT,
        ErrorKind::PermissionDenied => EACCES,
        ErrorKind::AlreadyExists => EEXIST,
        ErrorKind::InvalidInput => EINVAL,
        ErrorKind::NotADirectory => ENOTDIR,
        ErrorKind::IsADirectory => EISDIR,
        ErrorKind::DirectoryNotEmpty => ENOTEMPTY,
        _ => match err.raw_os_error() {
            // Host errnos that share Darwin's numbering for
            // the path-classification cases.
            Some(2) => ENOENT,
            Some(20) => ENOTDIR,
            Some(40) => ELOOP,
            _ => EIO,
        },
    }
}

/// Materialize the cached host CA bundle into the
/// sandbox and return its host path, rewriting only
/// when the cached copy differs. `None` when the host
/// has no readable CA source.
fn materialize_host_ca_bundle(state: &mut HleState) -> Option<PathBuf> {
    let pem = networking::host_ca_bundle_pem()?;
    let path = state.libsys.sandbox().join(".host-ca-bundle.pem");
    let fresh = std::fs::read_to_string(&path)
        .map(|cached| cached == pem.as_ref())
        .unwrap_or(false);
    if !fresh {
        std::fs::write(&path, pem.as_bytes()).ok()?;
    }
    Some(path)
}

/// Open a guest path. Returns the fd or a Darwin errno.
fn open_guest_path(
    state: &mut HleState,
    guest: &str,
    flags: u32,
) -> Result<i32, i32> {
    // O_NOFOLLOW (0x100) leaves a final symlink unfollowed
    // and fails ELOOP on it, as the kernel does.
    let nofollow = flags & 0x100 != 0;
    let (mut host, under_system) = state.libsys.resolve_path_checked(guest, !nofollow)?;
    if nofollow
        && std::fs::symlink_metadata(&host)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
    {
        return Err(ELOOP);
    }
    state.libsys.open_paths.push(guest.to_string());
    let access = flags & 0x3;
    let write_intent = access != 0 || flags & 0x400 != 0 || flags & 0x200 != 0;
    if under_system && write_intent {
        return Err(EROFS);
    }
    let want_dir = flags & 0x100000 != 0;
    let meta = std::fs::metadata(&host);
    if want_dir || matches!(&meta, Ok(m) if m.is_dir()) {
        match meta {
            Ok(m) if m.is_dir() => {
                if write_intent {
                    return Err(EISDIR);
                }
                return Ok(state.libsys.alloc_fd(Fd::Dir(host)));
            }
            Ok(_) => return Err(ENOTDIR),
            Err(e) => return Err(errno_of(&e)),
        }
    }
    // A read of a missing cert.pem falls back to the
    // host CA bundle: OpenSSL-style stacks bundled in
    // guest apps open /etc/ssl/cert.pem (or an app-local
    // copy) and would otherwise verify against nothing.
    // An existing guest/system cert.pem always wins, and
    // writes never redirect. stat/access on the missing
    // path still report ENOENT; only the open succeeds.
    if access == 0
        && flags & (0x200 | 0x400) == 0
        && !host.exists()
        && guest.rsplit('/').next() == Some("cert.pem")
    {
        if let Some(bundle) = materialize_host_ca_bundle(state) {
            host = bundle;
        }
    }
    let mut opts = std::fs::OpenOptions::new();
    match access {
        1 => {
            opts.write(true);
        }
        2 => {
            opts.read(true).write(true);
        }
        _ => {
            opts.read(true);
        }
    }
    if flags & 0x200 != 0 {
        if flags & 0x800 != 0 {
            opts.create_new(true);
        } else {
            opts.create(true);
        }
    }
    if flags & 0x400 != 0 {
        opts.truncate(true);
    }
    if flags & 0x8 != 0 {
        opts.append(true);
    }
    match opts.open(&host) {
        Ok(file) => Ok(state.libsys.alloc_fd(Fd::File(file))),
        Err(e) => Err(errno_of(&e)),
    }
}

/// Guest path for a `*at` call: an absolute path or an
/// `AT_FDCWD` relative path is used as given (relative
/// paths root at the guest root, the cwd this bridge
/// reports); any other dirfd must be an open directory
/// (`EBADF` unknown, `ENOTDIR` not a directory) and the
/// path joins onto that directory's guest path. The join
/// is lexical only: the caller still runs the result
/// through the symlink-aware `resolve_path_checked` (or
/// `open_guest_path`), so intermediate symlinks, `.`/`..`
/// prefixes, and sandbox containment get the same namei
/// walk as the non-`*at` calls.
fn at_guest_path(state: &HleState, dirfd: i32, path: &str) -> Result<String, i32> {
    use darwin_kernel::files::AT_FDCWD;
    if path.is_empty() {
        return Err(ENOENT);
    }
    if path.starts_with('/') || dirfd == AT_FDCWD {
        return Ok(path.to_string());
    }
    match state.libsys.fds.get(&dirfd) {
        None => Err(EBADF),
        Some(Fd::Dir(base)) => {
            let guest = state.libsys.guest_path_for(base, true);
            if guest == "/" {
                Ok(format!("/{path}"))
            } else {
                Ok(format!("{guest}/{path}"))
            }
        }
        Some(_) => Err(ENOTDIR),
    }
}

/// A final `.` or `..` component, which `unlinkat` and
/// `renameat` reject with EINVAL instead of removing or
/// moving the directory it names.
fn final_dot_component(path: &str) -> bool {
    matches!(path.trim_end_matches('/').rsplit('/').next(), Some("." | ".."))
}

/// The BSD `*at` family (openat 463, renameat 465,
/// faccessat 466, fchmodat 467, fchownat 468, fstatat
/// 469, linkat 471, unlinkat 472, readlinkat 473,
/// symlinkat 474, mkdirat 475) over the same host
/// filesystem view as the non-`*at` handlers: dirfds are
/// `Fd::Dir` descriptors, resolution is the symlink-aware
/// `resolve_path_checked`, and the system image stays
/// read-only (EROFS on writes). Flag words take the
/// Darwin `AT_*` values from darwin-kernel; an unknown
/// flag bit is EINVAL, never ignored. Returns the call's
/// result (fd, byte count, or 0) or a Darwin errno.
fn at_family_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    index: u32,
    x: &[u64],
) -> Result<i64, i32> {
    use darwin_kernel::files::{
        AT_EACCESS, AT_REMOVEDIR, AT_SYMLINK_FOLLOW, AT_SYMLINK_NOFOLLOW,
    };
    use libsys_fn as f;
    let check_flags = |flag: i32, allowed: i32| -> Result<(), i32> {
        if flag & !allowed != 0 {
            Err(EINVAL)
        } else {
            Ok(())
        }
    };
    match index {
        // openat(dirfd, path, flags, mode): mode only
        // matters with O_CREAT and this bridge has no umask
        // model, exactly as `open` treats it.
        f::OPENAT => {
            let path = read_cstr_lossy(core, x[1]);
            let guest = at_guest_path(state, x[0] as i32, &path)?;
            let fd = open_guest_path(state, &guest, x[2] as u32)?;
            let flags = x[2] as i32;
            state.libsys.fd_flags.insert(
                fd,
                FdFlags {
                    cloexec: flags & O_CLOEXEC != 0,
                    clofork: flags & O_CLOFORK != 0,
                    nonblock: flags & O_NONBLOCK != 0,
                },
            );
            Ok(fd as i64)
        }
        // renameat(fromdirfd, from, todirfd, to)
        f::RENAMEAT => {
            let from = read_cstr_lossy(core, x[1]);
            let to = read_cstr_lossy(core, x[3]);
            if final_dot_component(&from) || final_dot_component(&to) {
                return Err(EINVAL);
            }
            let from = at_guest_path(state, x[0] as i32, &from)?;
            let to = at_guest_path(state, x[2] as i32, &to)?;
            let (host_from, sys_from) =
                state.libsys.resolve_path_checked(&from, false)?;
            let (host_to, sys_to) = state.libsys.resolve_path_checked(&to, false)?;
            if sys_from || sys_to {
                return Err(EROFS);
            }
            std::fs::rename(&host_from, &host_to)
                .map(|()| 0)
                .map_err(|e| errno_of(&e))
        }
        // faccessat(dirfd, path, mode, flag): AT_EACCESS is
        // accepted; the guest's real and effective ids
        // coincide, so it changes nothing. Existence and
        // the read-only system image decide, as in access.
        f::FACCESSAT => {
            let flag = x[3] as i32;
            check_flags(flag, AT_EACCESS | AT_SYMLINK_NOFOLLOW)?;
            let path = read_cstr_lossy(core, x[1]);
            let guest = at_guest_path(state, x[0] as i32, &path)?;
            let follow = flag & AT_SYMLINK_NOFOLLOW == 0;
            let (host, under_system) =
                state.libsys.resolve_path_checked(&guest, follow)?;
            let meta = if follow {
                std::fs::metadata(&host)
            } else {
                std::fs::symlink_metadata(&host)
            };
            meta.map_err(|e| errno_of(&e))?;
            if under_system && x[2] & 2 != 0 {
                return Err(EROFS);
            }
            Ok(0)
        }
        // fchmodat(dirfd, path, mode, flag): with
        // AT_SYMLINK_NOFOLLOW on a symlink itself there is
        // no host lchmod to call, so that one shape is
        // ENOTSUP instead of chmodding the target.
        f::FCHMODAT => {
            let flag = x[3] as i32;
            check_flags(flag, AT_SYMLINK_NOFOLLOW)?;
            let path = read_cstr_lossy(core, x[1]);
            let guest = at_guest_path(state, x[0] as i32, &path)?;
            let follow = flag & AT_SYMLINK_NOFOLLOW == 0;
            let (host, under_system) =
                state.libsys.resolve_path_checked(&guest, follow)?;
            if under_system {
                return Err(EROFS);
            }
            if !follow
                && std::fs::symlink_metadata(&host)
                    .map(|m| m.file_type().is_symlink())
                    .unwrap_or(false)
            {
                return Err(ENOTSUP);
            }
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(
                &host,
                std::fs::Permissions::from_mode(x[2] as u32 & 0o7777),
            )
            .map(|()| 0)
            .map_err(|e| errno_of(&e))
        }
        // fchownat(dirfd, path, uid, gid, flag): ownership
        // lives in the same override store setattrlist
        // uses (the host cannot hold guest owners); -1
        // leaves that id unchanged.
        f::FCHOWNAT => {
            let flag = x[4] as i32;
            check_flags(flag, AT_SYMLINK_NOFOLLOW)?;
            let path = read_cstr_lossy(core, x[1]);
            let guest = at_guest_path(state, x[0] as i32, &path)?;
            let follow = flag & AT_SYMLINK_NOFOLLOW == 0;
            let (host, under_system) =
                state.libsys.resolve_path_checked(&guest, follow)?;
            if under_system {
                return Err(EROFS);
            }
            let meta = if follow {
                std::fs::metadata(&host)
            } else {
                std::fs::symlink_metadata(&host)
            }
            .map_err(|e| errno_of(&e))?;
            use std::os::unix::fs::MetadataExt;
            let key = (meta.dev(), meta.ino());
            let (uid, gid, flags) = state
                .libsys
                .attr_overrides
                .get(&key)
                .copied()
                .unwrap_or((501, 20, 0));
            let uid = if x[2] as i32 == -1 { uid } else { x[2] as u32 };
            let gid = if x[3] as i32 == -1 { gid } else { x[3] as u32 };
            state.libsys.attr_overrides.insert(key, (uid, gid, flags));
            Ok(0)
        }
        // fstatat(dirfd, path, buf, flag)
        f::FSTATAT => {
            let flag = x[3] as i32;
            check_flags(flag, AT_SYMLINK_NOFOLLOW)?;
            let path = read_cstr_lossy(core, x[1]);
            let guest = at_guest_path(state, x[0] as i32, &path)?;
            let follow = flag & AT_SYMLINK_NOFOLLOW == 0;
            let (host, _) = state.libsys.resolve_path_checked(&guest, follow)?;
            let meta = if follow {
                std::fs::metadata(&host)
            } else {
                std::fs::symlink_metadata(&host)
            }
            .map_err(|e| errno_of(&e))?;
            fill_stat(core, x[2], &meta);
            Ok(0)
        }
        // linkat(fromdirfd, from, todirfd, to, flag):
        // AT_SYMLINK_FOLLOW links the target instead of
        // the symlink itself.
        f::LINKAT => {
            let flag = x[4] as i32;
            check_flags(flag, AT_SYMLINK_FOLLOW)?;
            let from = read_cstr_lossy(core, x[1]);
            let to = read_cstr_lossy(core, x[3]);
            let from = at_guest_path(state, x[0] as i32, &from)?;
            let to = at_guest_path(state, x[2] as i32, &to)?;
            let (host_from, _) = state
                .libsys
                .resolve_path_checked(&from, flag & AT_SYMLINK_FOLLOW != 0)?;
            let (host_to, under_system) =
                state.libsys.resolve_path_checked(&to, false)?;
            if under_system {
                return Err(EROFS);
            }
            std::fs::hard_link(&host_from, &host_to)
                .map(|()| 0)
                .map_err(|e| errno_of(&e))
        }
        // unlinkat(dirfd, path, flag): AT_REMOVEDIR makes
        // it rmdir; without it a directory is refused by
        // remove_file, as unlink refuses one.
        f::UNLINKAT => {
            let flag = x[2] as i32;
            check_flags(flag, AT_REMOVEDIR)?;
            let path = read_cstr_lossy(core, x[1]);
            if final_dot_component(&path) {
                return Err(EINVAL);
            }
            let guest = at_guest_path(state, x[0] as i32, &path)?;
            let (host, under_system) =
                state.libsys.resolve_path_checked(&guest, false)?;
            if under_system {
                return Err(EROFS);
            }
            let removed = if flag & AT_REMOVEDIR != 0 {
                std::fs::remove_dir(&host)
            } else {
                std::fs::remove_file(&host)
            };
            removed.map(|()| 0).map_err(|e| errno_of(&e))
        }
        // readlinkat(dirfd, path, buf, bufsize)
        f::READLINKAT => {
            if x[3] == 0 {
                return Err(EINVAL);
            }
            let path = read_cstr_lossy(core, x[1]);
            let guest = at_guest_path(state, x[0] as i32, &path)?;
            let (host, _) = state.libsys.resolve_path_checked(&guest, false)?;
            let target = std::fs::read_link(&host).map_err(|e| errno_of(&e))?;
            let text = target.to_string_lossy().to_string();
            let n = text.len().min(x[3] as usize);
            put_bytes(core, x[2], &text.as_bytes()[..n]);
            Ok(n as i64)
        }
        // symlinkat(target, dirfd, path): the target text
        // is stored as given, never resolved.
        f::SYMLINKAT => {
            let target = read_cstr_lossy(core, x[0]);
            if target.is_empty() {
                return Err(ENOENT);
            }
            let path = read_cstr_lossy(core, x[2]);
            let guest = at_guest_path(state, x[1] as i32, &path)?;
            let (host, under_system) =
                state.libsys.resolve_path_checked(&guest, false)?;
            if under_system {
                return Err(EROFS);
            }
            std::os::unix::fs::symlink(&target, &host)
                .map(|()| 0)
                .map_err(|e| errno_of(&e))
        }
        // mkdirat(dirfd, path, mode): mode is ignored, as
        // in the mkdir handler (no umask model).
        f::MKDIRAT => {
            let path = read_cstr_lossy(core, x[1]);
            let guest = at_guest_path(state, x[0] as i32, &path)?;
            let (host, under_system) =
                state.libsys.resolve_path_checked(&guest, false)?;
            if under_system {
                return Err(EROFS);
            }
            std::fs::create_dir(&host)
                .map(|()| 0)
                .map_err(|e| errno_of(&e))
        }
        _ => Err(ENOSYS),
    }
}

/// Darwin xattr option bits (`sys/xattr.h`).
const XATTR_NOFOLLOW: i32 = 0x0001;
const XATTR_CREATE: i32 = 0x0002;
const XATTR_REPLACE: i32 = 0x0004;
const XATTR_NOSECURITY: i32 = 0x0008;
const XATTR_NODEFAULT: i32 = 0x0010;
const XATTR_SHOWCOMPRESSION: i32 = 0x0020;
/// Darwin `XATTR_MAXNAMELEN` (`sys/xattr.h`).
const XATTR_MAXNAMELEN: usize = 127;

/// Map a host (Linux/Android) xattr errno to Darwin's
/// numbering (`sys/errno.h`): the missing-attribute case
/// is ENOATTR (93), not the host ENODATA (61), and
/// ENOTSUP/ENAMETOOLONG/ELOOP/EDQUOT all differ. Values
/// the two systems share pass through.
fn xattr_errno(raw: i32) -> i32 {
    match raw {
        61 => ENOATTR,      // host ENODATA
        95 => ENOTSUP,      // host EOPNOTSUPP
        36 => ENAMETOOLONG, // host ENAMETOOLONG
        40 => ELOOP,        // host ELOOP
        122 => 69,          // host EDQUOT -> Darwin EDQUOT
        other => other,
    }
}

fn host_xattr_errno() -> i32 {
    xattr_errno(
        std::io::Error::last_os_error()
            .raw_os_error()
            .unwrap_or(EIO),
    )
}

/// Where an xattr call lands on the host: a resolved path
/// (followed or not, per XATTR_NOFOLLOW) or an open host
/// descriptor from the fd table.
enum XattrTarget {
    Path(std::ffi::CString, bool),
    Fd(i32),
}

impl XattrTarget {
    fn get(&self, name: &std::ffi::CStr) -> Result<Vec<u8>, i32> {
        // Probe the length first, then read the whole
        // value: the guest buffer rules (size 0 reports
        // the length, a short buffer is ERANGE) are
        // applied by the caller against the real value.
        let len = unsafe {
            match self {
                XattrTarget::Path(path, true) => {
                    libc::getxattr(path.as_ptr(), name.as_ptr(), std::ptr::null_mut(), 0)
                }
                XattrTarget::Path(path, false) => {
                    libc::lgetxattr(path.as_ptr(), name.as_ptr(), std::ptr::null_mut(), 0)
                }
                XattrTarget::Fd(fd) => libc::fgetxattr(*fd, name.as_ptr(), std::ptr::null_mut(), 0),
            }
        };
        if len < 0 {
            return Err(host_xattr_errno());
        }
        let mut buf = vec![0u8; len as usize];
        if len == 0 {
            return Ok(buf);
        }
        let read = unsafe {
            match self {
                XattrTarget::Path(path, true) => libc::getxattr(
                    path.as_ptr(),
                    name.as_ptr(),
                    buf.as_mut_ptr() as *mut libc::c_void,
                    buf.len(),
                ),
                XattrTarget::Path(path, false) => libc::lgetxattr(
                    path.as_ptr(),
                    name.as_ptr(),
                    buf.as_mut_ptr() as *mut libc::c_void,
                    buf.len(),
                ),
                XattrTarget::Fd(fd) => libc::fgetxattr(
                    *fd,
                    name.as_ptr(),
                    buf.as_mut_ptr() as *mut libc::c_void,
                    buf.len(),
                ),
            }
        };
        if read < 0 {
            return Err(host_xattr_errno());
        }
        buf.truncate(read as usize);
        Ok(buf)
    }

    fn set(&self, name: &std::ffi::CStr, value: &[u8], flags: i32) -> Result<(), i32> {
        let ptr = if value.is_empty() {
            std::ptr::null()
        } else {
            value.as_ptr() as *const libc::c_void
        };
        let rc = unsafe {
            match self {
                XattrTarget::Path(path, true) => {
                    libc::setxattr(path.as_ptr(), name.as_ptr(), ptr, value.len(), flags)
                }
                XattrTarget::Path(path, false) => {
                    libc::lsetxattr(path.as_ptr(), name.as_ptr(), ptr, value.len(), flags)
                }
                XattrTarget::Fd(fd) => libc::fsetxattr(*fd, name.as_ptr(), ptr, value.len(), flags),
            }
        };
        if rc < 0 {
            Err(host_xattr_errno())
        } else {
            Ok(())
        }
    }

    fn remove(&self, name: &std::ffi::CStr) -> Result<(), i32> {
        let rc = unsafe {
            match self {
                XattrTarget::Path(path, true) => libc::removexattr(path.as_ptr(), name.as_ptr()),
                XattrTarget::Path(path, false) => libc::lremovexattr(path.as_ptr(), name.as_ptr()),
                XattrTarget::Fd(fd) => libc::fremovexattr(*fd, name.as_ptr()),
            }
        };
        if rc < 0 {
            Err(host_xattr_errno())
        } else {
            Ok(())
        }
    }

    fn list(&self) -> Result<Vec<String>, i32> {
        let len = unsafe {
            match self {
                XattrTarget::Path(path, true) => {
                    libc::listxattr(path.as_ptr(), std::ptr::null_mut(), 0)
                }
                XattrTarget::Path(path, false) => {
                    libc::llistxattr(path.as_ptr(), std::ptr::null_mut(), 0)
                }
                XattrTarget::Fd(fd) => libc::flistxattr(*fd, std::ptr::null_mut(), 0),
            }
        };
        if len < 0 {
            return Err(host_xattr_errno());
        }
        let mut buf = vec![0u8; len as usize];
        if len > 0 {
            let read = unsafe {
                match self {
                    XattrTarget::Path(path, true) => libc::listxattr(
                        path.as_ptr(),
                        buf.as_mut_ptr() as *mut libc::c_char,
                        buf.len(),
                    ),
                    XattrTarget::Path(path, false) => libc::llistxattr(
                        path.as_ptr(),
                        buf.as_mut_ptr() as *mut libc::c_char,
                        buf.len(),
                    ),
                    XattrTarget::Fd(fd) => {
                        libc::flistxattr(*fd, buf.as_mut_ptr() as *mut libc::c_char, buf.len())
                    }
                }
            };
            if read < 0 {
                return Err(host_xattr_errno());
            }
            buf.truncate(read as usize);
        }
        // Only the guest namespace is visible: host names
        // outside `user.` (security labels and the like)
        // are not Darwin attributes and never listed.
        let mut names: Vec<String> = buf
            .split(|b| *b == 0)
            .filter(|n| !n.is_empty())
            .filter_map(|n| std::str::from_utf8(n).ok())
            .filter_map(|n| n.strip_prefix("user.").map(str::to_string))
            .collect();
        names.sort();
        Ok(names)
    }
}

/// The extended-attribute family (234-241) over real host
/// xattrs. Darwin names live in the host `user.` namespace
/// (`com.apple.FinderInfo` is stored as
/// `user.com.apple.FinderInfo`), so values persist with
/// the sandbox file and path/fd forms see the same store,
/// the round4 per-path store's semantics on real files.
/// Signatures are `sys/xattr.h`'s: get/set take
/// (target, name, value, size, position, options),
/// remove (target, name, options), list (target, buffer,
/// size, options).
///
/// Darwin edges kept: a missing attribute is ENOATTR
/// (93); size 0 on get/list reports the length needed
/// and writes nothing; a nonzero buffer shorter than the
/// value or name list is ERANGE (34); XATTR_CREATE on an
/// existing attribute is EEXIST, XATTR_REPLACE on a
/// missing one ENOATTR, both bits together or an unknown
/// option bit EINVAL; an empty name is EINVAL and a name
/// past XATTR_MAXNAMELEN ENAMETOOLONG; writes under the
/// system image are EROFS. Honest limits: a nonzero
/// `position` is EINVAL (it addresses only the resource
/// fork, which is not modelled), XATTR_NOSECURITY /
/// NODEFAULT / SHOWCOMPRESSION are accepted and ignored
/// (no security, default, or compression attributes are
/// modelled), a NOFOLLOW write on a symlink itself
/// answers the host's EPERM (Linux forbids `user.`
/// attributes on symlinks), and a known non-file fd
/// (pipe, socket, stdio, kqueue) is ENOTSUP while an
/// unknown or closed fd is EBADF. A host filesystem
/// without xattr support answers ENOTSUP, never a fake
/// success.
fn xattr_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    index: u32,
    x: &[u64],
) -> Result<i64, i32> {
    use libsys_fn as f;
    use std::os::fd::AsRawFd;
    use std::os::unix::ffi::OsStrExt;
    let by_fd = matches!(
        index,
        f::FGETXATTR | f::FSETXATTR | f::FREMOVEXATTR | f::FLISTXATTR
    );
    let writing = matches!(
        index,
        f::SETXATTR | f::FSETXATTR | f::REMOVEXATTR | f::FREMOVEXATTR
    );
    let listing = matches!(index, f::LISTXATTR | f::FLISTXATTR);
    // Argument slots differ per shape (see the doc above).
    let (name_at, options_at) = if listing {
        (None, 3)
    } else if matches!(index, f::REMOVEXATTR | f::FREMOVEXATTR) {
        (Some(1), 2)
    } else {
        (Some(1), 5)
    };
    let options = x[options_at] as i32;
    let known = XATTR_NOFOLLOW
        | XATTR_CREATE
        | XATTR_REPLACE
        | XATTR_NOSECURITY
        | XATTR_NODEFAULT
        | XATTR_SHOWCOMPRESSION;
    if options & !known != 0
        || (options & XATTR_CREATE != 0 && options & XATTR_REPLACE != 0)
        || (!writing && options & (XATTR_CREATE | XATTR_REPLACE) != 0)
    {
        return Err(EINVAL);
    }
    if !listing && !matches!(index, f::REMOVEXATTR | f::FREMOVEXATTR) && x[4] as u32 != 0 {
        return Err(EINVAL);
    }
    let name = match name_at {
        Some(at) => {
            if x[at] == 0 {
                return Err(EFAULT);
            }
            let name = read_cstr_lossy(core, x[at]);
            if name.is_empty() {
                return Err(EINVAL);
            }
            if name.len() > XATTR_MAXNAMELEN {
                return Err(ENAMETOOLONG);
            }
            Some(std::ffi::CString::new(format!("user.{name}")).map_err(|_| EINVAL)?)
        }
        None => None,
    };
    let follow = options & XATTR_NOFOLLOW == 0;
    let target = if by_fd {
        let fd = x[0] as i32;
        state.libsys.ensure_files(core);
        if state.libsys.closed_fds.contains(&fd) {
            return Err(EBADF);
        }
        match state.libsys.fds.get(&fd) {
            Some(Fd::File(file)) => XattrTarget::Fd(file.as_raw_fd()),
            Some(Fd::Dir(path)) => XattrTarget::Path(
                std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|_| EINVAL)?,
                true,
            ),
            Some(_) => return Err(ENOTSUP),
            None => return Err(EBADF),
        }
    } else {
        let path = read_cstr_lossy(core, x[0]);
        if path.is_empty() {
            return Err(ENOENT);
        }
        let (host, under_system) = state.libsys.resolve_path_checked(&path, follow)?;
        if writing && under_system {
            return Err(EROFS);
        }
        XattrTarget::Path(
            std::ffi::CString::new(host.as_os_str().as_bytes()).map_err(|_| EINVAL)?,
            follow,
        )
    };
    if listing {
        let names = target.list()?;
        let mut blob = Vec::new();
        for name in &names {
            blob.extend_from_slice(name.as_bytes());
            blob.push(0);
        }
        let size = x[2] as usize;
        if size == 0 {
            return Ok(blob.len() as i64);
        }
        if x[1] == 0 {
            return Err(EFAULT);
        }
        if size < blob.len() {
            return Err(ERANGE);
        }
        put_bytes(core, x[1], &blob);
        return Ok(blob.len() as i64);
    }
    let name = name.as_deref().unwrap();
    match index {
        f::GETXATTR | f::FGETXATTR => {
            let value = target.get(name)?;
            let size = x[3] as usize;
            if size == 0 {
                return Ok(value.len() as i64);
            }
            if x[2] == 0 {
                return Err(EFAULT);
            }
            if size < value.len() {
                return Err(ERANGE);
            }
            put_bytes(core, x[2], &value);
            Ok(value.len() as i64)
        }
        f::SETXATTR | f::FSETXATTR => {
            let size = x[3] as usize;
            let value = if size == 0 {
                Vec::new()
            } else {
                if x[2] == 0 {
                    return Err(EFAULT);
                }
                let bytes = guest_bytes(core, x[2], size);
                if bytes.len() != size {
                    return Err(EFAULT);
                }
                bytes
            };
            // Host flags share Darwin's intent, not its
            // values: Linux XATTR_CREATE is 1, REPLACE 2.
            let flags = if options & XATTR_CREATE != 0 {
                libc::XATTR_CREATE
            } else if options & XATTR_REPLACE != 0 {
                libc::XATTR_REPLACE
            } else {
                0
            };
            target.set(name, &value, flags)?;
            Ok(0)
        }
        _ => {
            target.remove(name)?;
            Ok(0)
        }
    }
}
/// Darwin `IOV_MAX` (`sys/syslimits.h`): more iovecs than
/// this, or a non-positive count, is EINVAL.
const IOV_MAX: i32 = 1024;

/// Parse a guest `struct iovec` array: 16 bytes per entry
/// on arm64, `iov_base` (u64) then `iov_len` (size_t).
/// The whole array is validated before any IO, so a bad
/// entry faults (EFAULT) with nothing consumed or written:
/// an unreadable array, a null base with a nonzero length,
/// or a base+len wrap. A summed length past INT_MAX is
/// EINVAL, the readv(2)/writev(2) overflow rule. Zero-length
/// entries are kept (they move no bytes, null base or not).
fn parse_iovecs(core: &BridgeCore, addr: u64, count: i32) -> Result<Vec<(u64, u64)>, i32> {
    if count <= 0 || count > IOV_MAX {
        return Err(EINVAL);
    }
    if addr == 0 {
        return Err(EFAULT);
    }
    let mut iovecs = Vec::with_capacity(count as usize);
    let mut total: u64 = 0;
    for i in 0..count as u64 {
        let entry = addr
            .checked_add(i * 16)
            .ok_or(EFAULT)
            .and_then(|at| core.read_bytes(at, 16).map_err(|_| EFAULT))?;
        let base = u64::from_le_bytes(entry[0..8].try_into().unwrap());
        let len = u64::from_le_bytes(entry[8..16].try_into().unwrap());
        if len > 0 && (base == 0 || base.checked_add(len).is_none()) {
            return Err(EFAULT);
        }
        total = total.checked_add(len).ok_or(EINVAL)?;
        if total > i32::MAX as u64 {
            return Err(EINVAL);
        }
        iovecs.push((base, len));
    }
    Ok(iovecs)
}


/// Process groups, sessions, and supplementary groups:
/// getgroups (79), setgroups (80), getpgrp (81),
/// setpgid (82), setsid (147), getpgid (151), getsid
/// (310), over the round10 session table seeded for
/// the single guest process (host pid, parent pid 1,
/// starting in pid 1's group and session) and the
/// round2 identity supplementary groups. pid 0 means
/// the caller for getpgid/getsid/setpgid; an unknown
/// pid is ESRCH, a negative pgid EINVAL, and the
/// leader rules are round10's POSIX ones (setsid by a
/// group leader and moving a session leader are
/// EPERM, joining a group outside the session is
/// EPERM). getgroups with size 0 answers the count
/// without touching the pointer, a size under the
/// count is EINVAL, NULL with a usable size EFAULT;
/// gid_t is u32. setgroups validates the count
/// (Darwin NGROUPS_MAX 16, past it EINVAL, NULL with
/// a nonzero count EFAULT) and then answers EPERM:
/// the guest identity (501) is not the superuser, so
/// the supplementary set never moves. Honest limit:
/// there is one guest process and no job control, so
/// no other pid exists to move or query beyond pid 1
/// and the caller, and no SIGHUP/SIGCONT is ever sent
/// to an orphaned group; there is no such signal
/// model.
fn procgroup_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    index: u32,
    x: &[u64],
) -> Result<i64, i32> {
    use libsys_fn as f;
    fn errno_of_kernel(err: darwin_kernel::DarwinError) -> i32 {
        match err {
            darwin_kernel::DarwinError::SystemCall { errno, .. } => errno,
            _ => EINVAL,
        }
    }
    let self_pid = std::process::id() as i32;
    let table = &mut state.libsys.session_table;
    match index {
        f::GETGROUPS => {
            let size = x[0] as i32;
            let count = state.libsys.guest_groups.len() as i32;
            if size < 0 {
                return Err(EINVAL);
            }
            if size == 0 {
                return Ok(count as i64);
            }
            if size < count {
                return Err(EINVAL);
            }
            if x[1] == 0 {
                return Err(EFAULT);
            }
            let mut bytes = Vec::with_capacity(count as usize * 4);
            for gid in &state.libsys.guest_groups {
                bytes.extend_from_slice(&gid.to_le_bytes());
            }
            put_bytes(core, x[1], &bytes);
            Ok(count as i64)
        }
        f::SETGROUPS => {
            const NGROUPS_MAX: i32 = 16;
            let count = x[0] as i32;
            if !(0..=NGROUPS_MAX).contains(&count) {
                return Err(EINVAL);
            }
            if count > 0 && x[1] == 0 {
                return Err(EFAULT);
            }
            if count > 0 && guest_bytes(core, x[1], count as usize * 4).len()
                != count as usize * 4
            {
                return Err(EFAULT);
            }
            Err(EPERM)
        }
        f::GETPGRP => table
            .getpgid10(self_pid)
            .map(|pgid| pgid as i64)
            .map_err(errno_of_kernel),
        f::GETPGID | f::GETSID => {
            let pid = if x[0] as i32 == 0 {
                self_pid
            } else {
                x[0] as i32
            };
            let result = if index == f::GETPGID {
                table.getpgid10(pid)
            } else {
                table.getsid10(pid)
            };
            result.map(|id| id as i64).map_err(errno_of_kernel)
        }
        f::SETPGID => {
            if (x[1] as i32) < 0 {
                return Err(EINVAL);
            }
            table
                .setpgid10(self_pid, x[0] as i32, x[1] as i32)
                .map(|()| 0)
                .map_err(errno_of_kernel)
        }
        f::SETSID => table
            .setsid10(self_pid)
            .map(|sid| sid as i64)
            .map_err(errno_of_kernel),
        // BSD setpgrp() is setpgid(0, 0): own group,
        // same leader rules, 0 on success.
        f::SETPGRP => table
            .setpgid10(self_pid, 0, 0)
            .map(|()| 0)
            .map_err(errno_of_kernel),
        f::KILLPG => {
            let signo = x[1] as i32;
            if !(0..=31).contains(&signo) {
                return Err(EINVAL);
            }
            let pgrp = x[0] as i32;
            if pgrp < 0 {
                return Err(EINVAL);
            }
            let own = table.getpgid10(self_pid).map_err(errno_of_kernel)?;
            let target = if pgrp == 0 { own } else { pgrp };
            if target == own {
                // Own group holds only the guest (and,
                // before any move, pid 1 as leader):
                // posts nothing, like kill to self.
                Ok(0)
            } else if target == 1 {
                // Pid 1's group exists but is not the
                // guest's to signal.
                Err(EPERM)
            } else {
                Err(ESRCH)
            }
        }
        _ => Err(ENOSYS),
    }
}

/// Audit identity: getauid (353), setauid (354),
/// getaudit_addr (357), setaudit_addr (358), over
/// the darwin-kernel ProcessAuditState. `au_id_t`
/// is one u32; `struct auditinfo_addr` is ten u32
/// words (auid, mask success, mask failure,
/// terminal port, terminal address 4 words, asid,
/// flags), 40 bytes. The audit uid starts unset
/// (AU_DEFAUDITID, -1) with zero masks, terminal,
/// asid, and flags, and no identity is invented
/// for it. Pointer validation comes first on
/// every call: NULL, misaligned, or unmapped is
/// EFAULT, so a bad pointer from this non-root
/// guest is EFAULT, not EPERM. Both setters then
/// answer EPERM and change nothing, because the
/// guest identity (501) is not the superuser,
/// the same rule setauid carries host-side and
/// setgroups carries on this bridge. Honest
/// limits: there is no audit daemon, record
/// sink, or audit session behind this state, so
/// audit/auditon/auditctl and the legacy
/// getaudit/setaudit (enosys slots 355/356)
/// stay ENOSYS rather than pretending records
/// land anywhere.
fn audit_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    index: u32,
    x: &[u64],
) -> Result<i64, i32> {
    use darwin_kernel::audit_auid::{audit_ptr_is_bad, AUDITINFO_ADDR_WORDS};
    use libsys_fn as f;
    fn errno_of_kernel(err: darwin_kernel::DarwinError) -> i32 {
        match err {
            darwin_kernel::DarwinError::SystemCall { errno, .. } => errno,
            _ => EINVAL,
        }
    }
    let addr = x[0];
    match index {
        f::GETAUID => {
            let word = state
                .libsys
                .audit
                .getauid_at(addr)
                .map_err(errno_of_kernel)?;
            core.write_bytes(addr, &word.to_le_bytes())
                .map_err(|_| EFAULT)?;
            Ok(0)
        }
        f::SETAUID => {
            if audit_ptr_is_bad(addr) {
                return Err(EFAULT);
            }
            let bytes = guest_bytes(core, addr, 4);
            let value = if bytes.len() == 4 {
                Some(u32::from_le_bytes(bytes.try_into().unwrap()))
            } else {
                None
            };
            state
                .libsys
                .audit
                .setauid_at(addr, value)
                .map(|()| 0)
                .map_err(errno_of_kernel)
        }
        f::GETAUDIT_ADDR => {
            if audit_ptr_is_bad(addr) {
                return Err(EFAULT);
            }
            let mut buf = [0u8; AUDITINFO_ADDR_WORDS * 4];
            for (i, word) in state
                .libsys
                .audit
                .auditinfo_addr_words()
                .iter()
                .enumerate()
            {
                buf[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
            }
            core.write_bytes(addr, &buf).map_err(|_| EFAULT)?;
            Ok(0)
        }
        f::SETAUDIT_ADDR => {
            if audit_ptr_is_bad(addr)
                || guest_bytes(core, addr, AUDITINFO_ADDR_WORDS * 4).len()
                    != AUDITINFO_ADDR_WORDS * 4
            {
                return Err(EFAULT);
            }
            // Pointer is readable; the privilege rule
            // is the one setauid carries: only the
            // superuser may move the audit identity,
            // and the guest identity (501) is not.
            Err(EPERM)
        }
        _ => Err(ENOSYS),
    }
}


/// kevent64 (369) over the same guest kqueue core
/// kevent uses: 48-byte `kevent64_s` records (the
/// round8 natural-alignment layout) translate to
/// plain kevents for registration and back for
/// delivery, so no event is invented here -- a
/// fired record is exactly what the core's
/// `pending` reported, with EVFILT_READ data
/// carrying the byte count like kevent. Honest
/// limits: the core does not retain the ext
/// words, so delivered ext is zero (receipts echo
/// the changelist ext); timeout is accepted and
/// never waited on; counts cap at 1024 like the
/// kevent handler. Validation order: pointers
/// first (NULL/misaligned/unmapped changelist,
/// eventlist, or timeout is EFAULT, before flags
/// or the kqueue are read), then flags (bits
/// outside KEVENT_FLAG_USER, both dynamic-kq
/// bits, KEVENT_FLAG_WORKQ/WORKLOOP on this
/// plain queue, and negative counts are EINVAL;
/// DYNAMIC_KQ_MUST_EXIST alone is satisfied by
/// the named queue, MUST_NOT_EXIST contradicts
/// it), then the kqueue itself (EBADF, or EINVAL
/// for a non-kqueue descriptor). ERROR_EVENTS
/// returns receipts only and STACK_DATA reverses
/// the output, per round8 semantics.
fn kevent64_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    use darwin_kernel::round8::{
        Kevent64, KEVENT_FLAG_DYNAMIC_KQ_MUST_EXIST8,
        KEVENT_FLAG_DYNAMIC_KQ_MUST_NOT_EXIST8, KEVENT_FLAG_ERROR_EVENTS8,
        KEVENT_FLAG_STACK_DATA8, KEVENT_FLAG_USER8, KEVENT_FLAG_WORKLOOP8,
        KEVENT_FLAG_WORKQ8,
    };
    let nchanges = x[2] as i32;
    let nevents = x[4] as i32;
    // Pointer validation first.
    let mut changes: Vec<Kevent64> = Vec::new();
    if nchanges > 0 {
        if x[1] == 0 || x[1] % 8 != 0 {
            return Err(EFAULT);
        }
        for i in 0..(nchanges as usize).min(1024) {
            let at = x[1]
                .checked_add((i as u64) * 48)
                .ok_or(EFAULT)?;
            let bytes = core.read_bytes(at, 48).map_err(|_| EFAULT)?;
            changes.push(Kevent64::decode8(&bytes).map_err(|_| EFAULT)?);
        }
    }
    if nevents > 0 {
        if x[3] == 0 || x[3] % 8 != 0 {
            return Err(EFAULT);
        }
        let span = (nevents as usize).min(1024) * 48;
        core.read_bytes(x[3], span).map_err(|_| EFAULT)?;
    }
    if x[6] != 0 {
        if x[6] % 8 != 0 {
            return Err(EFAULT);
        }
        core.read_bytes(x[6], 16).map_err(|_| EFAULT)?;
    }
    // Then flags and counts.
    let flags = x[5] as u32;
    if flags & !KEVENT_FLAG_USER8 != 0
        || (flags & KEVENT_FLAG_DYNAMIC_KQ_MUST_EXIST8 != 0
            && flags & KEVENT_FLAG_DYNAMIC_KQ_MUST_NOT_EXIST8 != 0)
        || flags & KEVENT_FLAG_DYNAMIC_KQ_MUST_NOT_EXIST8 != 0
        || flags & (KEVENT_FLAG_WORKQ8 | KEVENT_FLAG_WORKLOOP8) != 0
        || nchanges < 0
        || nevents < 0
    {
        return Err(EINVAL);
    }
    let kq = kqueue_of(state, x[0] as i32)?;
    let now = state.libsys.clock.elapsed_ns() / 1_000_000;
    let plain: Vec<darwin_kernel::events::Kevent> =
        changes.iter().map(|c| c.to_kevent()).collect();
    let receipts = kq.borrow_mut().register_receipts(&plain, now);
    let mut out: Vec<Kevent64> = receipts
        .iter()
        .map(|ev| {
            let ext = changes
                .iter()
                .find(|c| c.ident == ev.ident && c.filter == ev.filter)
                .map_or([0, 0], |c| c.ext);
            Kevent64::from_kevent(ev, ext)
        })
        .collect();
    if flags & KEVENT_FLAG_ERROR_EVENTS8 == 0 {
        let readable = |ident: u64| fd_readable(state, ident as i32, 0).0;
        let writable = |ident: u64| fd_writable(state, ident as i32, 0);
        let mut fired = kq.borrow_mut().pending(now, &readable, &writable);
        for ev in fired.iter_mut() {
            if ev.filter == darwin_kernel::events::EVFILT_READ {
                ev.data = fd_readable(state, ev.ident as i32, 0).1;
            }
        }
        out.extend(fired.iter().map(|ev| Kevent64::from_kevent(ev, [0, 0])));
    }
    out.truncate((nevents as usize).min(1024));
    if flags & KEVENT_FLAG_STACK_DATA8 != 0 {
        out.reverse();
    }
    for (i, ev) in out.iter().enumerate() {
        core.write_bytes(x[3] + (i as u64) * 48, &ev.encode8())
            .map_err(|_| EFAULT)?;
    }
    Ok(out.len() as i64)
}

/// proc_pidinfo(pid, flavor, arg, buffer,
/// buffersize) over the darwin-kernel proc_info
/// core. Identity agrees with this bridge's
/// getpid/getppid/getuid/getgid answers (host pid,
/// ppid 1, 501/20), pgid comes from the round10
/// session table, and nfiles is the bridge fd
/// table count; counters the bridge does not
/// track (faults, pageins, CPU time, sizes) stay
/// 0 per the core, never invented. Validation
/// order: pointer first (a positive buffersize
/// with a NULL/misaligned/unmapped buffer is
/// EFAULT, checked over the span this call could
/// write, at most the 232-byte taskallinfo), then
/// the core's kernel order: unknown pid ESRCH,
/// unknown flavor EINVAL, short buffer ENOMEM
/// with nothing written. A non-positive
/// buffersize is a short buffer. Returns the
/// flavor's struct size; a larger buffer keeps
/// its tail untouched.
fn proc_pidinfo_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    use darwin_kernel::proc_info::{self, ProcInfoState};
    let buffersize = x[4] as i32;
    if buffersize > 0 {
        if x[3] == 0 || x[3] % 8 != 0 {
            return Err(EFAULT);
        }
        let span = (buffersize as usize)
            .min(proc_info::PROC_TASKALLINFO_SIZE);
        core.read_bytes(x[3], span).map_err(|_| EFAULT)?;
    }
    let pid = std::process::id() as i32;
    let pstate = ProcInfoState {
        pid,
        ppid: 1,
        pgid: state
            .libsys
            .session_table
            .getpgid10(1)
            .unwrap_or(1),
        nfiles: state.libsys.fds.len() as u32,
        ..ProcInfoState::default()
    };
    let cap = buffersize.max(0) as usize;
    // A short buffer reaches the core at its true
    // length so ENOMEM fires; a larger one is
    // capped at the biggest struct, tail untouched.
    let mut buf = vec![0u8; cap.min(proc_info::PROC_TASKALLINFO_SIZE)];
    let written = proc_info::proc_pidinfo(
        &pstate,
        x[0] as i32,
        x[1] as i32,
        x[2],
        &mut buf,
    )
    .map_err(|e| match e {
        darwin_kernel::DarwinError::SystemCall { errno, .. } => errno,
        _ => EINVAL,
    })?;
    core.write_bytes(x[3], &buf[..written])
        .map_err(|_| EFAULT)?;
    Ok(written as i64)
}

/// proc_name(pid, buffer, buffersize): copies the
/// short process name, NUL-terminated and truncated
/// to the buffer, and returns its length. The one
/// guest process is the host pid getpid reports and
/// its name is the progname (GuestApp until set),
/// agreeing with getprogname. Any other pid is
/// ESRCH; a NULL buffer or non-positive size is
/// EINVAL; an unmapped buffer is EFAULT. Errors
/// return 0 with errno set, as libproc does.
fn proc_name_guest(
    state: &HleState,
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    if x[0] as i32 != std::process::id() as i32 {
        return Err(ESRCH);
    }
    let size = x[2] as i32;
    if x[1] == 0 || size <= 0 {
        return Err(EINVAL);
    }
    let name = if state.libsys.progname.is_empty() {
        "GuestApp".to_string()
    } else {
        state.libsys.progname.clone()
    };
    let n = name.len().min(size as usize - 1);
    core.read_bytes(x[1], n + 1).map_err(|_| EFAULT)?;
    core.write_bytes(x[1], &name.as_bytes()[..n])
        .map_err(|_| EFAULT)?;
    core.write_bytes(x[1] + n as u64, &[0])
        .map_err(|_| EFAULT)?;
    Ok(n as i64)
}

/// proc_listpids(type, typeinfo, buffer,
/// buffersize): fills the buffer with matching
/// pids as i32s and returns the byte count. The
/// guest is the only process, so ALL_PIDS, its
/// process group, uid/ruid 501, and ppid 1 match
/// it; TTY/KDBG and any other group/uid/ppid
/// match nothing and return 0. An unknown type is
/// EINVAL. A NULL buffer returns the needed byte
/// count without writing; a buffer too small for
/// the one pid also returns the needed count and
/// writes nothing. Errors return -1 with errno.
fn proc_listpids_guest(
    state: &HleState,
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    let pid = std::process::id() as i32;
    let pgid = state
        .libsys
        .session_table
        .getpgid10(1)
        .unwrap_or(1);
    // proc_info.h PROC_*_ONLY selectors.
    let matches = match x[0] as u32 {
        1 => true,                    // PROC_ALL_PIDS
        2 => x[1] as i32 == pgid,    // PROC_PGRP_ONLY
        3 | 7 => false,               // TTY / KDBG: none
        4 | 5 => x[1] as u32 == 501, // UID / RUID
        6 => x[1] as i32 == 1,       // PROC_PPID_ONLY
        _ => return Err(EINVAL),
    };
    if !matches {
        return Ok(0);
    }
    let size = x[3] as i32;
    if x[2] == 0 || size < 4 {
        return Ok(4);
    }
    core.read_bytes(x[2], 4).map_err(|_| EFAULT)?;
    core.write_bytes(x[2], &pid.to_le_bytes())
        .map_err(|_| EFAULT)?;
    Ok(4)
}

/// Credential setters: setuid/seteuid/setreuid
/// and setgid/setegid/setregid over the one guest
/// identity getuid/geteuid/getgid/getegid report
/// (real, effective, and saved uid all 501; gid
/// all 20). The guest is not the superuser, so
/// POSIX lets it move an id only to a value it
/// already holds: naming the current id succeeds
/// as a no-op, any other id is EPERM and nothing
/// moves. In the setre* pair, -1 leaves that half
/// unchanged. There is no mutable credential
/// state to update because no permitted call can
/// change the identity.
fn setid_guest(index: u32, x: &[u64]) -> Result<i64, i32> {
    use libsys_fn as f;
    // (current id, first arg, second arg or None
    // for the single-id setters).
    let (current, first, second): (u32, u32, Option<u32>) = match index {
        f::SETUID | f::SETEUID => (501, x[0] as u32, None),
        f::SETGID | f::SETEGID => (20, x[0] as u32, None),
        f::SETREUID => (501, x[0] as u32, Some(x[1] as u32)),
        f::SETREGID => (20, x[0] as u32, Some(x[1] as u32)),
        _ => return Err(ENOSYS),
    };
    let allowed = |id: u32| id == current;
    let ok = match second {
        None => allowed(first),
        // setreuid/setregid: -1 (u32::MAX) means
        // leave that half unchanged.
        Some(second) => {
            (first == u32::MAX || allowed(first))
                && (second == u32::MAX || allowed(second))
        }
    };
    if ok {
        Ok(0)
    } else {
        Err(EPERM)
    }
}

/// Signal sets and mask: sigemptyset/sigfillset/
/// sigaddset/sigdelset/sigismember over the Darwin
/// `sigset_t` (one u32, bit signo-1, signals
/// 1..=31), sigprocmask/pthread_sigmask over the
/// modelled mask, and sigpending. A NULL or
/// unmapped set pointer is EFAULT (real libSystem
/// dereferences it; the bridge answers instead of
/// crashing the guest), an out-of-range signo or
/// `how` is EINVAL. `how` is Darwin SIG_BLOCK 1,
/// SIG_UNBLOCK 2, SIG_SETMASK 3, and is ignored
/// when the set pointer is NULL (pure query), as
/// POSIX specifies. SIGKILL (9) and SIGSTOP (17)
/// bits are silently cleared from any new mask.
/// The old mask is written before the new one is
/// applied, so a bad old-set pointer is EFAULT
/// with the mask unchanged. pthread_sigmask
/// shares the one guest mask and reports its
/// error as the return value, never errno.
/// sigpending writes the empty set: raise/kill/
/// itimer expiry post no signal on this bridge,
/// so nothing is ever pending. Honest limit: the
/// mask blocks nothing observable, because there
/// is no delivery model to block; it is exact
/// state for the set/query contract guest code
/// uses, not a claim that handlers run.
fn sigset_read(core: &BridgeCore, addr: u64) -> Result<u32, i32> {
    if addr == 0 {
        return Err(EFAULT);
    }
    let bytes = core.read_bytes(addr, 4).map_err(|_| EFAULT)?;
    let raw: [u8; 4] = bytes.as_slice().try_into().map_err(|_| EFAULT)?;
    Ok(u32::from_le_bytes(raw))
}

fn sigset_write(core: &mut BridgeCore, addr: u64, set: u32) -> Result<(), i32> {
    if addr == 0 {
        return Err(EFAULT);
    }
    core.write_bytes(addr, &set.to_le_bytes())
        .map_err(|_| EFAULT)
}

fn sigset_guest(core: &mut BridgeCore, index: u32, x: &[u64]) -> Result<i64, i32> {
    use libsys_fn as f;
    match index {
        f::SIGEMPTYSET => sigset_write(core, x[0], 0).map(|()| 0),
        f::SIGFILLSET => sigset_write(core, x[0], u32::MAX).map(|()| 0),
        f::SIGADDSET | f::SIGDELSET | f::SIGISMEMBER => {
            let signo = x[1] as i32;
            if !(1..=31).contains(&signo) {
                return Err(EINVAL);
            }
            let bit = 1u32 << (signo - 1);
            let set = sigset_read(core, x[0])?;
            match index {
                f::SIGADDSET => sigset_write(core, x[0], set | bit).map(|()| 0),
                f::SIGDELSET => sigset_write(core, x[0], set & !bit).map(|()| 0),
                _ => Ok(i64::from(set & bit != 0)),
            }
        }
        _ => Err(ENOSYS),
    }
}

fn sigmask_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    index: u32,
    x: &[u64],
) -> Result<i64, i32> {
    use libsys_fn as f;
    if index == f::SIGPENDING {
        return sigset_write(core, x[0], 0).map(|()| 0);
    }
    // sigprocmask and pthread_sigmask share this
    // body; the caller maps the error channel.
    let old = state.libsys.sigmask;
    if x[1] != 0 {
        let set = sigset_read(core, x[1])?;
        // SIGKILL/SIGSTOP can never be blocked.
        let set = set & !((1u32 << 8) | (1u32 << 16));
        let new = match x[0] as i32 {
            1 => old | set,
            2 => old & !set,
            3 => set,
            _ => return Err(EINVAL),
        };
        if x[2] != 0 {
            sigset_write(core, x[2], old)?;
        }
        state.libsys.sigmask = new;
    } else if x[2] != 0 {
        sigset_write(core, x[2], old)?;
    }
    Ok(0)
}

/// tc* terminal control over the isatty model:
/// no fd here is a terminal, so an unknown or
/// closed fd is EBADF and an open fd (stdio,
/// file, pipe, socket) is ENOTTY. The termios
/// buffer is never written and no line discipline
/// state is invented.
fn tc_tty_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    // Standard fds exist from process start.
    state.libsys.ensure_files(core);
    let fd = x[0] as i32;
    if state.libsys.closed_fds.contains(&fd) {
        Err(EBADF)
    } else if state.libsys.fds.contains_key(&fd) {
        Err(ENOTTY)
    } else {
        Err(EBADF)
    }
}

/// fchdir over the chdir model: chdir validates
/// the directory and getcwd keeps reporting the
/// sandbox root, so fchdir validates the fd the
/// same way and moves nothing. A directory fd
/// (Fd::Dir, or a File whose metadata is a
/// directory) succeeds while it still names a
/// directory; any other open fd (stdio, file,
/// pipe, socket, kqueue) is ENOTDIR, and an
/// unknown or closed fd is EBADF.
fn fchdir_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    state.libsys.ensure_files(core);
    let fd = x[0] as i32;
    if state.libsys.closed_fds.contains(&fd) {
        return Err(EBADF);
    }
    match state.libsys.fds.get(&fd) {
        Some(Fd::Dir(path)) => match std::fs::metadata(path) {
            Ok(m) if m.is_dir() => Ok(0),
            Ok(_) => Err(ENOTDIR),
            Err(e) => Err(errno_of(&e)),
        },
        Some(Fd::File(file)) => match file.metadata() {
            Ok(m) if m.is_dir() => Ok(0),
            Ok(_) => Err(ENOTDIR),
            Err(e) => Err(errno_of(&e)),
        },
        Some(_) => Err(ENOTDIR),
        None => Err(EBADF),
    }
}

/// wait/waitpid/wait3/wait4 over the one guest
/// process: no child can exist because no child
/// creation is wired on this bridge, so every
/// form answers -1 ECHILD for any pid selector
/// (any child, process group, specific pid),
/// WNOHANG included. The status and rusage
/// pointers are never dereferenced, matching a
/// kernel that finds no child before any copyout,
/// so even an unmapped status pointer is ECHILD,
/// not EFAULT. Options outside Darwin's
/// WNOHANG/WUNTRACED/WCONTINUED are EINVAL,
/// checked first as the kernel validates the
/// request before searching for a child. wait
/// itself takes no options.
fn wait_guest(index: u32, x: &[u64]) -> Result<i64, i32> {
    use libsys_fn as f;
    const WNOHANG: i32 = 1;
    const WUNTRACED: i32 = 2;
    const WCONTINUED: i32 = 0x10;
    let options = match index {
        f::WAIT => 0,
        f::WAIT3 => x[1] as i32,
        _ => x[2] as i32,
    };
    if options & !(WNOHANG | WUNTRACED | WCONTINUED) != 0 {
        Err(EINVAL)
    } else {
        Err(ECHILD)
    }
}

/// mkstemp/mkdtemp/mkstemps/mktemp over the guest
/// sandbox filesystem. The template must carry at
/// least six trailing X characters (before the
/// mkstemps suffix); only the last six are replaced,
/// from the arc4random source, and the rewritten
/// template is stored back before success returns.
/// Creation is exclusive: a name that already exists
/// (file, directory, or symlink) is retried, never
/// truncated or followed, the file is 0600 opened
/// read/write, the directory 0700. mktemp creates
/// nothing and only proves the name unused at check
/// time. A template under the read-only system image
/// is EROFS for the creators; a missing parent is
/// ENOENT and a file parent ENOTDIR, from the same
/// namei walk open uses. NULL or unreadable template
/// is EFAULT, a bad X run or suffix length EINVAL,
/// and the template is left unchanged on failure.
fn mktemp_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    index: u32,
    x: &[u64],
) -> Result<i64, i32> {
    use libsys_fn as f;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let addr = x[0];
    if addr == 0 {
        return Err(EFAULT);
    }
    let template = core.read_cstr(addr).map_err(|_| EFAULT)?;
    let suffixlen = if index == f::MKSTEMPS {
        x[1] as i32
    } else {
        0
    };
    if suffixlen < 0 || suffixlen as usize >= template.len() {
        return Err(EINVAL);
    }
    let split = template.len() - suffixlen as usize;
    if split < 6 || !template[..split].ends_with("XXXXXX") {
        return Err(EINVAL);
    }
    // The template must be writable before anything
    // is created, so a read-only buffer is EFAULT
    // with no orphan file or directory behind it.
    core.write_bytes(addr, template.as_bytes())
        .map_err(|_| EFAULT)?;
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    for _ in 0..128 {
        let mut name = template.clone().into_bytes();
        let mut filled = 0;
        while filled < 6 {
            let mut byte = [0u8; 1];
            state.libsys.fill_random(&mut byte);
            if byte[0] < 248 {
                name[split - 6 + filled] = CHARS[(byte[0] % 62) as usize];
                filled += 1;
            }
        }
        let candidate = String::from_utf8(name).map_err(|_| EINVAL)?;
        let (host, under_system) =
            state.libsys.resolve_path_checked(&candidate, false)?;
        if index == f::MKTEMP {
            if std::fs::symlink_metadata(&host).is_err() {
                core.write_bytes(addr, candidate.as_bytes())
                    .map_err(|_| EFAULT)?;
                return Ok(addr as i64);
            }
            continue;
        }
        if under_system {
            return Err(EROFS);
        }
        let created: Result<i64, i32> = if index == f::MKDTEMP {
            match std::fs::create_dir(&host) {
                Ok(()) => {
                    let _ = std::fs::set_permissions(
                        &host,
                        std::fs::Permissions::from_mode(0o700),
                    );
                    Ok(addr as i64)
                }
                Err(e) => Err(errno_of(&e)),
            }
        } else {
            let mut opts = std::fs::OpenOptions::new();
            opts.read(true).write(true).create_new(true).mode(0o600);
            match opts.open(&host) {
                Ok(file) => Ok(state.libsys.alloc_fd(Fd::File(file)) as i64),
                Err(e) => Err(errno_of(&e)),
            }
        };
        match created {
            Ok(value) => {
                if core.write_bytes(addr, candidate.as_bytes()).is_err() {
                    // Buffer turned unwritable after the
                    // probe: undo the creation rather
                    // than leak an unnamed entry.
                    if index == f::MKDTEMP {
                        let _ = std::fs::remove_dir(&host);
                    } else {
                        state.libsys.fds.remove(&(value as i32));
                        let _ = std::fs::remove_file(&host);
                    }
                    return Err(EFAULT);
                }
                return Ok(value);
            }
            Err(EEXIST) => continue,
            Err(e) => return Err(e),
        }
    }
    Err(EEXIST)
}

/// Directory tmpfile/tmpnam mint names in: the
/// guest TMPDIR when set and non-empty, else
/// /tmp, matching the environment this bridge
/// hands the guest.
fn tmp_dir_guest(state: &HleState) -> String {
    match state.libsys.env.get("TMPDIR") {
        Some(dir) if !dir.is_empty() => dir.clone(),
        _ => "/tmp".to_string(),
    }
}

/// Mint one unused `{dir}/{prefix}XXXXXX` name in
/// the guest sandbox, creating nothing. The
/// directory must exist (ENOENT) and be a
/// directory (ENOTDIR) under the same namei walk
/// open uses; a prefix carrying a slash is
/// EINVAL. Only the first five prefix characters
/// are used, as tempnam documents. The six
/// random characters come from the arc4random
/// source and a name that already exists (file,
/// directory, or symlink) is retried, never
/// reused.
fn tmp_name_guest(
    state: &mut HleState,
    dir: &str,
    prefix: &str,
) -> Result<String, i32> {
    if prefix.contains('/') {
        return Err(EINVAL);
    }
    let (host_dir, _) = state.libsys.resolve_path_checked(dir, false)?;
    match std::fs::metadata(&host_dir) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err(ENOTDIR),
        Err(e) => return Err(errno_of(&e)),
    }
    let prefix: String = prefix.chars().take(5).collect();
    let base = dir.trim_end_matches('/');
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    for _ in 0..128 {
        let mut name = format!("{base}/{prefix}");
        let mut filled = 0;
        while filled < 6 {
            let mut byte = [0u8; 1];
            state.libsys.fill_random(&mut byte);
            if byte[0] < 248 {
                name.push(CHARS[(byte[0] % 62) as usize] as char);
                filled += 1;
            }
        }
        let (host, _) = state.libsys.resolve_path_checked(&name, false)?;
        if std::fs::symlink_metadata(&host).is_err() {
            return Ok(name);
        }
    }
    Err(EEXIST)
}

/// tmpfile(): an exclusive 0600 read/write file
/// in the guest TMPDIR, unlinked before it
/// returns so the returned FILE is its only
/// name and fclose leaves nothing behind. A
/// TMPDIR under the read-only system image is
/// EROFS, a missing one ENOENT.
fn tmpfile_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
) -> Result<i64, i32> {
    use std::os::unix::fs::OpenOptionsExt;
    let dir = tmp_dir_guest(state);
    for _ in 0..128 {
        let name = tmp_name_guest(state, &dir, "tmp.")?;
        let (host, under_system) =
            state.libsys.resolve_path_checked(&name, false)?;
        if under_system {
            return Err(EROFS);
        }
        let mut opts = std::fs::OpenOptions::new();
        opts.read(true).write(true).create_new(true).mode(0o600);
        match opts.open(&host) {
            Ok(file) => {
                // Unlink while open: the fd keeps
                // the inode, no directory entry
                // survives for another guest call
                // to find.
                let _ = std::fs::remove_file(&host);
                let fd = state.libsys.alloc_fd(Fd::File(file));
                return Ok(state.libsys.file_for_fd(core, fd) as i64);
            }
            Err(e) if errno_of(&e) == EEXIST => continue,
            Err(e) => return Err(errno_of(&e)),
        }
    }
    Err(EEXIST)
}

/// tmpnam(s): an unused name in the guest
/// TMPDIR, creating nothing. A NULL s returns
/// the static L_tmpnam buffer, overwritten by
/// each call; a non-NULL s is written in place
/// (its size is the caller's L_tmpnam promise)
/// and returned, an unwritable one EFAULT.
fn tmpnam_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    let dir = tmp_dir_guest(state);
    let name = tmp_name_guest(state, &dir, "tmp.")?;
    if x[0] == 0 {
        if state.libsys.tmpnam_addr == 0 {
            state.libsys.tmpnam_addr =
                state.libsys.heap_alloc(core, 1024, 16);
            if state.libsys.tmpnam_addr == 0 {
                return Err(ENOMEM);
            }
        }
        let addr = state.libsys.tmpnam_addr;
        write_cstr(core, addr, &name, 1024);
        return Ok(addr as i64);
    }
    let mut bytes = name.into_bytes();
    bytes.push(0);
    core.write_bytes(x[0], &bytes).map_err(|_| EFAULT)?;
    Ok(x[0] as i64)
}

/// tempnam(dir, prefix): an unused name as a
/// fresh heap string the caller frees, creating
/// nothing. A NULL or empty dir means the guest
/// TMPDIR; a NULL prefix means "tmp.", an empty
/// one no prefix. Unreadable non-NULL pointers
/// are EFAULT before anything is minted.
fn tempnam_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    let dir = if x[0] == 0 {
        tmp_dir_guest(state)
    } else {
        let dir = core.read_cstr(x[0]).map_err(|_| EFAULT)?;
        if dir.is_empty() {
            tmp_dir_guest(state)
        } else {
            dir
        }
    };
    let prefix = if x[1] == 0 {
        "tmp.".to_string()
    } else {
        core.read_cstr(x[1]).map_err(|_| EFAULT)?
    };
    let name = tmp_name_guest(state, &dir, &prefix)?;
    let addr = state
        .libsys
        .heap_alloc(core, name.len() as u64 + 1, 16);
    if addr == 0 {
        return Err(ENOMEM);
    }
    write_cstr(core, addr, &name, name.len() + 1);
    Ok(addr as i64)
}

/// alarm/ualarm over the itimer core's
/// ITIMER_REAL, the same timer setitimer/
/// getitimer expose: alarm(seconds) arms a
/// one-shot, alarm(0) cancels, and the return is
/// the previous remaining time rounded up to
/// whole seconds (0 when none was armed).
/// ualarm(useconds, interval) arms with a repeat
/// interval and returns the previous remaining
/// microseconds, saturated at u32::MAX. Expiry
/// is polled first, so an elapsed timer reports
/// 0 remaining. A seconds count past the core's
/// ITIMER_MAX_SEC saturates there instead of
/// failing: alarm has no error return. The due
/// SIGALRM is not delivered, the same stated
/// limit as setitimer; the countdown, cancel,
/// and getitimer visibility are real.
fn alarm_guest(state: &mut HleState, index: u32, x: &[u64]) -> Result<i64, i32> {
    use darwin_kernel::itimer::{ItimerError, Itimerval, Timeval, ITIMER_MAX_SEC, ITIMER_REAL};
    use libsys_fn as f;
    let now_us = state.libsys.clock.elapsed_ns() / 1_000;
    let _due = state.libsys.itimers.poll(now_us);
    let old = state
        .libsys
        .itimers
        .snapshot(ITIMER_REAL, now_us)
        .map_err(|_| EINVAL)?;
    let old_us = old.value.to_us();
    let new = match index {
        f::ALARM => Itimerval {
            interval: Timeval::default(),
            value: Timeval {
                sec: i64::from(x[0] as u32).min(ITIMER_MAX_SEC),
                usec: 0,
            },
        },
        f::UALARM => Itimerval {
            interval: Timeval::from_us(u64::from(x[1] as u32)),
            value: Timeval::from_us(u64::from(x[0] as u32)),
        },
        _ => return Err(ENOSYS),
    };
    state
        .libsys
        .itimers
        .setitimer(
            ITIMER_REAL,
            now_us,
            Some(|| Ok(new)),
            None::<fn(Itimerval) -> Result<(), ItimerError>>,
        )
        .map_err(|_| EINVAL)?;
    Ok(match index {
        f::ALARM => old_us.div_ceil(1_000_000) as i64,
        _ => old_us.min(u64::from(u32::MAX)) as i64,
    })
}

/// memorystatus_get_level(level): writes the
/// current memorystatus level (available memory
/// percent, 0..=100) as a u32 through the
/// pointer and returns 0. Pointer validation
/// first: NULL, misaligned, or unmapped is
/// EFAULT and nothing is written. The level is
/// sampled live from the host at each call over
/// the darwin-kernel jetsam SharedLevel; where
/// the host has no readable meminfo the last
/// level stands instead of an invented one.
fn memorystatus_get_level_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    if x[0] == 0 || x[0] % 4 != 0 {
        return Err(EFAULT);
    }
    core.read_bytes(x[0], 4).map_err(|_| EFAULT)?;
    state.libsys.memorystatus_level.sample_host();
    let level = state.libsys.memorystatus_level.get_level() as u32;
    core.write_bytes(x[0], &level.to_le_bytes())
        .map_err(|_| EFAULT)?;
    Ok(0)
}

/// getpriority/setpriority/nice over the guest
/// nice model. which: PRIO_PROCESS 0, PRIO_PGRP
/// 1, PRIO_USER 2 (sys/resource.h); anything else
/// is EINVAL. who 0 names the guest itself, its
/// group, or its user; the guest pid, session
/// pgid, and uid 501 name the same targets. Any
/// other who is a process this bridge does not
/// run, so ESRCH, never a guessed priority.
/// setpriority clamps prio to -20..=20 like XNU;
/// lowering the value raises scheduling priority
/// and needs privilege, so EACCES for uid 501
/// and the value does not move.
fn priority_target(
    state: &HleState,
    which: i32,
    who: i32,
) -> Result<(), i32> {
    let pid = std::process::id() as i32;
    let pgid = state
        .libsys
        .session_table
        .getpgid10(1)
        .unwrap_or(1);
    let known = match which {
        0 => who == 0 || who == pid,
        1 => who == 0 || who == pgid,
        2 => who == 0 || who == 501,
        _ => return Err(EINVAL),
    };
    if known { Ok(()) } else { Err(ESRCH) }
}

fn getpriority_guest(
    state: &mut HleState,
    x: &[u64],
) -> Result<i64, i32> {
    priority_target(state, x[0] as i32, x[1] as i32)?;
    Ok(state.libsys.nice_value as i64)
}

fn setpriority_guest(
    state: &mut HleState,
    x: &[u64],
) -> Result<i64, i32> {
    priority_target(state, x[0] as i32, x[1] as i32)?;
    let prio = (x[2] as i32).clamp(-20, 20);
    if prio < state.libsys.nice_value {
        return Err(EACCES);
    }
    state.libsys.nice_value = prio;
    Ok(0)
}

fn nice_guest(
    state: &mut HleState,
    x: &[u64],
) -> Result<i64, i32> {
    let target = state
        .libsys
        .nice_value
        .saturating_add(x[0] as i32)
        .clamp(-20, 20);
    if target < state.libsys.nice_value {
        return Err(EACCES);
    }
    state.libsys.nice_value = target;
    Ok(target as i64)
}

/// getlogin: returns the login name in a static
/// guest buffer, allocated once and reused, so
/// repeat calls return the same pointer like
/// libSystem. The name is the guest identity
/// mobile; it cannot be NULL here because a
/// login name always exists for the one guest
/// process.
fn getlogin_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
) -> u64 {
    if state.libsys.login_name_addr == 0 {
        let size = state.libsys.login_name.len() as u64 + 1;
        let addr = state.libsys.heap_alloc(core, size, 16);
        let name = state.libsys.login_name.clone();
        write_cstr(core, addr, &name, size as usize);
        state.libsys.login_name_addr = addr;
    }
    state.libsys.login_name_addr
}

/// getlogin_r(buf, size): returns the errno
/// itself, 0 on success, never -1. NULL buffer
/// is EFAULT; a buffer too small for the name
/// plus its NUL is ERANGE with nothing written;
/// an unmapped buffer is EFAULT. A larger
/// buffer keeps its tail untouched.
fn getlogin_r_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    x: &[u64],
) -> i32 {
    if x[0] == 0 {
        return EFAULT;
    }
    let needed = state.libsys.login_name.len() + 1;
    if (x[1] as usize) < needed {
        return ERANGE;
    }
    if core.read_bytes(x[0], needed).is_err() {
        return EFAULT;
    }
    let name = state.libsys.login_name.clone();
    write_cstr(core, x[0], &name, needed);
    0
}

/// setlogin(name): pointer validation first (a
/// NULL or unmapped name is EFAULT), then the
/// privilege rule: only the superuser may set
/// the login name and the guest uid 501 is not
/// it, so EPERM and the name never moves, the
/// same honest shape as setgroups/setauid.
fn setlogin_guest(
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    if x[0] == 0 || core.read_bytes(x[0], 1).is_err() {
        return Err(EFAULT);
    }
    Err(EPERM)
}

/// gethostname/getdomainname(name, namelen): NULL
/// or unmapped buffer is EFAULT; a buffer that
/// cannot hold the name plus its NUL is
/// ENAMETOOLONG with nothing written, never a
/// silent truncation. The domain name is empty
/// (no NIS domain), so one byte suffices there.
fn get_host_name_guest(
    core: &mut BridgeCore,
    x: &[u64],
    name: &str,
) -> Result<i64, i32> {
    if x[0] == 0 {
        return Err(EFAULT);
    }
    let needed = name.len() + 1;
    if (x[1] as usize) < needed {
        return Err(ENAMETOOLONG);
    }
    if core.read_bytes(x[0], needed).is_err() {
        return Err(EFAULT);
    }
    write_cstr(core, x[0], name, needed);
    Ok(0)
}

/// sethostname/setdomainname(name, namelen):
/// pointer and length validation first (NULL or
/// unmapped is EFAULT, longer than
/// MAXHOSTNAMELEN 255 is EINVAL), then the
/// privilege rule: only the superuser may set
/// either name and guest uid 501 is not it, so
/// EPERM and the modelled name never moves.
fn set_host_name_guest(
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    if x[0] == 0 {
        return Err(EFAULT);
    }
    if x[1] > 255 {
        return Err(EINVAL);
    }
    if x[1] > 0 && core.read_bytes(x[0], x[1] as usize).is_err() {
        return Err(EFAULT);
    }
    Err(EPERM)
}

/// getloadavg(loadavg, nelem): the 1/5/15-minute
/// load averages of the machine the guest runs
/// on, read live from /proc/loadavg. At most
/// three samples exist; a larger nelem is
/// clamped and the count written is returned,
/// nelem <= 0 writes nothing and returns 0.
/// NULL, misaligned, or unmapped output for a
/// positive nelem is EFAULT with nothing
/// written. If /proc/loadavg is unreadable or
/// unparsable the answer is ENOSYS, never an
/// invented load.
fn getloadavg_guest(
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    let nelem = x[1] as i32;
    if nelem <= 0 {
        return Ok(0);
    }
    let count = (nelem as usize).min(3);
    if x[0] == 0 || x[0] % 8 != 0 {
        return Err(EFAULT);
    }
    core.read_bytes(x[0], count * 8)
        .map_err(|_| EFAULT)?;
    let text = std::fs::read_to_string("/proc/loadavg")
        .map_err(|_| ENOSYS)?;
    let mut samples = [0f64; 3];
    let mut fields = text.split_whitespace();
    for sample in samples.iter_mut() {
        *sample = fields
            .next()
            .and_then(|field| field.parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value >= 0.0)
            .ok_or(ENOSYS)?;
    }
    let mut bytes = Vec::with_capacity(count * 8);
    for sample in &samples[..count] {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    core.write_bytes(x[0], &bytes)
        .map_err(|_| EFAULT)?;
    Ok(count as i64)
}

/// times(struct tms *): process times of the
/// host process the guest runs in, from
/// /proc/self/stat fields utime/stime/cutime/
/// cstime, written as four clock_t (i64) values
/// in the 32-byte Darwin tms. Host USER_HZ and
/// Darwin CLK_TCK are both 100, so the tick
/// values carry over 1:1. A NULL buffer is
/// allowed and only the return value is
/// produced: elapsed ticks since boot from
/// /proc/uptime, the arbitrary epoch POSIX
/// allows. A non-NULL misaligned or unmapped
/// buffer is EFAULT; unreadable /proc is
/// ENOSYS, never invented times.
fn times_guest(
    core: &mut BridgeCore,
    x: &[u64],
) -> Result<i64, i32> {
    if x[0] != 0 {
        if x[0] % 8 != 0 {
            return Err(EFAULT);
        }
        core.read_bytes(x[0], 32).map_err(|_| EFAULT)?;
    }
    let stat = std::fs::read_to_string("/proc/self/stat")
        .map_err(|_| ENOSYS)?;
    // comm (field 2) is parenthesised and may
    // contain spaces; fields after the last ')'
    // start at state (field 3), so utime (14) is
    // index 11 of the remainder.
    let rest = stat.rsplit_once(')').ok_or(ENOSYS)?.1;
    let fields: Vec<&str> = rest.split_whitespace().collect();
    let mut ticks = [0i64; 4];
    for (slot, index) in ticks.iter_mut().zip(11..15) {
        *slot = fields
            .get(index)
            .and_then(|field| field.parse::<i64>().ok())
            .filter(|value| *value >= 0)
            .ok_or(ENOSYS)?;
    }
    let uptime = std::fs::read_to_string("/proc/uptime")
        .map_err(|_| ENOSYS)?;
    let seconds = uptime
        .split_whitespace()
        .next()
        .and_then(|field| field.parse::<f64>().ok())
        .filter(|value| value.is_finite() && *value >= 0.0)
        .ok_or(ENOSYS)?;
    if x[0] != 0 {
        let mut bytes = Vec::with_capacity(32);
        for tick in ticks {
            bytes.extend_from_slice(&tick.to_le_bytes());
        }
        core.write_bytes(x[0], &bytes)
            .map_err(|_| EFAULT)?;
    }
    Ok((seconds * 100.0) as i64)
}

/// statvfs/fstatvfs output: the 88-byte Darwin
/// struct statvfs, eleven u64 fields (f_bsize,
/// f_frsize, f_blocks, f_bfree, f_bavail,
/// f_files, f_ffree, f_favail, f_fsid, f_flag,
/// f_namemax). Numbers come from the same
/// host_statfs answer statfs/fstatfs write, so
/// the two surfaces never disagree; f_frsize
/// equals the block size the counts are in,
/// f_favail equals f_ffree (no reserved file
/// pool is modelled), f_fsid is 0 as in the
/// statfs fill, f_flag is 0 (the sandbox volume
/// is writable and setuid is not suppressed:
/// ST_RDONLY/ST_NOSUID both clear), and
/// f_namemax is 255. NULL, misaligned, or
/// unmapped output is EFAULT, nothing written.
fn fill_statvfs(core: &mut BridgeCore, addr: u64) -> Result<(), i32> {
    if addr == 0 || addr % 8 != 0 {
        return Err(EFAULT);
    }
    core.read_bytes(addr, 88).map_err(|_| EFAULT)?;
    let fs = darwin_kernel::round4::host_statfs(&sandbox_base()).unwrap_or(
        darwin_kernel::round4::GuestStatfs {
            block_size: 4096,
            total_blocks: 1_000_000,
            free_blocks: 500_000,
            available_blocks: 500_000,
            total_files: 100_000,
            free_files: 50_000,
        },
    );
    let fields = [
        fs.block_size,
        fs.block_size,
        fs.total_blocks,
        fs.free_blocks,
        fs.available_blocks,
        fs.total_files,
        fs.free_files,
        fs.free_files,
        0,
        0,
        255,
    ];
    let mut bytes = Vec::with_capacity(88);
    for field in fields {
        bytes.extend_from_slice(&field.to_le_bytes());
    }
    core.write_bytes(addr, &bytes).map_err(|_| EFAULT)
}

/// Filesystem control: fsctl (242) and quotactl
/// (165). Honest limits, stated plainly: the one
/// guest volume is the host sandbox directory, so
/// there is no APFS (or any) fsctl request surface
/// to service and no quota system at all -- no
/// quota file, no per-user/group limits, nothing
/// to sync. No success is faked for either call.
/// What is real is Darwin's validation order:
/// pointers first (NULL or unmapped path is
/// EFAULT, a non-NULL unmapped buffer/addr is
/// EFAULT, and the data-carrying quotactl commands
/// require a non-NULL addr), then the path must
/// exist in the guest view (ENOENT, as namei would
/// answer), then the command itself: an unknown
/// quotactl command or quota type (sys/quota.h
/// QCMD(cmd, type), cmd 0x0100..=0x0600, type
/// USRQUOTA 0 / GRPQUOTA 1) is EINVAL, and every
/// known quotactl command and every fsctl request
/// on the guest volume is ENOTSUP. In particular
/// quotactl never answers EDQUOT: with no quota
/// system, no guest write is over a quota, and
/// Q_GETQUOTA does not invent a zeroed dqblk.
fn fsctl_quotactl_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    index: u32,
    x: &[u64],
) -> Result<i64, i32> {
    use libsys_fn as f;
    // Pointer validation first, before the path is
    // looked up or the command is read.
    if x[0] == 0 {
        return Err(EFAULT);
    }
    let path = core.read_cstr(x[0]).map_err(|_| EFAULT)?;
    let data_ptr = x[if index == f::FSCTL { 2 } else { 3 }];
    if data_ptr != 0 && guest_bytes(core, data_ptr, 1).is_empty() {
        return Err(EFAULT);
    }
    // namei: the path must exist in the guest view.
    let (host, _) = state.libsys.resolve_path_checked(&path, true)?;
    std::fs::metadata(&host).map_err(|e| errno_of(&e))?;
    match index {
        f::FSCTL => Err(ENOTSUP),
        f::QUOTACTL => {
            let cmd = x[1] as i32;
            let (op, quota_type) = (cmd & 0xff00, cmd & 0xff);
            if !(0x0100..=0x0600).contains(&op)
                || op % 0x100 != 0
                || quota_type > 1
            {
                return Err(EINVAL);
            }
            // Q_QUOTAON/Q_GETQUOTA/Q_SETQUOTA/Q_SETUSE
            // carry data through addr; Q_QUOTAOFF and
            // Q_SYNC ignore it.
            if matches!(op, 0x0100 | 0x0300 | 0x0400 | 0x0500) && data_ptr == 0 {
                return Err(EFAULT);
            }
            Err(ENOTSUP)
        }
        _ => Err(ENOSYS),
    }
}

/// Mount table: getfsstat (18), getfsstat64 (347),
/// and the libSystem getmntinfo family over the
/// same single guest volume statfs/fstatfs already
/// report (host filesystem holding the sandbox,
/// mounted at "/", fstype apfs). One entry is the
/// honest view: no other mounts exist for the
/// guest, and none are invented. `struct statfs`
/// is 2168 bytes, the fill_statfs layout. Flags
/// are MNT_WAIT (1) / MNT_NOWAIT (2); 0 is also
/// accepted as libSystem callers pass it, anything
/// else is EINVAL. getfsstat with a NULL buffer is
/// the documented count query and returns 1; a
/// non-NULL buffer is validated first (misaligned
/// or unmapped is EFAULT), a negative bufsize is
/// EINVAL, and a buffer too small for one entry
/// returns 0 entries. getmntinfo validates its
/// out-pointer first (NULL/misaligned/unmapped is
/// EFAULT), then hands back a fresh guest buffer
/// holding the one entry; the _r_np form is the
/// same allocation, caller-owned in name only
/// since guest free of it is a no-op here.
fn getfsstat_guest(
    core: &mut BridgeCore,
    index: u32,
    x: &[u64],
) -> Result<i64, i32> {
    use libsys_fn as f;
    const STATFS_SIZE: u64 = 2168;
    let flags = x[if matches!(index, f::GETFSSTAT | f::GETFSSTAT64) {
        2
    } else {
        1
    }] as u32;
    let bad_flags = !matches!(flags, 0 | 1 | 2);
    match index {
        f::GETFSSTAT | f::GETFSSTAT64 => {
            let (buf, bufsize) = (x[0], x[1] as i64);
            if buf == 0 {
                return if bad_flags { Err(EINVAL) } else { Ok(1) };
            }
            if buf % 8 != 0
                || (bufsize > 0
                    && guest_bytes(core, buf, bufsize.min(STATFS_SIZE as i64) as usize).len()
                        != bufsize.min(STATFS_SIZE as i64) as usize)
            {
                return Err(EFAULT);
            }
            if bad_flags || bufsize < 0 {
                return Err(EINVAL);
            }
            if (bufsize as u64) < STATFS_SIZE {
                return Ok(0);
            }
            fill_statfs(core, buf);
            Ok(1)
        }
        f::GETMNTINFO | f::GETMNTINFO64 | f::GETMNTINFO_R_NP => {
            let out = x[0];
            if out == 0 || out % 8 != 0 || guest_bytes(core, out, 8).len() != 8 {
                return Err(EFAULT);
            }
            if bad_flags {
                return Err(EINVAL);
            }
            let buf = core.data_alloc(STATFS_SIZE as usize, 8);
            fill_statfs(core, buf);
            core.write_bytes(out, &buf.to_le_bytes())
                .map_err(|_| EFAULT)?;
            Ok(1)
        }
        _ => Err(ENOSYS),
    }
}

/// Interval timers: setitimer (83), getitimer (86),
/// over the darwin-kernel ItimerCore on the session
/// mach clock. `struct itimerval` is interval then
/// value, each an arm64 timeval (i64 sec, i32 usec,
/// i32 padding), 32 bytes; padding is ignored on the
/// way in and zeroed on the way out. Selector is
/// unsigned (REAL 0, VIRTUAL 1, PROF 2; a negative
/// int is EINVAL) and checked before any copy, so
/// getitimer(bad, NULL) is EINVAL, not EFAULT.
/// setitimer keeps XNU copy order through the core:
/// copy new in (fault EFAULT, old untouched), copy
/// old out (fault EFAULT, timer unchanged), validate
/// (tv_sec 0..=100_000_000, tv_usec 0..<1_000_000;
/// invalid EINVAL, timer unchanged, old already
/// returned), then arm; a zero it_value disarms and
/// a NULL new value is a pure query. Expiry is
/// polled here first so the old/remaining value is
/// truthful past a deadline: one-shots disarm,
/// periodic timers reschedule past missed periods.
/// Honest limits: VIRTUAL and PROF track the same
/// monotonic clock as REAL, not guest CPU time, and
/// the due signal is never delivered (no handler
/// model on this bridge; see the state field), so
/// only the countdown and rescheduling are real.
fn itimer_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    index: u32,
    x: &[u64],
) -> Result<i64, i32> {
    use darwin_kernel::itimer::{ItimerError, Itimerval, ITIMERVAL_SIZE};
    use libsys_fn as f;
    fn errno_of(e: ItimerError) -> i32 {
        match e {
            ItimerError::Invalid => EINVAL,
            ItimerError::Fault => EFAULT,
        }
    }
    let now_us = state.libsys.clock.elapsed_ns() / 1_000;
    // Collect due timers so snapshots past a deadline
    // show the rescheduled/disarmed state. The due
    // signal numbers are dropped: nothing here can
    // deliver them (documented above).
    let _due = state.libsys.itimers.poll(now_us);
    let which = x[0] as u32;
    match index {
        f::GETITIMER => {
            let out = x[1];
            let copy_out = (out != 0).then(|| {
                |value: Itimerval| {
                    core.write_bytes(out, &value.to_bytes())
                        .map_err(|_| ItimerError::Fault)
                }
            });
            state
                .libsys
                .itimers
                .getitimer_opt(which, now_us, copy_out)
                .map(|()| 0)
                .map_err(errno_of)
        }
        f::SETITIMER => {
            // Pre-read the new value without returning
            // early: the core still checks the selector
            // first, so a bad selector with a bad new
            // pointer is EINVAL, and only then does the
            // stored copy-in result fault.
            let new_bytes = (x[1] != 0)
                .then(|| guest_bytes(core, x[1], ITIMERVAL_SIZE));
            let copy_in = new_bytes.map(|bytes| {
                move || {
                    let raw: [u8; ITIMERVAL_SIZE] = bytes
                        .as_slice()
                        .try_into()
                        .map_err(|_| ItimerError::Fault)?;
                    Ok(Itimerval::from_bytes(&raw))
                }
            });
            let old = x[2];
            let copy_out = (old != 0).then(|| {
                |value: Itimerval| {
                    core.write_bytes(old, &value.to_bytes())
                        .map_err(|_| ItimerError::Fault)
                }
            });
            state
                .libsys
                .itimers
                .setitimer(which, now_us, copy_in, copy_out)
                .map(|()| 0)
                .map_err(errno_of)
        }
        _ => Err(ENOSYS),
    }
}

/// Resource limits and path configuration:
/// getdtablesize (89), pathconf (191), fpathconf (192),
/// getrlimit (194), setrlimit (195). `struct rlimit` is
/// two u64 (rlim_cur, rlim_max); RLIM_INFINITY is
/// u64::MAX. Resource indexes are Darwin `sys/resource.h`
/// (CPU 0, FSIZE 1, DATA 2, STACK 3, CORE 4, RSS/AS 5,
/// MEMLOCK 6, NPROC 7, NOFILE 8); anything else is
/// EINVAL, a NULL rlimit pointer EFAULT. NOFILE is the
/// host-grounded pair (fileport), the rest start at
/// RLIM_INFINITY like the round4 batch. setrlimit rules
/// are Darwin's: soft past hard is EINVAL, raising the
/// hard limit is EPERM (one unprivileged guest identity).
/// Honest limit: a lowered limit is recorded and read
/// back, but crossing one raises no SIGXCPU/SIGXFSZ and
/// truncates nothing; there is no such signal model.
/// getdtablesize is the NOFILE soft limit, capped at
/// OPEN_MAX 10240 (the sysconf _SC_OPEN_MAX answer).
/// pathconf/fpathconf answer from the round4 table;
/// the path must exist in the guest view (ENOENT) and
/// the fd must be open (EBADF), an unknown _PC_ name is
/// -1/EINVAL.
fn rlimit_pathconf_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    index: u32,
    x: &[u64],
) -> Result<i64, i32> {
    use libsys_fn as f;
    const RLIMIT_NOFILE: i32 = 8;
    match index {
        f::GETDTABLESIZE => {
            let (soft, _) = state.libsys.nofile_limit.get();
            Ok(soft.min(10240) as i64)
        }
        f::GETRLIMIT | f::SETRLIMIT => {
            let which = x[0] as i32;
            if !(0..=RLIMIT_NOFILE).contains(&which) {
                return Err(EINVAL);
            }
            if x[1] == 0 {
                return Err(EFAULT);
            }
            if index == f::GETRLIMIT {
                let (soft, hard) = if which == RLIMIT_NOFILE {
                    state.libsys.nofile_limit.get()
                } else {
                    state
                        .libsys
                        .rlimits
                        .get(&which)
                        .copied()
                        .unwrap_or((u64::MAX, u64::MAX))
                };
                let mut b = [0u8; 16];
                b[0..8].copy_from_slice(&soft.to_le_bytes());
                b[8..16].copy_from_slice(&hard.to_le_bytes());
                put_bytes(core, x[1], &b);
                Ok(0)
            } else {
                let bytes = guest_bytes(core, x[1], 16);
                if bytes.len() != 16 {
                    return Err(EFAULT);
                }
                let soft = u64::from_le_bytes(bytes[0..8].try_into().unwrap());
                let hard = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
                if soft > hard {
                    return Err(EINVAL);
                }
                let (_, current_hard) = if which == RLIMIT_NOFILE {
                    state.libsys.nofile_limit.get()
                } else {
                    state
                        .libsys
                        .rlimits
                        .get(&which)
                        .copied()
                        .unwrap_or((u64::MAX, u64::MAX))
                };
                if hard > current_hard {
                    return Err(EPERM);
                }
                if which == RLIMIT_NOFILE {
                    state
                        .libsys
                        .nofile_limit
                        .set(soft, hard)
                        .map_err(|_| EINVAL)?;
                } else {
                    state.libsys.rlimits.insert(which, (soft, hard));
                }
                Ok(0)
            }
        }
        f::PATHCONF => {
            if x[0] == 0 {
                return Err(EFAULT);
            }
            let path = read_cstr_lossy(core, x[0]);
            let (host, _) = state.libsys.resolve_path_checked(&path, true)?;
            std::fs::metadata(&host).map_err(|e| errno_of(&e))?;
            let value = darwin_kernel::round4::pathconf_value_for(x[1] as i32);
            if value < 0 {
                Err(EINVAL)
            } else {
                Ok(value)
            }
        }
        f::FPATHCONF => {
            if !state.libsys.fds.contains_key(&(x[0] as i32)) {
                return Err(EBADF);
            }
            let value = darwin_kernel::round4::pathconf_value_for(x[1] as i32);
            if value < 0 {
                Err(EINVAL)
            } else {
                Ok(value)
            }
        }
        _ => Err(ENOSYS),
    }
}

/// POSIX named semaphores: sem_open (268), sem_close
/// (269), sem_unlink (270), sem_wait (271), sem_trywait
/// (272), sem_post (273), over the round5
/// `NamedSemWorld5` (PSEMNAMLEN name cap, SEM_VALUE_MAX
/// post cap, unlink frees the name at once while open
/// handles keep the object). Darwin `O_CREAT`/`O_EXCL`
/// (`sys/fcntl.h`) ride in the oflag argument; the
/// variadic mode/value pair is read from the stack slots
/// on the symbol route (Darwin arm64 variadic) and from
/// x2/x3 on the svc route, whose gate carries no stack.
/// Mode is not modeled: one guest identity (501/20), so
/// there is no second uid to deny. `sem_wait` never
/// blocks a host thread (one guest thread; the round5
/// caller-driven model): at value zero the handle is
/// recorded as a waiter and the call reports EAGAIN,
/// exactly the would-block result `sem_trywait` gives.
/// Failure is -1 with errno, except `sem_open`, whose
/// failure the caller maps to SEM_FAILED, also -1.
fn posix_sem_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    index: u32,
    x: &[u64],
    sp: u64,
) -> Result<i64, i32> {
    use libsys_fn as f;
    fn errno_of(e: darwin_kernel::DarwinError) -> i32 {
        match e {
            darwin_kernel::DarwinError::SystemCall { errno, .. } => errno,
            _ => EINVAL,
        }
    }
    let world = Rc::clone(&state.libsys.posix_sem_world);
    match index {
        f::SEM_OPEN => {
            if x[0] == 0 {
                return Err(EFAULT);
            }
            let name = read_cstr_lossy(core, x[0]);
            let flags = x[1] as i32;
            // Variadic (mode, value): stack slots when the
            // symbol route supplied a stack, x2/x3 on svc.
            let value = if sp != 0 {
                core.read_u64(sp + 8).unwrap_or(0)
            } else {
                x[3]
            } as u32;
            let (_, sem_id) = world
                .borrow_mut()
                .open(&name, flags, value)
                .map_err(errno_of)?;
            let handle = core.data_alloc(32, 8);
            state.libsys.posix_sem_handles.insert(handle, sem_id);
            Ok(handle as i64)
        }
        f::SEM_UNLINK => {
            if x[0] == 0 {
                return Err(EFAULT);
            }
            let name = read_cstr_lossy(core, x[0]);
            world.borrow_mut().unlink(&name).map_err(errno_of)
        }
        f::SEM_CLOSE => {
            let sem_id = state
                .libsys
                .posix_sem_handles
                .remove(&x[0])
                .ok_or(EINVAL)?;
            world.borrow_mut().close(sem_id);
            Ok(0)
        }
        f::SEM_WAIT | f::SEM_TRYWAIT | f::SEM_POST => {
            let sem_id = *state
                .libsys
                .posix_sem_handles
                .get(&x[0])
                .ok_or(EINVAL)?;
            let mut world = world.borrow_mut();
            match index {
                f::SEM_WAIT => world.wait(sem_id, x[0]),
                f::SEM_TRYWAIT => world.trywait(sem_id),
                _ => world.post(sem_id),
            }
            .map_err(errno_of)
        }
        _ => Err(ENOSYS),
    }
}

/// Vector IO: readv (120), writev (121), preadv (540),
/// pwritev (541), all `(fd, iov, iovcnt)` plus `offset`
/// for the positioned pair. The unpositioned pair reuses
/// the bridge `fd_read_errno`/`fd_write_errno` (files,
/// pipes, sockets, stdio, with their EPIPE/EAGAIN/EBADF
/// edges), the same one-read/write-per-iovec order
/// DarwinLayer::readv/writev and GuestFdTable::readv/
/// writev use host-side. The positioned pair is the
/// round4 preadv/pwritev semantics over `FileExt`
/// read_at/write_at: bytes move at `offset` and the
/// descriptor position never changes; a negative offset
/// is EINVAL, an unknown fd EBADF, and a known
/// non-seekable fd (pipe, socket, stdio, directory,
/// kqueue) ESPIPE.
///
/// Partial counts follow the real calls: a short read or
/// write stops the vector and returns what moved; an
/// error after some bytes moved returns that count, and
/// only an error with nothing moved is reported. Guest
/// buffers move in 64 KiB chunks so a large iov_len never
/// forces a matching host allocation; a buffer faulting
/// mid-vector likewise returns the bytes already moved.
fn vector_io_guest(
    state: &mut HleState,
    core: &mut BridgeCore,
    index: u32,
    x: &[u64],
) -> Result<i64, i32> {
    use libsys_fn as f;
    use std::os::unix::fs::FileExt;
    let fd = x[0] as i32;
    let iovecs = parse_iovecs(core, x[1], x[2] as i32)?;
    let positioned = matches!(index, f::PREADV | f::PWRITEV);
    let reading = matches!(index, f::READV | f::PREADV);
    let offset = if positioned {
        let offset = x[3] as i64;
        if offset < 0 {
            return Err(EINVAL);
        }
        offset as u64
    } else {
        0
    };
    // Standard fds exist from process start, as in read/write.
    state.libsys.ensure_files(core);
    if positioned {
        if state.libsys.closed_fds.contains(&fd) {
            return Err(EBADF);
        }
        match state.libsys.fds.get(&fd) {
            Some(Fd::File(_)) => {}
            Some(_) => return Err(ESPIPE),
            None => return Err(EBADF),
        }
    }
    let mut total: u64 = 0;
    for (base, len) in iovecs {
        let mut done: u64 = 0;
        while done < len {
            let chunk = (len - done).min(64 * 1024) as usize;
            let at = base + done;
            let moved = if reading {
                let mut buf = vec![0u8; chunk];
                let result = if positioned {
                    match state.libsys.fds.get(&fd) {
                        Some(Fd::File(file)) => file
                            .read_at(&mut buf, offset + total)
                            .map_err(|e| errno_of(&e)),
                        _ => Err(EBADF),
                    }
                } else {
                    state.libsys.fd_read_errno(fd, &mut buf)
                };
                match result {
                    Ok(0) => return Ok(total as i64),
                    Ok(n) => {
                        if core.write_bytes(at, &buf[..n]).is_err() {
                            return if total > 0 {
                                Ok(total as i64)
                            } else {
                                Err(EFAULT)
                            };
                        }
                        n
                    }
                    Err(e) => {
                        return if total > 0 {
                            Ok(total as i64)
                        } else {
                            Err(e)
                        }
                    }
                }
            } else {
                let bytes = match core.read_bytes(at, chunk) {
                    Ok(bytes) => bytes,
                    Err(_) => {
                        return if total > 0 {
                            Ok(total as i64)
                        } else {
                            Err(EFAULT)
                        }
                    }
                };
                let result = if positioned {
                    match state.libsys.fds.get(&fd) {
                        Some(Fd::File(file)) => file
                            .write_at(&bytes, offset + total)
                            .map_err(|e| errno_of(&e)),
                        _ => Err(EBADF),
                    }
                } else {
                    let HleState {
                        libsys, log_lines, ..
                    } = &mut *state;
                    libsys.fd_write_errno(log_lines, fd, &bytes)
                };
                match result {
                    Ok(0) => return Ok(total as i64),
                    Ok(n) => n,
                    Err(e) => {
                        return if total > 0 {
                            Ok(total as i64)
                        } else {
                            Err(e)
                        }
                    }
                }
            };
            total += moved as u64;
            done += moved as u64;
            if moved < chunk {
                // Short read/write stops the vector.
                return Ok(total as i64);
            }
        }
    }
    Ok(total as i64)
}

fn fd_meta(state: &HleState, fd: i32) -> Option<std::fs::Metadata> {
    match state.libsys.fds.get(&fd) {
        Some(Fd::File(file)) => file.metadata().ok(),
        Some(Fd::Dir(path)) => std::fs::metadata(path).ok(),
        Some(Fd::Stdout) | Some(Fd::Stderr) | Some(Fd::Stdin) => {
            std::fs::metadata("/dev/null").ok()
        }
        _ => None,
    }
}

/// `setattrlist` / `fsetattrlist` / `setattrlistat`
/// against the host filesystem. Validation,
/// authorization, and planning run in darwin-kernel's
/// XNU-semantics core (`setattrlist::plan_setattr`);
/// this bridge resolves the target, reads its current
/// attributes (mode and times from the host file,
/// owner/group/flags from the override store, since
/// the host cannot hold them), and applies the plan:
/// times first, then mode, then the override store, so
/// a host failure leaves the least partial state. The
/// guest owner defaults to `mobile` (501:20) in the
/// sandbox and root (0:0) under the system image.
fn setattrlist_guest(
    state: &mut HleState,
    core: &BridgeCore,
    index: u32,
    x: &[u64],
) -> Result<(), i32> {
    use darwin_kernel::files::{FileAttrs, AT_FDCWD};
    use darwin_kernel::setattrlist::{
        plan_setattr, AttrList, GuestCred, FSOPT_NOFOLLOW,
    };
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    // Argument positions differ per entry point.
    let (alist_at, buf_at, size_at, options_at) = match index {
        libsys_fn::SETATTRLISTAT => (2usize, 3usize, 4usize, 5usize),
        _ => (1usize, 2usize, 3usize, 4usize),
    };
    let options = x[options_at] as u32;
    let buf_size = x[size_at] as usize;

    // Resolve and hold the target first, as XNU does:
    // lookup errors beat a bad attrlist pointer. The
    // held target is the host path plus, for the fd
    // form, the descriptor itself (re-looked-up at
    // apply time so the borrow stays short).
    let raw_path = match index {
        libsys_fn::SETATTRLISTAT => read_setattr_path(core, x[1])?,
        libsys_fn::SETATTRLIST => read_setattr_path(core, x[0])?,
        _ => String::new(),
    };
    let mut held_fd: Option<i32> = None;
    let (host, under_system) = match index {
        libsys_fn::FSETATTRLIST => {
            let fd = x[0] as i32;
            match state.libsys.fds.get(&fd) {
                None => return Err(EBADF),
                Some(Fd::File(_)) => {
                    held_fd = Some(fd);
                    (PathBuf::new(), false)
                }
                Some(Fd::Dir(path)) => (path.clone(), false),
                Some(Fd::PipeRead(_)) | Some(Fd::PipeWrite(_)) => {
                    return Err(EINVAL)
                }
                Some(Fd::Stdin) | Some(Fd::Stdout) | Some(Fd::Stderr) => {
                    return Err(EINVAL)
                }
                Some(Fd::Socket(_)) | Some(Fd::Kqueue(_)) => {
                    return Err(EINVAL)
                }
            }
        }
        libsys_fn::SETATTRLISTAT => {
            let dirfd = x[0] as i32;
            darwin_kernel::setattrlist::check_lookup_options(options)
                .map_err(|_| ENOTSUP)?;
            if raw_path.starts_with('/') || dirfd == AT_FDCWD {
                state.libsys.resolve_path_checked(&raw_path, options & FSOPT_NOFOLLOW == 0)?
            } else {
                match state.libsys.fds.get(&dirfd) {
                    None => return Err(EBADF),
                    Some(Fd::Dir(base)) => {
                        // Join lexically, clamped at the
                        // directory: `..` cannot escape it.
                        let mut parts: Vec<&str> =
                            base.to_str().unwrap_or("").split('/').collect();
                        let floor = parts.len();
                        for part in raw_path.split('/') {
                            match part {
                                "" | "." => {}
                                ".." => {
                                    if parts.len() > floor {
                                        parts.pop();
                                    }
                                }
                                p => parts.push(p),
                            }
                        }
                        (PathBuf::from(parts.join("/")), false)
                    }
                    Some(_) => return Err(ENOTDIR),
                }
            }
        }
        _ => {
            darwin_kernel::setattrlist::check_lookup_options(options)
                .map_err(|_| ENOTSUP)?;
            state.libsys.resolve_path_checked(&raw_path, options & FSOPT_NOFOLLOW == 0)?
        }
    };

    // Current attributes from the held target. A
    // trailing slash names a directory.
    let meta = if let Some(fd) = held_fd {
        match state.libsys.fds.get(&fd) {
            Some(Fd::File(file)) => file.metadata().map_err(|e| errno_of(&e))?,
            _ => return Err(EBADF),
        }
    } else {
        let dir_only = raw_path.len() > 1 && raw_path.ends_with('/');
        let meta = if options & FSOPT_NOFOLLOW != 0 && !dir_only {
            std::fs::symlink_metadata(&host)
        } else {
            std::fs::metadata(&host)
        }
        .map_err(|e| errno_of(&e))?;
        if dir_only && !meta.is_dir() {
            return Err(ENOTDIR);
        }
        meta
    };
    let key = (meta.dev(), meta.ino());
    let (def_uid, def_gid) = if under_system { (0, 0) } else { (501, 20) };
    let (uid, gid, flags) = state
        .libsys
        .attr_overrides
        .get(&key)
        .copied()
        .unwrap_or((def_uid, def_gid, 0));
    let current = FileAttrs {
        uid,
        gid,
        mode: meta.mode() & 0o7777,
        flags,
        atime: (meta.atime(), meta.atime_nsec()),
        mtime: (meta.mtime(), meta.mtime_nsec()),
        ctime: (meta.ctime(), meta.ctime_nsec()),
    };

    // Copy in the attrlist and buffer.
    let alist_bytes = core
        .read_bytes(x[alist_at], AttrList::GUEST_SIZE)
        .map_err(|_| EFAULT)?;
    let al = AttrList::from_guest_bytes(&alist_bytes).ok_or(EFAULT)?;
    let buf = if buf_size == 0 || buf_size > 8192 {
        Vec::new()
    } else {
        core.read_bytes(x[buf_at], buf_size)
            .map_err(|_| EFAULT)?
    };

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| (d.as_secs() as i64, d.subsec_nanos() as i64))
        .unwrap_or((0, 0));
    let new = plan_setattr(
        &current,
        &al,
        &buf,
        buf_size,
        options,
        &GuestCred::mobile(),
        now,
    )
    .map_err(|e| match e {
        darwin_kernel::DarwinError::SystemCall { errno, .. } => errno,
        _ => EINVAL,
    })?;
    if new == current {
        return Ok(());
    }

    // Apply: times, then mode, then the override store.
    let to_system_time = |(sec, nsec): (i64, i64)| {
        if sec >= 0 {
            UNIX_EPOCH + std::time::Duration::new(sec as u64, nsec as u32)
        } else {
            UNIX_EPOCH
                - std::time::Duration::new((-sec - 1) as u64, (1_000_000_000 - nsec) as u32)
        }
    };
    if new.atime != current.atime || new.mtime != current.mtime {
        let times = std::fs::FileTimes::new()
            .set_accessed(to_system_time(new.atime))
            .set_modified(to_system_time(new.mtime));
        let result = match held_fd {
            Some(fd) => match state.libsys.fds.get(&fd) {
                Some(Fd::File(file)) => file.set_times(times),
                _ => return Err(EBADF),
            },
            None => std::fs::File::open(&host).and_then(|f| f.set_times(times)),
        };
        result.map_err(|e| errno_of(&e))?;
    }
    if new.mode != current.mode {
        let perms = std::fs::Permissions::from_mode(new.mode);
        let result = match held_fd {
            Some(fd) => match state.libsys.fds.get(&fd) {
                Some(Fd::File(file)) => file.set_permissions(perms),
                _ => return Err(EBADF),
            },
            None => std::fs::set_permissions(&host, perms),
        };
        result.map_err(|e| errno_of(&e))?;
    }
    state
        .libsys
        .attr_overrides
        .insert(key, (new.uid, new.gid, new.flags));
    Ok(())
}

/// Read a setattrlist path with the MAXPATHLEN copy-in
/// bound: no NUL within 1024 bytes is `ENAMETOOLONG`.
fn read_setattr_path(core: &BridgeCore, addr: u64) -> Result<String, i32> {
    let bytes = read_cstr_bytes(core, addr, 1025);
    if bytes.len() >= 1024 {
        return Err(ENAMETOOLONG);
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

// --- socket helpers (network-egress slice) ---

type SockRc = Rc<std::cell::RefCell<crate::guest_sockets::GuestSocket>>;
type KqueueRc = Rc<std::cell::RefCell<darwin_kernel::events::Kqueue>>;

fn sock_of(state: &HleState, fd: i32) -> Result<SockRc, i32> {
    match state.libsys.fds.get(&fd) {
        Some(Fd::Socket(sock)) => Ok(Rc::clone(sock)),
        Some(_) => Err(crate::guest_sockets::ENOTSOCK),
        None => Err(EBADF),
    }
}

fn kqueue_of(state: &HleState, fd: i32) -> Result<KqueueRc, i32> {
    match state.libsys.fds.get(&fd) {
        Some(Fd::Kqueue(kq)) => Ok(Rc::clone(kq)),
        Some(_) => Err(crate::guest_sockets::EINVAL),
        None => Err(EBADF),
    }
}

fn read_sockaddr(
    core: &BridgeCore,
    addr: u64,
    len: u64,
) -> Result<crate::guest_sockets::GuestAddr, i32> {
    if addr == 0 || len < 2 {
        return Err(crate::guest_sockets::EINVAL);
    }
    let bytes = core
        .read_bytes(addr, (len as usize).min(128))
        .map_err(|_| crate::guest_sockets::EFAULT)?;
    crate::guest_sockets::parse_sockaddr(&bytes)
}

fn write_sockaddr(
    core: &mut BridgeCore,
    addr: u64,
    len_ptr: u64,
    guest: &crate::guest_sockets::GuestAddr,
) {
    if addr == 0 || len_ptr == 0 {
        return;
    }
    let bytes = crate::guest_sockets::format_sockaddr(guest);
    let capacity = core.read_bytes(len_ptr, 4).ok().map_or(0, |b| {
        u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize
    });
    let write_len = capacity.min(bytes.len());
    if write_len > 0 {
        let _ = core.write_bytes(addr, &bytes[..write_len]);
    }
    let _ = core.write_bytes(len_ptr, &(bytes.len() as u32).to_le_bytes());
}

/// Host path for a guest AF_UNIX path: resolved into the
/// sandbox like any guest file path, parent created.
fn unix_host_path(state: &mut HleState, guest_path: &str) -> PathBuf {
    let (host, _) = state.libsys.resolve_path(guest_path);
    if let Some(parent) = host.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    host
}

/// Readiness for kqueue/poll/select: (ready, bytes for
/// EVFILT_READ data). Depth caps kqueue-on-kqueue chains.
fn fd_readable(state: &HleState, fd: i32, depth: u32) -> (bool, i64) {
    match state.libsys.fds.get(&fd) {
        Some(Fd::Socket(sock)) => {
            let sock = Rc::clone(sock);
            let mut sock = sock.borrow_mut();
            (sock.readable(), sock.readable_bytes())
        }
        Some(Fd::PipeRead(id)) => match state.libsys.pipes.get(id) {
            Some(buf) => (!buf.is_empty(), buf.len() as i64),
            None => (true, 0),
        },
        Some(Fd::File(_)) => (true, 1),
        Some(Fd::Kqueue(kq)) => {
            if depth > 2 {
                return (false, 0);
            }
            let kq = Rc::clone(kq);
            let now = state.libsys.clock.elapsed_ns() / 1_000_000;
            let readable = |ident: u64| fd_readable(state, ident as i32, depth + 1).0;
            let writable = |ident: u64| fd_writable(state, ident as i32, depth + 1);
            let pending = kq.borrow_mut().pending(now, &readable, &writable);
            (!pending.is_empty(), pending.len() as i64)
        }
        Some(Fd::Stdin) => (false, 0),
        _ => (false, 0),
    }
}

fn fd_writable(state: &HleState, fd: i32, _depth: u32) -> bool {
    match state.libsys.fds.get(&fd) {
        Some(Fd::Socket(sock)) => {
            let sock = Rc::clone(sock);
            let ready = sock.borrow_mut().writable();
            ready
        }
        Some(Fd::PipeWrite(_)) => true,
        Some(Fd::File(_)) | Some(Fd::Stdout) | Some(Fd::Stderr) => true,
        _ => false,
    }
}

fn fd_exception(state: &HleState, fd: i32) -> bool {
    match state.libsys.fds.get(&fd) {
        Some(Fd::Socket(sock)) => {
            let sock = Rc::clone(sock);
            let err = sock.borrow_mut().pending_error();
            err != 0
        }
        _ => false,
    }
}

/// The libSystem C-function handler. Indices 396+ (see
/// libsys_fn) and MATH_BASE+kind for math symbols.
// --- CFRuntime ---
//
// Instances carry a CFRuntimeBase header: _cfisa at +0
// (the guest CFRuntimeClass struct address) and _cfinfoa
// at +8 with the type ID in bits 16..31 and the refcount
// in bits 32..63. Extra bytes follow at +16, zeroed.

fn cf_info(type_id: u64, rc: u32) -> u64 {
    ((rc as u64) << 32) | (type_id << 16)
}

fn cf_register_class(cell: &HleCell, core: &BridgeCore, class_ptr: u64) -> u64 {
    if class_ptr == 0 {
        return 0;
    }
    {
        let state = cell.borrow();
        if let Some((i, _)) = state
            .libsys
            .cf_classes
            .iter()
            .enumerate()
            .find(|(_, c)| c.class_addr == class_ptr)
        {
            return (i + 1) as u64;
        }
    }
    let read = |off: u64| core.read_u64(class_ptr + off).unwrap_or(0);
    let version = read(0);
    let name = read_cstr_lossy(core, read(8));
    let class = CfClass {
        name,
        class_addr: class_ptr,
        version,
        init: read(16),
        copy: read(24),
        finalize: read(32),
        equal: read(40),
        hash: read(48),
        fmt_desc: read(56),
        debug_desc: read(64),
        reclaim: if version != 0 { read(72) } else { 0 },
        refcount_cb: if version != 0 { read(80) } else { 0 },
    };
    let mut state = cell.borrow_mut();
    state.libsys.cf_classes.push(class);
    let id = state.libsys.cf_classes.len() as u64;
    if std::env::var_os("IOS_RUNTIME_TRACE").is_some() {
        let c = &state.libsys.cf_classes[(id - 1) as usize];
        eprintln!(
            "trace: cf register id={} name={:?} addr={:#x} version={} init={:#x} finalize={:#x}",
            id, c.name, c.class_addr, c.version, c.init, c.finalize
        );
    }
    id
}

fn cf_class_by_id(cell: &HleCell, type_id: u64) -> Option<CfClass> {
    if type_id == 0 {
        return None;
    }
    let state = cell.borrow();
    state
        .libsys
        .cf_classes
        .get((type_id - 1) as usize)
        .cloned()
}

fn cf_create_instance(
    cell: &HleCell,
    core: &mut BridgeCore,
    type_id: u64,
    extra: u64,
) -> Result<u64, BridgeError> {
    let Some(class) = cf_class_by_id(cell, type_id) else {
        return Ok(0);
    };
    if extra > 64 * 1024 * 1024 {
        return Ok(0);
    }
    let size = 16 + extra;
    let addr = {
        let mut state = cell.borrow_mut();
        let addr = state.libsys.heap_alloc(core, size, 16);
        if addr == 0 {
            return Ok(0);
        }
        state
            .libsys
            .cf_instances
            .insert(addr, CfInstance { type_id, rc: 1 });
        addr
    };
    core.mark_cf_live(addr);
    let zeros = vec![0u8; size.min(1 << 24) as usize];
    put_bytes(core, addr, &zeros);
    core.write_u64(addr, class.class_addr);
    core.write_u64(addr + 8, cf_info(type_id, 1));
    if std::env::var_os("IOS_RUNTIME_TRACE").is_some() {
        eprintln!(
            "trace: cf create type={} name={:?} addr={:#x} extra={} init={:#x}",
            type_id, class.name, addr, extra, class.init
        );
    }
    if class.init != 0 {
        core.call_guest_fn(class.init, &[addr], &[])?;
    }
    Ok(addr)
}

fn cf_retain_instance(cell: &HleCell, core: &mut BridgeCore, addr: u64) -> Option<u64> {
    let type_id = {
        let state = cell.borrow();
        state.libsys.cf_instances.get(&addr)?.type_id
    };
    core.retain(addr);
    let rc = core.refcount(addr).max(0) as u32;
    eprintln!("CFRETAIN addr={addr:#x} type={type_id} rc={rc}");
    {
        let mut state = cell.borrow_mut();
        if let Some(inst) = state.libsys.cf_instances.get_mut(&addr) {
            inst.rc = rc;
        }
    }
    core.write_u64(addr + 8, cf_info(type_id, rc));
    Some(addr)
}

fn cf_release_instance(
    cell: &HleCell,
    core: &mut BridgeCore,
    addr: u64,
) -> Result<bool, BridgeError> {
    let type_id = {
        let state = cell.borrow();
        let Some(inst) = state.libsys.cf_instances.get(&addr) else {
            return Ok(false);
        };
        if inst.rc == u32::MAX {
            return Ok(true);
        }
        inst.type_id
    };
    // One shared refcount (BridgeCore) serves objc_retain,
    // swift_retain via objc_retain, and CFRetain/CFRelease:
    // a Swift reference retained through objc_retain keeps
    // the CF instance alive against CFRelease.
    eprintln!("CFRELEASE addr={addr:#x} type={type_id} rc_before={}", core.refcount(addr));
    match core.release(addr) {
        Some((class, _)) if class == "__cf__" => {
            eprintln!("CFFINALIZE addr={addr:#x} type={type_id}");
            cf_finalize_instance(cell, core, addr)?;
        }
        _ => {
            let rc = core.refcount(addr).max(0) as u32;
            {
                let mut state = cell.borrow_mut();
                if let Some(inst) = state.libsys.cf_instances.get_mut(&addr) {
                    inst.rc = rc;
                }
            }
            core.write_u64(addr + 8, cf_info(type_id, rc));
        }
    }
    Ok(true)
}

/// Run a CFRuntime instance's finalize/reclaim and free
/// its block. Called when the shared refcount reaches
/// zero, from CFRelease and from the dispatcher's dealloc
/// hook (objc_release path).
pub fn cf_finalize_instance(
    cell: &HleCell,
    core: &mut BridgeCore,
    addr: u64,
) -> Result<(), BridgeError> {
    eprintln!("CFFINALIZE-ENTRY addr={addr:#x}");
    let class = {
        let mut state = cell.borrow_mut();
        let Some(inst) = state.libsys.cf_instances.remove(&addr) else {
            return Ok(());
        };
        state
            .libsys
            .cf_classes
            .get((inst.type_id - 1) as usize)
            .cloned()
    };
    core.unmark_cf_live(addr);
    if let Some(class) = class {
        if class.finalize != 0 {
            core.call_guest_fn(class.finalize, &[addr], &[])?;
        }
        if class.reclaim != 0 {
            core.call_guest_fn(class.reclaim, &[addr], &[])?;
            return Ok(());
        }
    }
    let mut state = cell.borrow_mut();
    state.libsys.heap_free_block(addr);
    Ok(())
}

fn cf_instance_type(cell: &HleCell, addr: u64) -> Option<u64> {
    let state = cell.borrow();
    state.libsys.cf_instances.get(&addr).map(|i| i.type_id)
}

fn cf_string_type_id(cell: &HleCell, core: &mut BridgeCore) -> u64 {
    {
        let state = cell.borrow();
        if state.libsys.cf_string_type_id != 0 {
            return state.libsys.cf_string_type_id;
        }
    }
    let name_addr = core.data_alloc(16, 1);
    write_cstr(core, name_addr, "CFString", 16);
    let class_addr = core.data_alloc(88, 8);
    core.write_u64(class_addr, 0);
    core.write_u64(class_addr + 8, name_addr);
    let mut state = cell.borrow_mut();
    state.libsys.cf_classes.push(CfClass {
        name: "CFString".to_string(),
        class_addr,
        version: 0,
        init: 0,
        copy: 0,
        finalize: 0,
        equal: 0,
        hash: 0,
        fmt_desc: 0,
        debug_desc: 0,
        reclaim: 0,
        refcount_cb: 0,
    });
    let id = state.libsys.cf_classes.len() as u64;
    state.libsys.cf_string_type_id = id;
    id
}

fn cf_make_string(
    cell: &HleCell,
    core: &mut BridgeCore,
    text: &str,
) -> Result<u64, BridgeError> {
    let type_id = cf_string_type_id(cell, core);
    let bytes = text.as_bytes();
    let addr = cf_create_instance(cell, core, type_id, 8 + bytes.len() as u64)?;
    if addr == 0 {
        return Ok(0);
    }
    core.write_u64(addr + 16, bytes.len() as u64);
    put_bytes(core, addr + 24, bytes);
    Ok(addr)
}

/// Decode a Swift String value from its two guts words
/// (small inline, native/shared storage, or NSString-backed).
fn decode_swift_string(core: &BridgeCore, w0: u64, w1: u64) -> String {
    match (w1 >> 60) & 0xf {
        0xe => {
            let count = ((w1 >> 56) & 0xf) as usize;
            let mut bytes = Vec::with_capacity(count);
            bytes.extend_from_slice(&w0.to_le_bytes());
            bytes.extend_from_slice(&(w1 & 0x00ff_ffff_ffff_ffff).to_le_bytes()[..7]);
            bytes.truncate(count);
            String::from_utf8_lossy(&bytes).into_owned()
        }
        0xa | 0xb => {
            let count_flags = core.read_u64(w0 + 24).unwrap_or(0);
            let count = (count_flags >> 1) as usize;
            let start = if (w1 >> 60) & 0xf == 0xb {
                core.read_u64(w0 + 32).unwrap_or(0) as usize
            } else {
                0
            };
            let bytes = core
                .read_bytes(w0 + 32 + start as u64, count.min(1 << 20))
                .unwrap_or_default();
            String::from_utf8_lossy(&bytes).into_owned()
        }
        _ => String::new(),
    }
}

fn cf_string_bytes(cell: &HleCell, core: &BridgeCore, addr: u64) -> Option<Vec<u8>> {
    let type_id = cf_instance_type(cell, addr)?;
    let string_id = {
        let state = cell.borrow();
        state.libsys.cf_string_type_id
    };
    if string_id == 0 || type_id != string_id {
        return None;
    }
    let len = core.read_u64(addr + 16).unwrap_or(0) as usize;
    Some(guest_bytes(core, addr + 24, len.min(1 << 20)))
}

pub fn call_libsys_fn(
    cell: &HleCell,
    core: &mut BridgeCore,
    index: u32,
    gate: &mut DirectGate,
) -> Result<(), BridgeError> {
    use libsys_fn as f;
    let x = gate.x;
    if std::env::var_os("IOS_RUNTIME_TRACE").is_some() {
        eprintln!("trace: libsys {} x0={:#x} x1={:#x} x2={:#x} lr={:#x}", index, x[0], x[1], x[2], gate.lr);
    }
    if index == f::OS_UNFAIR_LOCK_LOCK {
        use std::sync::atomic::{AtomicU64, Ordering};
        static LOCK_CALLS: AtomicU64 = AtomicU64::new(0);
        let n = LOCK_CALLS.fetch_add(1, Ordering::Relaxed);
        if n % 20000 == 0 && n > 0 {
            eprintln!("lockwatch: {} locks, x0={:#x} lr={:#x}", n, x[0], gate.lr);
        }
        if n > 60000 {
            eprintln!("lockwatch: aborting at {} locks, x0={:#x} lr={:#x}", n, x[0], gate.lr);
            let base = gate as *const _ as *const u8;
            let mut fp = unsafe { std::ptr::read_unaligned(base.add(320) as *const u64) };
            let mut frames: Vec<u64> = Vec::new();
            for depth in 0..24 {
                if fp == 0 {
                    break;
                }
                let ret = core.read_u64(fp + 8).unwrap_or(0);
                eprintln!("lockwatch: frame {} fp={:#x} ret={:#x}", depth, fp, ret);
                frames.push(fp);
                fp = core.read_u64(fp).unwrap_or(0);
            }
            // Dump qwords below frame 2 (inside
            // _swift_getGenericMetadata): the descriptor
            // pointer lives in a callee-saved register slot.
            // Resolve candidate descriptors to names.
            if let Some(f2) = frames.get(2) {
                for i in 0..40u64 {
                    let addr = f2.wrapping_sub(320 - i * 8);
                    let v = core.read_u64(addr).unwrap_or(0);
                    if v == 0 {
                        continue;
                    }
                    let mut name = String::new();
                    if let Ok(rel) = core.read_u64(v + 8) {
                        let rel32 = (rel & 0xffff_ffff) as u32 as i32 as i64;
                        let name_addr = (v + 8).wrapping_add(rel32 as u64);
                        if let Ok(bytes) = core.read_bytes(name_addr, 48) {
                            let end = bytes.iter().position(|b| *b == 0).unwrap_or(0);
                            if end > 0 && bytes[..end].iter().all(|b| (0x20..0x7f).contains(b)) {
                                name = String::from_utf8_lossy(&bytes[..end]).into_owned();
                            }
                        }
                    }
                    eprintln!("lockwatch: stack[{i}] @{addr:#x} = {v:#x} {name}");
                }
            }
            // Dump the UIHostingController specialization
            // metadata (classpair addr from earlier logs).
            for meta in [0x7c04fc8e8u64] {
                let words: Vec<String> = (0..20)
                    .map(|i| format!("{:#x}", core.read_u64(meta + i * 8).unwrap_or(0)))
                    .collect();
                eprintln!("lockwatch: meta {meta:#x} [{}]", words.join(", "));
                let data = core.read_u64(meta + 32).unwrap_or(0);
                let ro = data & !7;
                let ro_flags = core.read_u64(ro).unwrap_or(0) as u32;
                eprintln!("lockwatch: meta ro {ro:#x} flags {ro_flags:#x}");
            }
            // Identify the image owning gate.lr: scan down to the
            // Mach-O header (magic at image base = slide cursor).
            let mut base = gate.lr & !0x3fff;
            for _ in 0..20000 {
                let magic = core.read_u64(base).unwrap_or(0) as u32;
                if magic == 0xfeedfacf {
                    break;
                }
                if base == 0 {
                    break;
                }
                base -= 0x4000;
            }
            eprintln!("lockwatch: lr image base={:#x} offset={:#x}", base, gate.lr - base);
            if let Ok(hdr) = core.read_bytes(base, 4096) {
                let ncmds = u32::from_le_bytes(hdr[16..20].try_into().unwrap_or([0; 4])) as usize;
                let mut off = 32usize;
                for _ in 0..ncmds.min(64) {
                    if off + 8 > hdr.len() {
                        break;
                    }
                    let cmd = u32::from_le_bytes(hdr[off..off + 4].try_into().unwrap_or([0; 4]));
                    let size = u32::from_le_bytes(hdr[off + 4..off + 8].try_into().unwrap_or([0; 4])) as usize;
                    if size < 8 {
                        break;
                    }
                    if cmd == 0xd && off + 24 <= hdr.len() {
                        let name_off = u32::from_le_bytes(hdr[off + 8..off + 12].try_into().unwrap_or([0; 4])) as usize;
                        let start = off + name_off;
                        if start < hdr.len() {
                            let end = hdr[start..].iter().position(|b| *b == 0).map(|p| start + p).unwrap_or(hdr.len());
                            eprintln!("lockwatch: lr image {}", String::from_utf8_lossy(&hdr[start..end]));
                        }
                    }
                    off += size;
                }
            }
            return Err(BridgeError::Dispatch("unfair lock loop".into()));
        }
    }
    if (f::MATH_BASE..f::MATH_BASE + 160).contains(&index) {
        return eval_math(core, index - f::MATH_BASE, gate);
    }
    if (f::OBJC_RETAIN_X_BASE..f::OBJC_RETAIN_X_BASE + 29).contains(&index) {
        let obj = objc_runtime::direct::saved_reg(gate, index - f::OBJC_RETAIN_X_BASE);
        if obj != 0 && cf_retain_instance(cell, core, obj).is_none() {
            core.retain(obj);
        }
        ret(gate, obj);
        return Ok(());
    }
    if (f::OBJC_RELEASE_X_BASE..f::OBJC_RELEASE_X_BASE + 29).contains(&index) {
        let obj = objc_runtime::direct::saved_reg(gate, index - f::OBJC_RELEASE_X_BASE);
        if obj != 0 && !cf_release_instance(cell, core, obj)? {
            core.release(obj);
        }
        ret(gate, 0);
        return Ok(());
    }
    match index {
        // --- heap ---
        f::MALLOC => {
            let mut state = cell.borrow_mut();
            let addr = state.libsys.heap_alloc(core, x[0], 16);
            if addr == 0 {
                fail(core, &mut state, gate, ENOMEM);
            } else {
                ret(gate, addr);
            }
        }
        f::CALLOC => {
            let mut state = cell.borrow_mut();
            let total = x[0].saturating_mul(x[1]);
            let addr = state.libsys.heap_alloc(core, total, 16);
            if addr == 0 {
                fail(core, &mut state, gate, ENOMEM);
            } else {
                let zeros = vec![0u8; total.min(1 << 24) as usize];
                if total > 0 {
                    put_bytes(core, addr, &zeros);
                }
                ret(gate, addr);
            }
        }
        f::REALLOC => {
            let mut state = cell.borrow_mut();
            let (ptr, size) = (x[0], x[1]);
            if (0xf10102f00..0xf10103000).contains(&ptr) {
                eprintln!("HEAPREALLOC ptr={ptr:#x} size={size:#x} old={:#x}", state.libsys.heap_size_of(ptr));
            }
            if ptr == 0 {
                let addr = state.libsys.heap_alloc(core, size, 16);
                ret(gate, addr);
                return Ok(());
            }
            if size == 0 {
                state.libsys.heap_free_block(ptr);
                ret(gate, 0);
                return Ok(());
            }
            let old_size = state.libsys.heap_size_of(ptr);
            if size <= old_size {
                // Shrink in place; free a large tail. The
                // block total spans from the block base
                // (which may precede ptr by an alignment
                // front), so the freed tail starts at
                // base + front + size,
                // not ptr + size with a total-relative tail.
                if let Some(entry) = state.libsys.heap_used.get_mut(&ptr) {
                    let front = ptr - entry.1;
                    let needed = front + size;
                    let tail = entry.2.saturating_sub(needed);
                    entry.0 = size;
                    if tail >= 32 {
                        let free_addr = entry.1 + needed;
                        entry.2 = needed;
                        state.libsys.heap_free.push((free_addr, tail));
                    }
                }
                ret(gate, ptr);
                return Ok(());
            }
            let addr = state.libsys.heap_alloc(core, size, 16);
            if addr == 0 {
                fail(core, &mut state, gate, ENOMEM);
                return Ok(());
            }
            let copy_len = old_size.min(size) as usize;
            let bytes = guest_bytes(core, ptr, copy_len);
            put_bytes(core, addr, &bytes);
            state.libsys.heap_free_block(ptr);
            ret(gate, addr);
        }
        f::FREE => {
            let mut state = cell.borrow_mut();
            if x[0] != 0 {
                state.libsys.heap_free_block(x[0]);
            }
            ret(gate, 0);
        }
        f::POSIX_MEMALIGN => {
            let mut state = cell.borrow_mut();
            let align = x[1];
            if align < 8 || !align.is_power_of_two() {
                ret(gate, EINVAL as u64);
                return Ok(());
            }
            let addr = state.libsys.heap_alloc(core, x[2], align);
            if addr == 0 {
                ret(gate, ENOMEM as u64);
            } else {
                core.write_u64(x[0], addr);
                ret(gate, 0);
            }
        }
        f::ALIGNED_ALLOC => {
            let mut state = cell.borrow_mut();
            let addr = state.libsys.heap_alloc(core, x[1], x[0].max(16));
            ret(gate, addr);
        }
        f::MALLOC_SIZE => {
            let state = cell.borrow();
            ret(gate, state.libsys.heap_size_of(x[0]));
        }
        f::MALLOC_GOOD_SIZE => {
            ret(gate, x[0].max(16).div_ceil(16) * 16);
        }
        f::VALLOC => {
            let mut state = cell.borrow_mut();
            let addr = state.libsys.heap_alloc(core, x[0], 16384);
            ret(gate, addr);
        }
        f::MALLOC_DEFAULT_ZONE => {
            ret(gate, core.data_slot(&[0x5au8; 8]));
        }
        f::MALLOC_ZONE_MALLOC => {
            let mut state = cell.borrow_mut();
            ret(gate, state.libsys.heap_alloc(core, x[1], 16));
        }
        f::MALLOC_ZONE_CALLOC => {
            let mut state = cell.borrow_mut();
            let total = x[1].saturating_mul(x[2]);
            let addr = state.libsys.heap_alloc(core, total, 16);
            if addr != 0 && total > 0 {
                let zeros = vec![0u8; total.min(1 << 24) as usize];
                put_bytes(core, addr, &zeros);
            }
            ret(gate, addr);
        }
        f::MALLOC_ZONE_REALLOC => {
            gate.x[0] = x[1];
            gate.x[1] = x[2];
            return call_libsys_fn(cell, core, f::REALLOC, gate);
        }
        f::MALLOC_ZONE_FREE => {
            let mut state = cell.borrow_mut();
            if x[1] != 0 {
                state.libsys.heap_free_block(x[1]);
            }
            ret(gate, 0);
        }
        f::ERROR_FN => {
            let mut state = cell.borrow_mut();
            ret(gate, state.libsys.errno_addr(core));
        }
        // --- file IO ---
        f::WRITE => {
            let bytes = guest_bytes(core, x[1], x[2] as usize);
            let mut state = cell.borrow_mut();
            // Standard fds exist from process start: a raw
            // write(1) before any stdio call must land.
            state.libsys.ensure_files(core);
            let HleState { libsys, log_lines, .. } = &mut *state;
            match libsys.fd_write_errno(log_lines, x[0] as i32, &bytes) {
                Ok(n) => ret_i64(gate, n as i64),
                Err(e) => {
                    state.libsys.set_errno(core, e);
                    ret_i64(gate, -1);
                }
            }
        }
        f::READ => {
            let mut buf = vec![0u8; x[2] as usize];
            let mut state = cell.borrow_mut();
            state.libsys.ensure_files(core);
            match state.libsys.fd_read_errno(x[0] as i32, &mut buf) {
                Ok(n) => {
                    if n > 0 {
                        put_bytes(core, x[1], &buf[..n]);
                    }
                    ret_i64(gate, n as i64);
                }
                Err(e) => {
                    state.libsys.set_errno(core, e);
                    ret_i64(gate, -1);
                }
            }
        }
        f::OPEN => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            match open_guest_path(&mut state, &path, x[1] as u32) {
                Ok(fd) => {
                    let flags = x[1] as i32;
                    state.libsys.fd_flags.insert(
                        fd,
                        FdFlags {
                            cloexec: flags & O_CLOEXEC != 0,
                            clofork: flags & O_CLOFORK != 0,
                            nonblock: flags & O_NONBLOCK != 0,
                        },
                    );
                    ret_i64(gate, fd as i64);
                }
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        // BSD *at family: one helper over the non-*at
        // handlers' filesystem view (see at_family_guest).
        f::OPENAT
        | f::RENAMEAT
        | f::FACCESSAT
        | f::FCHMODAT
        | f::FCHOWNAT
        | f::FSTATAT
        | f::LINKAT
        | f::UNLINKAT
        | f::READLINKAT
        | f::SYMLINKAT
        | f::MKDIRAT => {
            let mut state = cell.borrow_mut();
            match at_family_guest(&mut state, core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        // Vector IO: one helper over fd_read_errno/
        // fd_write_errno and FileExt read_at/write_at
        // (see vector_io_guest).
        f::READV | f::WRITEV | f::PREADV | f::PWRITEV => {
            let mut state = cell.borrow_mut();
            match vector_io_guest(&mut state, core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETXATTR | f::FGETXATTR | f::SETXATTR | f::FSETXATTR | f::REMOVEXATTR
        | f::FREMOVEXATTR | f::LISTXATTR | f::FLISTXATTR => {
            let mut state = cell.borrow_mut();
            match xattr_guest(&mut state, core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::CLOSE => {
            let mut state = cell.borrow_mut();
            let fd = x[0] as i32;
            state.libsys.release_fd(fd);
            if state.libsys.fds.remove(&fd).is_some() {
                if fd <= 2 {
                    state.libsys.closed_fds.insert(fd);
                }
                ret(gate, 0);
            } else {
                fail(core, &mut state, gate, EBADF);
            }
        }
        f::LSEEK => {
            let mut state = cell.borrow_mut();
            let fd = x[0] as i32;
            let offset = x[1] as i64;
            let whence = x[2] as i32;
            match state.libsys.fds.get_mut(&fd) {
                Some(Fd::File(file)) => {
                    let pos = match whence {
                        0 => SeekFrom::Start(offset.max(0) as u64),
                        1 => SeekFrom::Current(offset),
                        _ => SeekFrom::End(offset),
                    };
                    match file.seek(pos) {
                        Ok(p) => ret_i64(gate, p as i64),
                        Err(e) => fail(core, &mut state, gate, errno_of(&e)),
                    }
                }
                Some(Fd::Dir(_)) => ret_i64(gate, 0),
                _ => fail(core, &mut state, gate, EBADF),
            }
        }
        f::FSTAT => {
            let state = cell.borrow();
            match fd_meta(&state, x[0] as i32) {
                Some(meta) => {
                    fill_stat(core, x[1], &meta);
                    ret(gate, 0);
                }
                None => {
                    // Sockets and kqueues stat as S_IFSOCK /
                    // S_IFIFO with zero size, like Darwin.
                    let mode = match state.libsys.fds.get(&(x[0] as i32)) {
                        Some(Fd::Socket(_)) => Some(0o140777u16),
                        Some(Fd::Kqueue(_)) => Some(0o010777u16),
                        _ => None,
                    };
                    match mode {
                        Some(mode) => {
                            let mut b = [0u8; 144];
                            b[4..6].copy_from_slice(&mode.to_le_bytes());
                            b[6..8].copy_from_slice(&1u16.to_le_bytes());
                            b[112..116].copy_from_slice(&4096i32.to_le_bytes());
                            put_bytes(core, x[1], &b);
                            ret(gate, 0);
                        }
                        None => {
                            drop(state);
                            let mut state = cell.borrow_mut();
                            fail(core, &mut state, gate, EBADF);
                        }
                    }
                }
            }
        }
        f::STAT | f::LSTAT => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let (host, _) = match state.libsys.resolve_path_checked(&path, index == f::STAT) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            let meta = if index == f::LSTAT {
                std::fs::symlink_metadata(&host)
            } else {
                std::fs::metadata(&host)
            };
            match meta {
                Ok(m) => {
                    fill_stat(core, x[1], &m);
                    ret(gate, 0);
                }
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::ACCESS => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let (host, under_system) = match state.libsys.resolve_path_checked(&path, true) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            if let Err(e) = std::fs::metadata(&host) {
                fail(core, &mut state, gate, errno_of(&e));
            } else if under_system && x[1] & 2 != 0 {
                fail(core, &mut state, gate, EROFS);
            } else {
                ret(gate, 0);
            }
        }
        f::FTRUNCATE => {
            let mut state = cell.borrow_mut();
            let fd = x[0] as i32;
            match state.libsys.fds.get(&fd) {
                Some(Fd::File(file)) => match file.set_len(x[1]) {
                    Ok(()) => ret(gate, 0),
                    Err(e) => fail(core, &mut state, gate, errno_of(&e)),
                },
                _ => fail(core, &mut state, gate, EBADF),
            }
        }
        f::TRUNCATE => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let (host, under_system) = match state.libsys.resolve_path_checked(&path, true) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            if under_system {
                fail(core, &mut state, gate, EROFS);
                return Ok(());
            }
            match std::fs::OpenOptions::new().write(true).open(&host) {
                Ok(file) => match file.set_len(x[1]) {
                    Ok(()) => ret(gate, 0),
                    Err(e) => fail(core, &mut state, gate, errno_of(&e)),
                },
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::UNLINK => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let (host, under_system) = match state.libsys.resolve_path_checked(&path, false) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            if under_system {
                fail(core, &mut state, gate, EROFS);
                return Ok(());
            }
            match std::fs::remove_file(&host) {
                Ok(()) => ret(gate, 0),
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::RENAME => {
            let from = read_cstr_lossy(core, x[0]);
            let to = read_cstr_lossy(core, x[1]);
            let mut state = cell.borrow_mut();
            let (host_from, sys_from) = match state.libsys.resolve_path_checked(&from, false) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            let (host_to, sys_to) = match state.libsys.resolve_path_checked(&to, false) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            if sys_from || sys_to {
                fail(core, &mut state, gate, EROFS);
                return Ok(());
            }
            match std::fs::rename(&host_from, &host_to) {
                Ok(()) => ret(gate, 0),
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::MKDIR => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let (host, under_system) = match state.libsys.resolve_path_checked(&path, false) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            if under_system {
                fail(core, &mut state, gate, EROFS);
                return Ok(());
            }
            match std::fs::create_dir(&host) {
                Ok(()) => ret(gate, 0),
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::RMDIR => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let (host, under_system) = match state.libsys.resolve_path_checked(&path, false) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            if under_system {
                fail(core, &mut state, gate, EROFS);
                return Ok(());
            }
            match std::fs::remove_dir(&host) {
                Ok(()) => ret(gate, 0),
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::GETCWD => {
            let mut state = cell.borrow_mut();
            let cwd = state.libsys.sandbox().to_string_lossy().to_string();
            if x[0] == 0 {
                let addr = state.libsys.heap_alloc(core, cwd.len() as u64 + 1, 16);
                write_cstr(core, addr, &cwd, cwd.len() + 1);
                ret(gate, addr);
            } else {
                write_cstr(core, x[0], &cwd, x[1] as usize);
                ret(gate, x[0]);
            }
        }
        f::CHDIR => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let (host, _) = match state.libsys.resolve_path_checked(&path, true) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            match std::fs::metadata(&host) {
                Ok(m) if m.is_dir() => ret(gate, 0),
                Ok(_) => fail(core, &mut state, gate, ENOTDIR),
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::REALPATH => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let (host, under_system) = match state.libsys.resolve_path_checked(&path, true) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            if let Err(e) = std::fs::metadata(&host) {
                fail(core, &mut state, gate, errno_of(&e));
                return Ok(());
            }
            let guest = state.libsys.guest_path_for(&host, under_system);
            if x[1] == 0 {
                let addr = state.libsys.heap_alloc(core, guest.len() as u64 + 1, 16);
                write_cstr(core, addr, &guest, guest.len() + 1);
                ret(gate, addr);
            } else {
                write_cstr(core, x[1], &guest, 1024);
                ret(gate, x[1]);
            }
        }
        f::PREAD => {
            let mut buf = vec![0u8; x[2] as usize];
            let mut state = cell.borrow_mut();
            let fd = x[0] as i32;
            let result = match state.libsys.fds.get(&fd) {
                Some(Fd::File(file)) => {
                    use std::os::unix::fs::FileExt;
                    file.read_at(&mut buf, x[3])
                }
                _ => Err(std::io::Error::from_raw_os_error(9)),
            };
            match result {
                Ok(n) => {
                    put_bytes(core, x[1], &buf[..n]);
                    ret_i64(gate, n as i64);
                }
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::PWRITE => {
            let bytes = guest_bytes(core, x[1], x[2] as usize);
            let mut state = cell.borrow_mut();
            let fd = x[0] as i32;
            let result = match state.libsys.fds.get(&fd) {
                Some(Fd::File(file)) => {
                    use std::os::unix::fs::FileExt;
                    file.write_at(&bytes, x[3])
                }
                _ => Err(std::io::Error::from_raw_os_error(9)),
            };
            match result {
                Ok(n) => ret_i64(gate, n as i64),
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::FCNTL => {
            let mut state = cell.borrow_mut();
            let fd = x[0] as i32;
            let cmd = x[1] as i32;
            // fcntl is variadic: on Darwin arm64 the third
            // argument rides the stack, not x2.
            let arg = core.read_u64(gate.sp).unwrap_or(0) as i32;
            if !state.libsys.fds.contains_key(&fd) {
                fail(core, &mut state, gate, EBADF);
                return Ok(());
            }
            match cmd {
                0 => {
                    // F_DUPFD: duplicate to a fresh fd. The
                    // minimum in arg is honored by allocation
                    // order only loosely: descriptors are
                    // handed out past the counter, never below
                    // it, so a minimum under the counter is
                    // met and a larger one is not searched for.
                    match state.libsys.clone_fd_kind(fd) {
                        Some(new_fd_kind) => {
                            let mut flags = state
                                .libsys
                                .fd_flags
                                .get(&fd)
                                .copied()
                                .unwrap_or_default();
                            flags.cloexec = false;
                            flags.clofork = false;
                            let new_fd = state.libsys.alloc_fd(new_fd_kind);
                            state.libsys.fd_flags.insert(new_fd, flags);
                            ret_i64(gate, new_fd as i64);
                        }
                        None => fail(core, &mut state, gate, EIO),
                    }
                }
                // F_GETFD: the descriptor flags pipe2/dup3 set.
                1 => {
                    let flags = state
                        .libsys
                        .fd_flags
                        .get(&fd)
                        .copied()
                        .unwrap_or_default();
                    ret_i64(
                        gate,
                        (if flags.cloexec { FD_CLOEXEC } else { 0 }
                            | if flags.clofork { FD_CLOFORK } else { 0 })
                            as i64,
                    );
                }
                // F_SETFD.
                2 => {
                    let flags = state.libsys.fd_flags.entry(fd).or_default();
                    flags.cloexec = arg & FD_CLOEXEC != 0;
                    flags.clofork = arg & FD_CLOFORK != 0;
                    ret(gate, 0);
                }
                // F_GETFL: this layer tracks O_NONBLOCK as
                // the one status bit; access mode and append
                // live in the host file, not the table.
                3 => {
                    let mut nonblock = state
                        .libsys
                        .fd_flags
                        .get(&fd)
                        .map(|f| f.nonblock)
                        .unwrap_or(false);
                    if let Some(Fd::Socket(sock)) = state.libsys.fds.get(&fd) {
                        nonblock = sock.borrow().nonblock();
                    }
                    ret_i64(gate, if nonblock { O_NONBLOCK as i64 } else { 0 });
                }
                // F_SETFL.
                4 => {
                    let flags = state.libsys.fd_flags.entry(fd).or_default();
                    flags.nonblock = arg & O_NONBLOCK != 0;
                    if let Some(Fd::Socket(sock)) = state.libsys.fds.get(&fd) {
                        let sock = Rc::clone(sock);
                        sock.borrow_mut().set_nonblock(arg & O_NONBLOCK != 0);
                    }
                    ret(gate, 0);
                }
                _ => ret(gate, 0),
            }
        }
        f::IOCTL => {
            let mut state = cell.borrow_mut();
            let request = x[1] as u32;
            match request {
                0x40087468 => {
                    // TIOCGWINSZ: rows, cols, xpix, ypix.
                    let mut b = [0u8; 8];
                    b[0..2].copy_from_slice(&24u16.to_le_bytes());
                    b[2..4].copy_from_slice(&80u16.to_le_bytes());
                    put_bytes(core, x[2], &b);
                    ret(gate, 0);
                }
                0x4004667f => {
                    put_bytes(core, x[2], &0i32.to_le_bytes());
                    ret(gate, 0);
                }
                _ => fail(core, &mut state, gate, ENOTTY),
            }
        }
        f::DUP => {
            let mut state = cell.borrow_mut();
            let fd = x[0] as i32;
            match state.libsys.clone_fd_kind(fd) {
                Some(kind) => {
                    let mut flags = state
                        .libsys
                        .fd_flags
                        .get(&fd)
                        .copied()
                        .unwrap_or_default();
                    flags.cloexec = false;
                    flags.clofork = false;
                    let new_fd = state.libsys.alloc_fd(kind);
                    state.libsys.fd_flags.insert(new_fd, flags);
                    ret_i64(gate, new_fd as i64);
                }
                None => fail(core, &mut state, gate, EBADF),
            }
        }
        f::DUP2 => {
            let mut state = cell.borrow_mut();
            let (from, to) = (x[0] as i32, x[1] as i32);
            if from == to {
                if state.libsys.fds.contains_key(&from) {
                    ret_i64(gate, to as i64);
                } else {
                    fail(core, &mut state, gate, EBADF);
                }
                return Ok(());
            }
            match state.libsys.clone_fd_kind(from) {
                Some(kind) => {
                    let mut flags = state
                        .libsys
                        .fd_flags
                        .get(&from)
                        .copied()
                        .unwrap_or_default();
                    flags.cloexec = false;
                    flags.clofork = false;
                    state.libsys.install_fd(to, kind, flags);
                    ret_i64(gate, to as i64);
                }
                None => fail(core, &mut state, gate, EBADF),
            }
        }
        f::DUP3 => {
            let mut state = cell.borrow_mut();
            let (from, to, flags) = (x[0] as i32, x[1] as i32, x[2] as i32);
            if flags & !(O_CLOEXEC | O_CLOFORK) != 0 || from == to {
                fail(core, &mut state, gate, EINVAL);
                return Ok(());
            }
            if !(0..1024).contains(&to) {
                fail(core, &mut state, gate, EBADF);
                return Ok(());
            }
            match state.libsys.clone_fd_kind(from) {
                Some(kind) => {
                    let mut new_flags = state
                        .libsys
                        .fd_flags
                        .get(&from)
                        .copied()
                        .unwrap_or_default();
                    new_flags.cloexec = flags & O_CLOEXEC != 0;
                    new_flags.clofork = flags & O_CLOFORK != 0;
                    state.libsys.install_fd(to, kind, new_flags);
                    ret_i64(gate, to as i64);
                }
                None => fail(core, &mut state, gate, EBADF),
            }
        }
        f::PIPE => {
            let mut state = cell.borrow_mut();
            let id = state.libsys.next_pipe;
            state.libsys.next_pipe += 1;
            state.libsys.pipes.insert(
                id,
                PipeBuf {
                    buf: VecDeque::new(),
                    readers: 1,
                    writers: 1,
                },
            );
            let read_fd = state.libsys.alloc_fd(Fd::PipeRead(id));
            let write_fd = state.libsys.alloc_fd(Fd::PipeWrite(id));
            core.write_u64(x[0], ((write_fd as u64) << 32) | (read_fd as u64 & 0xffff_ffff));
            ret(gate, 0);
        }
        f::PIPE2 => {
            let mut state = cell.borrow_mut();
            let flags = x[1] as i32;
            if flags & !(O_NONBLOCK | O_CLOEXEC | O_CLOFORK) != 0 {
                fail(core, &mut state, gate, EINVAL);
                return Ok(());
            }
            let id = state.libsys.next_pipe;
            state.libsys.next_pipe += 1;
            state.libsys.pipes.insert(
                id,
                PipeBuf {
                    buf: VecDeque::new(),
                    readers: 1,
                    writers: 1,
                },
            );
            let pair_flags = FdFlags {
                cloexec: flags & O_CLOEXEC != 0,
                clofork: flags & O_CLOFORK != 0,
                nonblock: flags & O_NONBLOCK != 0,
            };
            let read_fd = state.libsys.alloc_fd(Fd::PipeRead(id));
            state.libsys.fd_flags.insert(read_fd, pair_flags);
            let write_fd = state.libsys.alloc_fd(Fd::PipeWrite(id));
            state.libsys.fd_flags.insert(write_fd, pair_flags);
            core.write_u64(x[0], ((write_fd as u64) << 32) | (read_fd as u64 & 0xffff_ffff));
            ret(gate, 0);
        }
        f::ISATTY => {
            ret(gate, 0);
        }
        f::FSYNC => {
            let mut state = cell.borrow_mut();
            let fd = x[0] as i32;
            match state.libsys.fds.get(&fd) {
                Some(Fd::File(file)) => match file.sync_all() {
                    Ok(()) => ret(gate, 0),
                    Err(e) => fail(core, &mut state, gate, errno_of(&e)),
                },
                Some(_) => ret(gate, 0),
                None => fail(core, &mut state, gate, EBADF),
            }
        }
        f::OPENDIR => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let (host, _) = match state.libsys.resolve_path_checked(&path, true) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            match std::fs::read_dir(&host) {
                Ok(read) => {
                    let mut entries: Vec<(String, u8)> =
                        vec![(".".to_string(), 4), ("..".to_string(), 4)];
                    for entry in read.flatten() {
                        let name = entry.file_name().to_string_lossy().to_string();
                        let dtype = match entry.file_type() {
                            Ok(t) if t.is_dir() => 4,
                            Ok(t) if t.is_symlink() => 10,
                            Ok(t) if t.is_file() => 8,
                            _ => 0,
                        };
                        entries.push((name, dtype));
                    }
                    let dirent_addr = core.data_alloc(1048, 8);
                    let handle = core.data_alloc(64, 8);
                    state.libsys.dir_handles.insert(
                        handle,
                        DirState { entries, index: 0, dirent_addr },
                    );
                    ret(gate, handle);
                }
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::READDIR => {
            let mut state = cell.borrow_mut();
            match state.libsys.dir_handles.get_mut(&x[0]) {
                Some(dir) => {
                    if dir.index >= dir.entries.len() {
                        ret(gate, 0);
                        return Ok(());
                    }
                    let (name, dtype) = dir.entries[dir.index].clone();
                    let seekoff = dir.index as u64;
                    dir.index += 1;
                    let addr = dir.dirent_addr;
                    let mut b = vec![0u8; 1048];
                    let ino = name
                        .bytes()
                        .fold(0xcbf29ce484222325u64, |h, c| {
                            (h ^ c as u64).wrapping_mul(0x100000001b3)
                        });
                    b[0..8].copy_from_slice(&ino.to_le_bytes());
                    b[8..16].copy_from_slice(&seekoff.to_le_bytes());
                    b[16..18].copy_from_slice(&1048u16.to_le_bytes());
                    b[18..20].copy_from_slice(&(name.len() as u16).to_le_bytes());
                    b[20] = dtype;
                    let name_bytes = name.as_bytes();
                    let n = name_bytes.len().min(1023);
                    b[21..21 + n].copy_from_slice(&name_bytes[..n]);
                    put_bytes(core, addr, &b);
                    ret(gate, addr);
                }
                None => fail(core, &mut state, gate, EBADF),
            }
        }
        f::CLOSEDIR => {
            let mut state = cell.borrow_mut();
            if state.libsys.dir_handles.remove(&x[0]).is_some() {
                ret(gate, 0);
            } else {
                fail(core, &mut state, gate, EBADF);
            }
        }
        f::READLINK => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let (host, _) = match state.libsys.resolve_path_checked(&path, false) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            match std::fs::read_link(&host) {
                Ok(target) => {
                    let text = target.to_string_lossy().to_string();
                    let n = text.len().min(x[2] as usize);
                    put_bytes(core, x[1], &text.as_bytes()[..n]);
                    ret_i64(gate, n as i64);
                }
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::SYMLINK => {
            let target = read_cstr_lossy(core, x[0]);
            let path = read_cstr_lossy(core, x[1]);
            let mut state = cell.borrow_mut();
            let (host, under_system) = match state.libsys.resolve_path_checked(&path, false) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            if under_system {
                fail(core, &mut state, gate, EROFS);
                return Ok(());
            }
            match std::os::unix::fs::symlink(&target, &host) {
                Ok(()) => ret(gate, 0),
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::LINK => {
            let from = read_cstr_lossy(core, x[0]);
            let to = read_cstr_lossy(core, x[1]);
            let mut state = cell.borrow_mut();
            let (host_from, _) = match state.libsys.resolve_path_checked(&from, false) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            let (host_to, under_system) = match state.libsys.resolve_path_checked(&to, false) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            if under_system {
                fail(core, &mut state, gate, EROFS);
                return Ok(());
            }
            match std::fs::hard_link(&host_from, &host_to) {
                Ok(()) => ret(gate, 0),
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::CHMOD => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let (host, under_system) = match state.libsys.resolve_path_checked(&path, true) {
                Ok(v) => v,
                Err(e) => {
                    fail(core, &mut state, gate, e);
                    return Ok(());
                }
            };
            if under_system {
                fail(core, &mut state, gate, EROFS);
                return Ok(());
            }
            use std::os::unix::fs::PermissionsExt;
            match std::fs::set_permissions(
                &host,
                std::fs::Permissions::from_mode(x[1] as u32 & 0o7777),
            ) {
                Ok(()) => ret(gate, 0),
                Err(e) => fail(core, &mut state, gate, errno_of(&e)),
            }
        }
        f::FCHMOD => {
            let mut state = cell.borrow_mut();
            let fd = x[0] as i32;
            match state.libsys.fds.get(&fd) {
                Some(Fd::File(file)) => {
                    use std::os::unix::fs::PermissionsExt;
                    match file.set_permissions(std::fs::Permissions::from_mode(
                        x[1] as u32 & 0o7777,
                    )) {
                        Ok(()) => ret(gate, 0),
                        Err(e) => fail(core, &mut state, gate, errno_of(&e)),
                    }
                }
                Some(_) => ret(gate, 0),
                None => fail(core, &mut state, gate, EBADF),
            }
        }
        f::FLOCK => {
            ret(gate, 0);
        }
        f::MMAP => {
            // Real host mapping honouring prot; the hint in
            // x[0] is ignored (MAP_FIXED is refused inside).
            let mut state = cell.borrow_mut();
            match state
                .libsys
                .guest_mmap(core, x[1], x[2], x[3], x[4] as i32, x[5] as i64)
            {
                Ok(addr) => ret(gate, addr),
                Err(errno) => {
                    state.libsys.set_errno(core, errno);
                    ret(gate, u64::MAX);
                }
            }
        }
        f::MUNMAP => {
            let mut state = cell.borrow_mut();
            match state.libsys.guest_munmap(core, x[0], x[1]) {
                Ok(()) => ret(gate, 0),
                Err(errno) => fail(core, &mut state, gate, errno),
            }
        }
        f::MPROTECT => {
            let mut state = cell.borrow_mut();
            match state.libsys.guest_mprotect(core, x[0], x[1], x[2]) {
                Ok(()) => ret(gate, 0),
                Err(errno) => fail(core, &mut state, gate, errno),
            }
        }
        f::MSYNC => {
            let mut state = cell.borrow_mut();
            match state.libsys.guest_msync(x[0], x[1], x[2]) {
                Ok(()) => ret(gate, 0),
                Err(errno) => fail(core, &mut state, gate, errno),
            }
        }
        // Cache maintenance (round 84): real maintenance over
        // the guest range, bounds-checked and resolved against
        // known guest mappings by the core. Both Darwin calls
        // return void; a refusal (null, zero, oversized, or
        // unmapped range) is counted on the core, never a
        // silent no-op success.
        f::SYS_ICACHE_INVALIDATE | f::SYS_DCACHE_FLUSH => {
            let op = if index == f::SYS_ICACHE_INVALIDATE {
                guest_memory::cache::CacheOp::InvalidateICache
            } else {
                guest_memory::cache::CacheOp::FlushDCache
            };
            let _ = core.guest_cache_maintenance(op, x[0], x[1]);
            ret(gate, 0);
        }
        // --- environment / process ---
        f::GETENV => {
            let name = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            ret(gate, state.libsys.env_value_addr(core, &name));
        }
        f::SETENV => {
            let name = read_cstr_lossy(core, x[0]);
            let value = read_cstr_lossy(core, x[1]);
            let mut state = cell.borrow_mut();
            if x[2] == 0 && state.libsys.env.contains_key(&name) {
                ret(gate, 0);
                return Ok(());
            }
            state.libsys.env.insert(name, value);
            state.libsys.environ_slot = 0;
            state.libsys.envp_addr = 0;
            ret(gate, 0);
        }
        f::UNSETENV => {
            let name = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            state.libsys.env.remove(&name);
            state.libsys.environ_slot = 0;
            state.libsys.envp_addr = 0;
            ret(gate, 0);
        }
        f::NS_GET_ENVIRON => {
            let mut state = cell.borrow_mut();
            ret(gate, state.libsys.ensure_environ(core));
        }
        f::GETPROGNAME => {
            let mut state = cell.borrow_mut();
            if state.libsys.progname_addr == 0 {
                let name = if state.libsys.progname.is_empty() {
                    "GuestApp".to_string()
                } else {
                    state.libsys.progname.clone()
                };
                let addr = core.data_alloc(name.len() + 1, 1);
                write_cstr(core, addr, &name, name.len() + 1);
                state.libsys.progname_addr = addr;
            }
            ret(gate, state.libsys.progname_addr);
        }
        f::SETPROGNAME => {
            let name = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            state.libsys.progname = name;
            state.libsys.progname_addr = 0;
            ret(gate, 0);
        }
        f::ABORT => {
            if std::env::var_os("IOS_RUNTIME_TRACE").is_some() {
                let msg = core
                    .read_bytes(x[0], 160)
                    .map(|b| String::from_utf8_lossy(&b).into_owned())
                    .unwrap_or_default();
                eprintln!("trace: guest abort lr={:#x} sp={:#x} x0msg={msg:?}", gate.lr, gate.sp);
                let mut fp = gate.sp;
                for i in 0..24 {
                    let next = core.read_u64(fp).unwrap_or(0);
                    let ret = core.read_u64(fp + 8).unwrap_or(0);
                    eprintln!("trace: abort frame {i} fp={fp:#x} ret={ret:#x}");
                    if next <= fp || next == 0 {
                        break;
                    }
                    fp = next;
                }
            }
            return Err(BridgeError::Dispatch("guest abort".into()));
        }
        f::EXIT => {
            let mut state = cell.borrow_mut();
            exit_guest(&mut state, core, gate, x[0] & 0xff, false);
        }
        f::_EXIT => {
            let mut state = cell.borrow_mut();
            exit_guest(&mut state, core, gate, x[0] & 0xff, true);
        }
        f::ATEXIT => {
            let mut state = cell.borrow_mut();
            state.libsys.atexit_handlers.push((x[0], 0));
            ret(gate, 0);
        }
        f::CXA_ATEXIT => {
            let mut state = cell.borrow_mut();
            state.libsys.atexit_handlers.push((x[0], x[1]));
            ret(gate, 0);
        }
        f::CXA_FINALIZE => {
            ret(gate, 0);
        }
        f::CXA_GUARD_ACQUIRE => {
            let guard = core.read_bytes(x[0], 1).unwrap_or_default();
            if guard.first().copied().unwrap_or(0) != 0 {
                ret(gate, 0);
            } else {
                put_bytes(core, x[0], &[1u8]);
                ret(gate, 1);
            }
        }
        f::CXA_GUARD_RELEASE => {
            put_bytes(core, x[0], &[1u8]);
            ret(gate, 0);
        }
        f::CXA_GUARD_ABORT => {
            put_bytes(core, x[0], &[0u8]);
            ret(gate, 0);
        }
        f::CXA_THROW => {
            // Forward to the host C++ ABI when the whole
            // forwarding set is live (cxx_eh: critical symbols
            // resolved, __register_frame present, a guest
            // __eh_frame registered); the host unwinder then
            // reaches guest landing pads and only a genuinely
            // uncaught exception ends the session. No state
            // borrow is held across the throw. Otherwise the
            // legacy fatal path.
            if let Some(abi) = crate::cxx_eh::forwarding_abi() {
                let dtor = if x[2] == 0 {
                    None
                } else {
                    // SAFETY: guest destructor address in the
                    // shared address space.
                    Some(unsafe {
                        std::mem::transmute::<u64, unsafe extern "C" fn(*mut std::ffi::c_void)>(
                            x[2],
                        )
                    })
                };
                // SAFETY: exception object and typeinfo are
                // guest addresses in the shared address space;
                // the object came from the forwarded
                // __cxa_allocate_exception, so its host header
                // is where the host ABI expects it. Noreturn.
                unsafe {
                    (abi.throw)(
                        x[0] as *mut std::ffi::c_void,
                        x[1] as *mut std::ffi::c_void,
                        dtor,
                    )
                }
            }
            return Err(BridgeError::Dispatch(
                "__cxa_throw: C++ exceptions across the bridge are not supported".into(),
            ));
        }
        // --- time ---
        f::CLOCK_GETTIME => {
            let clk = x[0] as i32;
            let (sec, nsec) = if clk == 0 {
                // CLOCK_REALTIME: host + the guest offset.
                let state = cell.borrow();
                guest_wall_now(&state.libsys)
            } else {
                // Monotonic family (CLOCK_MONOTONIC and the
                // raw/uptime variants): same elapsed source
                // as the mach counter. No sleep model, so
                // sleep-inclusive and sleep-exclusive ids
                // coincide.
                let state = cell.borrow();
                state.libsys.clock.monotonic_timespec()
            };
            let mut b = [0u8; 16];
            b[0..8].copy_from_slice(&sec.to_le_bytes());
            b[8..16].copy_from_slice(&nsec.to_le_bytes());
            put_bytes(core, x[1], &b);
            ret(gate, 0);
        }
        f::CLOCK_GETRES => {
            // Monotonic resolution is one 24 MHz tick
            // (125/3 ns, reported rounded up); realtime
            // keeps the host nanosecond resolution.
            let res_ns: i64 = if x[0] as i32 == 0 { 1 } else { 42 };
            let mut b = [0u8; 16];
            b[8..16].copy_from_slice(&res_ns.to_le_bytes());
            put_bytes(core, x[1], &b);
            ret(gate, 0);
        }
        f::GETTIMEOFDAY => {
            let (sec, nsec) = {
                let state = cell.borrow();
                guest_wall_now(&state.libsys)
            };
            let mut b = [0u8; 16];
            b[0..8].copy_from_slice(&sec.to_le_bytes());
            b[8..12].copy_from_slice(&((nsec / 1000) as i32).to_le_bytes());
            put_bytes(core, x[0], &b);
            ret(gate, 0);
        }
        f::TIME => {
            let (sec, _) = {
                let state = cell.borrow();
                guest_wall_now(&state.libsys)
            };
            if x[0] != 0 {
                core.write_u64(x[0], sec as u64);
            }
            ret_i64(gate, sec);
        }
        // --- guest wall-clock setters (round 83) ---
        // The host clock is never set: each setter records
        // the guest offset from the host, and the reads
        // above follow host + offset. The core
        // (darwin_kernel::guest_clock) owns validation and
        // the typed EINVAL refusals.
        f::SETTIMEOFDAY => {
            // struct timeval { i64 sec; i32 usec; i32 pad }
            // The obsolete timezone argument is ignored.
            let bytes = if x[0] != 0 {
                guest_bytes(core, x[0], 16)
            } else {
                Vec::new()
            };
            let mut state = cell.borrow_mut();
            if bytes.len() != 16 {
                fail(core, &mut state, gate, EFAULT);
            } else {
                let sec = i64::from_le_bytes(bytes[0..8].try_into().unwrap());
                let usec = i32::from_le_bytes(bytes[8..12].try_into().unwrap());
                match state
                    .libsys
                    .wall_clock
                    .settimeofday(sec, usec, host_now_ns())
                {
                    Ok(_) => ret(gate, 0),
                    Err(e) => fail(core, &mut state, gate, e.errno()),
                }
            }
        }
        f::CLOCK_SETTIME => {
            // struct timespec { i64 sec; i64 nsec }. Only
            // CLOCK_REALTIME sets; the monotonic family is
            // refused EINVAL by the core.
            let bytes = if x[1] != 0 {
                guest_bytes(core, x[1], 16)
            } else {
                Vec::new()
            };
            let mut state = cell.borrow_mut();
            if bytes.len() != 16 {
                fail(core, &mut state, gate, EFAULT);
            } else {
                let sec = i64::from_le_bytes(bytes[0..8].try_into().unwrap());
                let nsec = i64::from_le_bytes(bytes[8..16].try_into().unwrap());
                match state.libsys.wall_clock.clock_settime(
                    x[0] as i32 as u32,
                    sec,
                    nsec,
                    host_now_ns(),
                ) {
                    Ok(_) => ret(gate, 0),
                    Err(e) => fail(core, &mut state, gate, e.errno()),
                }
            }
        }
        f::ADJTIME => {
            // adjtime(delta, old): a NULL delta is a pure
            // query. The core steps, so the outstanding
            // adjustment written to old is always zero.
            let bytes = if x[0] != 0 {
                guest_bytes(core, x[0], 16)
            } else {
                Vec::new()
            };
            let mut state = cell.borrow_mut();
            let outcome = if x[0] == 0 {
                Ok(state.libsys.wall_clock.remaining_adjtime_ns())
            } else if bytes.len() != 16 {
                Err(EFAULT)
            } else {
                let sec = i64::from_le_bytes(bytes[0..8].try_into().unwrap());
                let usec = i32::from_le_bytes(bytes[8..12].try_into().unwrap());
                state
                    .libsys
                    .wall_clock
                    .adjtime(sec, usec, host_now_ns())
                    .map_err(|e| e.errno())
            };
            match outcome {
                Ok(remaining_ns) => {
                    if x[1] != 0 {
                        let mut b = [0u8; 16];
                        b[0..8].copy_from_slice(
                            &remaining_ns.div_euclid(1_000_000_000).to_le_bytes(),
                        );
                        b[8..12].copy_from_slice(
                            &((remaining_ns.rem_euclid(1_000_000_000) / 1_000) as i32)
                                .to_le_bytes(),
                        );
                        put_bytes(core, x[1], &b);
                    }
                    ret(gate, 0);
                }
                Err(errno) => fail(core, &mut state, gate, errno),
            }
        }
        f::MACH_ABSOLUTE_TIME => {
            let state = cell.borrow();
            ret(gate, state.libsys.clock.ticks());
        }
        f::MACH_TIMEBASE_INFO => {
            let state = cell.borrow();
            let (numer, denom) = state.libsys.clock.timebase();
            let mut b = [0u8; 8];
            b[0..4].copy_from_slice(&numer.to_le_bytes());
            b[4..8].copy_from_slice(&denom.to_le_bytes());
            put_bytes(core, x[0], &b);
            ret(gate, 0);
        }
        f::NANOSLEEP => {
            let bytes = guest_bytes(core, x[0], 16);
            if bytes.len() == 16 {
                let sec = i64::from_le_bytes(bytes[0..8].try_into().unwrap());
                let nsec = i64::from_le_bytes(bytes[8..16].try_into().unwrap());
                let total = (sec.max(0) as u64)
                    .saturating_mul(1_000_000_000)
                    .saturating_add(nsec.max(0) as u64)
                    .min(10_000_000_000);
                std::thread::sleep(std::time::Duration::from_nanos(total));
            }
            if x[1] != 0 {
                put_bytes(core, x[1], &[0u8; 16]);
            }
            ret(gate, 0);
        }
        f::USLEEP => {
            std::thread::sleep(std::time::Duration::from_micros(x[0].min(10_000_000)));
            ret(gate, 0);
        }
        f::SLEEP => {
            std::thread::sleep(std::time::Duration::from_secs(x[0].min(10)));
            ret(gate, 0);
        }
        // --- random ---
        f::ARC4RANDOM => {
            let mut state = cell.borrow_mut();
            ret(gate, state.libsys.next_rand() as u32 as u64);
        }
        f::ARC4RANDOM_BUF => {
            let mut buf = vec![0u8; x[1] as usize];
            let mut state = cell.borrow_mut();
            state.libsys.fill_random(&mut buf);
            put_bytes(core, x[0], &buf);
            ret(gate, 0);
        }
        f::GETENTROPY => {
            let mut buf = vec![0u8; x[1] as usize];
            let mut state = cell.borrow_mut();
            state.libsys.fill_random(&mut buf);
            put_bytes(core, x[0], &buf);
            ret(gate, 0);
        }
        // --- sysinfo ---
        f::SYSCONF => {
            let mut state = cell.borrow_mut();
            match x[0] as i32 {
                3 => ret_i64(gate, 100),
                5 => ret_i64(gate, 10240),
                29 => ret_i64(gate, 16384),
                57 | 58 => ret_i64(gate, 4),
                200 => ret_i64(gate, 524288),
                _ => fail(core, &mut state, gate, EINVAL),
            }
        }
        f::GETPAGESIZE => ret_i64(gate, 16384),
        f::GETPID => ret_i64(gate, std::process::id() as i64),
        f::GETPPID => ret_i64(gate, 1),
        f::GETUID | f::GETEUID => ret_i64(gate, 501),
        f::GETGID | f::GETEGID => ret_i64(gate, 20),
        f::GETHOSTNAME => {
            let mut state = cell.borrow_mut();
            let name = state.libsys.hostname.clone();
            match get_host_name_guest(core, &x, &name) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::UNAME => {
            let hostname = cell.borrow().libsys.hostname.clone();
            let fields = [
                "Darwin",
                hostname.as_str(),
                "24.0.0",
                "Darwin Kernel Version 24.0.0",
                "iPhone16,1",
            ];
            for (i, field) in fields.iter().enumerate() {
                write_cstr(core, x[0] + (i as u64) * 256, field, 256);
            }
            ret(gate, 0);
        }
        f::SYSCTL => {
            let mut state = cell.borrow_mut();
            fail(core, &mut state, gate, ENOENT);
        }
        f::SYSCTLBYNAME => {
            let name = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let (oldp, oldlenp) = (x[1], x[2]);
            let write_i32 = |core: &mut BridgeCore, value: i32| {
                if oldlenp != 0 {
                    let cap = core.read_u64(oldlenp).unwrap_or(0);
                    if cap >= 4 && oldp != 0 {
                        put_bytes(core, oldp, &value.to_le_bytes());
                    }
                    core.write_u64(oldlenp, 4);
                }
            };
            let write_u64 = |core: &mut BridgeCore, value: u64| {
                if oldlenp != 0 {
                    let cap = core.read_u64(oldlenp).unwrap_or(0);
                    if cap >= 8 && oldp != 0 {
                        core.write_u64(oldp, value);
                    }
                    core.write_u64(oldlenp, 8);
                }
            };
            let write_str = |core: &mut BridgeCore, value: &str| {
                if oldlenp != 0 {
                    let cap = core.read_u64(oldlenp).unwrap_or(0) as usize;
                    if oldp != 0 && cap > 0 {
                        write_cstr(core, oldp, value, cap);
                    }
                    core.write_u64(oldlenp, (value.len() + 1) as u64);
                }
            };
            match name.as_str() {
                "hw.ncpu" | "hw.logicalcpu" | "hw.physicalcpu" => {
                    write_i32(core, 4);
                    ret(gate, 0);
                }
                "hw.memsize" => {
                    write_u64(core, 8 * 1024 * 1024 * 1024);
                    ret(gate, 0);
                }
                "hw.pagesize" => {
                    write_i32(core, 16384);
                    ret(gate, 0);
                }
                "kern.osrelease" => {
                    write_str(core, "24.0.0");
                    ret(gate, 0);
                }
                "kern.ostype" => {
                    write_str(core, "Darwin");
                    ret(gate, 0);
                }
                "hw.machine" | "hw.model" => {
                    write_str(core, "iPhone16,1");
                    ret(gate, 0);
                }
                "machdep.cpu.brand_string" => {
                    write_str(core, "Apple A17 Pro");
                    ret(gate, 0);
                }
                "kern.memorystatus_level" => {
                    state.libsys.memorystatus_level.sample_host();
                    let level =
                        state.libsys.memorystatus_level.get_level();
                    write_i32(core, level as i32);
                    ret(gate, 0);
                }
                "kern.hostname" => {
                    let name = state.libsys.hostname.clone();
                    write_str(core, &name);
                    ret(gate, 0);
                }
                _ => fail(core, &mut state, gate, ENOENT),
            }
        }
        f::ISSETUGID => ret(gate, 0),
        // --- dl ---
        f::DLOPEN => {
            let mut state = cell.borrow_mut();
            if x[0] == 0 {
                ret(gate, 1);
                return Ok(());
            }
            let path = read_cstr_lossy(core, x[0]);
            let base = path.rsplit('/').next().unwrap_or(&path).to_string();
            let found = core
                .dyld_images
                .iter()
                .position(|img| {
                    img.name == path
                        || img.name.rsplit('/').next().unwrap_or(&img.name) == base
                })
                .map(|i| core.dyld_images[i].name.clone());
            match found {
                Some(name) => {
                    let handle = state.libsys.next_dl;
                    state.libsys.next_dl += 1;
                    state.libsys.dl_handles.insert(handle, name);
                    ret(gate, handle);
                }
                None => {
                    state.libsys.dl_error = format!("dlopen({path}): image not found");
                    ret(gate, 0);
                }
            }
        }
        f::DLSYM => {
            let name = read_cstr_lossy(core, x[1]);
            let state = cell.borrow();
            let lookup = |map: &HashMap<String, u64>| -> Option<u64> {
                map.get(&name)
                    .copied()
                    .or_else(|| map.get(&format!("_{name}")).copied())
            };
            let handle = x[0];
            let addr = if handle == u64::MAX - 1 || handle == 0 {
                lookup(&state.libsys.dl_flat)
            } else if handle == 1 {
                core.dyld_images
                    .first()
                    .and_then(|img| state.libsys.dl_by_image.get(&img.name))
                    .and_then(|map| lookup(map))
                    .or_else(|| lookup(&state.libsys.dl_flat))
            } else if let Some(image_name) = state.libsys.dl_handles.get(&handle) {
                state
                    .libsys
                    .dl_by_image
                    .get(image_name)
                    .and_then(|map| lookup(map))
            } else {
                lookup(&state.libsys.dl_flat)
            };
            drop(state);
            match addr {
                Some(addr) => ret(gate, addr),
                None => {
                    let mut state = cell.borrow_mut();
                    state.libsys.dl_error = format!("dlsym({name}): symbol not found");
                    ret(gate, 0);
                }
            }
        }
        f::DLCLOSE => ret(gate, 0),
        f::DLERROR => {
            let mut state = cell.borrow_mut();
            if state.libsys.dl_error.is_empty() {
                ret(gate, 0);
                return Ok(());
            }
            if state.libsys.dl_error_addr == 0 {
                state.libsys.dl_error_addr = core.data_alloc(512, 1);
            }
            let addr = state.libsys.dl_error_addr;
            let text = std::mem::take(&mut state.libsys.dl_error);
            write_cstr(core, addr, &text, 512);
            ret(gate, addr);
        }
        f::DLADDR => {
            let addr = x[0];
            let state = cell.borrow();
            let image = core
                .dyld_images
                .iter()
                .find(|img| addr >= img.header && addr < img.end.max(img.header + 1))
                .cloned();
            match image {
                Some(img) => {
                    let mut sname = 0u64;
                    let mut saddr = 0u64;
                    if let Some(map) = state.libsys.dl_by_image.get(&img.name) {
                        let mut best: Option<(&String, u64)> = None;
                        for (sym, &sym_addr) in map {
                            if sym_addr <= addr
                                && best.map(|(_, b)| sym_addr > b).unwrap_or(true)
                            {
                                best = Some((sym, sym_addr));
                            }
                        }
                        if let Some((sym, sym_addr)) = best {
                            saddr = sym_addr;
                            let text = sym.clone();
                            drop(state);
                            sname = core.data_alloc(text.len() + 1, 1);
                            write_cstr(core, sname, &text, text.len() + 1);
                        }
                    }
                    let info = x[1];
                    if info != 0 {
                        core.write_u64(info, img.name_addr);
                        core.write_u64(info + 8, img.header);
                        core.write_u64(info + 16, sname);
                        core.write_u64(info + 24, saddr);
                    }
                    ret(gate, 1);
                }
                None => ret(gate, 0),
            }
        }
        // --- pthread ---
        f::PTHREAD_SELF => ret(gate, 1),
        f::PTHREAD_EQUAL => ret(gate, u64::from(x[0] == x[1])),
        f::PTHREAD_KEY_CREATE => {
            let mut state = cell.borrow_mut();
            let key = state.libsys.next_pthread_key;
            state.libsys.next_pthread_key += 1;
            state.libsys.pthread_keys.insert(key, x[1]);
            core.write_u64(x[0], key);
            eprintln!("PTHREAD_KEY_CREATE key={key} slot={:#x} lr={:#x}", x[0], gate.lr);
            ret(gate, 0);
        }
        f::PTHREAD_KEY_DELETE => {
            let mut state = cell.borrow_mut();
            state.libsys.pthread_keys.remove(&x[0]);
            state.libsys.pthread_values.remove(&x[0]);
            ret(gate, 0);
        }
        f::PTHREAD_GETSPECIFIC => {
            let state = cell.borrow();
            let v = state.libsys.pthread_values.get(&x[0]).copied().unwrap_or(0);
            if (0xf10000000..0xf10200000).contains(&v) {
                eprintln!("PTHREAD_GETSPECIFIC key={} val={v:#x} lr={:#x}", x[0], gate.lr);
            }
            ret(gate, v);
        }
        f::PTHREAD_SETSPECIFIC => {
            if (0xf10000000..0xf10200000).contains(&x[1]) || x[1] == 0 {
                eprintln!("PTHREAD_SETSPECIFIC key={} val={:#x} lr={:#x}", x[0], x[1], gate.lr);
            }
            let mut state = cell.borrow_mut();
            if x[1] == 0 {
                state.libsys.pthread_values.remove(&x[0]);
            } else {
                state.libsys.pthread_values.insert(x[0], x[1]);
            }
            ret(gate, 0);
        }
        f::PTHREAD_KEY_INIT_NP => {
            let current = core.read_u64(x[0]).unwrap_or(0);
            if current == 0 {
                let mut state = cell.borrow_mut();
                let key = state.libsys.next_pthread_key;
                state.libsys.next_pthread_key += 1;
                state.libsys.pthread_keys.insert(key, x[1]);
                core.write_u64(x[0], key);
            }
            ret(gate, 0);
        }
        f::PTHREAD_ONCE => {
            let predicate = x[0];
            let init = x[1];
            let should_run = {
                let mut state = cell.borrow_mut();
                if state.libsys.once_done.contains(&predicate)
                    || state.libsys.once_running.contains(&predicate)
                {
                    false
                } else {
                    state.libsys.once_running.insert(predicate);
                    true
                }
            };
            if should_run {
                let result = core.call_guest_fn(init, &[], &[]);
                let mut state = cell.borrow_mut();
                state.libsys.once_running.remove(&predicate);
                state.libsys.once_done.insert(predicate);
                core.write_u64(predicate, 1);
                result?;
            }
            ret(gate, 0);
        }
        f::PTHREAD_MUTEX_INIT | f::PTHREAD_RWLOCK_INIT | f::PTHREAD_COND_INIT => {
            put_bytes(core, x[0], &[0u8; 64]);
            let mut state = cell.borrow_mut();
            state.libsys.mutex_counts.insert(x[0], 0);
            ret(gate, 0);
        }
        f::PTHREAD_MUTEX_LOCK | f::PTHREAD_RWLOCK_RDLOCK | f::PTHREAD_RWLOCK_WRLOCK => {
            let mut state = cell.borrow_mut();
            *state.libsys.mutex_counts.entry(x[0]).or_insert(0) += 1;
            ret(gate, 0);
        }
        f::PTHREAD_MUTEX_TRYLOCK => {
            let mut state = cell.borrow_mut();
            let count = state.libsys.mutex_counts.entry(x[0]).or_insert(0);
            if *count > 0 {
                ret(gate, 16); // EBUSY
            } else {
                *count = 1;
                ret(gate, 0);
            }
        }
        f::PTHREAD_MUTEX_UNLOCK | f::PTHREAD_RWLOCK_UNLOCK => {
            let mut state = cell.borrow_mut();
            let count = state.libsys.mutex_counts.entry(x[0]).or_insert(0);
            *count = count.saturating_sub(1);
            ret(gate, 0);
        }
        f::PTHREAD_MUTEX_DESTROY
        | f::PTHREAD_RWLOCK_DESTROY
        | f::PTHREAD_COND_DESTROY
        | f::PTHREAD_COND_SIGNAL
        | f::PTHREAD_COND_BROADCAST => {
            ret(gate, 0);
        }
        f::PTHREAD_COND_WAIT | f::PTHREAD_COND_TIMEDWAIT => {
            // Single guest thread: no other thread can signal,
            // so waiting would deadlock by construction.
            ret(gate, 0);
        }
        f::PTHREAD_CREATE => {
            ret(gate, EAGAIN as u64);
        }
        f::PTHREAD_JOIN | f::PTHREAD_DETACH => {
            ret(gate, 0);
        }
        f::PTHREAD_EXIT => {
            let mut state = cell.borrow_mut();
            exit_guest(&mut state, core, gate, 0, false);
        }
        f::PTHREAD_MAIN_NP => ret(gate, 1),
        f::PTHREAD_THREADID_NP => {
            if x[1] != 0 {
                core.write_u64(x[1], 1);
            }
            ret(gate, 0);
        }
        f::PTHREAD_GET_STACKADDR_NP => {
            let state = cell.borrow();
            ret(gate, state.libsys.stack_base + state.libsys.stack_size);
        }
        f::PTHREAD_GET_STACKSIZE_NP => {
            let state = cell.borrow();
            ret(gate, state.libsys.stack_size);
        }
        f::PTHREAD_SETNAME_NP => ret(gate, 0),
        f::PTHREAD_GETNAME_NP => {
            write_cstr(core, x[1], "main", x[2] as usize);
            ret(gate, 0);
        }
        f::PTHREAD_ATTR => {
            put_bytes(core, x[0], &[0u8; 64]);
            ret(gate, 0);
        }
        f::SCHED_YIELD => ret(gate, 0),
        f::OS_UNFAIR_LOCK_LOCK => {
            put_bytes(core, x[0], &1u32.to_le_bytes());
            ret(gate, 0);
        }
        f::OS_UNFAIR_LOCK_UNLOCK => {
            put_bytes(core, x[0], &0u32.to_le_bytes());
            ret(gate, 0);
        }
        f::OS_UNFAIR_LOCK_TRYLOCK => {
            let current = core
                .read_bytes(x[0], 4)
                .map(|b| u32::from_le_bytes(b.try_into().unwrap_or([0; 4])))
                .unwrap_or(0);
            if current == 0 {
                put_bytes(core, x[0], &1u32.to_le_bytes());
                ret(gate, 1);
            } else {
                ret(gate, 0);
            }
        }
        f::OS_UNFAIR_LOCK_ASSERT => ret(gate, 0),
        // --- dyld image APIs ---
        f::DYLD_IMAGE_COUNT => ret(gate, core.dyld_images.len() as u64),
        f::DYLD_GET_IMAGE_NAME => {
            ret(
                gate,
                core.dyld_images
                    .get(x[0] as usize)
                    .map(|img| img.name_addr)
                    .unwrap_or(0),
            );
        }
        f::DYLD_GET_IMAGE_HEADER => {
            ret(
                gate,
                core.dyld_images
                    .get(x[0] as usize)
                    .map(|img| img.header)
                    .unwrap_or(0),
            );
        }
        f::DYLD_GET_IMAGE_VMADDR_SLIDE => {
            ret(
                gate,
                core.dyld_images
                    .get(x[0] as usize)
                    .map(|img| img.slide)
                    .unwrap_or(0),
            );
        }
        f::DYLD_REGISTER_ADD_IMAGE => {
            let images: Vec<(u64, u64)> = core
                .dyld_images
                .iter()
                .map(|img| (img.header, img.slide))
                .collect();
            if std::env::var_os("IOS_RUNTIME_TRACE").is_some() {
                eprintln!(
                    "trace: dyld_register_func_for_add_image {:#x} over {} images",
                    x[0],
                    images.len()
                );
            }
            for (header, slide) in images {
                core.call_guest_fn(x[0], &[header, slide], &[])?;
            }
            ret(gate, 0);
        }
        f::DYLD_REGISTER_REMOVE_IMAGE => {
            ret(gate, 0);
        }
        f::DYLD_GET_IMAGE_UUID => {
            match core.dyld_images.get(x[0] as usize) {
                Some(img) => {
                    let mut hash = 0xcbf29ce484222325u64;
                    for byte in img.name.bytes() {
                        hash ^= byte as u64;
                        hash = hash.wrapping_mul(0x100000001b3);
                    }
                    let mut uuid = [0u8; 16];
                    uuid[0..8].copy_from_slice(&hash.to_le_bytes());
                    uuid[8..16].copy_from_slice(&hash.wrapping_mul(0x9e3779b97f4a7c15).to_le_bytes());
                    put_bytes(core, x[1], &uuid);
                    ret(gate, 1);
                }
                None => ret(gate, 0),
            }
        }
        f::DYLD_GET_PROGRAM_SDK_VERSION | f::DYLD_GET_SDK_VERSION | f::DYLD_GET_MIN_OS_VERSION => {
            ret(gate, 18 << 16);
        }
        f::DYLD_PROGRAM_SDK_AT_LEAST | f::DYLD_PROGRAM_MINOS_AT_LEAST => {
            // dyld version checks against the program SDK /
            // minos this runtime reports (18.0, matching
            // _dyld_get_program_sdk_version above). The
            // argument is dyld_build_version_t packed in
            // x0: platform in the low word, version in
            // the high word. Platform max carries a
            // date-based version set (year<<16 | minor<<8
            // | patch; guest SwiftUI semantics use this,
            // 0x07e8_0400 is the iOS 18.4 set), other
            // platforms carry major<<16 | minor<<8 |
            // patch. Reading x1 instead compared a
            // leftover register.
            let platform = x[0] as u32;
            let version = (x[0] >> 32) as u32;
            let at_least = if platform == u32::MAX {
                version <= 0x07e8_0400
            } else {
                version <= 18 << 16
            };
            ret(gate, u64::from(at_least));
        }
        f::IS_PLATFORM_VERSION_AT_LEAST => {
            let want = (x[1] << 16) | (x[2] << 8) | x[3];
            ret(gate, u64::from(want <= 18 << 16));
        }
        f::DYLD_IMAGE_PATH_CONTAINING_ADDRESS => {
            ret(
                gate,
                core.dyld_images
                    .iter()
                    .find(|img| x[0] >= img.header && x[0] < img.end.max(img.header + 1))
                    .map(|img| img.name_addr)
                    .unwrap_or(0),
            );
        }
        f::DYLD_FIND_UNWIND_SECTIONS => {
            put_bytes(core, x[1], &[0u8; 40]);
            ret(gate, 0);
        }
        f::DYLD_IS_OBJC_CONSTANT => ret(gate, 0),
        _ => {
            return call_libsys_fn_rest(cell, core, index, gate);
        }
    }
    Ok(())
}

fn file_fd(state: &HleState, file: u64) -> Option<i32> {
    state.libsys.files.get(&file).copied()
}

fn read_file_bytes(
    state: &mut HleState,
    file: u64,
    out: &mut [u8],
) -> i64 {
    let Some(fd) = file_fd(state, file) else {
        return -1;
    };
    let mut filled = 0usize;
    if let Some(pushback) = state.libsys.file_pushback.get_mut(&file) {
        while filled < out.len() && !pushback.is_empty() {
            out[filled] = pushback.remove(0);
            filled += 1;
        }
    }
    if filled < out.len() {
        let n = state.libsys.fd_read(fd, &mut out[filled..]);
        if n < 0 {
            return if filled > 0 { filled as i64 } else { -1 };
        }
        filled += n as usize;
        if n == 0 {
            state.libsys.file_eof.insert(file);
        }
    }
    filled as i64
}

fn write_file_bytes(state: &mut HleState, file: u64, bytes: &[u8]) -> i64 {
    let Some(fd) = file_fd(state, file) else {
        return -1;
    };
    let HleState { libsys, log_lines, .. } = state;
    libsys.fd_write(log_lines, fd, bytes)
}

/// One va_list slot reader (Darwin arm64: variadic args are
/// 8-byte stack slots; va_list points at them).
struct VaCursor {
    addr: u64,
    index: u64,
}

impl VaCursor {
    fn next_u64(&mut self, core: &BridgeCore) -> u64 {
        let value = core.read_u64(self.addr + self.index * 8).unwrap_or(0);
        self.index += 1;
        value
    }

    fn next_i64(&mut self, core: &BridgeCore) -> i64 {
        self.next_u64(core) as i64
    }

    fn next_f64(&mut self, core: &BridgeCore) -> f64 {
        f64::from_bits(self.next_u64(core))
    }
}

fn format_float_g(value: f64, precision: i32, upper: bool, alt: bool) -> String {
    if value.is_nan() {
        return if upper { "NAN".into() } else { "nan".into() };
    }
    if value.is_infinite() {
        return if upper { "INF".into() } else { "inf".into() };
    }
    let prec = if precision < 0 { 6 } else if precision == 0 { 1 } else { precision };
    if value == 0.0 {
        return if alt {
            format!("0.{}", "0".repeat((prec - 1).max(0) as usize))
        } else {
            "0".into()
        };
    }
    let exp = value.abs().log10().floor() as i32;
    if exp >= -4 && exp < prec {
        let decimals = (prec - 1 - exp).max(0) as usize;
        let mut s = format!("{:.*}", decimals, value);
        if !alt {
            if s.contains('.') {
                while s.ends_with('0') {
                    s.pop();
                }
                if s.ends_with('.') {
                    s.pop();
                }
            }
        }
        s
    } else {
        let decimals = (prec - 1).max(0) as usize;
        let raw = format!("{:.*e}", decimals, value);
        let (mantissa, exponent) = raw.split_once('e').unwrap();
        let mut mantissa = mantissa.to_string();
        if !alt && mantissa.contains('.') {
            while mantissa.ends_with('0') {
                mantissa.pop();
            }
            if mantissa.ends_with('.') {
                mantissa.pop();
            }
        }
        let e: i32 = exponent.parse().unwrap_or(0);
        let e_char = if upper { 'E' } else { 'e' };
        format!("{mantissa}{e_char}{e:+03}")
    }
}

fn format_float_e(value: f64, precision: i32, upper: bool, alt: bool) -> String {
    if value.is_nan() {
        return if upper { "NAN".into() } else { "nan".into() };
    }
    if value.is_infinite() {
        return if upper { "INF".into() } else { "inf".into() };
    }
    let prec = if precision < 0 { 6 } else { precision } as usize;
    let raw = format!("{:.*e}", prec, value);
    let (mantissa, exponent) = raw.split_once('e').unwrap();
    let mut mantissa = mantissa.to_string();
    if alt && !mantissa.contains('.') {
        mantissa.push('.');
    }
    let e: i32 = exponent.parse().unwrap_or(0);
    let e_char = if upper { 'E' } else { 'e' };
    format!("{mantissa}{e_char}{e:+03}")
}

fn pad_field(body: String, width: usize, left: bool, zero: bool, sign_prefix: usize) -> String {
    if body.len() >= width {
        return body;
    }
    let pad = width - body.len();
    if left {
        format!("{body}{}", " ".repeat(pad))
    } else if zero {
        let (head, tail) = body.split_at(sign_prefix.min(body.len()));
        format!("{head}{}{tail}", "0".repeat(pad))
    } else {
        format!("{}{body}", " ".repeat(pad))
    }
}

/// C printf engine over a Darwin stack va_list.
fn format_c(core: &mut BridgeCore, fmt_addr: u64, va_addr: u64) -> String {
    let fmt = read_cstr_lossy(core, fmt_addr);
    let bytes = fmt.as_bytes();
    let mut va = VaCursor { addr: va_addr, index: 0 };
    let mut out = String::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != b'%' {
            // Copy one UTF-8 char.
            let ch_len = utf8_len(bytes[i]);
            let end = (i + ch_len).min(bytes.len());
            out.push_str(&String::from_utf8_lossy(&bytes[i..end]));
            i = end;
            continue;
        }
        i += 1;
        if i >= bytes.len() {
            break;
        }
        if bytes[i] == b'%' {
            out.push('%');
            i += 1;
            continue;
        }
        let mut left = false;
        let mut plus = false;
        let mut space = false;
        let mut alt = false;
        let mut zero = false;
        loop {
            match bytes.get(i) {
                Some(b'-') => left = true,
                Some(b'+') => plus = true,
                Some(b' ') => space = true,
                Some(b'#') => alt = true,
                Some(b'0') => zero = true,
                Some(b'\'') => {}
                _ => break,
            }
            i += 1;
        }
        let mut width: i32 = 0;
        if bytes.get(i) == Some(&b'*') {
            width = va.next_i64(core) as i32;
            i += 1;
            if width < 0 {
                left = true;
                width = -width;
            }
        } else {
            while let Some(&d) = bytes.get(i) {
                if d.is_ascii_digit() {
                    width = width * 10 + (d - b'0') as i32;
                    i += 1;
                } else {
                    break;
                }
            }
        }
        let mut precision: i32 = -1;
        if bytes.get(i) == Some(&b'.') {
            i += 1;
            precision = 0;
            if bytes.get(i) == Some(&b'*') {
                precision = va.next_i64(core) as i32;
                i += 1;
                if precision < 0 {
                    precision = -1;
                }
            } else {
                while let Some(&d) = bytes.get(i) {
                    if d.is_ascii_digit() {
                        precision = precision * 10 + (d - b'0') as i32;
                        i += 1;
                    } else {
                        break;
                    }
                }
            }
        }
        // Length modifiers.
        let mut long = 0u32; // 1 = l/z/t/j, 2 = ll/q, -1 handled below
        let mut short = 0u32;
        loop {
            match bytes.get(i) {
                Some(b'l') => {
                    long += 1;
                    i += 1;
                }
                Some(b'h') => {
                    short += 1;
                    i += 1;
                }
                Some(b'z') | Some(b't') | Some(b'j') | Some(b'q') => {
                    long = 2;
                    i += 1;
                }
                Some(b'L') => {
                    long = 2;
                    i += 1;
                }
                _ => break,
            }
        }
        let conv = match bytes.get(i) {
            Some(&c) => c,
            None => break,
        };
        i += 1;
        let width_usize = width.max(0) as usize;
        match conv {
            b'd' | b'i' => {
                let raw = va.next_i64(core);
                let value = if short >= 2 {
                    raw as i8 as i64
                } else if short == 1 {
                    raw as i16 as i64
                } else if long == 0 {
                    raw as i32 as i64
                } else {
                    raw
                };
                let sign = if value < 0 {
                    "-"
                } else if plus {
                    "+"
                } else if space {
                    " "
                } else {
                    ""
                };
                let mut digits = value.unsigned_abs().to_string();
                if precision >= 0 {
                    zero = false;
                    if value == 0 && precision == 0 {
                        digits.clear();
                    } else if digits.len() < precision as usize {
                        digits = format!("{}{digits}", "0".repeat(precision as usize - digits.len()));
                    }
                }
                let body = format!("{sign}{digits}");
                out.push_str(&pad_field(body, width_usize, left, zero, sign.len()));
            }
            b'u' | b'x' | b'X' | b'o' => {
                let raw = va.next_u64(core);
                let value = if short >= 2 {
                    raw as u8 as u64
                } else if short == 1 {
                    raw as u16 as u64
                } else if long == 0 {
                    raw as u32 as u64
                } else {
                    raw
                };
                let mut digits = match conv {
                    b'u' => value.to_string(),
                    b'x' => format!("{value:x}"),
                    b'X' => format!("{value:X}"),
                    _ => format!("{value:o}"),
                };
                let prefix = if alt && value != 0 {
                    match conv {
                        b'x' => "0x",
                        b'X' => "0X",
                        b'o' => "0",
                        _ => "",
                    }
                } else {
                    ""
                };
                if precision >= 0 {
                    zero = false;
                    if value == 0 && precision == 0 {
                        digits.clear();
                    } else if digits.len() < precision as usize {
                        digits = format!("{}{digits}", "0".repeat(precision as usize - digits.len()));
                    }
                }
                let body = format!("{prefix}{digits}");
                out.push_str(&pad_field(body, width_usize, left, zero, prefix.len()));
            }
            b'c' => {
                let value = va.next_u64(core) as u8;
                let body = (value as char).to_string();
                out.push_str(&pad_field(body, width_usize, left, false, 0));
            }
            b's' => {
                let addr = va.next_u64(core);
                let mut text = if addr == 0 {
                    "(null)".to_string()
                } else {
                    read_cstr_lossy(core, addr)
                };
                if precision >= 0 {
                    text.truncate(precision as usize);
                }
                out.push_str(&pad_field(text, width_usize, left, false, 0));
            }
            b'p' => {
                let addr = va.next_u64(core);
                let body = format!("{addr:#x}");
                out.push_str(&pad_field(body, width_usize, left, zero, 2));
            }
            b'f' | b'F' => {
                let value = va.next_f64(core);
                let upper = conv == b'F';
                let body = if value.is_nan() {
                    if upper { "NAN".into() } else { "nan".into() }
                } else if value.is_infinite() {
                    if upper { "INF".into() } else { "inf".into() }
                } else {
                    let prec = if precision < 0 { 6 } else { precision } as usize;
                    let mut s = format!("{:.*}", prec, value);
                    if alt && !s.contains('.') {
                        s.push('.');
                    }
                    s
                };
                let sign_len = usize::from(body.starts_with('-'));
                let body = if !body.starts_with('-') && (plus || space) && value.is_finite() {
                    format!("{}{body}", if plus { "+" } else { " " })
                } else {
                    body
                };
                let zero_ok = zero && value.is_finite();
                out.push_str(&pad_field(body, width_usize, left, zero_ok, sign_len));
            }
            b'e' | b'E' => {
                let value = va.next_f64(core);
                let body = format_float_e(value, precision, conv == b'E', alt);
                let sign_len = usize::from(body.starts_with('-'));
                let body = if !body.starts_with('-') && (plus || space) && value.is_finite() {
                    format!("{}{body}", if plus { "+" } else { " " })
                } else {
                    body
                };
                out.push_str(&pad_field(body, width_usize, left, zero && value.is_finite(), sign_len));
            }
            b'g' | b'G' => {
                let value = va.next_f64(core);
                let body = format_float_g(value, precision, conv == b'G', alt);
                let sign_len = usize::from(body.starts_with('-'));
                let body = if !body.starts_with('-') && (plus || space) && value.is_finite() {
                    format!("{}{body}", if plus { "+" } else { " " })
                } else {
                    body
                };
                out.push_str(&pad_field(body, width_usize, left, zero && value.is_finite(), sign_len));
            }
            b'a' | b'A' => {
                let value = va.next_f64(core);
                let upper = conv == b'A';
                let body = if value == 0.0 {
                    if upper { "0X0P+0".into() } else { "0x0p+0".into() }
                } else if !value.is_finite() {
                    if value.is_nan() {
                        if upper { "NAN".into() } else { "nan".into() }
                    } else if upper {
                        "INF".into()
                    } else {
                        "inf".into()
                    }
                } else {
                    let bits = value.to_bits();
                    let sign = if bits >> 63 != 0 { "-" } else { "" };
                    let exp = ((bits >> 52) & 0x7ff) as i32 - 1023;
                    let frac = bits & ((1u64 << 52) - 1);
                    let prec = if precision < 0 { 13 } else { precision } as usize;
                    let hex = format!("{frac:013x}");
                    let hex = &hex[..prec.min(13)];
                    if upper {
                        format!("{sign}0X1.{hex}P{exp:+}", hex = hex.to_uppercase())
                    } else {
                        format!("{sign}0x1.{hex}p{exp:+}")
                    }
                };
                out.push_str(&pad_field(body, width_usize, left, false, 0));
            }
            b'n' => {
                let addr = va.next_u64(core);
                if addr != 0 {
                    put_bytes(core, addr, &(out.len() as i32).to_le_bytes());
                }
            }
            _ => {
                out.push('%');
                out.push(conv as char);
            }
        }
    }
    out
}

fn utf8_len(first: u8) -> usize {
    if first < 0x80 {
        1
    } else if first >> 5 == 0b110 {
        2
    } else if first >> 4 == 0b1110 {
        3
    } else {
        4
    }
}

fn strerror_text(errno: i32) -> &'static str {
    match errno {
        1 => "Operation not permitted",
        2 => "No such file or directory",
        3 => "No such process",
        4 => "Interrupted system call",
        5 => "Input/output error",
        6 => "Device not configured",
        9 => "Bad file descriptor",
        11 => "Resource deadlock avoided",
        12 => "Cannot allocate memory",
        13 => "Permission denied",
        16 => "Resource busy",
        17 => "File exists",
        20 => "Not a directory",
        21 => "Is a directory",
        22 => "Invalid argument",
        24 => "Too many open files",
        25 => "Inappropriate ioctl for device",
        28 => "No space left on device",
        30 => "Read-only file system",
        32 => "Broken pipe",
        35 => "Resource temporarily unavailable",
        36 => "Operation now in progress",
        39 => "Directory not empty",
        40 => "Too many levels of symbolic links",
        66 => "Directory not empty",
        78 => "Function not implemented",
        _ => "Unknown error",
    }
}

fn parse_int_prefix(text: &str, base: u32) -> (i128, usize, bool) {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && (bytes[i] as char).is_whitespace() {
        i += 1;
    }
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let mut radix = base;
    if radix == 0 || radix == 16 {
        if i + 1 < bytes.len() && bytes[i] == b'0' && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
            radix = 16;
            i += 2;
        } else if radix == 0 {
            radix = if i < bytes.len() && bytes[i] == b'0' { 8 } else { 10 };
        }
    }
    let mut value: i128 = 0;
    let mut any = false;
    while i < bytes.len() {
        let digit = (bytes[i] as char).to_digit(radix);
        match digit {
            Some(d) => {
                value = value.saturating_mul(radix as i128).saturating_add(d as i128);
                any = true;
                i += 1;
            }
            None => break,
        }
    }
    if negative {
        value = -value;
    }
    (value, if any { i } else { 0 }, any)
}

fn parse_float_prefix(text: &str) -> (f64, usize) {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && (bytes[i] as char).is_whitespace() {
        i += 1;
    }
    let start = i;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        i += 1;
    }
    let rest = &text[i..];
    if rest.to_lowercase().starts_with("inf") {
        let value = if text[start..].starts_with('-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
        return (value, i + 3);
    }
    if rest.to_lowercase().starts_with("nan") {
        return (f64::NAN, i + 3);
    }
    let mut seen_digit = false;
    let mut seen_dot = false;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c.is_ascii_digit() {
            seen_digit = true;
            i += 1;
        } else if c == '.' && !seen_dot {
            seen_dot = true;
            i += 1;
        } else {
            break;
        }
    }
    if seen_digit && i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
        let mut j = i + 1;
        if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
            j += 1;
        }
        let exp_start = j;
        while j < bytes.len() && (bytes[j] as char).is_ascii_digit() {
            j += 1;
        }
        if j > exp_start {
            i = j;
        }
    }
    if !seen_digit {
        return (0.0, 0);
    }
    let value: f64 = text[start..i].parse().unwrap_or(0.0);
    (value, i)
}

fn call_libsys_fn_rest(
    cell: &HleCell,
    core: &mut BridgeCore,
    index: u32,
    gate: &mut DirectGate,
) -> Result<(), BridgeError> {
    use libsys_fn as f;
    let x = gate.x;
    match index {
        // --- stdio ---
        f::FWRITE => {
            let bytes = guest_bytes(core, x[0], (x[1] * x[2]) as usize);
            let mut state = cell.borrow_mut();
            let n = write_file_bytes(&mut state, x[3], &bytes);
            if n < 0 || x[1] == 0 {
                ret(gate, 0);
            } else {
                ret(gate, n as u64 / x[1]);
            }
        }
        f::FREAD => {
            let mut buf = vec![0u8; (x[1] * x[2]) as usize];
            let mut state = cell.borrow_mut();
            let n = read_file_bytes(&mut state, x[3], &mut buf);
            if n > 0 {
                put_bytes(core, x[0], &buf[..n as usize]);
            }
            if n < 0 || x[1] == 0 {
                ret(gate, 0);
            } else {
                ret(gate, n as u64 / x[1]);
            }
        }
        f::FPUTS => {
            let text = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            let n = write_file_bytes(&mut state, x[1], text.as_bytes());
            ret_i64(gate, if n < 0 { -1 } else { 0 });
        }
        f::FPUTC => {
            let mut state = cell.borrow_mut();
            let n = write_file_bytes(&mut state, x[1], &[x[0] as u8]);
            ret_i64(gate, if n < 0 { -1 } else { x[0] as i64 & 0xff });
        }
        f::PUTCHAR => {
            let mut state = cell.borrow_mut();
            state.libsys.ensure_files(core);
            let stdout = state.libsys.stdout_file;
            let n = write_file_bytes(&mut state, stdout, &[x[0] as u8]);
            ret_i64(gate, if n < 0 { -1 } else { x[0] as i64 & 0xff });
        }
        f::PUTS => {
            let mut text = read_cstr_lossy(core, x[0]);
            text.push('\n');
            let mut state = cell.borrow_mut();
            state.libsys.ensure_files(core);
            let stdout = state.libsys.stdout_file;
            let n = write_file_bytes(&mut state, stdout, text.as_bytes());
            ret_i64(gate, if n < 0 { -1 } else { 0 });
        }
        f::FFLUSH => {
            let mut state = cell.borrow_mut();
            let HleState { libsys, log_lines, .. } = &mut *state;
            libsys.flush_partials(log_lines);
            ret(gate, 0);
        }
        f::FOPEN => {
            let path = read_cstr_lossy(core, x[0]);
            let mode = read_cstr_lossy(core, x[1]);
            let mut flags: u32 = if mode.starts_with('w') {
                1 | 0x200 | 0x400
            } else if mode.starts_with('a') {
                1 | 0x200 | 0x8
            } else {
                0
            };
            if mode.contains('+') {
                flags = (flags & !0x3) | 2;
            }
            let mut state = cell.borrow_mut();
            match open_guest_path(&mut state, &path, flags) {
                Ok(fd) => {
                    let file = state.libsys.file_for_fd(core, fd);
                    ret(gate, file);
                }
                Err(e) => {
                    state.libsys.set_errno(core, e);
                    ret(gate, 0);
                }
            }
        }
        f::FCLOSE => {
            let mut state = cell.borrow_mut();
            match state.libsys.files.remove(&x[0]) {
                Some(fd) => {
                    state.libsys.fds.remove(&fd);
                    ret(gate, 0);
                }
                None => ret_i64(gate, -1),
            }
        }
        f::FSEEK => {
            let mut state = cell.borrow_mut();
            let Some(fd) = file_fd(&state, x[0]) else {
                ret_i64(gate, -1);
                return Ok(());
            };
            state.libsys.file_pushback.remove(&x[0]);
            state.libsys.file_eof.remove(&x[0]);
            match state.libsys.fds.get_mut(&fd) {
                Some(Fd::File(file)) => {
                    let pos = match x[2] as i32 {
                        0 => SeekFrom::Start((x[1] as i64).max(0) as u64),
                        1 => SeekFrom::Current(x[1] as i64),
                        _ => SeekFrom::End(x[1] as i64),
                    };
                    match file.seek(pos) {
                        Ok(_) => ret(gate, 0),
                        Err(_) => ret_i64(gate, -1),
                    }
                }
                _ => ret(gate, 0),
            }
        }
        f::FTELL => {
            let mut state = cell.borrow_mut();
            let Some(fd) = file_fd(&state, x[0]) else {
                ret_i64(gate, -1);
                return Ok(());
            };
            let pushback = state
                .libsys
                .file_pushback
                .get(&x[0])
                .map(|v| v.len() as i64)
                .unwrap_or(0);
            match state.libsys.fds.get_mut(&fd) {
                Some(Fd::File(file)) => match file.stream_position() {
                    Ok(p) => ret_i64(gate, p as i64 - pushback),
                    Err(_) => ret_i64(gate, -1),
                },
                _ => ret_i64(gate, 0),
            }
        }
        f::REWIND => {
            gate.x[1] = 0;
            gate.x[2] = 0;
            return call_libsys_fn_rest(cell, core, f::FSEEK, gate);
        }
        f::FGETS => {
            let size = x[1] as usize;
            if size == 0 {
                ret(gate, 0);
                return Ok(());
            }
            let mut buf: Vec<u8> = Vec::new();
            let mut state = cell.borrow_mut();
            while buf.len() + 1 < size {
                let mut one = [0u8; 1];
                let n = read_file_bytes(&mut state, x[2], &mut one);
                if n <= 0 {
                    break;
                }
                buf.push(one[0]);
                if one[0] == b'\n' {
                    break;
                }
            }
            if buf.is_empty() {
                ret(gate, 0);
            } else {
                buf.push(0);
                put_bytes(core, x[0], &buf);
                ret(gate, x[0]);
            }
        }
        f::FGETC => {
            let mut one = [0u8; 1];
            let mut state = cell.borrow_mut();
            let n = read_file_bytes(&mut state, x[0], &mut one);
            if n <= 0 {
                ret_i64(gate, -1);
            } else {
                ret_i64(gate, one[0] as i64);
            }
        }
        f::UNGETC => {
            let mut state = cell.borrow_mut();
            if x[0] as i64 == -1 {
                ret_i64(gate, -1);
                return Ok(());
            }
            state
                .libsys
                .file_pushback
                .entry(x[1])
                .or_default()
                .insert(0, x[0] as u8);
            state.libsys.file_eof.remove(&x[1]);
            ret_i64(gate, x[0] as i64 & 0xff);
        }
        f::FEOF => {
            let state = cell.borrow();
            ret(gate, u64::from(state.libsys.file_eof.contains(&x[0])));
        }
        f::FERROR => ret(gate, 0),
        f::CLEARERR => {
            let mut state = cell.borrow_mut();
            state.libsys.file_eof.remove(&x[0]);
            ret(gate, 0);
        }
        f::FILENO => {
            let state = cell.borrow();
            match file_fd(&state, x[0]) {
                Some(fd) => ret_i64(gate, fd as i64),
                None => ret_i64(gate, -1),
            }
        }
        f::PRINTF => {
            let text = format_c(core, x[0], gate.sp);
            let mut state = cell.borrow_mut();
            let HleState { libsys, log_lines, .. } = &mut *state;
            libsys.ensure_files(core);
            let n = libsys.fd_write(log_lines, 1, text.as_bytes());
            ret_i64(gate, if n < 0 { -1 } else { text.len() as i64 });
        }
        f::VPRINTF => {
            let text = format_c(core, x[0], x[1]);
            let mut state = cell.borrow_mut();
            let HleState { libsys, log_lines, .. } = &mut *state;
            libsys.ensure_files(core);
            let n = libsys.fd_write(log_lines, 1, text.as_bytes());
            ret_i64(gate, if n < 0 { -1 } else { text.len() as i64 });
        }
        f::FPRINTF => {
            let text = format_c(core, x[1], gate.sp);
            let mut state = cell.borrow_mut();
            let n = write_file_bytes(&mut state, x[0], text.as_bytes());
            ret_i64(gate, if n < 0 { -1 } else { text.len() as i64 });
        }
        f::VFPRINTF => {
            let text = format_c(core, x[1], x[2]);
            let mut state = cell.borrow_mut();
            let n = write_file_bytes(&mut state, x[0], text.as_bytes());
            ret_i64(gate, if n < 0 { -1 } else { text.len() as i64 });
        }
        f::SPRINTF => {
            let text = format_c(core, x[1], gate.sp);
            write_cstr(core, x[0], &text, text.len() + 1);
            ret_i64(gate, text.len() as i64);
        }
        f::VSPRINTF => {
            let text = format_c(core, x[1], x[2]);
            write_cstr(core, x[0], &text, text.len() + 1);
            ret_i64(gate, text.len() as i64);
        }
        f::SNPRINTF => {
            let text = format_c(core, x[2], gate.sp);
            write_cstr(core, x[0], &text, x[1] as usize);
            ret_i64(gate, text.len() as i64);
        }
        f::VSNPRINTF => {
            let text = format_c(core, x[2], x[3]);
            write_cstr(core, x[0], &text, x[1] as usize);
            ret_i64(gate, text.len() as i64);
        }
        f::ASPRINTF => {
            let text = format_c(core, x[1], gate.sp);
            let mut state = cell.borrow_mut();
            let addr = state.libsys.heap_alloc(core, text.len() as u64 + 1, 16);
            if addr == 0 {
                ret_i64(gate, -1);
            } else {
                write_cstr(core, addr, &text, text.len() + 1);
                core.write_u64(x[0], addr);
                ret_i64(gate, text.len() as i64);
            }
        }
        f::VASPRINTF => {
            let text = format_c(core, x[1], x[2]);
            let mut state = cell.borrow_mut();
            let addr = state.libsys.heap_alloc(core, text.len() as u64 + 1, 16);
            if addr == 0 {
                ret_i64(gate, -1);
            } else {
                write_cstr(core, addr, &text, text.len() + 1);
                core.write_u64(x[0], addr);
                ret_i64(gate, text.len() as i64);
            }
        }
        f::DPRINTF => {
            let text = format_c(core, x[1], gate.sp);
            let mut state = cell.borrow_mut();
            let HleState { libsys, log_lines, .. } = &mut *state;
            let n = libsys.fd_write(log_lines, x[0] as i32, text.as_bytes());
            ret_i64(gate, if n < 0 { -1 } else { text.len() as i64 });
        }
        f::VDPRINTF => {
            let text = format_c(core, x[1], x[2]);
            let mut state = cell.borrow_mut();
            let HleState { libsys, log_lines, .. } = &mut *state;
            let n = libsys.fd_write(log_lines, x[0] as i32, text.as_bytes());
            ret_i64(gate, if n < 0 { -1 } else { text.len() as i64 });
        }
        // --- strings ---
        f::STRCMP | f::STRNCMP => {
            // Compare raw bytes up to the limit; the operands may
            // be length-delimited (Swift StringRef text) without a
            // NUL terminator, so never read past the limit or
            // require a terminator to exist.
            let limit = if index == f::STRNCMP {
                x[2] as usize
            } else {
                usize::MAX
            };
            ret_i64(gate, guest_strcmp(core, x[0], x[1], limit, false));
        }
        f::STRTOK => {
            let delims = read_cstr_bytes(core, x[1], 4096);
            let mut state = cell.borrow_mut();
            let mut save = state.libsys.strtok_save;
            let token = strtok_step(core, x[0], &delims, &mut save);
            state.libsys.strtok_save = save;
            ret(gate, token);
        }
        f::STRTOK_R => {
            let token = strtok_r_impl(core, x[0], x[1], x[2]);
            ret(gate, token);
        }
        f::STRCHR | f::STRRCHR => {
            let text = read_cstr_lossy(core, x[0]);
            let needle = x[1] as u8;
            let found = if needle == 0 {
                Some(text.len())
            } else if index == f::STRCHR {
                text.as_bytes().iter().position(|&c| c == needle)
            } else {
                text.as_bytes().iter().rposition(|&c| c == needle)
            };
            match found {
                Some(pos) => ret(gate, x[0] + pos as u64),
                None => ret(gate, 0),
            }
        }
        f::STRSTR => {
            let haystack = read_cstr_lossy(core, x[0]);
            let needle = read_cstr_lossy(core, x[1]);
            match haystack.find(&needle) {
                Some(pos) => ret(gate, x[0] + pos as u64),
                None => ret(gate, 0),
            }
        }
        f::STRCPY => {
            let src = read_cstr_lossy(core, x[1]);
            write_cstr(core, x[0], &src, src.len() + 1);
            ret(gate, x[0]);
        }
        f::STRNCPY => {
            let src = read_cstr_lossy(core, x[1]);
            let n = x[2] as usize;
            let mut buf = vec![0u8; n];
            let copy = src.len().min(n);
            buf[..copy].copy_from_slice(&src.as_bytes()[..copy]);
            put_bytes(core, x[0], &buf);
            ret(gate, x[0]);
        }
        f::STRCAT | f::STRNCAT => {
            let dst = read_cstr_lossy(core, x[0]);
            let src = read_cstr_lossy(core, x[1]);
            let src = if index == f::STRNCAT {
                src.chars().take(x[2] as usize).collect::<String>()
            } else {
                src
            };
            let combined = format!("{dst}{src}");
            write_cstr(core, x[0], &combined, combined.len() + 1);
            ret(gate, x[0]);
        }
        f::STRDUP | f::STRNDUP => {
            let src = read_cstr_lossy(core, x[0]);
            let src = if index == f::STRNDUP {
                src.chars().take(x[1] as usize).collect::<String>()
            } else {
                src
            };
            let mut state = cell.borrow_mut();
            let addr = state.libsys.heap_alloc(core, src.len() as u64 + 1, 16);
            if addr != 0 {
                write_cstr(core, addr, &src, src.len() + 1);
            }
            ret(gate, addr);
        }
        f::STRLEN => {
            ret(gate, read_cstr_bytes(core, x[0], usize::MAX).len() as u64);
        }
        f::MEMCHR => {
            let bytes = guest_bytes(core, x[0], x[2] as usize);
            match bytes.iter().position(|&c| c == x[1] as u8) {
                Some(pos) => ret(gate, x[0] + pos as u64),
                None => ret(gate, 0),
            }
        }
        f::MEMCPY | f::MEMMOVE => {
            let bytes = guest_bytes(core, x[1], x[2] as usize);
            put_bytes(core, x[0], &bytes);
            ret(gate, x[0]);
        }
        f::MEMSET => {
            let buf = vec![x[1] as u8; x[2] as usize];
            put_bytes(core, x[0], &buf);
            ret(gate, x[0]);
        }
        f::MEMCMP => {
            let a = guest_bytes(core, x[0], x[2] as usize);
            let b = guest_bytes(core, x[1], x[2] as usize);
            let mut result = 0i64;
            for i in 0..a.len().min(b.len()) {
                if a[i] != b[i] {
                    result = a[i] as i64 - b[i] as i64;
                    break;
                }
            }
            ret_i64(gate, result);
        }
        f::BZERO => {
            let buf = vec![0u8; x[1] as usize];
            put_bytes(core, x[0], &buf);
            ret(gate, 0);
        }
        f::MEMSET_PATTERN16 => {
            let pattern = guest_bytes(core, x[1], 16);
            let len = x[2] as usize;
            let mut buf = Vec::with_capacity(len);
            while buf.len() < len {
                buf.extend_from_slice(&pattern);
            }
            buf.truncate(len);
            put_bytes(core, x[0], &buf);
            ret(gate, 0);
        }
        f::STRERROR => {
            let mut state = cell.borrow_mut();
            if state.libsys.strerror_buf == 0 {
                state.libsys.strerror_buf = core.data_alloc(128, 1);
            }
            let addr = state.libsys.strerror_buf;
            write_cstr(core, addr, strerror_text(x[0] as i32), 128);
            ret(gate, addr);
        }
        f::STRERROR_R => {
            write_cstr(core, x[1], strerror_text(x[0] as i32), x[2] as usize);
            ret(gate, 0);
        }
        f::STRTOL | f::STRTOLL | f::STRTOUL => {
            let text = read_cstr_lossy(core, x[0]);
            let (value, consumed, any) = parse_int_prefix(&text, x[2] as u32);
            if x[1] != 0 {
                core.write_u64(x[1], x[0] + consumed as u64);
            }
            if index == f::STRTOUL {
                ret(gate, value as u64);
            } else if index == f::STRTOL {
                ret_i64(gate, value.clamp(i32::MIN as i128, i32::MAX as i128) as i64);
            } else {
                ret_i64(gate, value.clamp(i64::MIN as i128, i64::MAX as i128) as i64);
            }
            if !any {
                let mut state = cell.borrow_mut();
                state.libsys.set_errno(core, EINVAL);
            }
        }
        f::STRTOD => {
            let text = read_cstr_lossy(core, x[0]);
            let (value, consumed) = parse_float_prefix(&text);
            if x[1] != 0 {
                core.write_u64(x[1], x[0] + consumed as u64);
            }
            ret_f64(gate, value);
        }
        f::ATOI => {
            let text = read_cstr_lossy(core, x[0]);
            let (value, _, _) = parse_int_prefix(&text, 10);
            ret_i64(gate, value as i32 as i64);
        }
        f::ATOF => {
            let text = read_cstr_lossy(core, x[0]);
            let (value, _) = parse_float_prefix(&text);
            ret_f64(gate, value);
        }
        f::QSORT => {
            let (base, nmemb, size, compar) = (x[0], x[1] as usize, x[2] as usize, x[3]);
            if nmemb > 1 && size > 0 && compar != 0 {
                let bytes = guest_bytes(core, base, nmemb * size);
                let mut indices: Vec<usize> = (0..nmemb).collect();
                let mut failure: Option<BridgeError> = None;
                indices.sort_by(|&a, &b| {
                    if failure.is_some() {
                        return std::cmp::Ordering::Equal;
                    }
                    match core.call_guest_fn(
                        compar,
                        &[base + (a * size) as u64, base + (b * size) as u64],
                        &[],
                    ) {
                        Ok(v) => (v as i64).cmp(&0),
                        Err(e) => {
                            failure = Some(e);
                            std::cmp::Ordering::Equal
                        }
                    }
                });
                if let Some(e) = failure {
                    return Err(e);
                }
                let mut sorted = Vec::with_capacity(bytes.len());
                for &idx in &indices {
                    sorted.extend_from_slice(&bytes[idx * size..(idx + 1) * size]);
                }
                put_bytes(core, base, &sorted);
            }
            ret(gate, 0);
        }
        f::BSEARCH => {
            let (key, base, nmemb, size, compar) =
                (x[0], x[1], x[2] as usize, x[3] as usize, x[4]);
            let mut lo = 0usize;
            let mut hi = nmemb;
            let mut found = 0u64;
            while lo < hi {
                let mid = (lo + hi) / 2;
                let elem = base + (mid * size) as u64;
                let cmp = core.call_guest_fn(compar, &[key, elem], &[])? as i64;
                match cmp.cmp(&0) {
                    std::cmp::Ordering::Equal => {
                        found = elem;
                        break;
                    }
                    std::cmp::Ordering::Less => hi = mid,
                    std::cmp::Ordering::Greater => lo = mid + 1,
                }
            }
            ret(gate, found);
        }
        f::BLOCK_COPY => {
            ret(gate, core.copy_block(x[0])?);
        }
        f::BLOCK_RELEASE => {
            core.release_block(x[0])?;
            ret(gate, 0);
        }
        _ => {
            return call_libsys_fn_tail(cell, core, index, gate);
        }
    }
    Ok(())
}

fn make_dispatch_data(state: &mut HleState, core: &mut BridgeCore, bytes: Vec<u8>) -> u64 {
    let addr = core.data_alloc(32, 8);
    state.libsys.dispatch_data.insert(addr, bytes);
    addr
}

fn dispatch_data_bytes(state: &HleState, addr: u64) -> Vec<u8> {
    state
        .libsys
        .dispatch_data
        .get(&addr)
        .cloned()
        .unwrap_or_default()
}

fn heap_buffer_for(
    state: &mut HleState,
    core: &mut BridgeCore,
    bytes: &[u8],
) -> u64 {
    let addr = state.libsys.heap_alloc(core, bytes.len().max(1) as u64, 16);
    if addr != 0 && !bytes.is_empty() {
        put_bytes(core, addr, bytes);
    }
    addr
}

fn run_block_arg(core: &mut BridgeCore, block: u64, args: &[u64]) -> Result<(), BridgeError> {
    if block == 0 {
        return Ok(());
    }
    let copied = core.copy_block(block)?;
    core.call_guest_block(copied, args, &[])?;
    Ok(())
}

#[derive(Clone, Copy)]
struct CmTime {
    value: i64,
    timescale: i32,
    flags: u32,
    epoch: i64,
}

const CMTIME_VALID: u32 = 1;
const CMTIME_POS_INF: u32 = 5;
const CMTIME_NEG_INF: u32 = 9;
const CMTIME_INDEFINITE: u32 = 17;

fn read_cmtime(core: &BridgeCore, addr: u64) -> CmTime {
    let b = guest_bytes(core, addr, 24);
    if b.len() < 24 {
        return CmTime { value: 0, timescale: 0, flags: 0, epoch: 0 };
    }
    CmTime {
        value: i64::from_le_bytes(b[0..8].try_into().unwrap()),
        timescale: i32::from_le_bytes(b[8..12].try_into().unwrap()),
        flags: u32::from_le_bytes(b[12..16].try_into().unwrap()),
        epoch: i64::from_le_bytes(b[16..24].try_into().unwrap()),
    }
}

fn write_cmtime(core: &mut BridgeCore, addr: u64, time: CmTime) {
    put_bytes(
        core,
        addr,
        &cmtime_bytes(time.value, time.timescale, time.flags, time.epoch),
    );
}

fn cmtime_invalid() -> CmTime {
    CmTime { value: 0, timescale: 0, flags: 0, epoch: 0 }
}

fn cmtime_seconds(time: CmTime) -> f64 {
    if time.flags & CMTIME_VALID == 0 {
        return f64::NAN;
    }
    if time.flags == CMTIME_POS_INF {
        return f64::INFINITY;
    }
    if time.flags == CMTIME_NEG_INF {
        return f64::NEG_INFINITY;
    }
    if time.flags == CMTIME_INDEFINITE {
        return f64::NAN;
    }
    if time.timescale == 0 {
        return 0.0;
    }
    time.value as f64 / time.timescale as f64
}

fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.max(1)
}

fn cmtime_add(a: CmTime, b: CmTime, subtract: bool) -> CmTime {
    if a.flags & CMTIME_VALID == 0 || b.flags & CMTIME_VALID == 0 {
        return cmtime_invalid();
    }
    if a.flags != CMTIME_VALID || b.flags != CMTIME_VALID {
        return cmtime_invalid();
    }
    if a.epoch != b.epoch {
        return cmtime_invalid();
    }
    let ta = if a.timescale == 0 { 1 } else { a.timescale as i128 };
    let tb = if b.timescale == 0 { 1 } else { b.timescale as i128 };
    let lcm = ta / gcd_i128(ta, tb) * tb;
    let va = a.value as i128 * (lcm / ta);
    let vb = b.value as i128 * (lcm / tb);
    let total = if subtract { va - vb } else { va + vb };
    if total > i64::MAX as i128 || total < i64::MIN as i128 || lcm > i32::MAX as i128 {
        return cmtime_invalid();
    }
    CmTime {
        value: total as i64,
        timescale: lcm as i32,
        flags: CMTIME_VALID,
        epoch: a.epoch,
    }
}

fn cmtime_compare(a: CmTime, b: CmTime) -> i64 {
    let sa = cmtime_seconds(a);
    let sb = cmtime_seconds(b);
    if sa.is_nan() && sb.is_nan() {
        return 0;
    }
    if sa.is_nan() {
        return -1;
    }
    if sb.is_nan() {
        return 1;
    }
    if a.flags == CMTIME_VALID && b.flags == CMTIME_VALID && a.timescale != 0 && b.timescale != 0 {
        let left = a.value as i128 * b.timescale as i128;
        let right = b.value as i128 * a.timescale as i128;
        return left.cmp(&right) as i64;
    }
    sa.partial_cmp(&sb).map(|o| o as i64).unwrap_or(0)
}

fn read_cmtime_range(core: &BridgeCore, addr: u64) -> (CmTime, CmTime) {
    (read_cmtime(core, addr), read_cmtime(core, addr + 24))
}

fn write_cmtime_range(core: &mut BridgeCore, addr: u64, start: CmTime, duration: CmTime) {
    write_cmtime(core, addr, start);
    write_cmtime(core, addr + 24, duration);
}

fn call_libsys_fn_tail(
    cell: &HleCell,
    core: &mut BridgeCore,
    index: u32,
    gate: &mut DirectGate,
) -> Result<(), BridgeError> {
    use libsys_fn as f;
    let x = gate.x;
    match index {
        // --- dispatch extras ---
        f::DISPATCH_APPLY => {
            let iterations = x[0];
            let block = x[2];
            if block != 0 {
                let copied = core.copy_block(block)?;
                for i in 0..iterations {
                    core.call_guest_block(copied, &[i], &[])?;
                }
            }
            ret(gate, 0);
        }
        f::DISPATCH_BARRIER => {
            run_block_arg(core, x[1], &[])?;
            ret(gate, 0);
        }
        f::DISPATCH_DATA_CREATE => {
            let bytes = guest_bytes(core, x[0], x[1] as usize);
            let mut state = cell.borrow_mut();
            let destructor = x[3];
            let free_stub = core.stub_addr(
                objc_runtime::direct::kind::C_FN,
                f::DISPATCH_DATA_DESTRUCTOR_FREE as u64,
            );
            let munmap_stub = core.stub_addr(
                objc_runtime::direct::kind::C_FN,
                f::DISPATCH_DATA_DESTRUCTOR_MUNMAP as u64,
            );
            if (destructor == free_stub || destructor == munmap_stub) && x[0] != 0 {
                state.libsys.heap_free_block(x[0]);
            }
            let addr = make_dispatch_data(&mut state, core, bytes);
            ret(gate, addr);
        }
        f::DISPATCH_DATA_GET_SIZE => {
            let state = cell.borrow();
            ret(gate, dispatch_data_bytes(&state, x[0]).len() as u64);
        }
        f::DISPATCH_DATA_COPY_REGION => {
            let mut state = cell.borrow_mut();
            let bytes = dispatch_data_bytes(&state, x[0]);
            let offset = x[1] as usize;
            if offset >= bytes.len() {
                if x[2] != 0 {
                    core.write_u64(x[2], 0);
                }
                let empty = make_dispatch_data(&mut state, core, Vec::new());
                ret(gate, empty);
                return Ok(());
            }
            let region = bytes[offset..].to_vec();
            let buffer = heap_buffer_for(&mut state, core, &region);
            if x[2] != 0 {
                core.write_u64(x[2], buffer);
            }
            let addr = make_dispatch_data(&mut state, core, region);
            ret(gate, addr);
        }
        f::DISPATCH_DATA_CREATE_CONCAT => {
            let mut state = cell.borrow_mut();
            let mut bytes = dispatch_data_bytes(&state, x[0]);
            bytes.extend_from_slice(&dispatch_data_bytes(&state, x[1]));
            let addr = make_dispatch_data(&mut state, core, bytes);
            ret(gate, addr);
        }
        f::DISPATCH_DATA_CREATE_MAP => {
            let mut state = cell.borrow_mut();
            let bytes = dispatch_data_bytes(&state, x[0]);
            let buffer = heap_buffer_for(&mut state, core, &bytes);
            if x[1] != 0 {
                core.write_u64(x[1], buffer);
            }
            if x[2] != 0 {
                core.write_u64(x[2], bytes.len() as u64);
            }
            ret(gate, x[0]);
        }
        f::DISPATCH_DATA_APPLY => {
            let (bytes, block) = {
                let state = cell.borrow();
                (dispatch_data_bytes(&state, x[0]), x[1])
            };
            if block != 0 {
                let mut state = cell.borrow_mut();
                let buffer = heap_buffer_for(&mut state, core, &bytes);
                let region = make_dispatch_data(&mut state, core, bytes.clone());
                drop(state);
                let copied = core.copy_block(block)?;
                core.call_guest_block(
                    copied,
                    &[region, 0, buffer, bytes.len() as u64],
                    &[],
                )?;
            }
            ret(gate, 1);
        }
        f::DISPATCH_DATA_CREATE_SUBRANGE => {
            let mut state = cell.borrow_mut();
            let bytes = dispatch_data_bytes(&state, x[0]);
            let offset = (x[1] as usize).min(bytes.len());
            let end = offset.saturating_add(x[2] as usize).min(bytes.len());
            let addr = make_dispatch_data(&mut state, core, bytes[offset..end].to_vec());
            ret(gate, addr);
        }
        f::DISPATCH_DATA_DESTRUCTOR_FREE | f::DISPATCH_DATA_DESTRUCTOR_MUNMAP => {
            let mut state = cell.borrow_mut();
            if x[0] != 0 {
                state.libsys.heap_free_block(x[0]);
            }
            ret(gate, 0);
        }
        f::DISPATCH_IO_CREATE => {
            let mut state = cell.borrow_mut();
            let addr = core.data_alloc(32, 8);
            state.libsys.io_objects.insert(
                addr,
                IoState { fd: x[1] as i32, path: None },
            );
            ret(gate, addr);
        }
        f::DISPATCH_IO_CREATE_WITH_PATH => {
            let path = read_cstr_lossy(core, x[1]);
            let mut state = cell.borrow_mut();
            match open_guest_path(&mut state, &path, x[2] as u32) {
                Ok(fd) => {
                    let addr = core.data_alloc(32, 8);
                    let host = state
                        .libsys
                        .resolve_path_checked(&path, true)
                        .ok()
                        .map(|(host, _)| host);
                    state.libsys.io_objects.insert(addr, IoState { fd, path: host });
                    ret(gate, addr);
                }
                Err(_) => ret(gate, 0),
            }
        }
        f::DISPATCH_IO_READ => {
            let (fd, handler) = {
                let state = cell.borrow();
                (
                    state.libsys.io_objects.get(&x[0]).map(|io| io.fd).unwrap_or(-1),
                    x[4],
                )
            };
            let offset = x[1] as i64;
            let length = x[2] as usize;
            let mut buf = vec![0u8; length];
            let mut state = cell.borrow_mut();
            let n = if offset >= 0 {
                match state.libsys.fds.get(&fd) {
                    Some(Fd::File(file)) => {
                        use std::os::unix::fs::FileExt;
                        file.read_at(&mut buf, offset as u64).map(|n| n as i64).unwrap_or(-1)
                    }
                    _ => state.libsys.fd_read(fd, &mut buf),
                }
            } else {
                state.libsys.fd_read(fd, &mut buf)
            };
            let data = if n > 0 {
                make_dispatch_data(&mut state, core, buf[..n as usize].to_vec())
            } else {
                make_dispatch_data(&mut state, core, Vec::new())
            };
            drop(state);
            run_block_arg(core, handler, &[1, data, 0])?;
            ret(gate, 0);
        }
        f::DISPATCH_IO_WRITE => {
            let (fd, handler) = {
                let state = cell.borrow();
                (
                    state.libsys.io_objects.get(&x[0]).map(|io| io.fd).unwrap_or(-1),
                    x[4],
                )
            };
            let offset = x[1] as i64;
            let mut state = cell.borrow_mut();
            let bytes = dispatch_data_bytes(&state, x[2]);
            let n = if offset >= 0 {
                match state.libsys.fds.get(&fd) {
                    Some(Fd::File(file)) => {
                        use std::os::unix::fs::FileExt;
                        file.write_at(&bytes, offset as u64).map(|n| n as i64).unwrap_or(-1)
                    }
                    _ => {
                        let HleState { libsys, log_lines, .. } = &mut *state;
                        libsys.fd_write(log_lines, fd, &bytes)
                    }
                }
            } else {
                let HleState { libsys, log_lines, .. } = &mut *state;
                libsys.fd_write(log_lines, fd, &bytes)
            };
            let empty = make_dispatch_data(&mut state, core, Vec::new());
            drop(state);
            run_block_arg(core, handler, &[1, empty, u64::from(n < 0) * 5])?;
            ret(gate, 0);
        }
        f::DISPATCH_IO_CLOSE => {
            let mut state = cell.borrow_mut();
            if let Some(io) = state.libsys.io_objects.remove(&x[0]) {
                state.libsys.fds.remove(&io.fd);
            }
            ret(gate, 0);
        }
        f::DISPATCH_IO_SET => ret(gate, 0),
        f::DISPATCH_READ => {
            let handler = x[3];
            let mut buf = vec![0u8; x[1] as usize];
            let mut state = cell.borrow_mut();
            let n = state.libsys.fd_read(x[0] as i32, &mut buf);
            let data = if n > 0 {
                make_dispatch_data(&mut state, core, buf[..n as usize].to_vec())
            } else {
                make_dispatch_data(&mut state, core, Vec::new())
            };
            drop(state);
            run_block_arg(core, handler, &[data, 0])?;
            ret(gate, 0);
        }
        f::DISPATCH_WRITE => {
            let handler = x[3];
            let mut state = cell.borrow_mut();
            let bytes = dispatch_data_bytes(&state, x[1]);
            let HleState { libsys, log_lines, .. } = &mut *state;
            libsys.fd_write(log_lines, x[0] as i32, &bytes);
            let empty = make_dispatch_data(&mut state, core, Vec::new());
            drop(state);
            run_block_arg(core, handler, &[empty, 0])?;
            ret(gate, 0);
        }
        f::DISPATCH_SOURCE_CREATE => {
            let mut state = cell.borrow_mut();
            let addr = core.data_alloc(32, 8);
            state.libsys.dispatch_sources.insert(
                addr,
                SourceState {
                    source_type: x[0],
                    handle: x[1],
                    mask: x[2],
                    queue: x[3],
                    event_handler: 0,
                    cancel_handler: 0,
                    registration_handler: 0,
                    timer: None,
                    resumed: false,
                    cancelled: false,
                    data: 0,
                },
            );
            ret(gate, addr);
        }
        f::DISPATCH_SOURCE_SET_EVENT_HANDLER => {
            let mut state = cell.borrow_mut();
            if let Some(source) = state.libsys.dispatch_sources.get_mut(&x[0]) {
                source.event_handler = x[1];
            }
            ret(gate, 0);
        }
        f::DISPATCH_SOURCE_SET_CANCEL_HANDLER => {
            let mut state = cell.borrow_mut();
            if let Some(source) = state.libsys.dispatch_sources.get_mut(&x[0]) {
                source.cancel_handler = x[1];
            }
            ret(gate, 0);
        }
        f::DISPATCH_SOURCE_SET_REGISTRATION_HANDLER => {
            let mut state = cell.borrow_mut();
            if let Some(source) = state.libsys.dispatch_sources.get_mut(&x[0]) {
                source.registration_handler = x[1];
            }
            ret(gate, 0);
        }
        f::DISPATCH_SOURCE_SET_TIMER => {
            let fire = {
                let mut state = cell.borrow_mut();
                match state.libsys.dispatch_sources.get_mut(&x[0]) {
                    Some(source) => {
                        source.timer = Some((x[1], x[2], x[3]));
                        if source.resumed && !source.cancelled && x[1] == 0 {
                            Some(source.event_handler)
                        } else {
                            None
                        }
                    }
                    None => None,
                }
            };
            if let Some(handler) = fire {
                run_block_arg(core, handler, &[])?;
            }
            ret(gate, 0);
        }
        f::DISPATCH_SOURCE_CANCEL => {
            let handler = {
                let mut state = cell.borrow_mut();
                match state.libsys.dispatch_sources.get_mut(&x[0]) {
                    Some(source) => {
                        source.cancelled = true;
                        source.cancel_handler
                    }
                    None => 0,
                }
            };
            run_block_arg(core, handler, &[])?;
            ret(gate, 0);
        }
        f::DISPATCH_SOURCE_GET_DATA => {
            let state = cell.borrow();
            ret(
                gate,
                state
                    .libsys
                    .dispatch_sources
                    .get(&x[0])
                    .map(|s| s.data)
                    .unwrap_or(0),
            );
        }
        f::DISPATCH_SOURCE_GET_HANDLE => {
            let state = cell.borrow();
            ret(
                gate,
                state
                    .libsys
                    .dispatch_sources
                    .get(&x[0])
                    .map(|s| s.handle)
                    .unwrap_or(0),
            );
        }
        f::DISPATCH_SOURCE_GET_MASK => {
            let state = cell.borrow();
            ret(
                gate,
                state
                    .libsys
                    .dispatch_sources
                    .get(&x[0])
                    .map(|s| s.mask)
                    .unwrap_or(0),
            );
        }
        f::DISPATCH_SOURCE_MERGE_DATA => {
            let handler = {
                let mut state = cell.borrow_mut();
                match state.libsys.dispatch_sources.get_mut(&x[0]) {
                    Some(source) => {
                        source.data = source.data.wrapping_add(x[1]);
                        if source.resumed && !source.cancelled {
                            source.event_handler
                        } else {
                            0
                        }
                    }
                    None => 0,
                }
            };
            run_block_arg(core, handler, &[])?;
            ret(gate, 0);
        }
        f::DISPATCH_SOURCE_TESTCANCEL => {
            let state = cell.borrow();
            ret(
                gate,
                u64::from(
                    state
                        .libsys
                        .dispatch_sources
                        .get(&x[0])
                        .map(|s| s.cancelled)
                        .unwrap_or(false),
                ),
            );
        }
        f::DISPATCH_RESUME => {
            let (registration, event) = {
                let mut state = cell.borrow_mut();
                match state.libsys.dispatch_sources.get_mut(&x[0]) {
                    Some(source) => {
                        let first = !source.resumed;
                        source.resumed = true;
                        let event = if !source.cancelled
                            && source.timer.map(|(start, _, _)| start == 0).unwrap_or(false)
                        {
                            source.event_handler
                        } else {
                            0
                        };
                        (if first { source.registration_handler } else { 0 }, event)
                    }
                    None => (0, 0),
                }
            };
            run_block_arg(core, registration, &[])?;
            run_block_arg(core, event, &[])?;
            ret(gate, 0);
        }
        f::DISPATCH_SUSPEND => ret(gate, 0),
        f::DISPATCH_SEMAPHORE_CREATE => {
            let mut state = cell.borrow_mut();
            let addr = core.data_alloc(32, 8);
            state.libsys.semaphores.insert(addr, x[0] as i64);
            ret(gate, addr);
        }
        f::DISPATCH_SEMAPHORE_SIGNAL => {
            let mut state = cell.borrow_mut();
            *state.libsys.semaphores.entry(x[0]).or_insert(0) += 1;
            ret(gate, 0);
        }
        f::DISPATCH_SEMAPHORE_WAIT => {
            let mut state = cell.borrow_mut();
            let count = state.libsys.semaphores.entry(x[0]).or_insert(0);
            if *count > 0 {
                *count -= 1;
                ret(gate, 0);
            } else if x[1] == u64::MAX {
                // DISPATCH_TIME_FOREVER on a single guest
                // thread can never be signaled; consume and
                // continue rather than deadlock the launch.
                *count -= 1;
                ret(gate, 0);
            } else {
                let wait_ns = x[1].min(100_000_000);
                drop(state);
                std::thread::sleep(std::time::Duration::from_nanos(wait_ns));
                ret(gate, 1);
            }
        }
        f::DISPATCH_GROUP_ASYNC => {
            {
                let mut state = cell.borrow_mut();
                state
                    .groups
                    .entry(x[0])
                    .or_insert(crate::hle_dispatch::GroupState {
                        count: 0,
                        pending_blocks: Vec::new(),
                    })
                    .count += 1;
            }
            run_block_arg(core, x[2], &[])?;
            let ready = {
                let mut state = cell.borrow_mut();
                match state.groups.get_mut(&x[0]) {
                    Some(group) => {
                        group.count -= 1;
                        if group.count <= 0 {
                            std::mem::take(&mut group.pending_blocks)
                        } else {
                            Vec::new()
                        }
                    }
                    None => Vec::new(),
                }
            };
            for block in ready {
                run_block_arg(core, block, &[])?;
            }
            ret(gate, 0);
        }
        f::DISPATCH_GROUP_WAIT => {
            let state = cell.borrow();
            let count = state.groups.get(&x[0]).map(|g| g.count).unwrap_or(0);
            ret(gate, u64::from(count > 0));
        }
        f::DISPATCH_QUEUE_GET_LABEL => {
            let state = cell.borrow();
            let label = if x[0] == core.main_queue_addr() {
                "com.apple.main-thread".to_string()
            } else {
                state
                    .libsys
                    .queue_labels
                    .get(&x[0])
                    .cloned()
                    .unwrap_or_else(|| "com.apple.root.default-qos".to_string())
            };
            drop(state);
            let addr = core.data_alloc(label.len() + 1, 1);
            write_cstr(core, addr, &label, label.len() + 1);
            ret(gate, addr);
        }
        f::DISPATCH_QUEUE_SET_SPECIFIC => {
            let mut state = cell.borrow_mut();
            state.libsys.queue_specifics.insert((x[0], x[1]), x[2]);
            ret(gate, 0);
        }
        f::DISPATCH_QUEUE_GET_SPECIFIC => {
            let state = cell.borrow();
            ret(
                gate,
                state
                    .libsys
                    .queue_specifics
                    .get(&(x[0], x[1]))
                    .copied()
                    .unwrap_or(0),
            );
        }
        f::DISPATCH_GET_SPECIFIC => {
            let state = cell.borrow();
            ret(
                gate,
                state
                    .libsys
                    .queue_specifics
                    .get(&(core.main_queue_addr(), x[0]))
                    .copied()
                    .unwrap_or(0),
            );
        }
        f::DISPATCH_SET_TARGET_QUEUE | f::DISPATCH_SET_FINALIZER => ret(gate, 0),
        f::DISPATCH_WALLTIME => {
            if x[0] == 0 {
                ret(gate, x[1]);
            } else {
                let bytes = guest_bytes(core, x[0], 16);
                let sec = i64::from_le_bytes(bytes[0..8].try_into().unwrap_or([0; 8]));
                let nsec = i64::from_le_bytes(bytes[8..16].try_into().unwrap_or([0; 8]));
                let base = (sec.max(0) as u64)
                    .saturating_mul(1_000_000_000)
                    .saturating_add(nsec.max(0) as u64);
                ret(gate, base.wrapping_add(x[1]));
            }
        }
        // --- CMTime ---
        f::CMTIME_MAKE => {
            let time = if x[1] as i32 == 0 {
                cmtime_invalid()
            } else {
                CmTime {
                    value: x[0] as i64,
                    timescale: x[1] as i32,
                    flags: CMTIME_VALID,
                    epoch: 0,
                }
            };
            write_cmtime(core, x[8], time);
            ret(gate, 0);
        }
        f::CMTIME_MAKE_WITH_SECONDS => {
            let seconds = arg_f64(gate, 0);
            let time = if seconds.is_nan() {
                cmtime_invalid()
            } else if seconds == f64::INFINITY {
                CmTime { value: 0, timescale: 0, flags: CMTIME_POS_INF, epoch: 0 }
            } else if seconds == f64::NEG_INFINITY {
                CmTime { value: 0, timescale: 0, flags: CMTIME_NEG_INF, epoch: 0 }
            } else {
                let timescale = if (x[0] as i32) > 0 { x[0] as i32 } else { 600 };
                CmTime {
                    value: (seconds * timescale as f64).round() as i64,
                    timescale,
                    flags: CMTIME_VALID,
                    epoch: 0,
                }
            };
            write_cmtime(core, x[8], time);
            ret(gate, 0);
        }
        f::CMTIME_GET_SECONDS => {
            ret_f64(gate, cmtime_seconds(read_cmtime(core, x[0])));
        }
        f::CMTIME_ADD => {
            let result = cmtime_add(read_cmtime(core, x[0]), read_cmtime(core, x[1]), false);
            write_cmtime(core, x[8], result);
            ret(gate, 0);
        }
        f::CMTIME_SUBTRACT => {
            let result = cmtime_add(read_cmtime(core, x[0]), read_cmtime(core, x[1]), true);
            write_cmtime(core, x[8], result);
            ret(gate, 0);
        }
        f::CMTIME_COMPARE => {
            ret_i64(gate, cmtime_compare(read_cmtime(core, x[0]), read_cmtime(core, x[1])));
        }
        f::CMTIME_CONVERT_SCALE => {
            let time = read_cmtime(core, x[0]);
            let new_scale = x[1] as i32;
            let method = x[2] as i32;
            let result = if time.flags != CMTIME_VALID || new_scale <= 0 {
                cmtime_invalid()
            } else if time.timescale == 0 {
                CmTime { value: 0, timescale: new_scale, flags: CMTIME_VALID, epoch: time.epoch }
            } else {
                let scaled = time.value as f64 * new_scale as f64 / time.timescale as f64;
                let rounded = match method {
                    1 => scaled.trunc(),
                    2 => scaled.abs().ceil() * scaled.signum(),
                    4 => scaled.ceil(),
                    5 => scaled.floor(),
                    _ => scaled.round(),
                };
                CmTime {
                    value: rounded as i64,
                    timescale: new_scale,
                    flags: CMTIME_VALID,
                    epoch: time.epoch,
                }
            };
            write_cmtime(core, x[8], result);
            ret(gate, 0);
        }
        f::CMTIME_MAKE_FROM_DICTIONARY => {
            write_cmtime(core, x[8], cmtime_invalid());
            ret(gate, 0);
        }
        f::CMTIME_RANGE_CONTAINS_TIME => {
            let (start, duration) = read_cmtime_range(core, x[0]);
            let time = read_cmtime(core, x[1]);
            let contains = if duration.flags == CMTIME_INDEFINITE {
                cmtime_compare(time, start) >= 0
            } else {
                let end = cmtime_add(start, duration, false);
                cmtime_compare(time, start) >= 0 && cmtime_compare(time, end) < 0
            };
            ret(gate, u64::from(contains));
        }
        f::CMTIME_RANGE_CONTAINS_RANGE => {
            let (start1, dur1) = read_cmtime_range(core, x[0]);
            let (start2, dur2) = read_cmtime_range(core, x[1]);
            let end1 = cmtime_add(start1, dur1, false);
            let end2 = cmtime_add(start2, dur2, false);
            let contains = cmtime_compare(start2, start1) >= 0
                && cmtime_compare(end2, end1) <= 0;
            ret(gate, u64::from(contains));
        }
        f::CMTIME_RANGE_EQUAL => {
            let (start1, dur1) = read_cmtime_range(core, x[0]);
            let (start2, dur2) = read_cmtime_range(core, x[1]);
            let equal = cmtime_compare(start1, start2) == 0
                && cmtime_compare(dur1, dur2) == 0;
            ret(gate, u64::from(equal));
        }
        f::CMTIME_RANGE_FROM_TIME_TO_TIME => {
            let start = read_cmtime(core, x[0]);
            let end = read_cmtime(core, x[1]);
            let duration = cmtime_add(end, start, true);
            write_cmtime_range(core, x[8], start, duration);
            ret(gate, 0);
        }
        f::CMTIME_RANGE_GET_END => {
            let (start, duration) = read_cmtime_range(core, x[0]);
            write_cmtime(core, x[8], cmtime_add(start, duration, false));
            ret(gate, 0);
        }
        f::CMTIME_RANGE_GET_INTERSECTION => {
            let (start1, dur1) = read_cmtime_range(core, x[0]);
            let (start2, dur2) = read_cmtime_range(core, x[1]);
            let end1 = cmtime_add(start1, dur1, false);
            let end2 = cmtime_add(start2, dur2, false);
            let start = if cmtime_compare(start1, start2) >= 0 { start1 } else { start2 };
            let end = if cmtime_compare(end1, end2) <= 0 { end1 } else { end2 };
            if cmtime_compare(end, start) <= 0 {
                write_cmtime_range(core, x[8], cmtime_invalid(), cmtime_invalid());
            } else {
                let duration = cmtime_add(end, start, true);
                write_cmtime_range(core, x[8], start, duration);
            }
            ret(gate, 0);
        }
        f::CMTIME_RANGE_GET_UNION => {
            let (start1, dur1) = read_cmtime_range(core, x[0]);
            let (start2, dur2) = read_cmtime_range(core, x[1]);
            let end1 = cmtime_add(start1, dur1, false);
            let end2 = cmtime_add(start2, dur2, false);
            let start = if cmtime_compare(start1, start2) <= 0 { start1 } else { start2 };
            let end = if cmtime_compare(end1, end2) >= 0 { end1 } else { end2 };
            let duration = cmtime_add(end, start, true);
            write_cmtime_range(core, x[8], start, duration);
            ret(gate, 0);
        }
        // --- sincos / matrix invert ---
        f::SINCOS_STRET => {
            // __double2 {sin, cos} is a two-double HFA:
            // returned in d0/d1, not through x8.
            let value = arg_f64(gate, 0);
            gate.v[0] = value.sin().to_bits() as u128;
            gate.v[1] = value.cos().to_bits() as u128;
            ret(gate, 0);
        }
        f::SINCOSF_STRET => {
            let value = arg_f32(gate, 0);
            gate.v[0] = value.sin().to_bits() as u128;
            gate.v[1] = value.cos().to_bits() as u128;
            ret(gate, 0);
        }
        f::INVERT_D2 => {
            let a = arg_f64(gate, 0);
            let c = f64::from_bits((gate.v[0] >> 64) as u64);
            let b = arg_f64(gate, 1);
            let d = f64::from_bits((gate.v[1] >> 64) as u64);
            let det = a * d - b * c;
            if det == 0.0 {
                gate.v[0] = 0;
                gate.v[1] = 0;
            } else {
                gate.v[0] = (d / det).to_bits() as u128 | (((-c / det).to_bits() as u128) << 64);
                gate.v[1] = ((-b / det).to_bits() as u128) | (((a / det).to_bits() as u128) << 64);
            }
            ret(gate, 0);
        }
        f::INVERT_D3 => {
            let cols: [[f64; 3]; 3] = [
                [
                    arg_f64(gate, 0),
                    f64::from_bits((gate.v[0] >> 64) as u64),
                    arg_f64(gate, 1),
                ],
                [
                    arg_f64(gate, 2),
                    f64::from_bits((gate.v[2] >> 64) as u64),
                    arg_f64(gate, 3),
                ],
                [
                    arg_f64(gate, 4),
                    f64::from_bits((gate.v[4] >> 64) as u64),
                    arg_f64(gate, 5),
                ],
            ];
            let m = [
                [cols[0][0], cols[1][0], cols[2][0]],
                [cols[0][1], cols[1][1], cols[2][1]],
                [cols[0][2], cols[1][2], cols[2][2]],
            ];
            match invert3(m) {
                Some(inv) => {
                    for col in 0..3 {
                        gate.v[col * 2] = inv[0][col].to_bits() as u128
                            | ((inv[1][col].to_bits() as u128) << 64);
                        gate.v[col * 2 + 1] = inv[2][col].to_bits() as u128;
                    }
                }
                None => {
                    for v in gate.v.iter_mut().take(6) {
                        *v = 0;
                    }
                }
            }
            ret(gate, 0);
        }
        f::INVERT_D4 => {
            let mut m = [[0f64; 4]; 4];
            for col in 0..4 {
                for row in 0..4 {
                    let v = gate.v[col * 2 + row / 2];
                    m[row][col] = f64::from_bits(if row % 2 == 0 {
                        v as u64
                    } else {
                        (v >> 64) as u64
                    });
                }
            }
            match invert4(m) {
                Some(inv) => {
                    for col in 0..4 {
                        for pair in 0..2 {
                            let lo = inv[pair * 2][col].to_bits() as u128;
                            let hi = inv[pair * 2 + 1][col].to_bits() as u128;
                            gate.v[col * 2 + pair] = lo | (hi << 64);
                        }
                    }
                }
                None => {
                    for v in gate.v.iter_mut() {
                        *v = 0;
                    }
                }
            }
            ret(gate, 0);
        }
        f::INVERT_F2 => {
            let a = arg_f32(gate, 0) as f64;
            let c = f32::from_bits((gate.v[0] >> 32) as u32) as f64;
            let b = arg_f32(gate, 1) as f64;
            let d = f32::from_bits((gate.v[1] >> 32) as u32) as f64;
            let det = a * d - b * c;
            if det == 0.0 {
                gate.v[0] = 0;
                gate.v[1] = 0;
            } else {
                gate.v[0] = ((d / det) as f32).to_bits() as u128
                    | (((( -c / det) as f32).to_bits() as u128) << 32);
                gate.v[1] = (((-b / det) as f32).to_bits() as u128)
                    | ((((a / det) as f32).to_bits() as u128) << 32);
            }
            ret(gate, 0);
        }
        f::INVERT_F3 => {
            let mut m = [[0f64; 3]; 3];
            for col in 0..3 {
                for row in 0..3 {
                    m[row][col] =
                        f32::from_bits((gate.v[col] >> (row * 32)) as u32) as f64;
                }
            }
            match invert3(m) {
                Some(inv) => {
                    for col in 0..3 {
                        let mut packed = 0u128;
                        for row in 0..3 {
                            packed |= ((inv[row][col] as f32).to_bits() as u128) << (row * 32);
                        }
                        gate.v[col] = packed;
                    }
                }
                None => {
                    for v in gate.v.iter_mut().take(3) {
                        *v = 0;
                    }
                }
            }
            ret(gate, 0);
        }
        f::INVERT_F4 => {
            let mut m = [[0f64; 4]; 4];
            for col in 0..4 {
                for row in 0..4 {
                    m[row][col] =
                        f32::from_bits((gate.v[col] >> (row * 32)) as u32) as f64;
                }
            }
            match invert4(m) {
                Some(inv) => {
                    for col in 0..4 {
                        let mut packed = 0u128;
                        for row in 0..4 {
                            packed |= ((inv[row][col] as f32).to_bits() as u128) << (row * 32);
                        }
                        gate.v[col] = packed;
                    }
                }
                None => {
                    for v in gate.v.iter_mut().take(4) {
                        *v = 0;
                    }
                }
            }
            ret(gate, 0);
        }
        // --- misc ---
        f::CHKSTK => {
            // ___chkstk_darwin probes the stack pages below SP
            // for an alloca of the size in x8/x9 and preserves
            // every register (callers keep the alloca size in
            // x8 across the call), so leave gate.x untouched.
            let size = x[8].min(1024 * 1024);
            let mut probe = gate.sp;
            let bottom = gate.sp.saturating_sub(size);
            while probe > bottom {
                probe = probe.saturating_sub(4096);
                let _ = core.read_bytes(probe, 1);
            }
        }
        f::GETADDRINFO => {
            use crate::guest_sockets as gs;
            let node = if x[0] != 0 {
                Some(read_cstr_lossy(core, x[0]))
            } else {
                None
            };
            let service = if x[1] != 0 {
                Some(read_cstr_lossy(core, x[1]))
            } else {
                None
            };
            let (mut hflags, mut hfamily, mut hsocktype, mut hprotocol) = (0i32, 0i32, 0i32, 0i32);
            if x[2] != 0 {
                if let Ok(b) = core.read_bytes(x[2], 16) {
                    hflags = i32::from_le_bytes(b[0..4].try_into().unwrap());
                    hfamily = i32::from_le_bytes(b[4..8].try_into().unwrap());
                    hsocktype = i32::from_le_bytes(b[8..12].try_into().unwrap());
                    hprotocol = i32::from_le_bytes(b[12..16].try_into().unwrap());
                }
            }
            let resolved = gs::resolve(
                node.as_deref(),
                service.as_deref(),
                hfamily,
                hsocktype,
                hprotocol,
                hflags,
            );
            match resolved {
                Err(eai) => {
                    if x[3] != 0 {
                        core.write_u64(x[3], 0);
                    }
                    ret(gate, eai as u64);
                }
                Ok(list) => {
                    let mut state = cell.borrow_mut();
                    let mut allocs: Vec<u64> = Vec::new();
                    let mut head = 0u64;
                    let mut prev = 0u64;
                    for item in &list {
                        let node_addr = state.libsys.heap_alloc(core, 48, 8);
                        let sa = gs::GuestAddr::Inet(item.addr);
                        let sa_bytes = gs::format_sockaddr(&sa);
                        let sa_addr = state.libsys.heap_alloc(core, sa_bytes.len() as u64, 8);
                        put_bytes(core, sa_addr, &sa_bytes);
                        let canon = if hflags & gs::AI_CANONNAME != 0 {
                            let name = node.clone().unwrap_or_default();
                            let addr = state.libsys.heap_alloc(core, name.len() as u64 + 1, 8);
                            let mut bytes = name.into_bytes();
                            bytes.push(0);
                            put_bytes(core, addr, &bytes);
                            allocs.push(addr);
                            addr
                        } else {
                            0
                        };
                        let mut b = [0u8; 48];
                        b[0..4].copy_from_slice(&hflags.to_le_bytes());
                        b[4..8].copy_from_slice(&sa.family().to_le_bytes());
                        b[8..12].copy_from_slice(&item.socktype.to_le_bytes());
                        b[12..16].copy_from_slice(&item.protocol.to_le_bytes());
                        b[16..20].copy_from_slice(&(sa_bytes.len() as u32).to_le_bytes());
                        b[24..32].copy_from_slice(&canon.to_le_bytes());
                        b[32..40].copy_from_slice(&sa_addr.to_le_bytes());
                        put_bytes(core, node_addr, &b);
                        allocs.push(node_addr);
                        allocs.push(sa_addr);
                        if head == 0 {
                            head = node_addr;
                        } else {
                            core.write_u64(prev + 40, node_addr);
                        }
                        prev = node_addr;
                    }
                    state.libsys.addrinfo_allocs.insert(head, allocs);
                    if x[3] != 0 {
                        core.write_u64(x[3], head);
                    }
                    ret(gate, 0);
                }
            }
        }
        f::FREEADDRINFO => {
            let mut state = cell.borrow_mut();
            if let Some(allocs) = state.libsys.addrinfo_allocs.remove(&x[0]) {
                for addr in allocs {
                    state.libsys.heap_free_block(addr);
                }
            }
            ret(gate, 0);
        }
        f::GETNAMEINFO => {
            use crate::guest_sockets as gs;
            // (sa, salen, host, hostlen, serv, servlen, flags)
            let parsed = read_sockaddr(core, x[0], x[1]);
            match parsed {
                Err(_) => ret(gate, gs::EAI_NONAME as u64),
                Ok(addr) => {
                    let flags = x[6] as i32;
                    let mut code = 0u64;
                    if x[2] != 0 && x[3] > 0 {
                        // NI_NAMEREQD (4): no reverse names in
                        // this runtime; fail honestly.
                        if flags & 0x4 != 0 {
                            code = gs::EAI_NONAME as u64;
                        } else {
                            let host = match &addr {
                                gs::GuestAddr::Inet(sa) => sa.ip().to_string(),
                                gs::GuestAddr::Unix(p) => p.clone(),
                                gs::GuestAddr::Unspec => String::new(),
                            };
                            let cap = (x[3] as usize).saturating_sub(1).min(host.len());
                            let mut bytes = host.as_bytes()[..cap].to_vec();
                            bytes.push(0);
                            put_bytes(core, x[2], &bytes);
                        }
                    }
                    if code == 0 && x[4] != 0 && x[5] > 0 {
                        let serv = match &addr {
                            gs::GuestAddr::Inet(sa) => {
                                let port = sa.port();
                                if flags & 0x8 != 0 {
                                    port.to_string()
                                } else {
                                    match port {
                                        80 => "http".to_string(),
                                        443 => "https".to_string(),
                                        53 => "domain".to_string(),
                                        22 => "ssh".to_string(),
                                        _ => port.to_string(),
                                    }
                                }
                            }
                            _ => String::new(),
                        };
                        let cap = (x[5] as usize).saturating_sub(1).min(serv.len());
                        let mut bytes = serv.as_bytes()[..cap].to_vec();
                        bytes.push(0);
                        put_bytes(core, x[4], &bytes);
                    }
                    ret(gate, code);
                }
            }
        }
        f::GAI_STRERROR => {
            use crate::guest_sockets as gs;
            let text = match x[0] as i32 {
                gs::EAI_AGAIN => "Temporary failure in name resolution",
                gs::EAI_BADFLAGS => "Bad value for ai_flags",
                gs::EAI_FAIL => "Non-recoverable failure in name resolution",
                gs::EAI_FAMILY => "ai_family not supported",
                gs::EAI_NONAME => "Name or service not known",
                gs::EAI_SERVICE => "Servname not supported for ai_socktype",
                _ => "Unknown error",
            };
            let mut state = cell.borrow_mut();
            let addr = state.libsys.heap_alloc(core, text.len() as u64 + 1, 8);
            let mut bytes = text.as_bytes().to_vec();
            bytes.push(0);
            put_bytes(core, addr, &bytes);
            ret(gate, addr);
        }
        // --- sockets (network-egress slice) ---
        f::SOCKET => {
            let mut state = cell.borrow_mut();
            match crate::guest_sockets::GuestSocket::new(x[0] as i32, x[1] as i32, x[2] as i32)
            {
                Ok(sock) => {
                    let fd = state.libsys.alloc_fd(Fd::Socket(Rc::new(std::cell::RefCell::new(sock))));
                    ret_i64(gate, fd as i64);
                }
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::SOCKETPAIR => {
            let mut state = cell.borrow_mut();
            if x[0] as i32 != crate::guest_sockets::AF_UNIX {
                fail(core, &mut state, gate, crate::guest_sockets::EAFNOSUPPORT);
            } else {
                match crate::guest_sockets::GuestSocket::pair() {
                    Ok((a, b)) => {
                        let fa = state.libsys.alloc_fd(Fd::Socket(Rc::new(std::cell::RefCell::new(a))));
                        let fb = state.libsys.alloc_fd(Fd::Socket(Rc::new(std::cell::RefCell::new(b))));
                        if x[3] != 0 {
                            let mut b8 = [0u8; 8];
                            b8[0..4].copy_from_slice(&fa.to_le_bytes());
                            b8[4..8].copy_from_slice(&fb.to_le_bytes());
                            put_bytes(core, x[3], &b8);
                        }
                        ret(gate, 0);
                    }
                    Err(e) => fail(core, &mut state, gate, e),
                }
            }
        }
        f::BIND => {
            let mut state = cell.borrow_mut();
            let parsed = read_sockaddr(core, x[1], x[2]);
            match (sock_of(&state, x[0] as i32), parsed) {
                (Ok(sock), Ok(addr)) => {
                    let host = match &addr {
                        crate::guest_sockets::GuestAddr::Unix(p) => {
                            Some(unix_host_path(&mut state, p))
                        }
                        _ => None,
                    };
                    match sock.borrow_mut().bind(&addr, host) {
                        Ok(()) => ret(gate, 0),
                        Err(e) => fail(core, &mut state, gate, e),
                    }
                }
                (Err(e), _) => fail(core, &mut state, gate, e),
                (_, Err(e)) => fail(core, &mut state, gate, e),
            }
        }
        f::LISTEN => {
            let mut state = cell.borrow_mut();
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => match sock.borrow_mut().listen(x[1] as i32) {
                    Ok(()) => ret(gate, 0),
                    Err(e) => fail(core, &mut state, gate, e),
                },
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::ACCEPT => {
            let mut state = cell.borrow_mut();
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => match sock.borrow_mut().accept() {
                    Ok(mut accepted) => {
                        let peer = accepted.peer_addr().unwrap_or(crate::guest_sockets::GuestAddr::Unspec);
                        let fd = state
                            .libsys
                            .alloc_fd(Fd::Socket(Rc::new(std::cell::RefCell::new(accepted))));
                        write_sockaddr(core, x[1], x[2], &peer);
                        ret_i64(gate, fd as i64);
                    }
                    Err(e) => fail(core, &mut state, gate, e),
                },
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::CONNECT => {
            let mut state = cell.borrow_mut();
            let parsed = read_sockaddr(core, x[1], x[2]);
            match (sock_of(&state, x[0] as i32), parsed) {
                (Ok(sock), Ok(addr)) => {
                    let host = match &addr {
                        crate::guest_sockets::GuestAddr::Unix(p) => {
                            Some(unix_host_path(&mut state, p))
                        }
                        _ => None,
                    };
                    match sock.borrow_mut().connect(&addr, host) {
                        Ok(()) => ret(gate, 0),
                        Err(e) => fail(core, &mut state, gate, e),
                    }
                }
                (Err(e), _) => fail(core, &mut state, gate, e),
                (_, Err(e)) => fail(core, &mut state, gate, e),
            }
        }
        f::CONNECTX => {
            // (fd, sa_endpoints*, associd, flags, iov, iovlen,
            // bytes_sent*)
            let mut state = cell.borrow_mut();
            let endpoints = core.read_bytes(x[1], 40).unwrap_or_default();
            let get_ptr = |off: usize| -> u64 {
                if endpoints.len() >= off + 8 {
                    u64::from_le_bytes(endpoints[off..off + 8].try_into().unwrap())
                } else {
                    0
                }
            };
            let get_len = |off: usize| -> u64 {
                if endpoints.len() >= off + 4 {
                    u32::from_le_bytes(endpoints[off..off + 4].try_into().unwrap()) as u64
                } else {
                    0
                }
            };
            let src = if get_ptr(8) != 0 {
                read_sockaddr(core, get_ptr(8), get_len(16)).ok()
            } else {
                None
            };
            let dst = read_sockaddr(core, get_ptr(24), get_len(32));
            match (sock_of(&state, x[0] as i32), dst) {
                (Ok(sock), Ok(dst)) => {
                    let src_host = match &src {
                        Some(crate::guest_sockets::GuestAddr::Unix(p)) => {
                            Some(unix_host_path(&mut state, p))
                        }
                        _ => None,
                    };
                    let dst_host = match &dst {
                        crate::guest_sockets::GuestAddr::Unix(p) => {
                            Some(unix_host_path(&mut state, p))
                        }
                        _ => None,
                    };
                    match sock.borrow_mut().connectx(src.as_ref(), &dst, src_host, dst_host) {
                        Ok(()) => {
                            // CONNECT_DATA: send the iov payload.
                            let mut sent = 0u64;
                            if x[4] != 0 && x[5] > 0 {
                                let mut payload = Vec::new();
                                for i in 0..(x[5] as usize).min(64) {
                                    if let Ok(b) = core.read_bytes(x[4] + (i as u64) * 16, 16) {
                                        let base = u64::from_le_bytes(b[0..8].try_into().unwrap());
                                        let len = u64::from_le_bytes(b[8..16].try_into().unwrap()) as usize;
                                        payload.extend(guest_bytes(core, base, len.min(65536)));
                                    }
                                }
                                if let Ok(n) = sock.borrow_mut().send(&payload, 0) {
                                    sent = n as u64;
                                }
                            }
                            if x[6] != 0 {
                                core.write_u64(x[6], sent);
                            }
                            ret(gate, 0);
                        }
                        Err(e) => fail(core, &mut state, gate, e),
                    }
                }
                (Err(e), _) => fail(core, &mut state, gate, e),
                (_, Err(e)) => fail(core, &mut state, gate, e),
            }
        }
        f::DISCONNECTX => {
            let mut state = cell.borrow_mut();
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => match sock.borrow_mut().disconnectx() {
                    Ok(()) => ret(gate, 0),
                    Err(e) => fail(core, &mut state, gate, e),
                },
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::SEND => {
            let bytes = guest_bytes(core, x[1], (x[2] as usize).min(1 << 20));
            let mut state = cell.borrow_mut();
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => match sock.borrow_mut().send(&bytes, x[3] as i32) {
                    Ok(n) => ret_i64(gate, n as i64),
                    Err(e) => fail(core, &mut state, gate, e),
                },
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::RECV => {
            let mut state = cell.borrow_mut();
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => {
                    let mut buf = vec![0u8; (x[2] as usize).min(1 << 20)];
                    match sock.borrow_mut().recv(&mut buf, x[3] as i32) {
                        Ok((n, _)) => {
                            if n > 0 {
                                put_bytes(core, x[1], &buf[..n]);
                            }
                            ret_i64(gate, n as i64);
                        }
                        Err(e) => fail(core, &mut state, gate, e),
                    }
                }
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::SENDTO => {
            let bytes = guest_bytes(core, x[1], (x[2] as usize).min(1 << 20));
            let mut state = cell.borrow_mut();
            let dest = if x[4] != 0 {
                match read_sockaddr(core, x[4], x[5]) {
                    Ok(a) => Some(a),
                    Err(e) => {
                        fail(core, &mut state, gate, e);
                        return Ok(());
                    }
                }
            } else {
                None
            };
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => {
                    let host = match &dest {
                        Some(crate::guest_sockets::GuestAddr::Unix(p)) => {
                            Some(unix_host_path(&mut state, p))
                        }
                        _ => None,
                    };
                    match sock.borrow_mut().send_to(&bytes, x[3] as i32, dest.as_ref(), host) {
                        Ok(n) => ret_i64(gate, n as i64),
                        Err(e) => fail(core, &mut state, gate, e),
                    }
                }
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::RECVFROM => {
            let mut state = cell.borrow_mut();
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => {
                    let mut buf = vec![0u8; (x[2] as usize).min(1 << 20)];
                    match sock.borrow_mut().recv(&mut buf, x[3] as i32) {
                        Ok((n, from)) => {
                            if n > 0 {
                                put_bytes(core, x[1], &buf[..n]);
                            }
                            if let Some(from) = from {
                                write_sockaddr(core, x[4], x[5], &from);
                            }
                            ret_i64(gate, n as i64);
                        }
                        Err(e) => fail(core, &mut state, gate, e),
                    }
                }
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::SENDMSG => {
            let mut state = cell.borrow_mut();
            let msg = core.read_bytes(x[1], 48).unwrap_or_default();
            let get_ptr = |b: &[u8], off: usize| -> u64 {
                if b.len() >= off + 8 {
                    u64::from_le_bytes(b[off..off + 8].try_into().unwrap())
                } else {
                    0
                }
            };
            let name_ptr = get_ptr(&msg, 0);
            let name_len = if msg.len() >= 12 {
                u32::from_le_bytes(msg[8..12].try_into().unwrap()) as u64
            } else {
                0
            };
            let iov_ptr = get_ptr(&msg, 16);
            let iov_len = if msg.len() >= 28 {
                i32::from_le_bytes(msg[24..28].try_into().unwrap())
            } else {
                0
            };
            let dest = if name_ptr != 0 {
                match read_sockaddr(core, name_ptr, name_len) {
                    Ok(a) => Some(a),
                    Err(e) => {
                        fail(core, &mut state, gate, e);
                        return Ok(());
                    }
                }
            } else {
                None
            };
            let mut payload = Vec::new();
            for i in 0..(iov_len.max(0) as usize).min(256) {
                if let Ok(b) = core.read_bytes(iov_ptr + (i as u64) * 16, 16) {
                    let base = u64::from_le_bytes(b[0..8].try_into().unwrap());
                    let len = u64::from_le_bytes(b[8..16].try_into().unwrap()) as usize;
                    payload.extend(guest_bytes(core, base, len.min(1 << 20)));
                    if payload.len() > (4 << 20) {
                        break;
                    }
                }
            }
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => {
                    let host = match &dest {
                        Some(crate::guest_sockets::GuestAddr::Unix(p)) => {
                            Some(unix_host_path(&mut state, p))
                        }
                        _ => None,
                    };
                    match sock.borrow_mut().send_to(&payload, x[2] as i32, dest.as_ref(), host) {
                        Ok(n) => ret_i64(gate, n as i64),
                        Err(e) => fail(core, &mut state, gate, e),
                    }
                }
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::RECVMSG => {
            let mut state = cell.borrow_mut();
            let msg = core.read_bytes(x[1], 48).unwrap_or_default();
            let get_ptr = |b: &[u8], off: usize| -> u64 {
                if b.len() >= off + 8 {
                    u64::from_le_bytes(b[off..off + 8].try_into().unwrap())
                } else {
                    0
                }
            };
            let name_ptr = get_ptr(&msg, 0);
            let iov_ptr = get_ptr(&msg, 16);
            let iov_len = if msg.len() >= 28 {
                i32::from_le_bytes(msg[24..28].try_into().unwrap())
            } else {
                0
            };
            let mut iovs: Vec<(u64, usize)> = Vec::new();
            let mut capacity = 0usize;
            for i in 0..(iov_len.max(0) as usize).min(256) {
                if let Ok(b) = core.read_bytes(iov_ptr + (i as u64) * 16, 16) {
                    let base = u64::from_le_bytes(b[0..8].try_into().unwrap());
                    let len = u64::from_le_bytes(b[8..16].try_into().unwrap()) as usize;
                    capacity += len.min(1 << 20);
                    iovs.push((base, len.min(1 << 20)));
                }
            }
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => {
                    let mut buf = vec![0u8; capacity];
                    match sock.borrow_mut().recv(&mut buf, x[2] as i32) {
                        Ok((n, from)) => {
                            let mut off = 0usize;
                            for (base, len) in &iovs {
                                if off >= n {
                                    break;
                                }
                                let take = (*len).min(n - off);
                                put_bytes(core, *base, &buf[off..off + take]);
                                off += take;
                            }
                            if name_ptr != 0 {
                                if let Some(from) = from {
                                    let bytes = crate::guest_sockets::format_sockaddr(&from);
                                    let cap = if msg.len() >= 12 {
                                        u32::from_le_bytes(msg[8..12].try_into().unwrap()) as usize
                                    } else {
                                        0
                                    };
                                    let w = cap.min(bytes.len());
                                    if w > 0 {
                                        let _ = core.write_bytes(name_ptr, &bytes[..w]);
                                    }
                                    let _ = core.write_bytes(
                                        x[1] + 8,
                                        &(bytes.len() as u32).to_le_bytes(),
                                    );
                                }
                            }
                            // msg_controllen = 0, msg_flags = 0:
                            // no ancillary data in this runtime.
                            let _ = core.write_bytes(x[1] + 40, &0u32.to_le_bytes());
                            let _ = core.write_bytes(x[1] + 44, &0i32.to_le_bytes());
                            ret_i64(gate, n as i64);
                        }
                        Err(e) => fail(core, &mut state, gate, e),
                    }
                }
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::SHUTDOWN => {
            let mut state = cell.borrow_mut();
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => match sock.borrow_mut().shutdown(x[1] as i32) {
                    Ok(()) => ret(gate, 0),
                    Err(e) => fail(core, &mut state, gate, e),
                },
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETSOCKNAME => {
            let mut state = cell.borrow_mut();
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => {
                    let local = sock.borrow_mut().local_addr();
                    write_sockaddr(core, x[1], x[2], &local);
                    ret(gate, 0);
                }
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETPEERNAME => {
            let mut state = cell.borrow_mut();
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => match sock.borrow_mut().peer_addr() {
                    Ok(peer) => {
                        write_sockaddr(core, x[1], x[2], &peer);
                        ret(gate, 0);
                    }
                    Err(e) => fail(core, &mut state, gate, e),
                },
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::SETSOCKOPT => {
            let mut state = cell.borrow_mut();
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => {
                    let value = core
                        .read_bytes(x[3], 4)
                        .ok()
                        .map_or(0, |b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]));
                    match sock.borrow_mut().set_option(x[1] as i32, x[2] as i32, value) {
                        Ok(()) => ret(gate, 0),
                        Err(e) => fail(core, &mut state, gate, e),
                    }
                }
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETSOCKOPT => {
            let mut state = cell.borrow_mut();
            match sock_of(&state, x[0] as i32) {
                Ok(sock) => match sock.borrow_mut().get_option(x[1] as i32, x[2] as i32) {
                    Ok(value) => {
                        if x[3] != 0 {
                            let _ = core.write_bytes(x[3], &value.to_le_bytes());
                        }
                        if x[4] != 0 {
                            let _ = core.write_bytes(x[4], &4u32.to_le_bytes());
                        }
                        ret(gate, 0);
                    }
                    Err(e) => fail(core, &mut state, gate, e),
                },
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::KQUEUE => {
            let mut state = cell.borrow_mut();
            let fd = state.libsys.alloc_fd(Fd::Kqueue(Rc::new(std::cell::RefCell::new(
                darwin_kernel::events::Kqueue::new(),
            ))));
            ret_i64(gate, fd as i64);
        }
        f::KEVENT => {
            // (kq, changelist, nchanges, eventlist, nevents,
            // timeout) — timeout accepted, never waited on
            // (the runtime is tick-driven; readiness is
            // reported as it stands).
            let mut state = cell.borrow_mut();
            match kqueue_of(&state, x[0] as i32) {
                Ok(kq) => {
                    let now = state.libsys.clock.elapsed_ns() / 1_000_000;
                    let mut receipts = Vec::new();
                    if x[1] != 0 && x[2] > 0 {
                        let mut changes = Vec::new();
                        for i in 0..(x[2] as usize).min(1024) {
                            if let Ok(b) = core.read_bytes(x[1] + (i as u64) * 32, 32) {
                                if let Some(ev) = darwin_kernel::events::Kevent::from_bytes(&b) {
                                    changes.push(ev);
                                }
                            }
                        }
                        receipts = kq.borrow_mut().register_receipts(&changes, now);
                    }
                    let readable = |ident: u64| fd_readable(&state, ident as i32, 0).0;
                    let writable = |ident: u64| fd_writable(&state, ident as i32, 0);
                    let mut fired = kq.borrow_mut().pending(now, &readable, &writable);
                    // EVFILT_READ data carries the byte count.
                    for ev in fired.iter_mut() {
                        if ev.filter == darwin_kernel::events::EVFILT_READ {
                            ev.data = fd_readable(&state, ev.ident as i32, 0).1;
                        }
                    }
                    let mut out: Vec<darwin_kernel::events::Kevent> = receipts;
                    out.extend(fired);
                    let cap = (x[4] as usize).min(1024);
                    let count = out.len().min(cap);
                    for (i, ev) in out.iter().take(count).enumerate() {
                        put_bytes(core, x[3] + (i as u64) * 32, &ev.to_bytes());
                    }
                    ret_i64(gate, count as i64);
                }
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::POLL => {
            // (fds, nfds, timeout) — timeout accepted, never
            // waited on, like kevent.
            let mut state = cell.borrow_mut();
            let nfds = (x[1] as usize).min(1024);
            let mut ready = 0i64;
            for i in 0..nfds {
                let base = x[0] + (i as u64) * 8;
                let Ok(b) = core.read_bytes(base, 8) else {
                    continue;
                };
                let fd = i32::from_le_bytes(b[0..4].try_into().unwrap());
                let events = i16::from_le_bytes(b[4..6].try_into().unwrap());
                let mut revents: i16 = 0;
                if fd >= 0 {
                    if !state.libsys.fds.contains_key(&fd) {
                        revents |= 0x20; // POLLNVAL
                    } else {
                        if events & 0x1 != 0 && fd_readable(&state, fd, 0).0 {
                            revents |= 0x1; // POLLIN
                        }
                        if events & 0x4 != 0 && fd_writable(&state, fd, 0) {
                            revents |= 0x4; // POLLOUT
                        }
                        if fd_exception(&state, fd) {
                            revents |= 0x8; // POLLERR
                        }
                    }
                }
                if revents != 0 {
                    ready += 1;
                }
                let _ = core.write_bytes(base + 6, &revents.to_le_bytes());
            }
            ret_i64(gate, ready);
        }
        f::SELECT => {
            // (nfds, readfds, writefds, exceptfds, timeout)
            let mut state = cell.borrow_mut();
            let nfds = (x[0] as i32).clamp(0, 1024);
            let read_set = |core: &BridgeCore, ptr: u64| -> [u8; 128] {
                let mut set = [0u8; 128];
                if ptr != 0 {
                    if let Ok(b) = core.read_bytes(ptr, 128) {
                        set.copy_from_slice(&b);
                    }
                }
                set
            };
            let in_set = |set: &[u8; 128], fd: i32| -> bool {
                fd >= 0 && (set[(fd / 8) as usize] >> (fd % 8)) & 1 == 1
            };
            let rset = read_set(core, x[1]);
            let wset = read_set(core, x[2]);
            let eset = read_set(core, x[3]);
            let mut rout = [0u8; 128];
            let mut wout = [0u8; 128];
            let mut eout = [0u8; 128];
            let mut ready = 0i64;
            for fd in 0..nfds {
                if in_set(&rset, fd) && fd_readable(&state, fd, 0).0 {
                    rout[(fd / 8) as usize] |= 1 << (fd % 8);
                    ready += 1;
                }
                if in_set(&wset, fd) && fd_writable(&state, fd, 0) {
                    wout[(fd / 8) as usize] |= 1 << (fd % 8);
                    ready += 1;
                }
                if in_set(&eset, fd) && fd_exception(&state, fd) {
                    eout[(fd / 8) as usize] |= 1 << (fd % 8);
                    ready += 1;
                }
            }
            if x[1] != 0 {
                put_bytes(core, x[1], &rout);
            }
            if x[2] != 0 {
                put_bytes(core, x[2], &wout);
            }
            if x[3] != 0 {
                put_bytes(core, x[3], &eout);
            }
            ret_i64(gate, ready);
        }
        // --- SCNetworkReachability: the single NECP path ---
        f::SC_REACH_CREATE_NAME => {
            let name = read_cstr_lossy(core, x[1]);
            let target = name
                .parse::<std::net::IpAddr>()
                .ok()
                .map(|ip| crate::guest_sockets::GuestAddr::Inet(std::net::SocketAddr::new(ip, 0)));
            let mut state = cell.borrow_mut();
            let handle = state.libsys.heap_alloc(core, 8, 8);
            state.libsys.reachability.insert(
                handle,
                ReachState {
                    target,
                    callback: 0,
                    context: 0,
                },
            );
            ret(gate, handle);
        }
        f::SC_REACH_CREATE_ADDR => {
            let target = read_sockaddr(core, x[1], 128).ok();
            let mut state = cell.borrow_mut();
            let handle = state.libsys.heap_alloc(core, 8, 8);
            state.libsys.reachability.insert(
                handle,
                ReachState {
                    target,
                    callback: 0,
                    context: 0,
                },
            );
            ret(gate, handle);
        }
        f::SC_REACH_GET_FLAGS => {
            let state = cell.borrow();
            match state.libsys.reachability.get(&x[0]) {
                Some(reach) => {
                    let flags = crate::guest_sockets::reachability_flags(reach.target.as_ref());
                    if x[1] != 0 {
                        let _ = core.write_bytes(x[1], &flags.to_le_bytes());
                    }
                    ret(gate, 1);
                }
                None => ret(gate, 0),
            }
        }
        f::SC_REACH_SET_CALLBACK => {
            let mut state = cell.borrow_mut();
            match state.libsys.reachability.get_mut(&x[0]) {
                Some(reach) => {
                    reach.callback = x[1];
                    // SCNetworkReachabilityContext: version
                    // (8 bytes with padding), then info.
                    reach.context = if x[2] != 0 {
                        core.read_u64(x[2] + 8).unwrap_or(0)
                    } else {
                        0
                    };
                    ret(gate, 1);
                }
                None => ret(gate, 0),
            }
        }
        f::SC_REACH_SCHEDULE => {
            // Fire the callback once with the current flags:
            // the single path is satisfied and never changes.
            let fire = {
                let state = cell.borrow();
                state.libsys.reachability.get(&x[0]).and_then(|reach| {
                    if reach.callback != 0 {
                        Some((
                            reach.callback,
                            crate::guest_sockets::reachability_flags(reach.target.as_ref())
                                as u64,
                            reach.context,
                        ))
                    } else {
                        None
                    }
                })
            };
            match fire {
                Some((callback, flags, context)) => {
                    core.call_guest_fn(callback, &[x[0], flags, context], &[])?;
                    ret(gate, 1);
                }
                None => {
                    let state = cell.borrow();
                    ret(gate, state.libsys.reachability.contains_key(&x[0]) as u64);
                }
            }
        }
        f::SC_REACH_UNSCHEDULE => ret(gate, 1),
        f::SEM_OPEN | f::SEM_CLOSE | f::SEM_UNLINK | f::SEM_WAIT | f::SEM_TRYWAIT
        | f::SEM_POST => {
            let mut state = cell.borrow_mut();
            match posix_sem_guest(&mut state, core, index, &x, gate.sp) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETDTABLESIZE | f::PATHCONF | f::FPATHCONF | f::GETRLIMIT
        | f::SETRLIMIT => {
            let mut state = cell.borrow_mut();
            match rlimit_pathconf_guest(&mut state, core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETGROUPS | f::SETGROUPS | f::GETPGRP | f::SETPGID | f::SETSID
        | f::GETPGID | f::GETSID | f::SETPGRP | f::KILLPG => {
            let mut state = cell.borrow_mut();
            match procgroup_guest(&mut state, core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::SETITIMER | f::GETITIMER => {
            let mut state = cell.borrow_mut();
            match itimer_guest(&mut state, core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETAUID | f::SETAUID | f::GETAUDIT_ADDR | f::SETAUDIT_ADDR => {
            let mut state = cell.borrow_mut();
            match audit_guest(&mut state, core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETFSSTAT | f::GETFSSTAT64 | f::GETMNTINFO | f::GETMNTINFO64
        | f::GETMNTINFO_R_NP => {
            let mut state = cell.borrow_mut();
            match getfsstat_guest(core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::FSCTL | f::QUOTACTL => {
            let mut state = cell.borrow_mut();
            match fsctl_quotactl_guest(&mut state, core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::KEVENT64 => {
            let mut state = cell.borrow_mut();
            match kevent64_guest(&mut state, core, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::PROC_PIDINFO => {
            let mut state = cell.borrow_mut();
            match proc_pidinfo_guest(&mut state, core, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::MEMORYSTATUS_GET_LEVEL => {
            let mut state = cell.borrow_mut();
            match memorystatus_get_level_guest(&mut state, core, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETPRIORITY => {
            let mut state = cell.borrow_mut();
            match getpriority_guest(&mut state, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::SETPRIORITY => {
            let mut state = cell.borrow_mut();
            match setpriority_guest(&mut state, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::NICE => {
            let mut state = cell.borrow_mut();
            match nice_guest(&mut state, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETLOGIN => {
            let mut state = cell.borrow_mut();
            let addr = getlogin_guest(&mut state, core);
            ret(gate, addr);
        }
        f::GETLOGIN_R => {
            let mut state = cell.borrow_mut();
            let rc = getlogin_r_guest(&mut state, core, &x);
            ret_i64(gate, rc as i64);
        }
        f::SETLOGIN => {
            let mut state = cell.borrow_mut();
            match setlogin_guest(core, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::SETHOSTNAME | f::SETDOMAINNAME => {
            let mut state = cell.borrow_mut();
            match set_host_name_guest(core, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETDOMAINNAME => {
            let mut state = cell.borrow_mut();
            let name = state.libsys.domain_name.clone();
            match get_host_name_guest(core, &x, &name) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETHOSTID => {
            let state = cell.borrow();
            ret_i64(gate, state.libsys.host_id);
        }
        f::SETHOSTID => {
            // Superuser only, like the name setters.
            let mut state = cell.borrow_mut();
            fail(core, &mut state, gate, EPERM);
        }
        f::GETLOADAVG => {
            let mut state = cell.borrow_mut();
            match getloadavg_guest(core, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::TIMES => {
            let mut state = cell.borrow_mut();
            match times_guest(core, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::STATVFS => {
            // Pointers first, then the path must
            // exist in the guest view, as statfs.
            let mut state = cell.borrow_mut();
            if x[0] == 0 || core.read_cstr(x[0]).is_err() {
                fail(core, &mut state, gate, EFAULT);
            } else {
                let path = read_cstr_lossy(core, x[0]);
                match state.libsys.resolve_path_checked(&path, true) {
                    Ok((host, _)) => match std::fs::metadata(&host) {
                        Ok(_) => match fill_statvfs(core, x[1]) {
                            Ok(()) => ret(gate, 0),
                            Err(e) => fail(core, &mut state, gate, e),
                        },
                        Err(e) => fail(core, &mut state, gate, errno_of(&e)),
                    },
                    Err(e) => fail(core, &mut state, gate, e),
                }
            }
        }
        f::FSTATVFS => {
            let mut state = cell.borrow_mut();
            let fd = x[0] as i32;
            let open = state.libsys.fds.contains_key(&fd)
                || ((0..=2).contains(&fd)
                    && !state.libsys.closed_fds.contains(&fd));
            if !open {
                fail(core, &mut state, gate, EBADF);
            } else {
                match fill_statvfs(core, x[1]) {
                    Ok(()) => ret(gate, 0),
                    Err(e) => fail(core, &mut state, gate, e),
                }
            }
        }
        f::PROC_NAME => {
            // libproc errors return 0, not -1.
            let mut state = cell.borrow_mut();
            match proc_name_guest(&state, core, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => {
                    state.libsys.set_errno(core, e);
                    ret_i64(gate, 0);
                }
            }
        }
        f::PROC_LISTPIDS => {
            let mut state = cell.borrow_mut();
            match proc_listpids_guest(&state, core, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::SETUID | f::SETEUID | f::SETREUID | f::SETGID
        | f::SETEGID | f::SETREGID => {
            let mut state = cell.borrow_mut();
            match setid_guest(index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::SIGEMPTYSET | f::SIGFILLSET | f::SIGADDSET | f::SIGDELSET
        | f::SIGISMEMBER => {
            let mut state = cell.borrow_mut();
            match sigset_guest(core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::SIGPROCMASK | f::SIGPENDING => {
            let mut state = cell.borrow_mut();
            match sigmask_guest(&mut state, core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::PTHREAD_SIGMASK => {
            // Returns the error number itself; errno
            // is left alone.
            let mut state = cell.borrow_mut();
            match sigmask_guest(&mut state, core, index, &x) {
                Ok(_) => ret_i64(gate, 0),
                Err(e) => ret_i64(gate, i64::from(e)),
            }
        }
        f::ALARM | f::UALARM => {
            let mut state = cell.borrow_mut();
            match alarm_guest(&mut state, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::TCGETATTR | f::TCSETATTR | f::TCDRAIN | f::TCFLUSH
        | f::TCFLOW | f::TCSENDBREAK | f::TCGETPGRP
        | f::TCSETPGRP | f::TCGETSID => {
            let mut state = cell.borrow_mut();
            match tc_tty_guest(&mut state, core, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::WAIT | f::WAITPID | f::WAIT3 | f::WAIT4 => {
            let mut state = cell.borrow_mut();
            match wait_guest(index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::MKSTEMP | f::MKSTEMPS => {
            let mut state = cell.borrow_mut();
            match mktemp_guest(&mut state, core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::MKDTEMP | f::MKTEMP => {
            // Pointer returns: failure is NULL with
            // errno set, not the -1 fail() writes.
            let mut state = cell.borrow_mut();
            match mktemp_guest(&mut state, core, index, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => {
                    state.libsys.set_errno(core, e);
                    ret(gate, 0);
                }
            }
        }
        f::TMPFILE | f::TMPNAM | f::TEMPNAM => {
            // Pointer returns: failure is NULL with
            // errno set, not the -1 fail() writes.
            let mut state = cell.borrow_mut();
            let result = match index {
                f::TMPFILE => tmpfile_guest(&mut state, core),
                f::TMPNAM => tmpnam_guest(&mut state, core, &x),
                _ => tempnam_guest(&mut state, core, &x),
            };
            match result {
                Ok(value) => ret_i64(gate, value),
                Err(e) => {
                    state.libsys.set_errno(core, e);
                    ret(gate, 0);
                }
            }
        }
        f::TTYNAME | f::CTERMID | f::CTERMID_R => {
            // Pointer returns: NULL with errno set.
            // ttyname takes the tc* verdict (ENOTTY
            // open, EBADF unknown/closed); ctermid
            // has no controlling terminal to name,
            // so ENOTTY and the buffer is untouched
            // rather than a fabricated /dev/tty.
            let mut state = cell.borrow_mut();
            let e = if index == f::TTYNAME {
                match tc_tty_guest(&mut state, core, &x) {
                    Ok(_) => ENOTTY,
                    Err(e) => e,
                }
            } else {
                ENOTTY
            };
            state.libsys.set_errno(core, e);
            ret(gate, 0);
        }
        f::TTYNAME_R => {
            // Returns the error number itself; errno
            // is left alone and the buffer untouched.
            let mut state = cell.borrow_mut();
            match tc_tty_guest(&mut state, core, &x) {
                Ok(_) => ret_i64(gate, i64::from(ENOTTY)),
                Err(e) => ret_i64(gate, i64::from(e)),
            }
        }
        f::FCHDIR => {
            let mut state = cell.borrow_mut();
            match fchdir_guest(&mut state, core, &x) {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETWD => {
            // getwd(buf): getcwd into a caller buffer
            // of at least MAXPATHLEN; NULL buffer is
            // NULL with EINVAL, nothing written.
            let mut state = cell.borrow_mut();
            if x[0] == 0 {
                state.libsys.set_errno(core, EINVAL);
                ret(gate, 0);
            } else {
                let cwd = state.libsys.sandbox().to_string_lossy().to_string();
                write_cstr(core, x[0], &cwd, 1024);
                ret(gate, x[0]);
            }
        }
        f::ARC4RANDOM_UNIFORM => {
            // Unbiased [0, upper): rejection sample
            // the arc4random source, upper < 2 is 0.
            let upper = x[0] as u32;
            if upper < 2 {
                ret(gate, 0);
            } else {
                let min = upper.wrapping_neg() % upper;
                let mut state = cell.borrow_mut();
                loop {
                    let r = state.libsys.next_rand() as u32;
                    if r >= min {
                        ret(gate, u64::from(r % upper));
                        break;
                    }
                }
            }
        }
        f::DRAND48 | f::LRAND48 | f::MRAND48 => {
            let mut state = cell.borrow_mut();
            let x48 = state.libsys.rand48_step();
            match index {
                f::DRAND48 => {
                    ret_f64(gate, x48 as f64 / (1u64 << 48) as f64)
                }
                f::LRAND48 => ret(gate, x48 >> 17),
                // mrand48: signed 32-bit, top 32 of X.
                _ => ret_i64(gate, i64::from((x48 >> 16) as u32 as i32)),
            }
        }
        f::ERAND48 | f::NRAND48 | f::JRAND48 => {
            // xsubi[3] caller state, default a/c;
            // stepped value written back. NULL is 0
            // rather than a guest crash.
            if x[0] == 0 {
                if index == f::ERAND48 {
                    ret_f64(gate, 0.0);
                } else {
                    ret(gate, 0);
                }
            } else {
                let b = guest_bytes(core, x[0], 6);
                let mut x48 = 0u64;
                for i in 0..3 {
                    x48 |= u64::from(u16::from_le_bytes([
                        b[2 * i],
                        b[2 * i + 1],
                    ])) << (16 * i);
                }
                x48 = 0x5deece66du64
                    .wrapping_mul(x48)
                    .wrapping_add(0xb)
                    & ((1u64 << 48) - 1);
                let mut out = [0u8; 6];
                for i in 0..3 {
                    out[2 * i..2 * i + 2].copy_from_slice(
                        &((x48 >> (16 * i)) as u16).to_le_bytes(),
                    );
                }
                put_bytes(core, x[0], &out);
                match index {
                    f::ERAND48 => {
                        ret_f64(gate, x48 as f64 / (1u64 << 48) as f64)
                    }
                    f::NRAND48 => ret(gate, x48 >> 17),
                    _ => ret_i64(
                        gate,
                        i64::from((x48 >> 16) as u32 as i32),
                    ),
                }
            }
        }
        f::SRAND48 => {
            let mut state = cell.borrow_mut();
            state.libsys.rand48_x =
                (u64::from(x[0] as u32) << 16) | 0x330e;
            state.libsys.rand48_a = 0x5deece66d;
            state.libsys.rand48_c = 0xb;
            ret(gate, 0);
        }
        f::SEED48 => {
            // Install seed16v[3] as X (a/c back to
            // defaults), return static old seed.
            if x[0] == 0 {
                ret(gate, 0);
            } else {
                let b = guest_bytes(core, x[0], 6);
                let mut state = cell.borrow_mut();
                if state.libsys.rand48_seed_buf == 0 {
                    state.libsys.rand48_seed_buf =
                        core.data_alloc(6, 2);
                }
                let buf = state.libsys.rand48_seed_buf;
                let old = state.libsys.rand48_x;
                let mut out = [0u8; 6];
                for i in 0..3 {
                    out[2 * i..2 * i + 2].copy_from_slice(
                        &((old >> (16 * i)) as u16).to_le_bytes(),
                    );
                }
                put_bytes(core, buf, &out);
                let mut x48 = 0u64;
                for i in 0..3 {
                    x48 |= u64::from(u16::from_le_bytes([
                        b[2 * i],
                        b[2 * i + 1],
                    ])) << (16 * i);
                }
                state.libsys.rand48_x = x48;
                state.libsys.rand48_a = 0x5deece66d;
                state.libsys.rand48_c = 0xb;
                ret(gate, buf);
            }
        }
        f::LCONG48 => {
            // param[7]: X, a, c from u16 triples.
            if x[0] != 0 {
                let b = guest_bytes(core, x[0], 14);
                let word = |i: usize| -> u64 {
                    u64::from(u16::from_le_bytes([
                        b[2 * i],
                        b[2 * i + 1],
                    ]))
                };
                let mut state = cell.borrow_mut();
                state.libsys.rand48_x =
                    word(0) | (word(1) << 16) | (word(2) << 32);
                state.libsys.rand48_a =
                    word(3) | (word(4) << 16) | (word(5) << 32);
                state.libsys.rand48_c = word(6);
            }
            ret(gate, 0);
        }
        f::RAND_R => {
            // Caller-seeded LCG, 31-bit result;
            // NULL seed is 0, nothing written.
            if x[0] == 0 {
                ret(gate, 0);
            } else {
                let b = guest_bytes(core, x[0], 4);
                let seed = u32::from_le_bytes([b[0], b[1], b[2], b[3]])
                    .wrapping_mul(1103515245)
                    .wrapping_add(12345);
                put_bytes(core, x[0], &seed.to_le_bytes());
                ret(gate, u64::from((seed >> 16) & 0x7fff_ffff));
            }
        }
        f::CLOCK_FN => {
            // utime+stime ticks (USER_HZ 100, the
            // times model) scaled to CLOCKS_PER_SEC.
            let stat = std::fs::read_to_string("/proc/self/stat")
                .unwrap_or_default();
            let ticks: i64 = stat
                .rsplit_once(')')
                .map(|(_, rest)| {
                    rest.split_whitespace()
                        .skip(11)
                        .take(2)
                        .filter_map(|f| f.parse::<i64>().ok())
                        .filter(|v| *v >= 0)
                        .sum()
                })
                .unwrap_or(0);
            ret_i64(gate, ticks.saturating_mul(10_000));
        }
        f::HOST_PAGE_SIZE => {
            // KERN_SUCCESS / KERN_INVALID_ARGUMENT.
            if x[0] == 0 || x[1] == 0 {
                ret_i64(gate, 4);
            } else {
                put_bytes(core, x[1], &16384u64.to_le_bytes());
                ret(gate, 0);
            }
        }
        f::CLOCK_GETCPUCLOCKID => {
            // Returns the error number itself.
            let pid = x[0] as i32;
            if x[1] == 0 {
                ret_i64(gate, i64::from(EINVAL));
            } else if pid == 0 || pid == std::process::id() as i32 {
                put_bytes(core, x[1], &12i32.to_le_bytes());
                ret(gate, 0);
            } else {
                ret_i64(gate, i64::from(ESRCH));
            }
        }
        f::PTHREAD_GETCPUCLOCKID => {
            if x[1] == 0 {
                ret_i64(gate, i64::from(EINVAL));
            } else if x[0] == 0 {
                ret_i64(gate, i64::from(ESRCH));
            } else {
                put_bytes(core, x[1], &16i32.to_le_bytes());
                ret(gate, 0);
            }
        }
        f::SCHED_GET_PRIORITY_MAX => ret_i64(gate, 47),
        f::SCHED_GET_PRIORITY_MIN => ret_i64(gate, 15),
        f::SCHED_GETSCHEDULER | f::SCHED_SETSCHEDULER | f::SCHED_GETPARAM
        | f::SCHED_SETPARAM => {
            // pid 0/self is the guest, pid 1 exists
            // but is not the guest's to move, any
            // other pid is ESRCH. sched_param's
            // first field is sched_priority (i32).
            let mut state = cell.borrow_mut();
            let pid = x[0] as i32;
            let self_pid = std::process::id() as i32;
            let own = pid == 0 || pid == self_pid;
            let result: Result<i64, i32> = match index {
                f::SCHED_GETSCHEDULER => {
                    if own {
                        Ok(i64::from(state.libsys.sched_policy))
                    } else if pid == 1 {
                        Ok(1)
                    } else {
                        Err(ESRCH)
                    }
                }
                f::SCHED_GETPARAM => {
                    if x[1] == 0 {
                        Err(EFAULT)
                    } else if own || pid == 1 {
                        let prio = if own {
                            state.libsys.sched_priority
                        } else {
                            31
                        };
                        put_bytes(core, x[1], &prio.to_le_bytes());
                        Ok(0)
                    } else {
                        Err(ESRCH)
                    }
                }
                f::SCHED_SETPARAM => {
                    if x[1] == 0 {
                        Err(EFAULT)
                    } else if pid == 1 {
                        Err(EPERM)
                    } else if !own {
                        Err(ESRCH)
                    } else {
                        let b = guest_bytes(core, x[1], 4);
                        let prio = i32::from_le_bytes(
                            b.try_into().unwrap_or([0; 4]),
                        );
                        if (15..=47).contains(&prio) {
                            state.libsys.sched_priority = prio;
                            Ok(0)
                        } else {
                            Err(EINVAL)
                        }
                    }
                }
                _ => {
                    // setscheduler(pid, policy, param)
                    // returns the previous policy.
                    let policy = x[1] as i32;
                    if pid == 1 {
                        Err(EPERM)
                    } else if !own {
                        Err(ESRCH)
                    } else if ![1, 2, 4].contains(&policy) {
                        Err(EINVAL)
                    } else if x[2] == 0 {
                        Err(EFAULT)
                    } else {
                        let b = guest_bytes(core, x[2], 4);
                        let prio = i32::from_le_bytes(
                            b.try_into().unwrap_or([0; 4]),
                        );
                        if !(15..=47).contains(&prio) {
                            Err(EINVAL)
                        } else if policy != 1 {
                            // Realtime RR/FIFO needs
                            // privilege uid 501 lacks.
                            Err(EPERM)
                        } else {
                            let prev = state.libsys.sched_policy;
                            state.libsys.sched_policy = policy;
                            state.libsys.sched_priority = prio;
                            Ok(i64::from(prev))
                        }
                    }
                }
            };
            match result {
                Ok(value) => ret_i64(gate, value),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::GETGROUPLIST | f::INITGROUPS => {
            let mut state = cell.borrow_mut();
            if x[0] == 0 {
                fail(core, &mut state, gate, EFAULT);
            } else if index == f::INITGROUPS {
                fail(core, &mut state, gate, EPERM);
            } else if x[3] == 0 {
                fail(core, &mut state, gate, EFAULT);
            } else {
                let name = read_cstr_lossy(core, x[0]);
                let basegid = x[1] as u32;
                let mut list = vec![basegid];
                if name == state.libsys.login_name {
                    for gid in &state.libsys.guest_groups {
                        if !list.contains(gid) {
                            list.push(*gid);
                        }
                    }
                }
                let cap_bytes = guest_bytes(core, x[3], 4);
                let cap = i32::from_le_bytes(
                    cap_bytes.try_into().unwrap_or([0; 4]),
                );
                if cap > 0 && x[2] == 0 {
                    fail(core, &mut state, gate, EFAULT);
                } else {
                    let fit = usize::try_from(cap)
                        .unwrap_or(0)
                        .min(list.len());
                    let mut bytes = Vec::with_capacity(fit * 4);
                    for gid in &list[..fit] {
                        bytes.extend_from_slice(&gid.to_le_bytes());
                    }
                    if fit > 0 {
                        put_bytes(core, x[2], &bytes);
                    }
                    put_bytes(
                        core,
                        x[3],
                        &(list.len() as i32).to_le_bytes(),
                    );
                    if cap >= list.len() as i32 {
                        ret(gate, 0);
                    } else {
                        // Short array: -1, errno
                        // untouched (BSD shape).
                        ret_i64(gate, -1);
                    }
                }
            }
        }
        f::SIGNAL => ret(gate, 0),
        f::SIGACTION => {
            if x[2] != 0 {
                put_bytes(core, x[2], &[0u8; 32]);
            }
            ret(gate, 0);
        }
        f::RAISE => ret(gate, 0),
        f::KILL => {
            // kill(pid, sig): sig 0 is the existence
            // probe, past Darwin NSIG-1 is EINVAL.
            // pid > 0 names the guest (posts nothing,
            // no delivery model) or pid 1 (EPERM, not
            // the guest's to signal); pid 0 is the
            // guest's own group, pid -1 every process
            // the guest may signal (only itself here),
            // pid < -1 the group -pid, judged by the
            // same session model as killpg. Anything
            // else is ESRCH.
            let mut state = cell.borrow_mut();
            let pid = x[0] as i32;
            let signo = x[1] as i32;
            let self_pid = std::process::id() as i32;
            let own = state
                .libsys
                .session_table
                .getpgid10(self_pid)
                .unwrap_or(1);
            let result: Result<(), i32> = if !(0..=31).contains(&signo) {
                Err(EINVAL)
            } else if pid == 0 || pid == -1 || pid == self_pid {
                Ok(())
            } else if pid == 1 {
                Err(EPERM)
            } else if pid < -1 {
                let target = -pid;
                if target == own {
                    Ok(())
                } else if target == 1 {
                    Err(EPERM)
                } else {
                    Err(ESRCH)
                }
            } else {
                Err(ESRCH)
            };
            match result {
                Ok(()) => ret(gate, 0),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::PTHREAD_GETSCHEDPARAM | f::PTHREAD_SETSCHEDPARAM => {
            // getschedparam(thread, &policy, &param);
            // setschedparam(thread, policy, &param).
            // Errors return the number itself.
            let mut state = cell.borrow_mut();
            let result: i32 = if x[0] == 0 {
                ESRCH
            } else if index == f::PTHREAD_GETSCHEDPARAM {
                if x[1] == 0 || x[2] == 0 {
                    EINVAL
                } else {
                    put_bytes(
                        core,
                        x[1],
                        &state.libsys.sched_policy.to_le_bytes(),
                    );
                    put_bytes(
                        core,
                        x[2],
                        &state.libsys.sched_priority.to_le_bytes(),
                    );
                    0
                }
            } else {
                let policy = x[1] as i32;
                if x[2] == 0 || ![1, 2, 4].contains(&policy) {
                    EINVAL
                } else {
                    let b = guest_bytes(core, x[2], 4);
                    let prio = i32::from_le_bytes(
                        b.try_into().unwrap_or([0; 4]),
                    );
                    if !(15..=47).contains(&prio) {
                        EINVAL
                    } else if policy != 1 {
                        EPERM
                    } else {
                        state.libsys.sched_policy = policy;
                        state.libsys.sched_priority = prio;
                        0
                    }
                }
            };
            ret_i64(gate, i64::from(result));
        }

        f::HOST_INFO | f::TASK_INFO => {
            // (port, flavor, info_out, &count_words);
            // kern_return_t is the return value.
            let (port, flavor, out, countp) =
                (x[0] as u32, x[1] as u32, x[2], x[3]);
            let kr: u32 = if out == 0 || countp == 0 {
                4 // KERN_INVALID_ARGUMENT
            } else if index == f::HOST_INFO {
                let cap = guest_bytes(core, countp, 4);
                let cap = u32::from_le_bytes(
                    cap.try_into().unwrap_or([0; 4]),
                );
                if port == 0 {
                    4
                } else if port
                    != darwin_kernel::mach_ipc::HOST_SELF_PORT
                {
                    22 // KERN_INVALID_HOST
                } else if flavor != 1 {
                    4
                } else if cap < 5 {
                    5 // KERN_FAILURE, XNU old-count rule
                } else {
                    // host_basic_info words; max_mem
                    // u64 at word 10 (offset 40).
                    let words: [u32; 10] = [
                        4, 4, 0, 0x0100_000c, 2, 0, 4, 4, 4, 4,
                    ];
                    let n = if cap >= 12 { 12 } else { 5 };
                    for (i, w) in words.iter().take(n).enumerate() {
                        put_bytes(
                            core,
                            out + (i as u64) * 4,
                            &w.to_le_bytes(),
                        );
                    }
                    if n == 12 {
                        put_bytes(
                            core,
                            out + 40,
                            &(8u64 * 1024 * 1024 * 1024)
                                .to_le_bytes(),
                        );
                    }
                    put_bytes(core, countp, &(n as u32).to_le_bytes());
                    0
                }
            } else {
                let cap = guest_bytes(core, countp, 4);
                let cap = u32::from_le_bytes(
                    cap.try_into().unwrap_or([0; 4]),
                );
                if port == 0 {
                    4
                } else if port
                    != darwin_kernel::mach_ipc::TASK_SELF_PORT
                {
                    16 // KERN_INVALID_TASK
                } else if flavor == 15 {
                    // TASK_AUDIT_TOKEN over the audit
                    // model: cap under 8 words writes
                    // nothing and reports count 0.
                    let mut token = [0u32; 8];
                    let n = {
                        let state = cell.borrow();
                        state.libsys.audit.task_audit_token(
                            cap as usize,
                            &mut token,
                        )
                    };
                    if n == 8 {
                        // Token pid is the guest pid
                        // getpid answers (host process),
                        // not the audit model's seed 1,
                        // so audit_token_to_pid agrees.
                        token[5] = std::process::id();
                        for (i, w) in token.iter().enumerate() {
                            put_bytes(
                                core,
                                out + (i as u64) * 4,
                                &w.to_le_bytes(),
                            );
                        }
                    }
                    put_bytes(core, countp, &(n as u32).to_le_bytes());
                    0
                } else if flavor != 20 {
                    4
                } else if cap < 12 {
                    4
                } else {
                    // mach_task_basic_info from /proc:
                    // VmSize/VmRSS/VmHWM kB and stat
                    // utime/stime ticks (USER_HZ 100).
                    let status = std::fs::read_to_string(
                        "/proc/self/status",
                    )
                    .unwrap_or_default();
                    let kb = |key: &str| -> Option<u64> {
                        status.lines().find_map(|line| {
                            line.strip_prefix(key)?
                                .split_whitespace()
                                .next()?
                                .parse::<u64>()
                                .ok()
                        })
                    };
                    let stat = std::fs::read_to_string(
                        "/proc/self/stat",
                    )
                    .unwrap_or_default();
                    let ticks: Vec<i64> = stat
                        .rsplit_once(')')
                        .map(|(_, rest)| {
                            rest.split_whitespace()
                                .skip(11)
                                .take(2)
                                .filter_map(|v| v.parse().ok())
                                .collect()
                        })
                        .unwrap_or_default();
                    match (kb("VmSize:"), kb("VmRSS:"), kb("VmHWM:"))
                    {
                        (Some(vs), Some(rss), Some(hwm))
                            if ticks.len() == 2 =>
                        {
                            let tv = |t: i64| -> [i32; 2] {
                                let t = t.max(0);
                                [(t / 100) as i32,
                                 ((t % 100) * 10_000) as i32]
                            };
                            let mut buf = [0u8; 48];
                            buf[0..8].copy_from_slice(
                                &(vs * 1024).to_le_bytes(),
                            );
                            buf[8..16].copy_from_slice(
                                &(rss * 1024).to_le_bytes(),
                            );
                            buf[16..24].copy_from_slice(
                                &(hwm * 1024).to_le_bytes(),
                            );
                            for (i, v) in tv(ticks[0])
                                .iter()
                                .chain(tv(ticks[1]).iter())
                                .enumerate()
                            {
                                buf[24 + i * 4..28 + i * 4]
                                    .copy_from_slice(
                                        &v.to_le_bytes(),
                                    );
                            }
                            // policy/suspend stay 0.
                            put_bytes(core, out, &buf);
                            put_bytes(
                                core,
                                countp,
                                &12u32.to_le_bytes(),
                            );
                            0
                        }
                        _ => 5, // KERN_FAILURE
                    }
                }
            };
            ret(gate, u64::from(kr));
        }
        f::THREAD_INFO => {
            // (port, flavor, info_out, &count_words);
            // kern_return_t is the return value.
            let (port, flavor, out, countp) =
                (x[0] as u32, x[1] as u32, x[2], x[3]);
            let need: u32 = match flavor {
                3 => 10,
                4 => 6,
                5 => 28,
                _ => 0,
            };
            let cap = if countp == 0 {
                0
            } else {
                u32::from_le_bytes(
                    guest_bytes(core, countp, 4)
                        .try_into()
                        .unwrap_or([0; 4]),
                )
            };
            let kr: u32 = if out == 0
                || countp == 0
                || port != darwin_kernel::mach_ipc::THREAD_SELF_PORT
                || need == 0
                || cap < need
            {
                4 // KERN_INVALID_ARGUMENT
            } else if flavor == 4 {
                // thread_id 1 (pthread_threadid_np
                // model); handle/qaddr unmodeled, 0.
                let mut buf = [0u8; 24];
                buf[0..8].copy_from_slice(&1u64.to_le_bytes());
                put_bytes(core, out, &buf);
                put_bytes(core, countp, &6u32.to_le_bytes());
                0
            } else {
                // /proc/self/stat utime/stime/
                // starttime ticks (USER_HZ 100)
                // and /proc/uptime for elapsed.
                let stat = std::fs::read_to_string(
                    "/proc/self/stat",
                )
                .unwrap_or_default();
                let fields: Vec<i64> = stat
                    .rsplit_once(')')
                    .map(|(_, rest)| {
                        rest.split_whitespace()
                            .filter_map(|v| v.parse().ok())
                            .collect()
                    })
                    .unwrap_or_default();
                // rest[0] is state (field 3, not
                // numeric, dropped): utime field
                // 14 is fields[10], stime [11],
                // starttime field 22 is [18].
                let uptime = std::fs::read_to_string(
                    "/proc/uptime",
                )
                .ok()
                .and_then(|s| {
                    s.split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<f64>().ok())
                });
                match (fields.get(10), fields.get(11),
                       fields.get(18), uptime)
                {
                    (Some(&ut), Some(&st), Some(&start),
                     Some(up)) => {
                        let elapsed =
                            (up * 100.0) as i64 - start;
                        let usage: i32 = if elapsed > 0 {
                            (((ut.max(0) + st.max(0)) * 1000)
                                / elapsed)
                                .clamp(0, 1000) as i32
                        } else {
                            0
                        };
                        let prio = {
                            let state = cell.borrow();
                            state.libsys.sched_priority
                        };
                        if flavor == 3 {
                            let tv = |t: i64| -> [i32; 2] {
                                let t = t.max(0);
                                [(t / 100) as i32,
                                 ((t % 100) * 10_000) as i32]
                            };
                            let words: [i32; 10] = [
                                tv(ut)[0], tv(ut)[1],
                                tv(st)[0], tv(st)[1],
                                usage, 1, 1, 0, 0, 0,
                            ];
                            for (i, w) in
                                words.iter().enumerate()
                            {
                                put_bytes(
                                    core,
                                    out + (i as u64) * 4,
                                    &w.to_le_bytes(),
                                );
                            }
                        } else {
                            let mut buf = [0u8; 112];
                            let ns = |t: i64| -> u64 {
                                (t.max(0) as u64) * 10_000_000
                            };
                            buf[0..8].copy_from_slice(
                                &ns(ut).to_le_bytes(),
                            );
                            buf[8..16].copy_from_slice(
                                &ns(st).to_le_bytes(),
                            );
                            let words: [i32; 8] = [
                                usage, 1, 1, 0, 0,
                                prio, prio, 47,
                            ];
                            for (i, w) in
                                words.iter().enumerate()
                            {
                                buf[16 + i * 4..20 + i * 4]
                                    .copy_from_slice(
                                        &w.to_le_bytes(),
                                    );
                            }
                            buf[48..52]
                                .copy_from_slice(b"main");
                            put_bytes(core, out, &buf);
                        }
                        put_bytes(
                            core,
                            countp,
                            &need.to_le_bytes(),
                        );
                        0
                    }
                    _ => 5, // KERN_FAILURE
                }
            };
            ret(gate, u64::from(kr));
        }
        f::HOST_STATISTICS => {
            // (host, flavor, info_out, &count_words);
            // kern_return_t is the return value.
            let (port, flavor, out, countp) =
                (x[0] as u32, x[1] as u32, x[2], x[3]);
            let cap = if countp == 0 {
                0
            } else {
                u32::from_le_bytes(
                    guest_bytes(core, countp, 4)
                        .try_into()
                        .unwrap_or([0; 4]),
                )
            };
            let kr: u32 = if out == 0 || countp == 0 {
                4 // KERN_INVALID_ARGUMENT
            } else if port
                != darwin_kernel::mach_ipc::HOST_SELF_PORT
            {
                22 // KERN_INVALID_HOST, XNU null-host rule
            } else if flavor != 3 {
                4 // only HOST_CPU_LOAD_INFO served
            } else if cap < 4 {
                5 // KERN_FAILURE, XNU short-count rule
            } else {
                // Aggregate /proc/stat cpu line:
                // user nice system idle iowait irq
                // softirq steal guest guest_nice.
                let fields: Vec<u64> =
                    std::fs::read_to_string("/proc/stat")
                        .unwrap_or_default()
                        .lines()
                        .find(|line| {
                            line.starts_with("cpu ")
                        })
                        .map(|line| {
                            line.split_whitespace()
                                .skip(1)
                                .filter_map(|v| v.parse().ok())
                                .collect()
                        })
                        .unwrap_or_default();
                if fields.len() < 7 {
                    5 // KERN_FAILURE
                } else {
                    let ticks: [u32; 4] = [
                        (fields[0] + fields[1]) as u32,
                        (fields[2] + fields[5] + fields[6])
                            as u32,
                        (fields[3] + fields[4]) as u32,
                        0, // XNU never increments NICE
                    ];
                    for (i, w) in ticks.iter().enumerate() {
                        put_bytes(
                            core,
                            out + (i as u64) * 4,
                            &w.to_le_bytes(),
                        );
                    }
                    put_bytes(core, countp, &4u32.to_le_bytes());
                    0
                }
            };
            ret(gate, u64::from(kr));
        }
        f::TASK_THREADS => {
            // (task, &thread_array, &thread_count);
            // kern_return_t is the return value.
            let (task, arrayp, countp) =
                (x[0] as u32, x[1], x[2]);
            let kr: u32 = if arrayp == 0 || countp == 0 {
                4 // KERN_INVALID_ARGUMENT
            } else if task == 0 {
                4
            } else if task
                != darwin_kernel::mach_ipc::TASK_SELF_PORT
            {
                16 // KERN_INVALID_TASK
            } else {
                let array = {
                    let mut state = cell.borrow_mut();
                    // One send right, vm_allocate-shaped
                    // allocation so vm_deallocate frees
                    // it; take the caller's send
                    // reference on the self thread port
                    // (MACH_PORT_RIGHT_SEND = 0).
                    let array =
                        state.libsys.heap_alloc(core, 4, 16384);
                    if array != 0 {
                        let _ = state.libsys.mach_ipc.mod_refs(
                            darwin_kernel::mach_ipc::THREAD_SELF_PORT,
                            0,
                            1,
                        );
                    }
                    array
                };
                if array == 0 {
                    6 // KERN_RESOURCE_SHORTAGE
                } else {
                    put_bytes(
                        core,
                        array,
                        &darwin_kernel::mach_ipc::THREAD_SELF_PORT
                            .to_le_bytes(),
                    );
                    put_bytes(core, arrayp, &array.to_le_bytes());
                    put_bytes(core, countp, &1u32.to_le_bytes());
                    0
                }
            };
            ret(gate, u64::from(kr));
        }
        f::HOST_PROCESSOR_INFO => {
            // (host, flavor, &processor_count,
            // &info_array, &info_count);
            // kern_return_t is the return value.
            let (port, flavor, countp, arrayp, infocountp) =
                (x[0] as u32, x[1] as u32, x[2], x[3], x[4]);
            let kr: u32 = if countp == 0 || arrayp == 0
                || infocountp == 0
            {
                4 // KERN_INVALID_ARGUMENT
            } else if port
                != darwin_kernel::mach_ipc::HOST_SELF_PORT
            {
                22 // KERN_INVALID_HOST
            } else if flavor != 1 && flavor != 2 {
                4 // only BASIC/CPU_LOAD served
            } else {
                match processor_info_words(flavor) {
                    None => 5, // KERN_FAILURE, source
                    Some(words) => {
                        let array = {
                            let mut state = cell.borrow_mut();
                            state.libsys.heap_alloc(
                                core,
                                (words.len() * 4) as u64,
                                16384,
                            )
                        };
                        if array == 0 {
                            6 // KERN_RESOURCE_SHORTAGE
                        } else {
                            for (i, w) in
                                words.iter().enumerate()
                            {
                                put_bytes(
                                    core,
                                    array + (i as u64) * 4,
                                    &w.to_le_bytes(),
                                );
                            }
                            put_bytes(
                                core, countp,
                                &4u32.to_le_bytes(),
                            );
                            put_bytes(
                                core, arrayp,
                                &array.to_le_bytes(),
                            );
                            put_bytes(
                                core, infocountp,
                                &(words.len() as u32)
                                    .to_le_bytes(),
                            );
                            0
                        }
                    }
                }
            };
            ret(gate, u64::from(kr));
        }
        f::HOST_PROCESSORS => {
            // (host, &processor_list, &processor_count);
            // kern_return_t is the return value.
            let (port, listp, countp) = (x[0] as u32, x[1], x[2]);
            let kr: u32 = if listp == 0 || countp == 0 {
                4 // KERN_INVALID_ARGUMENT
            } else if port
                != darwin_kernel::mach_ipc::HOST_SELF_PORT
            {
                22 // KERN_INVALID_HOST
            } else {
                let (array, ports) = {
                    let mut state = cell.borrow_mut();
                    // Allocate each slot's port once
                    // (receive right + send right in
                    // the guest namespace), then take
                    // the caller's fresh send
                    // reference per port, as
                    // task_threads does.
                    for slot in 0..4 {
                        if state.libsys.processor_ports[slot]
                            == 0
                        {
                            if let Ok(name) = state
                                .libsys
                                .mach_ipc
                                .allocate(1)
                            {
                                let _ = state
                                    .libsys
                                    .mach_ipc
                                    .insert_right(name, 0);
                                state.libsys.processor_ports
                                    [slot] = name;
                            }
                        }
                        let name =
                            state.libsys.processor_ports[slot];
                        if name != 0 {
                            let _ = state
                                .libsys
                                .mach_ipc
                                .mod_refs(name, 0, 1);
                        }
                    }
                    let ports = state.libsys.processor_ports;
                    let array = state
                        .libsys
                        .heap_alloc(core, 16, 16384);
                    (array, ports)
                };
                if array == 0 || ports.contains(&0) {
                    6 // KERN_RESOURCE_SHORTAGE
                } else {
                    for (i, name) in ports.iter().enumerate() {
                        put_bytes(
                            core,
                            array + (i as u64) * 4,
                            &name.to_le_bytes(),
                        );
                    }
                    put_bytes(
                        core, listp, &array.to_le_bytes(),
                    );
                    put_bytes(
                        core, countp, &4u32.to_le_bytes(),
                    );
                    0
                }
            };
            ret(gate, u64::from(kr));
        }
        f::PROCESSOR_INFO => {
            // (processor, flavor, &host, info_out,
            // &info_count); kern_return_t return.
            let (processor, flavor, hostp, out, countp) =
                (x[0] as u32, x[1] as u32, x[2], x[3], x[4]);
            let cap = if countp == 0 {
                0
            } else {
                u32::from_le_bytes(
                    guest_bytes(core, countp, 4)
                        .try_into()
                        .unwrap_or([0; 4]),
                )
            };
            let slot = {
                let state = cell.borrow();
                if processor == 0 {
                    None
                } else {
                    state
                        .libsys
                        .processor_ports
                        .iter()
                        .position(|&name| name == processor)
                }
            };
            let need: u32 = if flavor == 1 { 5 } else { 4 };
            let kr: u32 = if hostp == 0 || out == 0
                || countp == 0
            {
                4 // KERN_INVALID_ARGUMENT
            } else if slot.is_none() {
                4 // never handed out by host_processors
            } else if flavor != 1 && flavor != 2 {
                4 // only BASIC/CPU_LOAD served
            } else if cap < need {
                5 // KERN_FAILURE, host-family rule
            } else {
                match processor_info_words(flavor) {
                    None => 5, // KERN_FAILURE, source
                    Some(words) => {
                        let start =
                            slot.unwrap() * need as usize;
                        for (i, w) in words
                            [start..start + need as usize]
                            .iter()
                            .enumerate()
                        {
                            put_bytes(
                                core,
                                out + (i as u64) * 4,
                                &w.to_le_bytes(),
                            );
                        }
                        put_bytes(
                            core, hostp,
                            &darwin_kernel::mach_ipc::HOST_SELF_PORT
                                .to_le_bytes(),
                        );
                        put_bytes(
                            core, countp,
                            &need.to_le_bytes(),
                        );
                        0
                    }
                }
            };
            ret(gate, u64::from(kr));
        }
        f::PROCESSOR_SET_DEFAULT => {
            // (host, &pset_name); kern_return_t return.
            let (port, outp) = (x[0] as u32, x[1]);
            let kr: u32 = if outp == 0 {
                4 // KERN_INVALID_ARGUMENT
            } else if port
                != darwin_kernel::mach_ipc::HOST_SELF_PORT
            {
                22 // KERN_INVALID_HOST
            } else {
                let name = {
                    let mut state = cell.borrow_mut();
                    default_processor_set_port(&mut state.libsys)
                };
                if name == 0 {
                    6 // KERN_RESOURCE_SHORTAGE
                } else {
                    put_bytes(core, outp, &name.to_le_bytes());
                    0
                }
            };
            ret(gate, u64::from(kr));
        }
        f::HOST_PROCESSOR_SETS => {
            // (host_priv, &pset_list, &count); the one
            // set, vm_deallocate-able array.
            let (port, listp, countp) = (x[0] as u32, x[1], x[2]);
            let kr: u32 = if listp == 0 || countp == 0 {
                4 // KERN_INVALID_ARGUMENT
            } else if port
                != darwin_kernel::mach_ipc::HOST_SELF_PORT
            {
                22 // KERN_INVALID_HOST
            } else {
                let (array, name) = {
                    let mut state = cell.borrow_mut();
                    let name =
                        default_processor_set_port(&mut state.libsys);
                    let array =
                        state.libsys.heap_alloc(core, 4, 16384);
                    (array, name)
                };
                if array == 0 || name == 0 {
                    6 // KERN_RESOURCE_SHORTAGE
                } else {
                    put_bytes(core, array, &name.to_le_bytes());
                    put_bytes(core, listp, &array.to_le_bytes());
                    put_bytes(core, countp, &1u32.to_le_bytes());
                    0
                }
            };
            ret(gate, u64::from(kr));
        }
        f::HOST_PROCESSOR_SET_PRIV => {
            // (host_priv, pset_name, &pset_control);
            // XNU returns the same port.
            let (port, name, outp) = (x[0] as u32, x[1] as u32, x[2]);
            let known = {
                let state = cell.borrow();
                name != 0 && name == state.libsys.processor_set_port
            };
            let kr: u32 = if outp == 0 {
                4 // KERN_INVALID_ARGUMENT
            } else if port
                != darwin_kernel::mach_ipc::HOST_SELF_PORT
                || !known
            {
                // XNU null host/set shape: out is 0.
                put_bytes(core, outp, &0u32.to_le_bytes());
                4
            } else {
                let name = {
                    let mut state = cell.borrow_mut();
                    default_processor_set_port(&mut state.libsys)
                };
                put_bytes(core, outp, &name.to_le_bytes());
                0
            };
            ret(gate, u64::from(kr));
        }
        f::PROCESSOR_SET_INFO => {
            // (pset_name, flavor, &host, info_out,
            // &count_words); kern_return_t return.
            let (name, flavor, hostp, out, countp) =
                (x[0] as u32, x[1] as u32, x[2], x[3], x[4]);
            let cap = if countp == 0 {
                0
            } else {
                u32::from_le_bytes(
                    guest_bytes(core, countp, 4)
                        .try_into()
                        .unwrap_or([0; 4]),
                )
            };
            let known = {
                let state = cell.borrow();
                name != 0 && name == state.libsys.processor_set_port
            };
            let kr: u32 = if hostp == 0 || out == 0 || countp == 0 {
                4 // KERN_INVALID_ARGUMENT
            } else if !known {
                4 // never handed out
            } else if flavor != 2 {
                // Only SCHED_INFO served; BASIC_INFO
                // load/mach_factor unverified.
                4
            } else if cap < 2 {
                5 // KERN_FAILURE, host-family rule
            } else {
                // policies, max_priority.
                put_bytes(core, out, &1i32.to_le_bytes());
                put_bytes(core, out + 4, &47i32.to_le_bytes());
                put_bytes(
                    core, hostp,
                    &darwin_kernel::mach_ipc::HOST_SELF_PORT
                        .to_le_bytes(),
                );
                put_bytes(core, countp, &2u32.to_le_bytes());
                0
            };
            ret(gate, u64::from(kr));
        }
        f::PROCESSOR_SET_TASKS | f::PROCESSOR_SET_THREADS => {
            // (pset_control, &array, &count); the one
            // guest task (1) or thread (2).
            let (name, arrayp, countp) = (x[0] as u32, x[1], x[2]);
            let member = if index == f::PROCESSOR_SET_TASKS {
                darwin_kernel::mach_ipc::TASK_SELF_PORT
            } else {
                darwin_kernel::mach_ipc::THREAD_SELF_PORT
            };
            let known = {
                let state = cell.borrow();
                name != 0 && name == state.libsys.processor_set_port
            };
            let kr: u32 = if arrayp == 0 || countp == 0 {
                4 // KERN_INVALID_ARGUMENT
            } else if !known {
                4 // never handed out
            } else {
                let array = {
                    let mut state = cell.borrow_mut();
                    let array =
                        state.libsys.heap_alloc(core, 4, 16384);
                    if array != 0 {
                        let _ = state
                            .libsys
                            .mach_ipc
                            .mod_refs(member, 0, 1);
                    }
                    array
                };
                if array == 0 {
                    6 // KERN_RESOURCE_SHORTAGE
                } else {
                    put_bytes(core, array, &member.to_le_bytes());
                    put_bytes(core, arrayp, &array.to_le_bytes());
                    put_bytes(core, countp, &1u32.to_le_bytes());
                    0
                }
            };
            ret(gate, u64::from(kr));
        }
        f::TASK_POLICY | f::THREAD_POLICY | f::TASK_PRIORITY
        | f::THREAD_PRIORITY => {
            // task_policy(task, policy, base, count,
            // set_limit, change); thread_policy drops
            // change; task/thread_priority(port,
            // priority, change/set_max).
            // kern_return_t return.
            let is_task = matches!(
                index,
                f::TASK_POLICY | f::TASK_PRIORITY
            );
            let want_port = if is_task {
                darwin_kernel::mach_ipc::TASK_SELF_PORT
            } else {
                darwin_kernel::mach_ipc::THREAD_SELF_PORT
            };
            let is_policy = matches!(
                index,
                f::TASK_POLICY | f::THREAD_POLICY
            );
            let kr: u32 = if x[0] as u32 != want_port {
                if is_task { 16 } else { 4 }
            } else if is_policy && matches!(x[1] as u32, 2 | 3) {
                5 // KERN_FAILURE: not offered by pset0
            } else if is_policy && x[1] as u32 != 1 {
                4 // unknown policy
            } else if is_policy && (x[2] == 0 || x[3] as u32 == 0) {
                4 // null/short policy_base
            } else {
                let prio = if is_policy {
                    i32::from_le_bytes(
                        guest_bytes(core, x[2], 4)
                            .try_into()
                            .unwrap_or([0; 4]),
                    )
                } else {
                    x[1] as i32
                };
                if !(15..=47).contains(&prio) {
                    4 // outside the published band
                } else {
                    let mut state = cell.borrow_mut();
                    state.libsys.sched_policy = 1;
                    state.libsys.sched_priority = prio;
                    0
                }
            };
            ret(gate, u64::from(kr));
        }

        f::HOST_GET_CLOCK_SERVICE => {
            // (host, clock_id, &clock_serv).
            let (port, id, outp) = (x[0] as u32, x[1] as u32, x[2]);
            let kr: u32 = if outp == 0 || id > 1 {
                4 // KERN_INVALID_ARGUMENT
            } else if port
                != darwin_kernel::mach_ipc::HOST_SELF_PORT
            {
                22 // KERN_INVALID_HOST
            } else {
                let name = {
                    let mut state = cell.borrow_mut();
                    clock_service_port(&mut state.libsys, id as usize)
                };
                if name == 0 {
                    6 // KERN_RESOURCE_SHORTAGE
                } else {
                    put_bytes(core, outp, &name.to_le_bytes());
                    0
                }
            };
            ret(gate, u64::from(kr));
        }
        f::CLOCK_GET_TIME => {
            // (clock_serv, &mach_timespec_t): two u32.
            let (port, outp) = (x[0] as u32, x[1]);
            let id = {
                let state = cell.borrow();
                if port != 0 && port == state.libsys.clock_ports[0] {
                    Some(0usize)
                } else if port != 0
                    && port == state.libsys.clock_ports[1]
                {
                    Some(1usize)
                } else {
                    None
                }
            };
            let kr: u32 = if outp == 0 {
                4
            } else if let Some(id) = id {
                let (sec, nsec) = {
                    let state = cell.borrow();
                    if id == 0 {
                        state.libsys.clock.monotonic_timespec()
                    } else {
                        guest_wall_now(&state.libsys)
                    }
                };
                put_bytes(core, outp, &(sec as u32).to_le_bytes());
                put_bytes(
                    core, outp + 4, &(nsec as u32).to_le_bytes(),
                );
                0
            } else {
                4 // never handed out
            };
            ret(gate, u64::from(kr));
        }
        f::MACH_PORT_NAMES => {
            // (task, &names, &ncount, &types, &tcount).
            let (task, namesp, ncountp, typesp, tcountp) =
                (x[0] as u32, x[1], x[2], x[3], x[4]);
            let kr: u32 = if namesp == 0 || ncountp == 0
                || typesp == 0 || tcountp == 0
            {
                4
            } else if task
                != darwin_kernel::mach_ipc::TASK_SELF_PORT
            {
                16 // KERN_INVALID_TASK
            } else {
                let (names, types, names_arr, types_arr) = {
                    let mut state = cell.borrow_mut();
                    let reg = state.libsys.mach_ipc.rights();
                    let names = reg.port_names();
                    let types: Vec<u32> = names
                        .iter()
                        .map(|n| reg.port_type(*n).unwrap_or(0))
                        .collect();
                    let bytes = (names.len() as u64 * 4).max(4);
                    let names_arr =
                        state.libsys.heap_alloc(core, bytes, 16384);
                    let types_arr =
                        state.libsys.heap_alloc(core, bytes, 16384);
                    (names, types, names_arr, types_arr)
                };
                if names_arr == 0 || types_arr == 0 {
                    6 // KERN_RESOURCE_SHORTAGE
                } else {
                    for (i, (name, ty)) in
                        names.iter().zip(types.iter()).enumerate()
                    {
                        put_bytes(
                            core, names_arr + i as u64 * 4,
                            &name.to_le_bytes(),
                        );
                        put_bytes(
                            core, types_arr + i as u64 * 4,
                            &ty.to_le_bytes(),
                        );
                    }
                    let count = names.len() as u32;
                    put_bytes(core, namesp, &names_arr.to_le_bytes());
                    put_bytes(core, ncountp, &count.to_le_bytes());
                    put_bytes(core, typesp, &types_arr.to_le_bytes());
                    put_bytes(core, tcountp, &count.to_le_bytes());
                    0
                }
            };
            ret(gate, u64::from(kr));
        }
        f::MACH_PORT_GET_SET_STATUS => {
            // (task, set_name, &members, &count).
            let (task, name, membersp, countp) =
                (x[0] as u32, x[1] as u32, x[2], x[3]);
            let members = {
                let state = cell.borrow();
                state.libsys.mach_ipc.rights().set_members(name)
            };
            let kr: u32 = if membersp == 0 || countp == 0 {
                4
            } else if task
                != darwin_kernel::mach_ipc::TASK_SELF_PORT
            {
                16 // KERN_INVALID_TASK
            } else if let Some(members) = members {
                let array = {
                    let mut state = cell.borrow_mut();
                    let bytes = (members.len() as u64 * 4).max(4);
                    state.libsys.heap_alloc(core, bytes, 16384)
                };
                if array == 0 {
                    6
                } else {
                    for (i, member) in members.iter().enumerate() {
                        put_bytes(
                            core, array + i as u64 * 4,
                            &member.to_le_bytes(),
                        );
                    }
                    put_bytes(core, membersp, &array.to_le_bytes());
                    put_bytes(
                        core, countp,
                        &(members.len() as u32).to_le_bytes(),
                    );
                    0
                }
            } else {
                15 // KERN_INVALID_NAME: not a set
            };
            ret(gate, u64::from(kr));
        }
        f::MACH_TASK_SELF => ret(gate, darwin_kernel::mach_ipc::TASK_SELF_PORT as u64),
        f::MACH_THREAD_SELF => ret(gate, darwin_kernel::mach_ipc::THREAD_SELF_PORT as u64),
        f::MACH_HOST_SELF => ret(gate, darwin_kernel::mach_ipc::HOST_SELF_PORT as u64),
        f::MACH_REPLY_PORT => {
            let mut state = cell.borrow_mut();
            ret(gate, state.libsys.mach_ipc.reply_port() as u64);
        }
        // mach_port_allocate(task, right, &name)
        f::MACH_PORT_ALLOCATE | f::MACH_PORT_CONSTRUCT => {
            let mut state = cell.borrow_mut();
            // construct(task, options, context, &name):
            // options/context are not modeled; a receive
            // right is what construct creates.
            let (right, out) = if index == f::MACH_PORT_CONSTRUCT {
                (1, x[3])
            } else {
                (x[1] as u32, x[2])
            };
            match state.libsys.mach_ipc.allocate(right) {
                Ok(name) => {
                    put_bytes(core, out, &name.to_le_bytes());
                    ret(gate, 0);
                }
                Err(kr) => ret(gate, kr as u64),
            }
        }
        // mach_port_deallocate(task, name) / destroy(task, name)
        // / destruct(task, name, srdelta, guard)
        f::MACH_PORT_DEALLOCATE | f::MACH_PORT_DESTROY | f::MACH_PORT_DESTRUCT => {
            let mut state = cell.borrow_mut();
            let kr = state
                .libsys
                .mach_ipc
                .deallocate(x[1] as u32)
                .err()
                .unwrap_or(0);
            ret(gate, kr as u64);
        }
        // mach_port_insert_right(task, name, right)
        f::MACH_PORT_INSERT_RIGHT => {
            let mut state = cell.borrow_mut();
            let kr = state
                .libsys
                .mach_ipc
                .insert_right(x[1] as u32, x[2] as u32)
                .err()
                .unwrap_or(0);
            ret(gate, kr as u64);
        }
        // mach_port_mod_refs(task, name, right, delta)
        f::MACH_PORT_MOD_REFS => {
            let mut state = cell.borrow_mut();
            let kr = state
                .libsys
                .mach_ipc
                .mod_refs(x[1] as u32, x[2] as u32, x[3] as i32)
                .err()
                .unwrap_or(0);
            ret(gate, kr as u64);
        }
        // mach_port_{move,insert,extract}_member(task, port, set)
        f::MACH_PORT_MOVE_MEMBER | f::MACH_PORT_INSERT_MEMBER | f::MACH_PORT_EXTRACT_MEMBER => {
            let mut state = cell.borrow_mut();
            let ipc = &mut state.libsys.mach_ipc;
            let result = match index {
                f::MACH_PORT_MOVE_MEMBER => ipc.move_member(x[1] as u32, x[2] as u32),
                f::MACH_PORT_INSERT_MEMBER => ipc.insert_member(x[1] as u32, x[2] as u32),
                _ => ipc.extract_member(x[1] as u32, x[2] as u32),
            };
            ret(gate, result.err().unwrap_or(0) as u64);
        }
        // mach_port_type(task, name, &type)
        f::MACH_PORT_TYPE => {
            let state = cell.borrow();
            match state.libsys.mach_ipc.port_type(x[1] as u32) {
                Ok(ty) => {
                    put_bytes(core, x[2], &ty.to_le_bytes());
                    ret(gate, 0);
                }
                Err(kr) => ret(gate, kr as u64),
            }
        }
        // mach_port_get_refs(task, name, right, &refs)
        f::MACH_PORT_GET_REFS => {
            let state = cell.borrow();
            match state.libsys.mach_ipc.get_refs(x[1] as u32, x[2] as u32) {
                Ok(refs) => {
                    put_bytes(core, x[3], &refs.to_le_bytes());
                    ret(gate, 0);
                }
                Err(kr) => ret(gate, kr as u64),
            }
        }
        // mach_port_get_attributes(task, name, flavor, info,
        // &count): write the flavor's words and their count.
        f::MACH_PORT_GET_ATTRIBUTES => {
            let state = cell.borrow();
            match state.libsys.mach_ipc.get_attributes(x[1] as u32, x[2] as u32) {
                Ok(words) => {
                    let mut bytes = Vec::with_capacity(words.len() * 4);
                    for w in &words {
                        bytes.extend_from_slice(&w.to_le_bytes());
                    }
                    put_bytes(core, x[3], &bytes);
                    put_bytes(core, x[4], &(words.len() as u32).to_le_bytes());
                    ret(gate, 0);
                }
                Err(kr) => ret(gate, kr as u64),
            }
        }
        // mach_port_request_notification(task, name, msgid,
        // sync, notify, notify_type, &previous): the svc
        // gate carries six arguments, so *previous (stack
        // argument seven) cannot be written on the trap
        // route; arming/cancelling is exact. On the symbol
        // route the same handler runs and previous is
        // likewise left to the caller.
        f::MACH_PORT_REQUEST_NOTIFICATION => {
            let mut state = cell.borrow_mut();
            let kr = state
                .libsys
                .mach_ipc
                .request_notification(x[1] as u32, x[2] as u32, x[3] as u32, x[4] as u32)
                .err()
                .unwrap_or(0);
            ret(gate, kr as u64);
        }
        // semaphore_create(task, &semaphore, policy, value)
        f::SEMAPHORE_CREATE => {
            let mut state = cell.borrow_mut();
            match state
                .libsys
                .mach_ipc
                .semaphore_create(x[3] as i32, x[2] as i32)
            {
                Ok(name) => {
                    put_bytes(core, x[1], &name.to_le_bytes());
                    ret(gate, 0);
                }
                Err(kr) => ret(gate, kr as u64),
            }
        }
        // semaphore_destroy(task, semaphore)
        f::SEMAPHORE_DESTROY => {
            let mut state = cell.borrow_mut();
            let kr = state
                .libsys
                .mach_ipc
                .semaphore_destroy(x[1] as u32)
                .err()
                .unwrap_or(0);
            ret(gate, kr as u64);
        }
        // semaphore_signal/all/wait(semaphore),
        // signal_thread(semaphore, thread),
        // wait_signal(wait_semaphore, signal_semaphore).
        // Wait is non-blocking on this surface (see
        // mach_ipc): a zero count answers
        // KERN_OPERATION_TIMED_OUT instead of parking the
        // one guest thread inside the handler.
        f::SEMAPHORE_SIGNAL
        | f::SEMAPHORE_SIGNAL_ALL
        | f::SEMAPHORE_SIGNAL_THREAD
        | f::SEMAPHORE_WAIT
        | f::SEMAPHORE_WAIT_SIGNAL => {
            let state = cell.borrow();
            let ipc = &state.libsys.mach_ipc;
            let result = match index {
                f::SEMAPHORE_SIGNAL => ipc.semaphore_signal(x[0] as u32),
                f::SEMAPHORE_SIGNAL_ALL => ipc.semaphore_signal_all(x[0] as u32),
                f::SEMAPHORE_SIGNAL_THREAD => {
                    ipc.semaphore_signal_thread(x[0] as u32)
                }
                f::SEMAPHORE_WAIT => ipc.semaphore_wait(x[0] as u32),
                _ => ipc.semaphore_wait_signal(x[0] as u32, x[1] as u32),
            };
            ret(gate, result.err().unwrap_or(0) as u64);
        }
        // semaphore_timedwait(semaphore, mach_timespec_t)
        // packs sec/nsec in x1; the trap spelling passes
        // them as x1/x2. Both wait the bounded interval.
        f::SEMAPHORE_TIMEDWAIT | f::SEMAPHORE_TIMEDWAIT_TRAP => {
            let (sec, nsec) = if index == f::SEMAPHORE_TIMEDWAIT_TRAP {
                (x[1], x[2] as u32)
            } else {
                (x[1] & 0xffff_ffff, (x[1] >> 32) as u32)
            };
            let state = cell.borrow();
            let kr = state
                .libsys
                .mach_ipc
                .semaphore_timedwait(
                    x[0] as u32,
                    std::time::Duration::new(sec, nsec),
                )
                .err()
                .unwrap_or(0);
            ret(gate, kr as u64);
        }
        // mach_msg(msg, option, send_size, rcv_size, rcv_name,
        // timeout, notify). Send and receive halves run in
        // order, as the kernel does; a failed send skips the
        // receive. Receive never blocks (see mach_ipc).
        f::MACH_MSG | f::MACH_MSG_SEND | f::MACH_MSG_RECEIVE => {
            use darwin_kernel::mach_ipc as ipc;
            let (option, send_size, rcv_size, rcv_name) = match index {
                f::MACH_MSG_SEND => {
                    let header = guest_bytes(core, x[0], ipc::MACH_MSG_HEADER_SIZE);
                    let size = if header.len() == ipc::MACH_MSG_HEADER_SIZE {
                        u32::from_le_bytes(header[4..8].try_into().unwrap())
                    } else {
                        0
                    };
                    (ipc::MACH_SEND_MSG, size, 0, 0)
                }
                f::MACH_MSG_RECEIVE => {
                    let header = guest_bytes(core, x[0], ipc::MACH_MSG_HEADER_SIZE);
                    let (size, local) = if header.len() == ipc::MACH_MSG_HEADER_SIZE {
                        (
                            u32::from_le_bytes(header[4..8].try_into().unwrap()),
                            u32::from_le_bytes(header[12..16].try_into().unwrap()),
                        )
                    } else {
                        (0, 0)
                    };
                    (ipc::MACH_RCV_MSG, 0, size, local)
                }
                _ => (x[1] as u32, x[2] as u32, x[3] as u32, x[4] as u32),
            };
            let mut result = ipc::MACH_MSG_SUCCESS;
            if option & ipc::MACH_SEND_MSG != 0 {
                let bytes = guest_bytes(core, x[0], send_size as usize);
                let mut state = cell.borrow_mut();
                if let Err(code) = state.libsys.mach_ipc.send(&bytes) {
                    result = code;
                }
            }
            if result == ipc::MACH_MSG_SUCCESS && option & ipc::MACH_RCV_MSG != 0 {
                let large = option & ipc::MACH_RCV_LARGE != 0;
                let received = {
                    let mut state = cell.borrow_mut();
                    state
                        .libsys
                        .mach_ipc
                        .receive(rcv_name, rcv_size as usize, large)
                };
                match received {
                    Ok(msg) => {
                        let fits = msg.len().min(rcv_size as usize);
                        put_bytes(core, x[0], &msg[..fits]);
                        if msg.len() > rcv_size as usize {
                            // MACH_RCV_LARGE: header reports
                            // the true size, body truncated.
                            put_bytes(
                                core,
                                x[0] + 4,
                                &(msg.len() as u32).to_le_bytes(),
                            );
                            result = ipc::MACH_RCV_TOO_LARGE;
                        }
                    }
                    Err(code) => result = code,
                }
            }
            ret(gate, result as u64);
        }
        f::VM_ALLOCATE => {
            let mut state = cell.borrow_mut();
            let addr = state.libsys.heap_alloc(core, x[2], 16384);
            if addr == 0 {
                ret(gate, 3); // KERN_NO_SPACE
            } else {
                core.write_u64(x[1], addr);
                ret(gate, 0);
            }
        }
        f::VM_DEALLOCATE => {
            let mut state = cell.borrow_mut();
            state.libsys.heap_free_block(x[1]);
            ret(gate, 0);
        }
        f::VM_PROTECT => ret(gate, 0),
        f::OS_LOG => {
            let mut state = cell.borrow_mut();
            let format = read_cstr_lossy(core, x[3]);
            if !format.is_empty() {
                state.log_lines.push(format!("[os_log] {format}"));
            }
            ret(gate, 0);
        }
        f::OS_LOG_CREATE => {
            ret(gate, core.data_alloc(8, 8));
        }
        f::BACKTRACE => ret(gate, 0),
        f::NS_GET_ARGV => {
            let state = cell.borrow();
            let argv = state.libsys.argv;
            drop(state);
            let slot = core.data_alloc(8, 8);
            core.write_u64(slot, argv);
            ret(gate, slot);
        }
        f::NS_GET_ARGC => {
            let state = cell.borrow();
            let argc = state.libsys.argc;
            drop(state);
            let slot = core.data_alloc(8, 8);
            core.write_u64(slot, argc);
            ret(gate, slot);
        }
        f::NS_GET_MACH_EXECUTE_HEADER => {
            let state = cell.borrow();
            ret(gate, state.libsys.mach_header);
        }
        f::GETRUSAGE => {
            let mut b = [0u8; 144];
            b[32..40].copy_from_slice(&(32i64 * 1024 * 1024).to_le_bytes());
            put_bytes(core, x[1], &b);
            ret(gate, 0);
        }
        f::CF_RETAIN => {
            if x[0] == 0 {
                ret(gate, 0);
            } else if let Some(addr) = cf_retain_instance(cell, core, x[0]) {
                ret(gate, addr);
            } else {
                ret(gate, core.retain(x[0]));
            }
        }
        f::CF_RELEASE => {
            if x[0] != 0 && !cf_release_instance(cell, core, x[0])? {
                core.release(x[0]);
            }
            ret(gate, 0);
        }
        f::CF_AUTORELEASE => {
            ret(gate, x[0]);
        }
        f::GETSECTIONDATA => {
            let seg = read_cstr_lossy(core, x[1]);
            let sect = read_cstr_lossy(core, x[2]);
            let state = cell.borrow();
            let found = state.libsys.sections.get(&(x[0], seg.clone(), sect.clone())).copied();
            if std::env::var_os("IOS_RUNTIME_TRACE").is_some() {
                eprintln!(
                    "trace: getsectiondata header={:#x} seg={} sect={} -> {:?}",
                    x[0], seg, sect, found
                );
            }
            match found {
                Some((addr, size)) => {
                    if x[3] != 0 {
                        core.write_u64(x[3], size);
                    }
                    ret(gate, addr);
                }
                None => ret(gate, 0),
            }
        }
        f::GETSECTDATA => {
            let seg = read_cstr_lossy(core, x[0]);
            let sect = read_cstr_lossy(core, x[1]);
            let state = cell.borrow();
            match state
                .libsys
                .sections
                .get(&(state.libsys.mach_header, seg, sect))
            {
                Some(&(addr, size)) => {
                    if x[2] != 0 {
                        core.write_u64(x[2], size);
                    }
                    ret(gate, addr);
                }
                None => ret(gate, 0),
            }
        }
        f::GETSECTIONBYNAME | f::GETSECTBYNAMEFROMHEADER => {
            let (header, seg, sect) = if index == f::GETSECTIONBYNAME {
                let state = cell.borrow();
                (
                    state.libsys.mach_header,
                    read_cstr_lossy(core, x[0]),
                    read_cstr_lossy(core, x[1]),
                )
            } else {
                (
                    x[0],
                    read_cstr_lossy(core, x[1]),
                    read_cstr_lossy(core, x[2]),
                )
            };
            let mut state = cell.borrow_mut();
            let key = (header, seg.clone(), sect.clone());
            match state.libsys.sections.get(&key).copied() {
                Some((addr, size)) => {
                    if let Some(&existing) = state.libsys.section_structs.get(&key) {
                        ret(gate, existing);
                        return Ok(());
                    }
                    let struct_addr = core.data_alloc(80, 8);
                    let mut b = [0u8; 80];
                    b[0..sect.len().min(16)]
                        .copy_from_slice(&sect.as_bytes()[..sect.len().min(16)]);
                    b[16..16 + seg.len().min(16)]
                        .copy_from_slice(&seg.as_bytes()[..seg.len().min(16)]);
                    b[32..40].copy_from_slice(&addr.to_le_bytes());
                    b[40..48].copy_from_slice(&size.to_le_bytes());
                    put_bytes(core, struct_addr, &b);
                    state.libsys.section_structs.insert(key, struct_addr);
                    ret(gate, struct_addr);
                }
                None => ret(gate, 0),
            }
        }
        f::GETSEGMENTDATA => {
            let seg = read_cstr_lossy(core, x[1]);
            let state = cell.borrow();
            match state.libsys.segments.get(&(x[0], seg)) {
                Some(&(addr, size, _, _, _)) => {
                    if x[2] != 0 {
                        core.write_u64(x[2], size);
                    }
                    ret(gate, addr);
                }
                None => ret(gate, 0),
            }
        }
        f::GETSEGDATA => {
            let seg = read_cstr_lossy(core, x[0]);
            let state = cell.borrow();
            match state
                .libsys
                .segments
                .get(&(state.libsys.mach_header, seg))
            {
                Some(&(addr, size, _, _, _)) => {
                    if x[1] != 0 {
                        core.write_u64(x[1], size);
                    }
                    ret(gate, addr);
                }
                None => ret(gate, 0),
            }
        }
        _ if index >= f::DISPATCH_ONCE_F => {
            return call_libsys_fn_census(cell, core, index, gate);
        }
        f::GETSEGMENTBYNAMEFROMHEADER => {
            let seg = read_cstr_lossy(core, x[1]);
            let mut state = cell.borrow_mut();
            let key = (x[0], seg.clone());
            match state.libsys.segments.get(&key).copied() {
                Some((addr, size, fileoff, initprot, nsects)) => {
                    if let Some(&existing) = state.libsys.segment_structs.get(&key) {
                        ret(gate, existing);
                        return Ok(());
                    }
                    let struct_addr = core.data_alloc(72, 8);
                    let mut b = [0u8; 72];
                    b[0..4].copy_from_slice(&0x19u32.to_le_bytes());
                    b[4..8].copy_from_slice(&72u32.to_le_bytes());
                    b[8..8 + seg.len().min(16)]
                        .copy_from_slice(&seg.as_bytes()[..seg.len().min(16)]);
                    b[24..32].copy_from_slice(&addr.to_le_bytes());
                    b[32..40].copy_from_slice(&size.to_le_bytes());
                    b[40..48].copy_from_slice(&fileoff.to_le_bytes());
                    b[48..56].copy_from_slice(&size.to_le_bytes());
                    b[56..60].copy_from_slice(&initprot.to_le_bytes());
                    b[60..64].copy_from_slice(&initprot.to_le_bytes());
                    b[64..68].copy_from_slice(&nsects.to_le_bytes());
                    put_bytes(core, struct_addr, &b);
                    state.libsys.segment_structs.insert(key, struct_addr);
                    ret(gate, struct_addr);
                }
                None => ret(gate, 0),
            }
        }
        _ => {
            ret(gate, 0);
        }
    }
    Ok(())
}

fn invert3(m: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det == 0.0 {
        return None;
    }
    let inv_det = 1.0 / det;
    Some([
        [
            (m[1][1] * m[2][2] - m[1][2] * m[2][1]) * inv_det,
            (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inv_det,
            (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv_det,
        ],
        [
            (m[1][2] * m[2][0] - m[1][0] * m[2][2]) * inv_det,
            (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv_det,
            (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inv_det,
        ],
        [
            (m[1][0] * m[2][1] - m[1][1] * m[2][0]) * inv_det,
            (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inv_det,
            (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv_det,
        ],
    ])
}

fn invert4(m: [[f64; 4]; 4]) -> Option<[[f64; 4]; 4]> {
    let mut a = [[0f64; 8]; 4];
    for i in 0..4 {
        for j in 0..4 {
            a[i][j] = m[i][j];
        }
        a[i][4 + i] = 1.0;
    }
    for col in 0..4 {
        let mut pivot = col;
        for row in col + 1..4 {
            if a[row][col].abs() > a[pivot][col].abs() {
                pivot = row;
            }
        }
        if a[pivot][col].abs() < 1e-300 {
            return None;
        }
        a.swap(col, pivot);
        let div = a[col][col];
        for j in 0..8 {
            a[col][j] /= div;
        }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                for j in 0..8 {
                    a[row][j] -= factor * a[col][j];
                }
            }
        }
    }
    let mut out = [[0f64; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = a[i][4 + j];
        }
    }
    Some(out)
}

fn erf_approx(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let poly = t
        * (0.254829592
            + t * (-0.284496736
                + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    sign * (1.0 - poly * (-x * x).exp())
}

fn lgamma_lanczos(x: f64) -> (f64, i32) {
    const COEFF: [f64; 9] = [
        0.99999999999980993,
        676.5203681218851,
        -1259.1392167224028,
        771.32342877765313,
        -176.61502916214059,
        12.507343278686905,
        -0.13857109526572012,
        9.9843695780195716e-6,
        1.5056327351493116e-7,
    ];
    if x < 0.5 {
        // Reflection: Gamma(1-x) * Gamma(x) = pi / sin(pi x).
        let (lg, _) = lgamma_lanczos(1.0 - x);
        let s = (std::f64::consts::PI * x).sin();
        let sign = if s < 0.0 { -1 } else { 1 };
        return (std::f64::consts::PI.ln() - s.abs().ln() - lg, sign);
    }
    let z = x - 1.0;
    let mut sum = COEFF[0];
    for (i, c) in COEFF.iter().enumerate().skip(1) {
        sum += c / (z + i as f64);
    }
    let t = z + 7.5;
    let value = 0.5 * (2.0 * std::f64::consts::PI).ln() + (z + 0.5) * t.ln() - t + sum.ln();
    (value, 1)
}

fn bessel_j0(x: f64) -> f64 {
    let ax = x.abs();
    if ax < 8.0 {
        let mut sum = 0.0f64;
        let mut term = 1.0f64;
        let half = x / 2.0;
        for k in 0..40 {
            if k > 0 {
                term *= -(half * half) / ((k as f64) * (k as f64));
            }
            sum += term;
            if term.abs() < 1e-16 {
                break;
            }
        }
        sum
    } else {
        (2.0 / (std::f64::consts::PI * ax)).sqrt() * (ax - std::f64::consts::FRAC_PI_4).cos()
    }
}

fn bessel_j1(x: f64) -> f64 {
    let ax = x.abs();
    if ax < 8.0 {
        let half = x / 2.0;
        let mut sum = 0.0f64;
        let mut term = half;
        for k in 0..40 {
            if k > 0 {
                term *= -(half * half) / ((k as f64) * ((k + 1) as f64));
            }
            sum += term;
            if term.abs() < 1e-16 {
                break;
            }
        }
        sum
    } else {
        (2.0 / (std::f64::consts::PI * ax)).sqrt()
            * (ax - 3.0 * std::f64::consts::FRAC_PI_4).cos()
            * x.signum()
    }
}

fn bessel_jn(n: i32, x: f64) -> f64 {
    if n == 0 {
        return bessel_j0(x);
    }
    if n == 1 {
        return bessel_j1(x);
    }
    let negative = n < 0;
    let n = n.unsigned_abs() as usize;
    let half = x / 2.0;
    // Series: sum (-1)^k (x/2)^(2k+n) / (k! (k+n)!).
    let mut term = half.powi(n as i32);
    for i in 1..=n {
        term /= i as f64;
    }
    let mut sum = term;
    for k in 1..60 {
        term *= -(half * half) / ((k as f64) * ((k + n) as f64));
        sum += term;
        if term.abs() < 1e-16 {
            break;
        }
    }
    if negative && n % 2 == 1 {
        -sum
    } else {
        sum
    }
}

fn bessel_y0(x: f64) -> f64 {
    if x <= 0.0 {
        return f64::NAN;
    }
    if x < 8.0 {
        let half = x / 2.0;
        let gamma = 0.5772156649015329f64;
        let mut series = 0.0f64;
        let mut term = 1.0f64;
        let mut harmonic = 0.0f64;
        for k in 1..40 {
            term *= -(half * half) / ((k as f64) * (k as f64));
            harmonic += 1.0 / k as f64;
            series += -term * harmonic;
            if term.abs() < 1e-16 {
                break;
            }
        }
        (2.0 / std::f64::consts::PI) * ((half.ln() + gamma) * bessel_j0(x) + series)
    } else {
        (2.0 / (std::f64::consts::PI * x)).sqrt() * (x - std::f64::consts::FRAC_PI_4).sin()
    }
}

fn bessel_y1(x: f64) -> f64 {
    if x <= 0.0 {
        return f64::NAN;
    }
    if x < 8.0 {
        let gamma = 0.5772156649015329f64;
        let half = x / 2.0;
        let j1 = bessel_j1(x);
        let mut series = 0.0f64;
        let mut term = half;
        let mut harmonic = 1.0f64;
        for k in 1..40 {
            term *= -(half * half) / ((k as f64) * ((k + 1) as f64));
            harmonic += 1.0 / (k + 1) as f64;
            series += -term * harmonic;
            if term.abs() < 1e-16 {
                break;
            }
        }
        -2.0 / (std::f64::consts::PI * x)
            + (2.0 / std::f64::consts::PI) * ((half.ln() + gamma) * j1 + series)
    } else {
        (2.0 / (std::f64::consts::PI * x)).sqrt()
            * (x - 3.0 * std::f64::consts::FRAC_PI_4).sin()
    }
}

fn bessel_yn(n: i32, x: f64) -> f64 {
    if n == 0 {
        return bessel_y0(x);
    }
    if n == 1 {
        return bessel_y1(x);
    }
    let negative = n < 0;
    let n = n.unsigned_abs();
    let mut y_prev = bessel_y0(x);
    let mut y_curr = bessel_y1(x);
    for k in 1..n {
        let y_next = (2.0 * k as f64 / x) * y_curr - y_prev;
        y_prev = y_curr;
        y_curr = y_next;
    }
    if negative && n % 2 == 1 {
        -y_curr
    } else {
        y_curr
    }
}

fn nextafter_f64(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    if x == y {
        return y;
    }
    if x == 0.0 {
        return f64::from_bits(if y > 0.0 { 1 } else { (1u64 << 63) | 1 });
    }
    let bits = x.to_bits();
    let next = if (y > x) == (x > 0.0) {
        bits + 1
    } else {
        bits - 1
    };
    f64::from_bits(next)
}

fn eval_math(core: &mut BridgeCore, kind: u32, gate: &mut DirectGate) -> Result<(), BridgeError> {
    let x = gate.x;
    if kind >= 100 {
        let a = arg_f32(gate, 0) as f64;
        let b = arg_f32(gate, 1) as f64;
        let value = match kind {
            100 => a.sin(),
            101 => a.cos(),
            102 => a.tan(),
            103 => a.asin(),
            104 => a.acos(),
            105 => a.atan(),
            106 => a.sinh(),
            107 => a.cosh(),
            108 => a.tanh(),
            109 => a.asinh(),
            110 => a.acosh(),
            111 => a.atanh(),
            112 => a.exp(),
            113 => a.exp2(),
            114 => a.exp_m1(),
            115 => a.ln(),
            116 => a.log2(),
            117 => a.log10(),
            118 => a.ln_1p(),
            119 => a.sqrt(),
            120 => a.cbrt(),
            121 => erf_approx(a),
            122 => 1.0 - erf_approx(a),
            123 => {
                let (lg, sign) = lgamma_lanczos(a);
                sign as f64 * lg.exp()
            }
            128 => a.abs(),
            129 => a.floor(),
            130 => a.ceil(),
            131 => a.round(),
            132 => a.trunc(),
            133 => a.round_ties_even(),
            134 => {
                if a == 0.0 {
                    f64::NEG_INFINITY
                } else if a.is_nan() {
                    f64::NAN
                } else if a.is_infinite() {
                    f64::INFINITY
                } else {
                    a.abs().log2().floor()
                }
            }
            140 => a.atan2(b),
            141 => a.powf(b),
            142 => a.hypot(b),
            143 => a % b,
            144 => {
                let q = (a / b).round_ties_even();
                a - q * b
            }
            145 => {
                if a.is_nan() || b.is_nan() {
                    f64::NAN
                } else {
                    (a - b).max(0.0)
                }
            }
            146 => {
                let next = nextafter_f64(a, b);
                next as f32 as f64
            }
            147 => a.abs().copysign(b),
            148 => a.max(b),
            149 => a.min(b),
            150 => a * 2f64.powi(x[0] as i32),
            153 => {
                let (lg, sign) = lgamma_lanczos(a);
                if x[0] != 0 {
                    put_bytes(core, x[0], &sign.to_le_bytes());
                }
                lg
            }
            154 => f64::NAN,
            155 => {
                let (mantissa, exp) = frexp(a);
                if x[0] != 0 {
                    put_bytes(core, x[0], &exp.to_le_bytes());
                }
                mantissa
            }
            156 => {
                if x[0] != 0 {
                    put_bytes(core, x[0], &(a.trunc() as f32).to_le_bytes());
                }
                a.fract()
            }
            157 => a.mul_add(b, arg_f32(gate, 2) as f64),
            158 => {
                let q = (a / b).round_ties_even();
                if x[0] != 0 {
                    let quo = (q as i64 & 7) as i32 * if q < 0.0 { -1 } else { 1 };
                    put_bytes(core, x[0], &quo.to_le_bytes());
                }
                a - q * b
            }
            _ => 0.0,
        };
        ret_f32(gate, value as f32);
        return Ok(());
    }
    let a = arg_f64(gate, 0);
    let b = arg_f64(gate, 1);
    let value = match kind {
        0 => a.sin(),
        1 => a.cos(),
        2 => a.tan(),
        3 => a.asin(),
        4 => a.acos(),
        5 => a.atan(),
        6 => a.sinh(),
        7 => a.cosh(),
        8 => a.tanh(),
        9 => a.asinh(),
        10 => a.acosh(),
        11 => a.atanh(),
        12 => a.exp(),
        13 => a.exp2(),
        14 => a.exp_m1(),
        15 => a.ln(),
        16 => a.log2(),
        17 => a.log10(),
        18 => a.ln_1p(),
        19 => a.sqrt(),
        20 => a.cbrt(),
        21 => erf_approx(a),
        22 => 1.0 - erf_approx(a),
        23 => {
            let (lg, sign) = lgamma_lanczos(a);
            sign as f64 * lg.exp()
        }
        24 => bessel_j0(a),
        25 => bessel_j1(a),
        26 => bessel_y0(a),
        27 => bessel_y1(a),
        28 => a.abs(),
        29 => a.floor(),
        30 => a.ceil(),
        31 => a.round(),
        32 => a.trunc(),
        33 => a.round_ties_even(),
        34 => {
            if a == 0.0 {
                f64::NEG_INFINITY
            } else if a.is_nan() {
                f64::NAN
            } else if a.is_infinite() {
                f64::INFINITY
            } else {
                a.abs().log2().floor()
            }
        }
        35 => 10f64.powf(a),
        40 => a.atan2(b),
        41 => a.powf(b),
        42 => a.hypot(b),
        43 => a % b,
        44 => {
            let q = (a / b).round_ties_even();
            a - q * b
        }
        45 => {
            if a.is_nan() || b.is_nan() {
                f64::NAN
            } else {
                (a - b).max(0.0)
            }
        }
        46 => nextafter_f64(a, b),
        47 => a.abs().copysign(b),
        48 => a.max(b),
        49 => a.min(b),
        50 => a * 2f64.powi(x[0] as i32),
        51 => bessel_jn(x[0] as i32, a),
        52 => bessel_yn(x[0] as i32, a),
        53 => {
            let (lg, sign) = lgamma_lanczos(a);
            if x[0] != 0 {
                put_bytes(core, x[0], &sign.to_le_bytes());
            }
            lg
        }
        54 => f64::NAN,
        55 => {
            let (mantissa, exp) = frexp(a);
            if x[0] != 0 {
                put_bytes(core, x[0], &exp.to_le_bytes());
            }
            mantissa
        }
        56 => {
            if x[0] != 0 {
                put_bytes(core, x[0], &a.trunc().to_le_bytes());
            }
            a.fract()
        }
        57 => a.mul_add(b, arg_f64(gate, 2)),
        58 => {
            let q = (a / b).round_ties_even();
            if x[0] != 0 {
                let quo = (q as i64 & 7) as i32 * if q < 0.0 { -1 } else { 1 };
                put_bytes(core, x[0], &quo.to_le_bytes());
            }
            a - q * b
        }
        _ => 0.0,
    };
    ret_f64(gate, value);
    Ok(())
}

fn frexp(x: f64) -> (f64, i32) {
    if x == 0.0 || !x.is_finite() {
        return (x, 0);
    }
    let bits = x.to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i32 - 1022;
    let mantissa_bits = (bits & !(0x7ffu64 << 52)) | (1022u64 << 52);
    (f64::from_bits(mantissa_bits), exp)
}

fn fire_source_event(
    cell: &HleCell,
    core: &mut BridgeCore,
    source: u64,
    handler: u64,
) -> Result<(), BridgeError> {
    if handler == 0 {
        return Ok(());
    }
    let is_f = cell.borrow().libsys.source_f_handlers.contains(&source);
    if is_f {
        core.call_guest_fn(handler, &[source], &[])?;
        Ok(())
    } else {
        run_block_arg(core, handler, &[])
    }
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    // Howard Hinnant's civil_from_days (days since 1970-01-01).
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn fill_tm(core: &mut BridgeCore, addr: u64, epoch: i64) {
    let days = epoch.div_euclid(86400);
    let secs = epoch.rem_euclid(86400);
    let (year, month, day) = civil_from_days(days);
    let wday = (days + 4).rem_euclid(7); // 1970-01-01 was Thursday
    let yday = days - days_from_civil(year, 1, 1);
    let mut b = [0u8; 56];
    let fields = [
        (secs % 60) as i32,
        ((secs / 60) % 60) as i32,
        (secs / 3600) as i32,
        day as i32,
        month as i32 - 1,
        (year - 1900) as i32,
        wday as i32,
        yday as i32,
        0,
    ];
    for (i, value) in fields.iter().enumerate() {
        b[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
    }
    put_bytes(core, addr, &b);
    let zone = core.data_alloc(4, 1);
    write_cstr(core, zone, "UTC", 4);
    core.write_u64(addr + 48, zone);
}

fn read_tm(core: &BridgeCore, addr: u64) -> [i32; 9] {
    let b = guest_bytes(core, addr, 36);
    let mut out = [0i32; 9];
    for i in 0..9 {
        if b.len() >= i * 4 + 4 {
            out[i] = i32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
        }
    }
    out
}

fn cxx_string_read(core: &BridgeCore, addr: u64) -> String {
    let b = guest_bytes(core, addr, 24);
    if b.len() < 24 {
        return String::new();
    }
    if b[0] & 1 == 0 {
        let len = (b[0] >> 1) as usize;
        String::from_utf8_lossy(&b[1..1 + len.min(22)]).to_string()
    } else {
        let size = u64::from_le_bytes(b[8..16].try_into().unwrap()) as usize;
        let ptr = u64::from_le_bytes(b[16..24].try_into().unwrap());
        let bytes = guest_bytes(core, ptr, size);
        String::from_utf8_lossy(&bytes).to_string()
    }
}

fn cxx_string_write(state: &mut HleState, core: &mut BridgeCore, addr: u64, text: &str) {
    let old = guest_bytes(core, addr, 24);
    if old.len() == 24 && old[0] & 1 == 1 {
        let ptr = u64::from_le_bytes(old[16..24].try_into().unwrap());
        state.libsys.heap_free_block(ptr);
    }
    let mut b = [0u8; 24];
    if text.len() <= 22 {
        b[0] = (text.len() as u8) << 1;
        b[1..1 + text.len()].copy_from_slice(text.as_bytes());
        put_bytes(core, addr, &b);
    } else {
        let cap = (text.len() + 1) as u64;
        let ptr = state.libsys.heap_alloc(core, cap, 16);
        if ptr != 0 {
            let mut bytes = text.as_bytes().to_vec();
            bytes.push(0);
            put_bytes(core, ptr, &bytes);
        }
        b[0..8].copy_from_slice(&(cap | 1).to_le_bytes());
        b[8..16].copy_from_slice(&(text.len() as u64).to_le_bytes());
        b[16..24].copy_from_slice(&ptr.to_le_bytes());
        put_bytes(core, addr, &b);
    }
}

fn fill_statfs(core: &mut BridgeCore, addr: u64) {
    // One source for total and free: the host filesystem
    // holding the guest sandbox, so used = total - free is
    // always >= 0 and matches the kernel statfs surface.
    // Sandbox files already live on that filesystem, so
    // host free accounts for them. Fallback is the prior
    // fixed geometry (1,000,000 x 4096, half free), never
    // zeros.
    let fs = darwin_kernel::round4::host_statfs(&sandbox_base()).unwrap_or(
        darwin_kernel::round4::GuestStatfs {
            block_size: 4096,
            total_blocks: 1_000_000,
            free_blocks: 500_000,
            available_blocks: 500_000,
            total_files: 100_000,
            free_files: 50_000,
        },
    );
    let mut b = vec![0u8; 2168];
    b[0..4].copy_from_slice(&(fs.block_size as u32).to_le_bytes());
    b[4..8].copy_from_slice(&(fs.block_size as i32).to_le_bytes());
    b[8..16].copy_from_slice(&fs.total_blocks.to_le_bytes());
    b[16..24].copy_from_slice(&fs.free_blocks.to_le_bytes());
    b[24..32].copy_from_slice(&fs.available_blocks.to_le_bytes());
    b[32..40].copy_from_slice(&fs.total_files.to_le_bytes());
    b[40..48].copy_from_slice(&fs.free_files.to_le_bytes());
    b[64..69].copy_from_slice(b"apfs\0");
    b[80..82].copy_from_slice(b"/\0");
    b[1104..1116].copy_from_slice(b"/dev/disk0s1");
    put_bytes(core, addr, &b);
}

/// Fire registered CFRunLoop observers (beforeWaiting) and
/// queued perform blocks. The host tick is the run loop turn:
/// guest code that defers work to a run loop observer (SwiftUI
/// transaction flush) runs here, once per generation, until
/// no new work was queued during the drain.
/// Drain queued CFRunLoop observers/blocks. Returns how
/// many callouts fired (blocks + observer activities), so
/// touch diagnostics can tell a flush that ran from one
/// that never queued.
pub fn drain_cf_runloop(cell: &HleCell, core: &mut BridgeCore) -> Result<usize, BridgeError> {
    let mut fired = 0usize;
    for _ in 0..8 {
        let (observers, blocks, generation) = {
            let mut state = cell.borrow_mut();
            let observers = state.libsys.cf_runloop_observers.clone();
            state.libsys.cf_runloop_observers.retain(|o| o.3);
            let blocks = std::mem::take(&mut state.libsys.cf_runloop_blocks);
            (observers, blocks, state.libsys.cf_runloop_generation)
        };
        if observers.is_empty() && blocks.is_empty() {
            return Ok(fired);
        }
        for block in blocks {
            fired += 1;
            run_block_arg(core, block, &[])?;
        }
        for (observer, callout, info, _, activities) in observers {
            if callout != 0 {
                // One host tick is one run loop turn: fire
                // every activity the observer registered for,
                // in run loop order. SwiftUI registers its
                // update observer for more than beforeWaiting;
                // firing only that activity left scheduled
                // renders unexecuted.
                for activity in [1u64, 2, 4, 32, 64, 128] {
                    if activities & activity != 0 {
                        fired += 1;
                        core.call_guest_fn(callout, &[observer, activity, info], &[])?;
                    }
                }
            }
        }
        let now = cell.borrow().libsys.cf_runloop_generation;
        if now == generation {
            return Ok(fired);
        }
    }
    Ok(fired)
}

fn call_libsys_fn_census(
    cell: &HleCell,
    core: &mut BridgeCore,
    index: u32,
    gate: &mut DirectGate,
) -> Result<(), BridgeError> {
    use libsys_fn as f;
    let x = gate.x;
    match index {
        f::DISPATCH_ONCE_F => {
            let predicate = core.read_u64(x[0]).unwrap_or(0);
            if predicate != u64::MAX {
                core.call_guest_fn(x[2], &[x[1]], &[])?;
                core.write_u64(x[0], u64::MAX);
            }
            ret(gate, 0);
        }
        f::OS_SYSTEM_VERSION_GET_CURRENT_VERSION => {
            // os_system_version_t { u32 major, minor, patch }.
            // Report the guest components' deployment target
            // so availability checks in guest Swift code take
            // their modern paths. The Swift runtime calls
            // this unconditionally through a weak import
            // slot; leaving it bound to 0 branches to null.
            if x[0] != 0 {
                core.write_u32(x[0], 18);
                core.write_u32(x[0] + 4, 0);
                core.write_u32(x[0] + 8, 0);
            }
            ret(gate, 1);
        }
        f::CF_RUNLOOP_GET_CURRENT => {
            let addr = {
                let mut state = cell.borrow_mut();
                if state.libsys.cf_runloop_addr == 0 {
                    state.libsys.cf_runloop_addr = core.data_alloc(16, 8);
                }
                state.libsys.cf_runloop_addr
            };
            ret(gate, addr);
        }
        f::CF_RUNLOOP_OBSERVER_CREATE => {
            // (allocator, activities, repeats, order, callout, context)
            let addr = core.data_alloc(32, 8);
            let info = if x[5] != 0 { core.read_u64(x[5] + 8).unwrap_or(0) } else { 0 };
            let mut state = cell.borrow_mut();
            state.libsys.cf_runloop_observers.push((addr, x[4], info, x[2] != 0, x[1]));
            ret(gate, addr);
        }
        f::CF_RUNLOOP_ADD_OBSERVER => {
            let mut state = cell.borrow_mut();
            state.libsys.cf_runloop_generation += 1;
            ret(gate, 0);
        }
        f::CF_RUNLOOP_CONTAINS_OBSERVER => {
            let state = cell.borrow();
            let found = state.libsys.cf_runloop_observers.iter().any(|o| o.0 == x[1]);
            ret(gate, found as u64);
        }
        f::CF_RUNLOOP_COPY_CURRENT_MODE => {
            // No mode is running between ticks; SwiftUI only
            // checks observer membership for the returned mode.
            ret(gate, 0);
        }
        f::CF_RUNLOOP_PERFORM_BLOCK => {
            let mut state = cell.borrow_mut();
            state.libsys.cf_runloop_blocks.push(x[2]);
            state.libsys.cf_runloop_generation += 1;
            ret(gate, 0);
        }
        f::CF_RUNLOOP_RUN_IN_MODE => {
            let _ = drain_cf_runloop(cell, core)?;
            ret(gate, 2);
        }
        f::CF_RUNLOOP_REMOVE_OBSERVER | f::CF_RUNLOOP_OBSERVER_INVALIDATE => {
            let mut state = cell.borrow_mut();
            state.libsys.cf_runloop_observers.retain(|o| o.0 != x[1] && o.0 != x[0]);
            ret(gate, 0);
        }
        f::DISPATCH_ASYNC_F | f::DISPATCH_SYNC_F => {
            core.call_guest_fn(x[2], &[x[1]], &[])?;
            ret(gate, 0);
        }
        f::DISPATCH_AFTER_F => {
            core.call_guest_fn(x[3], &[x[2]], &[])?;
            ret(gate, 0);
        }
        f::DISPATCH_GROUP_ASYNC_F => {
            {
                let mut state = cell.borrow_mut();
                state
                    .groups
                    .entry(x[0])
                    .or_insert(crate::hle_dispatch::GroupState {
                        count: 0,
                        pending_blocks: Vec::new(),
                    })
                    .count += 1;
            }
            core.call_guest_fn(x[3], &[x[2]], &[])?;
            let ready = {
                let mut state = cell.borrow_mut();
                match state.groups.get_mut(&x[0]) {
                    Some(group) => {
                        group.count -= 1;
                        if group.count <= 0 {
                            std::mem::take(&mut group.pending_blocks)
                        } else {
                            Vec::new()
                        }
                    }
                    None => Vec::new(),
                }
            };
            for block in ready {
                run_block_arg(core, block, &[])?;
            }
            ret(gate, 0);
        }
        f::DISPATCH_ACTIVATE => {
            let (registration, event) = {
                let mut state = cell.borrow_mut();
                match state.libsys.dispatch_sources.get_mut(&x[0]) {
                    Some(source) => {
                        let first = !source.resumed;
                        source.resumed = true;
                        let event = if !source.cancelled
                            && source.timer.map(|(start, _, _)| start == 0).unwrap_or(false)
                        {
                            source.event_handler
                        } else {
                            0
                        };
                        (if first { source.registration_handler } else { 0 }, event)
                    }
                    None => (0, 0),
                }
            };
            run_block_arg(core, registration, &[])?;
            fire_source_event(cell, core, x[0], event)?;
            ret(gate, 0);
        }
        f::DISPATCH_RELEASE => ret(gate, 0),
        f::DISPATCH_SET_CONTEXT => {
            let mut state = cell.borrow_mut();
            state.libsys.queue_specifics.insert((x[0], u64::MAX), x[1]);
            ret(gate, 0);
        }
        f::DISPATCH_GET_CONTEXT => {
            let state = cell.borrow();
            ret(
                gate,
                state
                    .libsys
                    .queue_specifics
                    .get(&(x[0], u64::MAX))
                    .copied()
                    .unwrap_or(0),
            );
        }
        f::DISPATCH_SOURCE_SET_EVENT_HANDLER_F => {
            let mut state = cell.borrow_mut();
            if let Some(source) = state.libsys.dispatch_sources.get_mut(&x[0]) {
                source.event_handler = x[1];
            }
            state.libsys.source_f_handlers.insert(x[0]);
            ret(gate, 0);
        }
        f::OS_LOG_IMPL => {
            let format = read_cstr_lossy(core, x[3]);
            if std::env::var_os("IOS_RUNTIME_TRACE").is_some() {
                eprintln!("trace: os_log format={format}");
            }
            // Decode the argument buffer so %s/%@ payloads (e.g.
            // precondition failure messages) are visible: items
            // are (descriptor, size, payload); string items carry
            // a pointer payload, scalars inline bytes. Extract
            // every plausible C string from pointer payloads and
            // printable runs from the raw buffer.
            let buf_len = (x[5] as usize).min(1024);
            let buf = if x[4] != 0 && buf_len > 0 {
                guest_bytes(core, x[4], buf_len)
            } else {
                Vec::new()
            };
            let mut decoded: Vec<String> = Vec::new();
            // Scan every 8-byte-aligned slot for a pointer
            // payload that reads as a C string (the buffer
            // header layout varies by encoder version).
            let mut offset = 0usize;
            while offset + 8 <= buf.len() {
                let ptr = u64::from_le_bytes(buf[offset..offset + 8].try_into().unwrap());
                if ptr >= 0x10000 {
                    let s = read_cstr_lossy(core, ptr);
                    if s.len() >= 4 && s.chars().all(|c| !c.is_control()) {
                        decoded.push(s);
                    }
                }
                offset += 4;
            }
            let mut state = cell.borrow_mut();
            if !format.is_empty() {
                if decoded.is_empty() {
                    let hex: String = buf
                        .iter()
                        .take(64)
                        .map(|b| format!("{b:02x}"))
                        .collect::<Vec<_>>()
                        .join(" ");
                    state
                        .log_lines
                        .push(format!("[os_log] {format} | buf[{hex}]"));
                } else {
                    state
                        .log_lines
                        .push(format!("[os_log] {format} | {}", decoded.join(" | ")));
                }
            }
            ret(gate, 0);
        }
        f::OS_LOG_TYPE_ENABLED => ret(gate, 1),
        f::OS_SIGNPOST => ret(gate, 0),
        f::UUID_GENERATE => {
            let mut buf = [0u8; 16];
            let mut state = cell.borrow_mut();
            state.libsys.fill_random(&mut buf);
            buf[6] = (buf[6] & 0x0f) | 0x40;
            buf[8] = (buf[8] & 0x3f) | 0x80;
            put_bytes(core, x[0], &buf);
            ret(gate, 0);
        }
        f::UUID_CLEAR => {
            put_bytes(core, x[0], &[0u8; 16]);
            ret(gate, 0);
        }
        f::UUID_COMPARE => {
            let a = guest_bytes(core, x[0], 16);
            let b = guest_bytes(core, x[1], 16);
            ret_i64(gate, a.cmp(&b) as i64);
        }
        f::UUID_COPY => {
            let bytes = guest_bytes(core, x[1], 16);
            put_bytes(core, x[0], &bytes);
            ret(gate, 0);
        }
        f::UUID_IS_NULL => {
            let bytes = guest_bytes(core, x[0], 16);
            ret(gate, u64::from(bytes.iter().all(|&b| b == 0)));
        }
        f::UUID_PARSE => {
            let text = read_cstr_lossy(core, x[0]);
            let hex: String = text.chars().filter(|c| *c != '-').collect();
            if hex.len() != 32 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                ret_i64(gate, -1);
                return Ok(());
            }
            let mut buf = [0u8; 16];
            for i in 0..16 {
                buf[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap_or(0);
            }
            put_bytes(core, x[1], &buf);
            ret(gate, 0);
        }
        f::UUID_UNPARSE => {
            let bytes = guest_bytes(core, x[0], 16);
            if bytes.len() < 16 {
                ret(gate, 0);
                return Ok(());
            }
            let text = format!(
                "{:02X}{:02X}{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
                bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14],
                bytes[15]
            );
            write_cstr(core, x[1], &text, 37);
            ret(gate, 0);
        }
        f::GMTIME | f::LOCALTIME => {
            let epoch = core.read_u64(x[0]).unwrap_or(0) as i64;
            if x[1] != 0 {
                fill_tm(core, x[1], epoch);
                ret(gate, x[1]);
            } else {
                let mut state = cell.borrow_mut();
                if state.libsys.tm_buf == 0 {
                    state.libsys.tm_buf = core.data_alloc(56, 8);
                }
                let buf = state.libsys.tm_buf;
                drop(state);
                fill_tm(core, buf, epoch);
                ret(gate, buf);
            }
        }
        f::MKTIME => {
            let tm = read_tm(core, x[0]);
            let days = days_from_civil(tm[5] as i64 + 1900, (tm[4] + 1) as u32, tm[3] as u32);
            let epoch = days * 86400 + tm[2] as i64 * 3600 + tm[1] as i64 * 60 + tm[0] as i64;
            ret_i64(gate, epoch);
        }
        f::STRFTIME => {
            let format = read_cstr_lossy(core, x[2]);
            let tm = read_tm(core, x[3]);
            let days = days_from_civil(tm[5] as i64 + 1900, (tm[4] + 1) as u32, tm[3] as u32);
            let epoch = days * 86400 + tm[2] as i64 * 3600 + tm[1] as i64 * 60 + tm[0] as i64;
            let months = [
                "January", "February", "March", "April", "May", "June", "July", "August",
                "September", "October", "November", "December",
            ];
            let weekdays = [
                "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday",
            ];
            let mut out = String::new();
            let mut chars = format.chars();
            while let Some(c) = chars.next() {
                if c != '%' {
                    out.push(c);
                    continue;
                }
                match chars.next() {
                    Some('Y') => out.push_str(&format!("{}", tm[5] + 1900)),
                    Some('m') => out.push_str(&format!("{:02}", tm[4] + 1)),
                    Some('d') => out.push_str(&format!("{:02}", tm[3])),
                    Some('e') => out.push_str(&format!("{:2}", tm[3])),
                    Some('H') => out.push_str(&format!("{:02}", tm[2])),
                    Some('M') => out.push_str(&format!("{:02}", tm[1])),
                    Some('S') => out.push_str(&format!("{:02}", tm[0])),
                    Some('F') => out.push_str(&format!(
                        "{}-{:02}-{:02}",
                        tm[5] + 1900,
                        tm[4] + 1,
                        tm[3]
                    )),
                    Some('T') => out.push_str(&format!("{:02}:{:02}:{:02}", tm[2], tm[1], tm[0])),
                    Some('z') => out.push_str("+0000"),
                    Some('Z') => out.push_str("UTC"),
                    Some('a') => out.push_str(&weekdays[tm[6] as usize % 7][..3]),
                    Some('A') => out.push_str(weekdays[tm[6] as usize % 7]),
                    Some('b') | Some('h') => {
                        out.push_str(&months[tm[4] as usize % 12][..3])
                    }
                    Some('B') => out.push_str(months[tm[4] as usize % 12]),
                    Some('j') => out.push_str(&format!("{:03}", tm[7] + 1)),
                    Some('p') => out.push_str(if tm[2] < 12 { "AM" } else { "PM" }),
                    Some('s') => out.push_str(&epoch.to_string()),
                    Some('%') => out.push('%'),
                    Some(other) => {
                        out.push('%');
                        out.push(other);
                    }
                    None => out.push('%'),
                }
            }
            let max = x[1] as usize;
            if out.len() >= max {
                ret(gate, 0);
            } else {
                write_cstr(core, x[0], &out, max);
                ret(gate, out.len() as u64);
            }
        }
        f::TZSET => ret(gate, 0),
        f::TOUPPER => {
            let c = x[0] as u8;
            ret(gate, c.to_ascii_uppercase() as u64);
        }
        f::TOLOWER => {
            let c = x[0] as u8;
            ret(gate, c.to_ascii_lowercase() as u64);
        }
        f::MEMCPY_CHK | f::MEMMOVE_CHK => {
            let bytes = guest_bytes(core, x[1], x[2] as usize);
            put_bytes(core, x[0], &bytes);
            ret(gate, x[0]);
        }
        f::MEMSET_CHK => {
            let buf = vec![x[1] as u8; x[2] as usize];
            put_bytes(core, x[0], &buf);
            ret(gate, x[0]);
        }
        f::STRCAT_CHK => {
            let dst = read_cstr_lossy(core, x[0]);
            let src = read_cstr_lossy(core, x[1]);
            let combined = format!("{dst}{src}");
            write_cstr(core, x[0], &combined, combined.len() + 1);
            ret(gate, x[0]);
        }
        f::STRLCAT_CHK | f::STRLCAT => {
            let dst = read_cstr_lossy(core, x[0]);
            let src = read_cstr_lossy(core, x[1]);
            let size = x[2] as usize;
            let total = dst.len() + src.len();
            if size > dst.len() {
                let room = size - dst.len() - 1;
                let combined = format!("{dst}{}", &src[..src.len().min(room)]);
                write_cstr(core, x[0], &combined, size);
            }
            ret(gate, total as u64);
        }
        f::STRLCPY => {
            let src = read_cstr_lossy(core, x[1]);
            write_cstr(core, x[0], &src, x[2] as usize);
            ret(gate, src.len() as u64);
        }
        f::STRNLEN => {
            let text = read_cstr_lossy(core, x[0]);
            ret(gate, text.len().min(x[1] as usize) as u64);
        }
        f::STRSPN | f::STRCSPN => {
            let text = read_cstr_lossy(core, x[0]);
            let set = read_cstr_lossy(core, x[1]);
            let mut n = 0usize;
            for c in text.chars() {
                let in_set = set.contains(c);
                if (index == f::STRSPN) == in_set {
                    n += c.len_utf8();
                } else {
                    break;
                }
            }
            ret(gate, n as u64);
        }
        f::STRNCASECMP => {
            ret_i64(
                gate,
                guest_strcmp(core, x[0], x[1], x[2] as usize, true),
            );
        }
        f::STRTOD_L => {
            let text = read_cstr_lossy(core, x[0]);
            let (value, consumed) = parse_float_prefix(&text);
            if x[1] != 0 {
                core.write_u64(x[1], x[0] + consumed as u64);
            }
            ret_f64(gate, value);
        }
        f::SSCANF => {
            let input = read_cstr_lossy(core, x[0]);
            let format = read_cstr_lossy(core, x[1]);
            let mut va = VaCursor { addr: gate.sp, index: 0 };
            let assigned = sscanf_into(core, &input, &format, &mut va);
            ret_i64(gate, assigned);
        }
        f::GETLINE => {
            let mut state = cell.borrow_mut();
            let file = x[2];
            let mut line: Vec<u8> = Vec::new();
            loop {
                let mut one = [0u8; 1];
                let n = read_file_bytes(&mut state, file, &mut one);
                if n <= 0 {
                    break;
                }
                line.push(one[0]);
                if one[0] == b'\n' {
                    break;
                }
            }
            if line.is_empty() {
                ret_i64(gate, -1);
                return Ok(());
            }
            let mut capacity = core.read_u64(x[1]).unwrap_or(0);
            let mut buffer = core.read_u64(x[0]).unwrap_or(0);
            if capacity < line.len() as u64 + 1 {
                capacity = (line.len() as u64 + 1).next_power_of_two();
                buffer = state.libsys.heap_alloc(core, capacity, 16);
                core.write_u64(x[0], buffer);
                core.write_u64(x[1], capacity);
            }
            line.push(0);
            put_bytes(core, buffer, &line);
            ret_i64(gate, line.len() as i64 - 1);
        }
        f::NS_GET_EXECUTABLE_PATH => {
            let state = cell.borrow();
            let prog = if state.libsys.progname.is_empty() {
                "GuestApp".to_string()
            } else {
                state.libsys.progname.clone()
            };
            drop(state);
            let path = format!(
                "/private/var/containers/Bundle/Application/GuestApp/{prog}.app/{prog}"
            );
            let capacity = core.read_u64(x[1]).unwrap_or(0) as usize;
            if capacity < path.len() + 1 {
                core.write_u64(x[1], path.len() as u64 + 1);
                ret_i64(gate, -1);
            } else {
                write_cstr(core, x[0], &path, capacity);
                core.write_u64(x[1], path.len() as u64 + 1);
                ret(gate, 0);
            }
        }
        f::CONFSTR => {
            let value = match x[0] {
                65537 => "/tmp/",
                65536 => "/var/mobile/Library/Caches/",
                _ => "",
            };
            if value.is_empty() {
                ret(gate, 0);
            } else {
                write_cstr(core, x[1], value, x[2] as usize);
                ret(gate, value.len() as u64 + 1);
            }
        }
        f::SYSDIR_ENUM => ret(gate, 0),
        f::ENOSYS_FAIL => {
            let mut state = cell.borrow_mut();
            fail(core, &mut state, gate, ENOSYS);
        }
        f::FTS_OPEN => ret(gate, 0),
        f::NOOP_ZERO => ret(gate, 0),
        f::GETPWNAM_R | f::GETPWUID_R => {
            // struct passwd: name, passwd, uid, gid, change,
            // class, gecos, dir, shell, expire.
            let pwd = x[1];
            let name = core.data_alloc(8, 1);
            write_cstr(core, name, "mobile", 8);
            let dir = core.data_alloc(64, 1);
            write_cstr(
                core,
                dir,
                "/var/mobile/Containers/Data/Application/GuestApp",
                64,
            );
            let shell = core.data_alloc(8, 1);
            write_cstr(core, shell, "/bin/sh", 8);
            core.write_u64(pwd, name);
            core.write_u64(pwd + 8, name);
            core.write_u64(pwd + 16, 501 | (20u64 << 32));
            core.write_u64(pwd + 24, 0);
            core.write_u64(pwd + 32, name);
            core.write_u64(pwd + 40, name);
            core.write_u64(pwd + 48, dir);
            core.write_u64(pwd + 56, shell);
            core.write_u64(pwd + 64, 0);
            if x[4] != 0 {
                core.write_u64(x[4], pwd);
            }
            ret(gate, 0);
        }
        f::GETGRNAM_R | f::GETGRGID_R => {
            let grp = x[1];
            let name = core.data_alloc(8, 1);
            write_cstr(core, name, "staff", 8);
            core.write_u64(grp, name);
            core.write_u64(grp + 8, name);
            core.write_u64(grp + 16, 20);
            core.write_u64(grp + 24, 0);
            if x[4] != 0 {
                core.write_u64(x[4], grp);
            }
            ret(gate, 0);
        }
        f::MBRTWC => {
            let bytes = guest_bytes(core, x[1], x[2] as usize);
            if bytes.is_empty() {
                ret(gate, 0);
                return Ok(());
            }
            match std::str::from_utf8(&bytes) {
                Ok(text) => {
                    let c = text.chars().next().unwrap_or('\0');
                    if x[0] != 0 {
                        put_bytes(core, x[0], &(c as u32).to_le_bytes());
                    }
                    ret(gate, c.len_utf8() as u64);
                }
                Err(e) => {
                    let valid = e.valid_up_to();
                    if valid > 0 {
                        let text = std::str::from_utf8(&bytes[..valid]).unwrap();
                        let c = text.chars().next().unwrap();
                        if x[0] != 0 {
                            put_bytes(core, x[0], &(c as u32).to_le_bytes());
                        }
                        ret(gate, c.len_utf8() as u64);
                    } else if e.error_len().is_none() {
                        ret_i64(gate, -2);
                    } else {
                        ret_i64(gate, -1);
                    }
                }
            }
        }
        f::MBSTOWCS => {
            let text = read_cstr_lossy(core, x[1]);
            let mut count = 0usize;
            for c in text.chars() {
                if x[0] != 0 && count < x[2] as usize {
                    put_bytes(core, x[0] + (count as u64) * 4, &(c as u32).to_le_bytes());
                }
                count += 1;
            }
            if x[0] != 0 && count < x[2] as usize {
                put_bytes(core, x[0] + (count as u64) * 4, &0u32.to_le_bytes());
            }
            ret(gate, count as u64);
        }
        f::WCRTOMB => {
            let c = char::from_u32(x[1] as u32).unwrap_or('\0');
            let mut buf = [0u8; 4];
            let encoded = c.encode_utf8(&mut buf);
            put_bytes(core, x[0], encoded.as_bytes());
            ret(gate, encoded.len() as u64);
        }
        f::WCSTOMBS => {
            let mut text = String::new();
            let mut i = 0u64;
            loop {
                let b = guest_bytes(core, x[1] + i * 4, 4);
                if b.len() < 4 {
                    break;
                }
                let wc = u32::from_le_bytes(b.try_into().unwrap());
                if wc == 0 {
                    break;
                }
                text.push(char::from_u32(wc).unwrap_or('\u{fffd}'));
                i += 1;
            }
            if x[0] != 0 {
                write_cstr(core, x[0], &text, x[2] as usize);
            }
            ret(gate, text.len() as u64);
        }
        f::SETLOCALE => {
            let addr = core.data_alloc(16, 1);
            write_cstr(core, addr, "C", 16);
            ret(gate, addr);
        }
        f::USELOCALE => ret(gate, x[0]),
        f::NL_LANGINFO => {
            let value = if x[0] == 0 { "UTF-8" } else { "" };
            let addr = core.data_alloc(value.len() + 1, 1);
            write_cstr(core, addr, value, value.len() + 1);
            ret(gate, addr);
        }
        f::MASKRUNE => {
            let c = x[0] as u8 as char;
            let mask = x[1];
            let mut bits = 0u64;
            if c.is_ascii_alphabetic() {
                bits |= 0x0001;
            }
            if c.is_ascii_control() {
                bits |= 0x0002;
            }
            if c.is_ascii_digit() {
                bits |= 0x0004;
            }
            if c.is_ascii_graphic() {
                bits |= 0x0008;
            }
            if c.is_ascii_lowercase() {
                bits |= 0x0010;
            }
            if c.is_ascii_punctuation() {
                bits |= 0x0020;
            }
            if c.is_ascii_whitespace() {
                bits |= 0x0040;
            }
            if c.is_ascii_uppercase() {
                bits |= 0x0080;
            }
            if c.is_ascii_hexdigit() {
                bits |= 0x0100;
            }
            if c == ' ' {
                bits |= 0x0200;
            }
            ret(gate, bits & mask);
        }
        f::MB_CUR_MAX => ret(gate, 4),
        f::RANDOM_FN => {
            let mut state = cell.borrow_mut();
            ret(gate, (state.libsys.next_rand() >> 33) & 0x7fff_ffff);
        }
        f::DIV_FN => {
            let a = x[0] as i32 as i64;
            let b = x[1] as i32 as i64;
            if b == 0 {
                ret(gate, 0);
            } else {
                let q = (a / b) as u64 & 0xffff_ffff;
                let r = (a % b) as u64 & 0xffff_ffff;
                ret(gate, q | (r << 32));
            }
        }
        f::QOS_CLASS_SELF => ret(gate, 0x15),
        f::PTHREAD_GETUGID_NP => {
            if x[0] != 0 {
                put_bytes(core, x[0], &501u32.to_le_bytes());
            }
            if x[1] != 0 {
                put_bytes(core, x[1], &20u32.to_le_bytes());
            }
            ret(gate, 0);
        }
        f::VM_COPY => {
            let bytes = guest_bytes(core, x[1], x[2] as usize);
            put_bytes(core, x[3], &bytes);
            ret(gate, 0);
        }
        f::MALLOC_CREATE_ZONE => {
            ret(gate, core.data_alloc(8, 8));
        }
        f::MALLOC_ZONE_FROM_PTR => {
            ret(gate, core.data_slot(&[0x5au8; 8]));
        }
        f::STATFS => {
            let path = read_cstr_lossy(core, x[0]);
            let mut state = cell.borrow_mut();
            match state.libsys.resolve_path_checked(&path, true) {
                Ok((host, _)) => match std::fs::metadata(&host) {
                    Ok(_) => {
                        fill_statfs(core, x[1]);
                        ret(gate, 0);
                    }
                    Err(e) => fail(core, &mut state, gate, errno_of(&e)),
                },
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::FSTATFS => {
            fill_statfs(core, x[1]);
            ret(gate, 0);
        }
        f::UTIMES => ret(gate, 0),
        f::SETATTRLIST | f::FSETATTRLIST | f::SETATTRLISTAT => {
            let mut state = cell.borrow_mut();
            match setattrlist_guest(&mut state, core, index, &x) {
                Ok(()) => ret(gate, 0),
                Err(e) => fail(core, &mut state, gate, e),
            }
        }
        f::CF_EQUAL => {
            if x[0] == x[1] {
                ret(gate, 1);
                return Ok(());
            }
            if let (Some(a), Some(b)) = (
                cf_instance_type(cell, x[0]),
                cf_instance_type(cell, x[1]),
            ) {
                if a == b {
                    if let Some(class) = cf_class_by_id(cell, a) {
                        if class.equal != 0 {
                            let out = core.call_guest_fn(class.equal, &[x[0], x[1]], &[])?;
                            ret(gate, out);
                            return Ok(());
                        }
                    }
                    if let (Some(sa), Some(sb)) = (
                        cf_string_bytes(cell, core, x[0]),
                        cf_string_bytes(cell, core, x[1]),
                    ) {
                        ret(gate, u64::from(sa == sb));
                        return Ok(());
                    }
                }
                ret(gate, 0);
                return Ok(());
            }
            let mut state = cell.borrow_mut();
            let a = state.nsstring_value_of(core, x[0]);
            let b = state.nsstring_value_of(core, x[1]);
            ret(gate, u64::from(a.is_some() && a == b));
        }
        f::CF_HASH => {
            if let Some(type_id) = cf_instance_type(cell, x[0]) {
                if let Some(class) = cf_class_by_id(cell, type_id) {
                    if class.hash != 0 {
                        let out = core.call_guest_fn(class.hash, &[x[0]], &[])?;
                        ret(gate, out);
                        return Ok(());
                    }
                }
                if let Some(bytes) = cf_string_bytes(cell, core, x[0]) {
                    let mut hash = 0xcbf29ce484222325u64;
                    for byte in bytes {
                        hash ^= byte as u64;
                        hash = hash.wrapping_mul(0x100000001b3);
                    }
                    ret(gate, hash);
                    return Ok(());
                }
            }
            let mut state = cell.borrow_mut();
            match state.nsstring_value_of(core, x[0]) {
                Some(text) => {
                    let mut hash = 0xcbf29ce484222325u64;
                    for byte in text.bytes() {
                        hash ^= byte as u64;
                        hash = hash.wrapping_mul(0x100000001b3);
                    }
                    ret(gate, hash);
                }
                None => ret(gate, x[0] >> 4),
            }
        }
        f::CG_TRANSFORM_EQUAL => {
            let a = guest_bytes(core, x[0], 48);
            let b = guest_bytes(core, x[1], 48);
            ret(gate, u64::from(a == b && a.len() == 48));
        }
        f::CG_COLORSPACE_CREATE_WITH_NAME => {
            ret(gate, core.data_alloc(8, 8));
        }
        f::CG_RETURN_ARG0 => ret(gate, x[0]),
        f::CG_ZERO => ret(gate, 0),
        f::CG_MAKE_WITH_DICT => {
            put_bytes(core, x[1], &[0u8; 32]);
            ret(gate, 0);
        }
        f::CXX_NEW => {
            let mut state = cell.borrow_mut();
            let addr = state.libsys.heap_alloc(core, x[0].max(1), 16);
            if addr == 0 {
                return Err(BridgeError::Dispatch("operator new: out of memory".into()));
            }
            ret(gate, addr);
        }
        f::CXX_NEW_ALIGN => {
            let mut state = cell.borrow_mut();
            let addr = state.libsys.heap_alloc(core, x[0].max(1), x[1].max(16));
            if addr == 0 {
                return Err(BridgeError::Dispatch("operator new: out of memory".into()));
            }
            ret(gate, addr);
        }
        f::CXX_DELETE => {
            let mut state = cell.borrow_mut();
            if x[0] != 0 {
                state.libsys.heap_free_block(x[0]);
            }
            ret(gate, 0);
        }
        f::CXX_STRING_APPEND_CSTR => {
            let src = read_cstr_lossy(core, x[1]);
            let mut state = cell.borrow_mut();
            let mut text = cxx_string_read(core, x[0]);
            text.push_str(&src);
            cxx_string_write(&mut state, core, x[0], &text);
            ret(gate, x[0]);
        }
        f::CXX_STRING_APPEND_CSTR_N => {
            let bytes = guest_bytes(core, x[1], x[2] as usize);
            let src = String::from_utf8_lossy(&bytes).to_string();
            let mut state = cell.borrow_mut();
            let mut text = cxx_string_read(core, x[0]);
            text.push_str(&src);
            cxx_string_write(&mut state, core, x[0], &text);
            ret(gate, x[0]);
        }
        f::CXX_STRING_APPEND_NC => {
            let mut state = cell.borrow_mut();
            let mut text = cxx_string_read(core, x[0]);
            for _ in 0..x[1] {
                text.push(x[2] as u8 as char);
            }
            cxx_string_write(&mut state, core, x[0], &text);
            ret(gate, x[0]);
        }
        f::CXX_STRING_ASSIGN_CSTR => {
            let src = read_cstr_lossy(core, x[1]);
            let mut state = cell.borrow_mut();
            cxx_string_write(&mut state, core, x[0], &src);
            ret(gate, x[0]);
        }
        f::CXX_STRING_INSERT_CSTR => {
            let src = read_cstr_lossy(core, x[2]);
            let mut state = cell.borrow_mut();
            let mut text = cxx_string_read(core, x[0]);
            let pos = (x[1] as usize).min(text.len());
            text.insert_str(pos, &src);
            cxx_string_write(&mut state, core, x[0], &text);
            ret(gate, x[0]);
        }
        f::CXX_STRING_INSERT_CSTR_N => {
            let bytes = guest_bytes(core, x[2], x[3] as usize);
            let src = String::from_utf8_lossy(&bytes).to_string();
            let mut state = cell.borrow_mut();
            let mut text = cxx_string_read(core, x[0]);
            let pos = (x[1] as usize).min(text.len());
            text.insert_str(pos, &src);
            cxx_string_write(&mut state, core, x[0], &text);
            ret(gate, x[0]);
        }
        f::CXX_STRING_RESIZE => {
            let mut state = cell.borrow_mut();
            let mut text = cxx_string_read(core, x[0]);
            let n = x[1] as usize;
            if text.len() > n {
                text.truncate(n);
            } else {
                while text.len() < n {
                    text.push(x[2] as u8 as char);
                }
            }
            cxx_string_write(&mut state, core, x[0], &text);
            ret(gate, 0);
        }
        f::CXX_STRING_RESERVE => {
            let mut state = cell.borrow_mut();
            let text = cxx_string_read(core, x[0]);
            if x[1] as usize > 22 && text.len() <= 22 {
                // Force long form so capacity is real.
                let mut forced = text.clone();
                while forced.len() <= 22 {
                    forced.push('\0');
                }
                cxx_string_write(&mut state, core, x[0], &forced);
                let trimmed = cxx_string_read(core, x[0]);
                let _ = trimmed;
                // Restore logical contents by rewriting size.
                let size_addr = x[0] + 8;
                core.write_u64(size_addr, text.len() as u64);
            }
            ret(gate, 0);
        }
        f::CXX_STRING_PUSH_BACK => {
            let mut state = cell.borrow_mut();
            let mut text = cxx_string_read(core, x[0]);
            text.push(x[1] as u8 as char);
            cxx_string_write(&mut state, core, x[0], &text);
            ret(gate, 0);
        }
        f::CXX_STRING_ASSIGN => {
            let text = cxx_string_read(core, x[1]);
            let mut state = cell.borrow_mut();
            cxx_string_write(&mut state, core, x[0], &text);
            ret(gate, x[0]);
        }
        f::CXX_STRING_PLUS => {
            let left = read_cstr_lossy(core, x[0]);
            let right = cxx_string_read(core, x[1]);
            let mut state = cell.borrow_mut();
            cxx_string_write(&mut state, core, x[8], &format!("{left}{right}"));
            ret(gate, x[8]);
        }
        f::CXX_STRING_CTOR_CSTR => {
            let src = read_cstr_lossy(core, x[1]);
            let mut state = cell.borrow_mut();
            cxx_string_write(&mut state, core, x[0], &src);
            ret(gate, x[0]);
        }
        f::CXX_MUTEX_LOCK => {
            let mut state = cell.borrow_mut();
            *state.libsys.mutex_counts.entry(x[0]).or_insert(0) += 1;
            ret(gate, 0);
        }
        f::CXX_MUTEX_UNLOCK => {
            let mut state = cell.borrow_mut();
            let count = state.libsys.mutex_counts.entry(x[0]).or_insert(0);
            *count = count.saturating_sub(1);
            ret(gate, 0);
        }
        f::CXX_COND_WAIT => ret(gate, 0),
        f::CXX_HARDWARE_CONCURRENCY => ret(gate, 4),
        f::CXX_TO_STRING => {
            let text = (x[0] as i64).to_string();
            let mut state = cell.borrow_mut();
            cxx_string_write(&mut state, core, x[8], &text);
            ret(gate, x[8]);
        }
        f::CXX_CALL_ONCE => {
            let flag = core.read_u64(x[0]).unwrap_or(0);
            if flag == 0 {
                core.call_guest_fn(x[2], &[x[1]], &[])?;
                core.write_u64(x[0], 1);
            }
            ret(gate, 0);
        }
        f::CXX_NEXT_PRIME => {
            let mut n = x[0].max(2);
            loop {
                let mut prime = true;
                let mut d = 2u64;
                while d * d <= n {
                    if n % d == 0 {
                        prime = false;
                        break;
                    }
                    d += 1;
                }
                if prime {
                    break;
                }
                n += 1;
            }
            ret(gate, n);
        }
        f::CXX_EXCEPTION_CTOR => {
            let msg = read_cstr_lossy(core, x[1]);
            let vtable = core.data_alloc(64, 8);
            core.write_u64(x[0], vtable + 16);
            let mut state = cell.borrow_mut();
            cxx_string_write(&mut state, core, x[0] + 8, &msg);
            ret(gate, x[0]);
        }
        f::CXA_ALLOCATE_EXCEPTION => {
            // Forwarded allocation carries the host header a
            // forwarded __cxa_throw expects; legacy allocation
            // keeps its 128-byte guest header. The two never
            // mix: route is stable once images are registered.
            if let Some(abi) = crate::cxx_eh::forwarding_abi() {
                // SAFETY: host allocator, plain size argument.
                let ptr = unsafe { (abi.allocate_exception)(x[0] as usize) };
                ret(gate, ptr as u64);
            } else {
                let mut state = cell.borrow_mut();
                let addr = state.libsys.heap_alloc(core, x[0] + 128, 16);
                ret(gate, if addr == 0 { 0 } else { addr + 128 });
            }
        }
        f::CXA_FREE_EXCEPTION => {
            if let Some(abi) = crate::cxx_eh::forwarding_abi() {
                // SAFETY: object from the forwarded allocator.
                unsafe { (abi.free_exception)(x[0] as *mut std::ffi::c_void) };
            } else {
                let mut state = cell.borrow_mut();
                if x[0] >= 128 {
                    state.libsys.heap_free_block(x[0] - 128);
                }
            }
            ret(gate, 0);
        }
        f::CXA_BEGIN_CATCH => {
            if let Some(abi) = crate::cxx_eh::forwarding_abi() {
                // SAFETY: exception object from the host ABI.
                let ptr = unsafe { (abi.begin_catch)(x[0] as *mut std::ffi::c_void) };
                ret(gate, ptr as u64);
            } else {
                ret(gate, x[0]);
            }
        }
        f::CXA_END_CATCH => {
            if let Some(abi) = crate::cxx_eh::forwarding_abi() {
                // SAFETY: pairs with the forwarded begin_catch.
                unsafe { (abi.end_catch)() };
            }
            ret(gate, 0);
        }
        f::CXA_RETHROW => {
            if let Some(abi) = crate::cxx_eh::forwarding_abi() {
                // SAFETY: rethrows the host ABI's current
                // exception; noreturn, no borrow held.
                unsafe { (abi.rethrow)() }
            }
            return Err(BridgeError::Dispatch(
                "__cxa_rethrow: C++ exceptions across the bridge are not supported".into(),
            ));
        }
        f::CXA_DEMANGLE => {
            if x[3] != 0 {
                put_bytes(core, x[3], &(-2i32).to_le_bytes());
            }
            ret(gate, 0);
        }
        f::DYNAMIC_CAST => {
            let (class_ap, si_ap, vmi_ap) = {
                let mut state = cell.borrow_mut();
                state.libsys.cxx_typeinfo_address_points(core)
            };
            let result =
                dynamic_cast(core, x[0], x[1], x[2], x[3] as i64, class_ap, si_ap, vmi_ap);
            ret(gate, result);
        }
        f::GXX_PERSONALITY => {
            // Forwarded: the host personality reads the guest
            // LSDA from the unwind context and decides handler
            // vs continue, so guest landing pads can match.
            // Legacy: _URC_CONTINUE_UNWIND (8), no pad matches.
            if let Some(abi) = crate::cxx_eh::forwarding_abi() {
                // SAFETY: version/actions/class/object/context
                // pass through from the host unwinder.
                let code = unsafe {
                    (abi.personality)(
                        x[0] as i32,
                        x[1] as i32,
                        x[2],
                        x[3] as *mut std::ffi::c_void,
                        x[4] as *mut std::ffi::c_void,
                    )
                };
                ret(gate, code as i64 as u64);
            } else {
                ret(gate, 8);
            }
        }
        f::TERMINATE => {
            return Err(BridgeError::Dispatch("guest std::terminate".into()));
        }
        f::DIVTI3 | f::MODTI3 | f::UDIVTI3 | f::UMODTI3 => {
            let a = (x[0] as u128) | ((x[1] as u128) << 64);
            let b = (x[2] as u128) | ((x[3] as u128) << 64);
            let result = if b == 0 {
                0
            } else if index == f::UDIVTI3 {
                a / b
            } else if index == f::UMODTI3 {
                a % b
            } else {
                let sa = a as i128;
                let sb = b as i128;
                if index == f::DIVTI3 {
                    (sa / sb) as u128
                } else {
                    (sa % sb) as u128
                }
            };
            gate.x[0] = result as u64;
            gate.x[1] = (result >> 64) as u64;
        }
        f::WHAT_FN => {
            let addr = core.data_alloc(16, 1);
            write_cstr(core, addr, "std::exception", 16);
            ret(gate, addr);
        }
        f::CF_RUNTIME_REGISTER => {
            let id = cf_register_class(cell, core, x[0]);
            ret(gate, id);
        }
        f::CF_RUNTIME_CREATE => {
            let addr = cf_create_instance(cell, core, x[1], x[2])?;
            ret(gate, addr);
        }
        f::CF_RUNTIME_GET_CLASS => {
            let addr = cf_class_by_id(cell, x[0]).map(|c| c.class_addr).unwrap_or(0);
            ret(gate, addr);
        }
        f::CF_GET_TYPE_ID => {
            ret(gate, cf_instance_type(cell, x[0]).unwrap_or(0));
        }
        f::CF_GET_RETAIN_COUNT => {
            let state = cell.borrow();
            let rc = state
                .libsys
                .cf_instances
                .get(&x[0])
                .map(|i| i.rc as u64)
                .unwrap_or(1);
            ret(gate, rc);
        }
        f::CF_COPY_DESCRIPTION => {
            let mut out = 0u64;
            if let Some(type_id) = cf_instance_type(cell, x[0]) {
                if let Some(class) = cf_class_by_id(cell, type_id) {
                    if class.debug_desc != 0 {
                        out = core.call_guest_fn(class.debug_desc, &[x[0]], &[])?;
                    }
                    if out == 0 {
                        out = cf_make_string(
                            cell,
                            core,
                            &format!("<{} {:#x}>", class.name, x[0]),
                        )?;
                    }
                }
            }
            if out == 0 {
                out = cf_make_string(cell, core, &format!("<CFType {:#x}>", x[0]))?;
            }
            ret(gate, out);
        }
        f::CFSTRING_GET_TYPE_ID => {
            let id = cf_string_type_id(cell, core);
            ret(gate, id);
        }
        f::CFSTRING_CREATE_WITH_CSTRING => {
            let text = read_cstr_lossy(core, x[1]);
            let addr = cf_make_string(cell, core, &text)?;
            ret(gate, addr);
        }
        f::BRIDGE_DICT_TO_OBJC | f::BRIDGE_ARRAY_TO_OBJC | f::BRIDGE_SET_TO_OBJC => {
            // Collection _bridgeToObjectiveC: returning nil
            // corrupts downstream bridging. Hand back a real
            // (currently empty) host collection; storage
            // words are traced for the decode follow-up.
            let storage = x[0];
            let words: Vec<u64> = (0..24)
                .map(|i| core.read_u64(storage + i * 8).unwrap_or(0))
                .collect();
            let pre: Vec<u64> = (0..4)
                .map(|i| core.read_u64(storage - 32 + i * 8).unwrap_or(0))
                .collect();
            eprintln!("BRTOOBJC-COLL pre={pre:x?}");
            let buf = |p: u64| -> Vec<u64> {
                (0..8).map(|i| core.read_u64(p + i * 8).unwrap_or(0)).collect()
            };
            eprintln!(
                "BRTOOBJC-COLL index={index} storage={storage:#x} words={words:x?} x1={:#x} ({:?}) x2={:#x} ({:?}) x3={:#x} x4={:#x} buf6={:x?} buf7={:x?}",
                x[1],
                core.metadata_type_name(x[1]),
                x[2],
                core.metadata_type_name(x[2]),
                x[3],
                x[4],
                buf(words[6]),
                buf(words[7])
            );
            let (class, selector) = match index {
                f::BRIDGE_DICT_TO_OBJC => ("NSDictionary", "dictionary"),
                f::BRIDGE_ARRAY_TO_OBJC => ("NSArray", "array"),
                _ => ("NSSet", "set"),
            };
            let mut state = cell.borrow_mut();
            let mut addr = match state.foundation.send_class_message(class, selector, &[]) {
                Ok(foundation::FoundationValue::Object(id)) => {
                    core.object_addr_for(class, id.0)
                }
                _ => 0,
            };
            // Dictionary decode: _DictionaryStorage header
            // carries count at +0x10, occupancy bitmap at
            // +0x20, keys buffer at +0x30, values at +0x38.
            if index == f::BRIDGE_DICT_TO_OBJC && addr != 0 {
                let count = core.read_u64(storage + 0x10).unwrap_or(0);
                let bitmap = core.read_u64(storage + 0x20).unwrap_or(0);
                let keys_ptr = core.read_u64(storage + 0x30).unwrap_or(0);
                let values_ptr = core.read_u64(storage + 0x38).unwrap_or(0);
                let stride_of = |core: &BridgeCore, meta: u64| -> u64 {
                    let vwt = core.read_u64(meta.wrapping_sub(8)).unwrap_or(0);
                    if vwt == 0 {
                        8
                    } else {
                        core.read_u64(vwt + 0x48).unwrap_or(8).max(8)
                    }
                };
                let key_stride = stride_of(core, x[1]);
                let value_stride = stride_of(core, x[2]);
                if let Ok(foundation::FoundationValue::Object(dict_id)) =
                    state
                        .foundation
                        .send_class_message("NSMutableDictionary", "dictionary", &[])
                {
                    let mut placed = 0u64;
                    for bucket in 0..64u64 {
                        // The occupancy bitmap's polarity
                        // depends on the storage's capacity
                        // encoding; empty buckets carry a null
                        // key, which the check below skips.
                        let _ = bitmap;
                        if placed >= count {
                            break;
                        }
                        let key_addr = keys_ptr + bucket * key_stride;
                        let key_ptr = core.read_u64(key_addr).unwrap_or(0);
                        if key_ptr == 0 {
                            continue;
                        }
                        let key_text = cf_string_bytes(cell, core, key_ptr)
                            .map(|b| String::from_utf8_lossy(&b).into_owned())
                            .or_else(|| state.nsstring_value_of(core, key_ptr));
                        let Some(key_text) = key_text else {
                            continue;
                        };
                        let value_addr = values_ptr + bucket * value_stride;
                        let value_id = {
                            let meta = core.read_u64(value_addr + 24).unwrap_or(0);
                            let payload = core.read_u64(value_addr).unwrap_or(0);
                            let meta_name = core.metadata_type_name(meta);
                            match meta_name.as_ref().map(|(m, n)| (m.as_str(), n.as_str())) {
                                Some(("Swift", "String")) => {
                                    let w1 = core.read_u64(value_addr + 8).unwrap_or(0);
                                    let text = decode_swift_string(core, payload, w1);
                                    Some(state.foundation.nsstring(&text))
                                }
                                _ => {
                                    let is_class = meta != 0
                                        && core.read_u64(meta + 0x40).unwrap_or(0) != 0
                                        && core
                                            .read_u32(
                                                core.read_u64(meta + 32).unwrap_or(0)
                                                    & !7,
                                            )
                                            .unwrap_or(0)
                                            & 0x80
                                            != 0;
                                    if is_class && payload != 0 {
                                        // The host dictionary retains
                                        // its own model reference; the
                                        // guest object needs a real
                                        // retain or its CF/ObjC
                                        // refcount reaches zero while
                                        // the dictionary still points
                                        // at it.
                                        core.retain(payload);
                                        state.foundation_id_or_external(core, payload)
                                    } else {
                                        match state.foundation.send_class_message(
                                            "NSNumber",
                                            "numberWithLongLong:",
                                            &[foundation::FoundationValue::Int(
                                                payload as i64,
                                            )],
                                        ) {
                                            Ok(foundation::FoundationValue::Object(
                                                id,
                                            )) => Some(id),
                                            _ => None,
                                        }
                                    }
                                }
                            }
                        };
                        let Some(value_id) = value_id else {
                            continue;
                        };
                        let key_id = state.foundation.nsstring(&key_text);
                        let _ = state.foundation.send_message(
                            "NSMutableDictionary",
                            "setObject:forKey:",
                            dict_id,
                            &[
                                foundation::FoundationValue::Object(value_id),
                                foundation::FoundationValue::Object(key_id),
                            ],
                        );
                        placed += 1;
                    }
                    eprintln!("BRTOOBJC-DICT placed={placed}/{count}");
                    addr = core.object_addr_for("NSMutableDictionary", dict_id.0);
                }
            }
            ret(gate, addr);
        }
        f::BRIDGE_STRING_TO_OBJC => {
            // String._bridgeToObjectiveC: decode the Swift
            // String value in (x0, x1) and hand back a
            // toll-free CFString.
            let (w0, w1) = (x[0], x[1]);
            let disc = (w1 >> 60) & 0xf;
            let text = match disc {
                0xe => {
                    let count = ((w1 >> 56) & 0xf) as usize;
                    let mut bytes = Vec::with_capacity(count);
                    bytes.extend_from_slice(&w0.to_le_bytes());
                    bytes.extend_from_slice(&(w1 & 0x00ff_ffff_ffff_ffff).to_le_bytes()[..7]);
                    bytes.truncate(count);
                    String::from_utf8_lossy(&bytes).into_owned()
                }
                0xa | 0xb => {
                    // Native/shared storage: isa, refcount,
                    // capacityAndFlags, countAndFlags, bytes.
                    let count_flags = core.read_u64(w0 + 24).unwrap_or(0);
                    let count = (count_flags >> 1) as usize;
                    let start = if disc == 0xb {
                        core.read_u64(w0 + 32).unwrap_or(0) as usize
                    } else {
                        0
                    };
                    let base = w0 + 32 + start as u64;
                    let bytes = core.read_bytes(base, count.min(1 << 20)).unwrap_or_default();
                    eprintln!(
                        "BRTOOBJC disc={disc:#x} storage={w0:#x} count_flags={count_flags:#x} count={count} start={start} text={:?}",
                        String::from_utf8_lossy(&bytes)
                    );
                    String::from_utf8_lossy(&bytes).into_owned()
                }
                0x8 => {
                    let mut state = cell.borrow_mut();
                    state
                        .nsstring_value_of(core, w0)
                        .unwrap_or_default()
                }
                _ => {
                    eprintln!("BRTOOBJC unknown disc={disc:#x} w0={w0:#x} w1={w1:#x}");
                    String::new()
                }
            };
            let addr = cf_make_string(cell, core, &text)?;
            ret(gate, addr);
        }
        f::CFSTRING_CREATE_COPY => {
            if cf_string_bytes(cell, core, x[1]).is_some() {
                let addr = cf_retain_instance(cell, core, x[1]).unwrap_or(0);
                ret(gate, addr);
            } else {
                ret(gate, 0);
            }
        }
        f::CFSTRING_GET_LENGTH => {
            let len = cf_string_bytes(cell, core, x[0])
                .map(|b| b.len() as u64)
                .unwrap_or(0);
            ret(gate, len);
        }
        f::CFSTRING_GET_CSTRING => {
            let mut ok = 0u64;
            if let Some(bytes) = cf_string_bytes(cell, core, x[0]) {
                if (bytes.len() as u64) < x[2] {
                    put_bytes(core, x[1], &bytes);
                    put_bytes(core, x[1] + bytes.len() as u64, &[0]);
                    ok = 1;
                }
            }
            ret(gate, ok);
        }
        f::OBJC_POOL_PUSH => {
            let token = core.pool_push();
            ret(gate, token);
        }
        f::OBJC_POOL_POP => {
            core.pool_pop(x[0]);
            ret(gate, 0);
        }
        f::OBJC_CLAIM_AUTORELEASED | f::OBJC_RETAIN_AUTORELEASED => {
            if x[0] != 0 && cf_retain_instance(cell, core, x[0]).is_none() {
                core.retain(x[0]);
            }
            ret(gate, x[0]);
        }
        f::OBJC_ROOT_AUTORELEASE => {
            if cf_instance_type(cell, x[0]).is_none() {
                core.autorelease(x[0]);
            }
            ret(gate, x[0]);
        }
        f::OBJC_BEGIN_CATCH => ret(gate, x[0]),
        f::OBJC_END_CATCH => ret(gate, 0),
        f::OBJC_EXCEPTION_RETHROW => {
            return Err(BridgeError::InvalidState("objc_exception_rethrow".into()));
        }
        f::OBJC_TERMINATE => {
            return Err(BridgeError::InvalidState("objc_terminate".into()));
        }
        f::BRIDGE_SET_FROM_OBJC
        | f::BRIDGE_ARRAY_FROM_OBJC
        | f::BRIDGE_DICT_FROM_OBJC
        | f::BRIDGE_STRING_FROM_OBJC
        | f::BRIDGE_SET_FROM_OBJC_OPT
        | f::BRIDGE_ARRAY_FROM_OBJC_OPT
        | f::BRIDGE_DICT_FROM_OBJC_OPT
        | f::BRIDGE_STRING_FROM_OBJC_OPT => {
            // Foundation bridging from Objective-C collections
            // and strings, built from guest stdlib cocoa
            // storage constructors so the returned values are
            // real Swift Set/Array/Dictionary/String values.
            let optional = matches!(
                index,
                f::BRIDGE_SET_FROM_OBJC_OPT
                    | f::BRIDGE_ARRAY_FROM_OBJC_OPT
                    | f::BRIDGE_DICT_FROM_OBJC_OPT
                    | f::BRIDGE_STRING_FROM_OBJC_OPT
            );
            let source = x[0];
            eprintln!(
                "BRFROM index={index} source={source:#x} lr={:#x} x1={:#x} x2={:#x}",
                gate.lr, x[1], x[2]
            );
            let export = |name: &str| -> Option<u64> {
                let state = cell.borrow();
                state
                    .libsys
                    .dl_flat
                    .get(name)
                    .copied()
                    .or_else(|| state.libsys.dl_flat.get(&format!("_{name}")).copied())
            };
            if source == 0 {
                if optional {
                    ret(gate, 0);
                    gate.x[1] = 0;
                    gate.x[2] = 1;
                } else {
                    match index {
                        f::BRIDGE_SET_FROM_OBJC => {
                            let empty = export(
                                "_$ss15__RawSetStorageC5emptys07__EmptyB9SingletonCvgZ",
                            )
                            .and_then(|addr| core.call_guest_fn(addr, &[], &[]).ok())
                            .unwrap_or(0);
                            ret(gate, empty);
                        }
                        f::BRIDGE_ARRAY_FROM_OBJC => {
                            let empty = export(
                                "_$ss18_emptyArrayStorages07__EmptybC0Cvg",
                            )
                            .and_then(|addr| core.call_guest_fn(addr, &[], &[]).ok())
                            .unwrap_or(0);
                            ret(gate, empty);
                        }
                        f::BRIDGE_DICT_FROM_OBJC => {
                            let empty = export(
                                "_$ss22__RawDictionaryStorageC5emptys07__EmptyB9SingletonCvgZ",
                            )
                            .and_then(|addr| core.call_guest_fn(addr, &[], &[]).ok())
                            .unwrap_or(0);
                            ret(gate, empty);
                        }
                        _ => {
                            // Empty small string: (0, 0xE000...)
                            // is the valid empty String value;
                            // (0, 0) dereferences null storage
                            // in getSharedUTF8Start.
                            ret(gate, 0);
                            gate.x[1] = 0xE000_0000_0000_0000;
                        }
                    }
                }
            } else {
                match index {
                    f::BRIDGE_SET_FROM_OBJC | f::BRIDGE_SET_FROM_OBJC_OPT => {
                        let cocoa = export("_$ss10__CocoaSetVyAByXlncfC")
                            .and_then(|addr| {
                                core.call_guest_fn(addr, &[source], &[]).ok()
                            })
                            .unwrap_or(0);
                        let set = export("_$sSh6_cocoaShyxGs10__CocoaSetVn_tcfC")
                            .and_then(|addr| {
                                core.call_guest_fn(addr, &[cocoa, x[1], x[2]], &[])
                                    .ok()
                            })
                            .unwrap_or(0);
                        ret(gate, set);
                    }
                    f::BRIDGE_ARRAY_FROM_OBJC | f::BRIDGE_ARRAY_FROM_OBJC_OPT => {
                        // Build a native contiguous buffer:
                        // _bridgeCocoaArray returns bridged
                        // storage pointing at the source object,
                        // and the stdlib contiguous-copy path
                        // then reads elements inline from the
                        // source object's header words. Convert
                        // each element through the witness
                        // table's _unconditionallyBridgeFrom-
                        // ObjectiveC (slot at pwt+40) instead.
                        let (elem_meta, elem_pwt) = (x[1], x[2]);
                        let count = guest_send(core, source, "count", &[]);
                        eprintln!(
                            "BRARRN source={source:#x} class={:?} count={count} elem={:?}",
                            core.object_class_name(source),
                            core.metadata_type_name(elem_meta)
                        );
                        let count = if count > 1_000_000 { 0 } else { count };
                        let (buf, elems) =
                            alloc_native_array(core, cell, count, elem_meta);
                        if buf == 0 {
                            let empty = export(
                                "_$ss18_emptyArrayStorages07__EmptybC0Cvg",
                            )
                            .and_then(|addr| {
                                core.call_guest_fn(addr, &[], &[]).ok()
                            })
                            .unwrap_or(0);
                            ret(gate, empty);
                        } else {
                            let vwt = core.read_u64(elem_meta - 8).unwrap_or(0);
                            let (size, stride) = if vwt != 0 {
                                (
                                    core.read_u64(vwt + 0x40).unwrap_or(8),
                                    core.read_u64(vwt + 0x48).unwrap_or(8).max(1),
                                )
                            } else {
                                (8, 8)
                            };
                            let witness =
                                core.read_u64(elem_pwt + 40).unwrap_or(0);
                            eprintln!(
                                "BRARRW pwt={elem_pwt:#x} words: {:#x} {:#x} {:#x} {:#x} {:#x} {:#x}",
                                core.read_u64(elem_pwt).unwrap_or(0),
                                core.read_u64(elem_pwt + 8).unwrap_or(0),
                                core.read_u64(elem_pwt + 16).unwrap_or(0),
                                core.read_u64(elem_pwt + 24).unwrap_or(0),
                                core.read_u64(elem_pwt + 32).unwrap_or(0),
                                witness
                            );
                            // Any elements convert through
                            // _bridgeAnythingFromObjectiveC; the
                            // Any _ObjectiveCBridgeable witness
                            // table is a placeholder whose slots
                            // are not callable.
                            // _$sypN symbol addr is the word
                            // before the Any metadata (its VWT
                            // slot); callers pass symbol+8.
                            let any_meta = dl_export(cell, "_$sypN").unwrap_or(0);
                            let bridge_anything = if elem_meta == any_meta
                                || elem_meta == any_meta + 8
                            {
                                dl_export(
                                    cell,
                                    "_$ss24_bridgeAnythingFromObjectiveCyypXlF",
                                )
                                .unwrap_or(0)
                            } else {
                                0
                            };
                            for i in 0..count {
                                let slot = elems + i * stride;
                                let obj = guest_send(
                                    core,
                                    source,
                                    "objectAtIndex:",
                                    &[i],
                                );
                                if bridge_anything != 0 {
                                    let _ = core.call_guest_fn_sret(
                                        bridge_anything,
                                        &[obj],
                                        slot,
                                    );
                                } else if elem_meta == any_meta
                                    || elem_meta == any_meta + 8
                                {
                                    // _bridgeAnythingFromObjectiveC
                                    // is not exported by the guest
                                    // Foundation: build the Any
                                    // existential directly (class
                                    // instance + its class
                                    // metadata, retained).
                                    let meta = core
                                        .object_class_name(obj)
                                        .and_then(|n| core.guest_class_addr(&n))
                                        .unwrap_or(0);
                                    if meta != 0 {
                                        // ObjC-ancestry objects carry
                                        // no Swift refcount word at
                                        // +8 (their first ivar lives
                                        // there); retain them through
                                        // the ObjC side table.
                                        if core.has_objc_ancestry(meta) {
                                            core.retain(obj);
                                        } else if let Some(retain) =
                                            dl_export(cell, "_swift_retain")
                                        {
                                            let _ = core.call_guest_fn(
                                                retain,
                                                &[obj],
                                                &[],
                                            );
                                        }
                                        core.write_u64(slot, obj);
                                        core.write_u64(slot + 8, 0);
                                        core.write_u64(slot + 16, 0);
                                        core.write_u64(slot + 24, meta);
                                    }
                                } else if witness != 0 {
                                    if size > 16 {
                                        let _ = core.call_guest_fn_sret(
                                            witness,
                                            &[obj, elem_meta, elem_pwt],
                                            slot,
                                        );
                                    } else if size > 8 {
                                        if let Ok((a, b)) = core.call_guest_fn2(
                                            witness,
                                            &[obj, elem_meta, elem_pwt],
                                            &[],
                                        ) {
                                            core.write_u64(slot, a);
                                            core.write_u64(slot + 8, b);
                                        }
                                    } else {
                                        let a = core
                                            .call_guest_fn(
                                                witness,
                                                &[obj, elem_meta, elem_pwt],
                                                &[],
                                            )
                                            .unwrap_or(0);
                                        core.write_u64(slot, a);
                                    }
                                } else if let Some((module, name)) =
                                    core.metadata_type_name(elem_meta)
                                {
                                    // No real witness (Foundation
                                    // overlay conformance): convert
                                    // stdlib scalars directly.
                                    if module == "Swift" && name == "String" {
                                        let (g0, g1) = export(
                                            "_$ss18_bridgeCocoaStringys01_C4GutsVyXlF",
                                        )
                                        .and_then(|addr| {
                                            core.call_guest_fn2(
                                                addr,
                                                &[obj],
                                                &[],
                                            )
                                            .ok()
                                        })
                                        .unwrap_or((0, 0));
                                        core.write_u64(slot, g0);
                                        core.write_u64(slot + 8, g1);
                                    } else if module == "Swift" {
                                        let v = guest_send(
                                            core,
                                            obj,
                                            "longLongValue",
                                            &[],
                                        );
                                        core.write_u64(slot, v);
                                    }
                                }
                            }
                            ret(gate, buf);
                        }
                    }
                    f::BRIDGE_DICT_FROM_OBJC | f::BRIDGE_DICT_FROM_OBJC_OPT => {
                        let cocoa = export("_$ss17__CocoaDictionaryVyAByXlncfC")
                            .and_then(|addr| {
                                core.call_guest_fn(addr, &[source], &[]).ok()
                            })
                            .unwrap_or(0);
                        let dict =
                            export("_$sSD6_cocoaSDyxq_Gs17__CocoaDictionaryVn_tcfC")
                                .and_then(|addr| {
                                    core.call_guest_fn(
                                        addr,
                                        &[cocoa, x[1], x[2], x[3]],
                                        &[],
                                    )
                                    .ok()
                                })
                                .unwrap_or(0);
                        ret(gate, dict);
                    }
                    _ => {
                        // __SwiftString sources carry the Swift
                        // String storage inline at +8; the cocoa
                        // constructor's copyWithZone: dispatch
                        // cannot reach them (their class pair is
                        // not name-registered), so decode the
                        // storage directly like the stdlib fast
                        // path.
                        let swift_string_words = {
                            let w0 = core.read_u64(source + 8).unwrap_or(0);
                            let w1 = core.read_u64(source + 16).unwrap_or(0);
                            let disc = (w1 >> 60) & 0xf;
                            let class_name = core.object_class_name(source);
                            let looks_swift_string = class_name
                                .as_deref()
                                .is_some_and(|n| n.contains("SwiftString"));
                            eprintln!(
                                "BRFROM-STR source={source:#x} class={class_name:?} words={:#x?} fast={looks_swift_string}",
                                (0..6u64)
                                    .map(|i| core.read_u64(source + i * 8).unwrap_or(0))
                                    .collect::<Vec<_>>()
                            );
                            if looks_swift_string
                                && matches!(disc, 0xe | 0xa | 0xb | 0x8)
                            {
                                Some((w0, w1))
                            } else {
                                None
                            }
                        };
                        // Inline-layout sources (__SwiftString /
                        // CFString instances) decode directly to
                        // a small string when they fit.
                        let inline_small = {
                            let cfinfo = core.read_u64(source + 8).unwrap_or(0);
                            let length = core.read_u64(source + 16).unwrap_or(0) as usize;
                            if (cfinfo >> 32) != 0
                                && (cfinfo & 0xffff) == 0
                                && length <= 15
                            {
                                let bytes = core
                                    .read_bytes(source + 24, length)
                                    .unwrap_or_default();
                                if bytes.len() == length
                                    && std::str::from_utf8(&bytes).is_ok()
                                {
                                    let mut w0 = [0u8; 8];
                                    let mut w1 = [0u8; 8];
                                    let split = length.min(8);
                                    w0[..split].copy_from_slice(&bytes[..split]);
                                    if length > 8 {
                                        w1[..length - 8]
                                            .copy_from_slice(&bytes[8..]);
                                    }
                                    let g1 = u64::from_le_bytes(w1)
                                        | ((length as u64) << 56)
                                        | 0xe000_0000_0000_0000;
                                    Some((u64::from_le_bytes(w0), g1))
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        };
                        let (g0, g1) = match inline_small.or(swift_string_words) {
                            Some((w0, w1)) => {
                                if matches!((w1 >> 60) & 0xf, 0xa | 0xb) {
                                    if let Some(retain) =
                                        export("_swift_retain")
                                    {
                                        let _ = core
                                            .call_guest_fn(retain, &[w0], &[]);
                                    }
                                }
                                (w0, w1)
                            }
                            None => export("_$ss18_bridgeCocoaStringys01_C4GutsVyXlF")
                                .and_then(|addr| {
                                    core.call_guest_fn2(addr, &[source], &[]).ok()
                                })
                                .unwrap_or((0, 0)),
                        };
                        ret(gate, g0);
                        gate.x[1] = g1;
                        if optional {
                            gate.x[2] = 0;
                        }
                    }
                }
            }
        }
        f::SWIFT_CAST_OBJC_CLASS => {
            // Name-based ObjC class cast: the guest runtime's
            // pointer walk fails when the object's isa is an
            // HLE class struct but the target class pointer
            // came from a stub dylib's class struct (same
            // class, different struct address). Resolve both
            // sides to class names and walk the superclass
            // chain by name.
            let object = x[0];
            let target = x[1];
            let mut result = 0u64;
            if object != 0 && target != 0 {
                let target_name = core
                    .class_name(target)
                    .map(|s| s.to_string())
                    .or_else(|| core.name_from_class_struct(target).ok());
                let object_class = core
                    .lookup_object(object)
                    .map(|(class, _)| class)
                    .or_else(|| match core.resolve_receiver(object) {
                        Ok(objc_runtime::direct::ResolvedReceiver::GuestObject {
                            class, ..
                        }) => Some(class),
                        Ok(objc_runtime::direct::ResolvedReceiver::Object {
                            class, ..
                        }) => Some(class),
                        _ => None,
                    })
                    .or_else(|| {
                        let isa = core.read_u64(object).unwrap_or(0) & !0x7;
                        if isa == 0 {
                            None
                        } else {
                            core.class_name(isa)
                                .map(|s| s.to_string())
                                .or_else(|| core.name_from_class_struct(isa).ok())
                        }
                    });
                if let (Some(target_name), Some(mut class)) = (target_name, object_class) {
                    for _ in 0..64 {
                        if class == target_name {
                            result = object;
                            break;
                        }
                        let next = core
                            .superclass_name(&class)
                            .map(|s| s.to_string())
                            .or_else(|| {
                                core.guest_class(&class)
                                    .and_then(|g| g.superclass_name.clone())
                            });
                        match next {
                            Some(parent) => class = parent,
                            None => break,
                        }
                    }
                }
            }
            if std::env::var_os("IOS_RUNTIME_TRACE").is_some() {
                eprintln!(
                    "trace: dynamicCastObjCClass object={object:#x} target={target:#x} result={result:#x}"
                );
            }
            ret(gate, result);
        }
        f::PTHREAD_MAIN_THREAD_NP => ret(gate, 1),
        f::KDEBUG_IS_ENABLED => ret(gate, 0),
        f::KDEBUG_TRACE => ret(gate, 0),
        f::TLV_GET_ADDR => {
            let addr = core.tlv_get_addr(x[0]);
            ret(gate, addr);
        }
        f::ALLOCATE_UNINITIALIZED_ARRAY => {
            // _allocateUninitializedArray(count, elementType)
            // -> (buffer, elementsPtr). Bulk-trapping this
            // returned a null buffer and every contiguous
            // copy wrote through it.
            eprintln!("ALLOCARR-ENTER count={} meta={:#x}", x[0], x[1]);
            let (buf, ptr) = alloc_native_array(core, cell, x[0], x[1]);
            eprintln!(
                "ALLOCARR count={} meta={:#x} buf={buf:#x}",
                x[0], x[1]
            );
            if buf == 0 {
                let empty = dl_export(
                    cell,
                    "_$ss18_emptyArrayStorages07__EmptybC0Cvg",
                )
                .and_then(|addr| core.call_guest_fn(addr, &[], &[]).ok())
                .unwrap_or(0);
                ret(gate, empty);
                gate.x[1] = empty + 32;
            } else {
                ret(gate, buf);
                gate.x[1] = ptr;
            }
        }
        f::SWIFT_IS_ESCAPING_CLOSURE => {
            // Debug-only escaping check; closures here are
            // called in place, never stored past the call.
            ret(gate, 0);
        }
        f::SWIFT_ONCE => {
            // swift_once(token, initFunction, context): token
            // 0 = not run, -1 = complete. The init function
            // receives the context pointer in x0; lazy global
            // initializers store through it.
            let token = core.read_u64(x[0]).unwrap_or(0);
            if token == 0 {
                core.call_guest_fn(x[1], &[x[2]], &[])?;
                core.write_u64(x[0], u64::MAX);
            }
            ret(gate, 0);
        }
        f::INIT_STRUCT_METADATA | f::GET_GENERIC_METADATA | f::CHECK_METADATA_STATE => {
            // Logging forwarders for the Swift metadata
            // completion hunt: resolve the real libswiftCore
            // entry, log descriptor + witness size before and
            // after, then forward.
            let (sym, nargs): (&str, usize) = match index {
                f::INIT_STRUCT_METADATA => ("_swift_initStructMetadata", 5),
                f::GET_GENERIC_METADATA => ("_swift_getGenericMetadata", 2),
                _ => ("_swift_checkMetadataState", 2),
            };
            let real = {
                let state = cell.borrow();
                state.libsys.dl_flat.get(sym).copied().unwrap_or(0)
            };
            let meta_of = |core: &BridgeCore, m: u64| -> (u64, u64, String) {
                if m == 0 {
                    return (0, 0, String::new());
                }
                let wit = core.read_u64(m.wrapping_sub(8)).unwrap_or(0);
                let (size, flags) = if wit != 0 {
                    (
                        core.read_u64(wit + 0x40).unwrap_or(0),
                        core.read_u64(wit + 0x50).unwrap_or(0),
                    )
                } else {
                    (0, 0)
                };
                let desc = core.read_u64(m + 8).unwrap_or(0);
                let mut name = String::new();
                if desc != 0 {
                    if let Ok(rel) = core.read_u64(desc + 8) {
                        let rel32 = (rel & 0xffff_ffff) as u32 as i32 as i64;
                        let name_addr = (desc + 8).wrapping_add(rel32 as u64);
                        if let Ok(bytes) = core.read_bytes(name_addr, 48) {
                            let end = bytes.iter().position(|b| *b == 0).unwrap_or(0);
                            if end > 0 && bytes[..end].iter().all(|b| (0x20..0x7f).contains(b)) {
                                name = String::from_utf8_lossy(&bytes[..end]).into_owned();
                            }
                        }
                    }
                }
                (size, flags, name)
            };
            let trace = std::env::var_os("IOS_RUNTIME_META_TRACE").is_some();
            if real == 0 {
                ret(gate, 0);
                return Ok(());
            }
            let args: Vec<u64> = x[..nargs].to_vec();
            let watch_meta = if index == f::GET_GENERIC_METADATA { 0 } else { x[0] };
            let (pre_size, pre_flags, pre_name) = meta_of(core, watch_meta);
            let result = core.call_guest_fn(real, &args, &[])?;
            let post_meta = if index == f::GET_GENERIC_METADATA { result } else { watch_meta };
            let (post_size, post_flags, post_name) = meta_of(core, post_meta);
            if trace
                || pre_size != post_size
                || post_name.contains("DynamicView")
                || post_name.contains("Time")
            {
                eprintln!(
                    "metatrace: {} meta={:#x} name={} size {:#x}->{:#x} flags {:#x}->{:#x} lr={:#x}",
                    sym, post_meta, post_name, pre_size, post_size, pre_flags, post_flags, gate.lr
                );
            }
            ret(gate, result);
        }
        f::SWIFT_OS_LOG => {
            // Swift os_log/os_signpost entry points: the
            // guest libswiftosStub implementation walks the
            // CVarArg existentials through witness tables
            // that are bulk placeholders for Foundation
            // conformances (String: CVarArg), calling a null
            // _cVarArgEncoding witness. Logging has no
            // observable effect on the app; drop it here
            // instead of running the stub closure.
            if std::env::var_os("IOS_RUNTIME_TRACE").is_some() {
                let mut parts = Vec::new();
                for i in 0..7 {
                    let text = decode_swift_string(core, x[i], x[i + 1]);
                    if text.len() > 2 && text.chars().all(|c| !c.is_control() || c == '\n') {
                        parts.push(format!("x{i}={text:?}"));
                    }
                }
                eprintln!("swift_os_log lr={:#x} {}", gate.lr, parts.join(" "));
            }
            ret(gate, 0);
        }
        f::DEMANGLE_SYMBOLIC_NAME_REF => {
            // makeSymbolicMangledNameStringRef(const char *)
            // -> StringRef {ptr, len} in x0/x1. The scan skips
            // symbolic references embedded in the name: a byte
            // below 0x18 carries a 4-byte relative offset, a
            // byte in 0x18..=0x1f an 8-byte one; the name ends
            // at the first NUL outside a reference. Mirrors
            // libswiftCore's __runtime implementation.
            let ptr = x[0];
            if ptr == 0 {
                gate.x[1] = 0;
                ret(gate, 0);
            } else {
                let mut p = ptr;
                loop {
                    let byte = core.read_bytes(p, 1).map(|b| b[0]).unwrap_or(0);
                    if byte == 0 {
                        break;
                    }
                    let extra: u64 = if byte < 0x18 {
                        4
                    } else if byte & 0xf8 == 0x18 {
                        8
                    } else {
                        0
                    };
                    p += extra + 1;
                }
                gate.x[1] = p - ptr;
                ret(gate, ptr);
            }
        }
        _ => ret(gate, 0),
    }
    Ok(())
}

fn sscanf_into(core: &mut BridgeCore, input: &str, format: &str, va: &mut VaCursor) -> i64 {
    let input_bytes = input.as_bytes();
    let mut pos = 0usize;
    let mut assigned = 0i64;
    let mut chars = format.chars().peekable();
    let skip_ws = |pos: &mut usize| {
        while *pos < input_bytes.len() && (input_bytes[*pos] as char).is_whitespace() {
            *pos += 1;
        }
    };
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            skip_ws(&mut pos);
            continue;
        }
        if c != '%' {
            if pos < input_bytes.len() && input_bytes[pos] as char == c {
                pos += 1;
            } else {
                break;
            }
            continue;
        }
        let mut suppress = false;
        if chars.peek() == Some(&'*') {
            suppress = true;
            chars.next();
        }
        let mut width: usize = usize::MAX;
        let mut width_text = String::new();
        while let Some(&d) = chars.peek() {
            if d.is_ascii_digit() {
                width_text.push(d);
                chars.next();
            } else {
                break;
            }
        }
        if !width_text.is_empty() {
            width = width_text.parse().unwrap_or(usize::MAX);
        }
        let mut long = 0u32;
        while let Some(&l) = chars.peek() {
            if l == 'l' || l == 'h' {
                if l == 'l' {
                    long += 1;
                }
                chars.next();
            } else {
                break;
            }
        }
        let conv = match chars.next() {
            Some(c) => c,
            None => break,
        };
        match conv {
            '%' => {
                if pos < input_bytes.len() && input_bytes[pos] == b'%' {
                    pos += 1;
                } else {
                    break;
                }
            }
            'n' => {
                let addr = va.next_u64(core);
                if addr != 0 {
                    put_bytes(core, addr, &(pos as i32).to_le_bytes());
                }
            }
            'c' => {
                let n = if width == usize::MAX { 1 } else { width };
                if pos >= input_bytes.len() {
                    break;
                }
                let take = n.min(input_bytes.len() - pos);
                if !suppress {
                    let addr = va.next_u64(core);
                    put_bytes(core, addr, &input_bytes[pos..pos + take]);
                    assigned += 1;
                }
                pos += take;
            }
            's' => {
                skip_ws(&mut pos);
                let start = pos;
                while pos < input_bytes.len()
                    && !(input_bytes[pos] as char).is_whitespace()
                    && pos - start < width
                {
                    pos += 1;
                }
                if pos == start {
                    break;
                }
                if !suppress {
                    let addr = va.next_u64(core);
                    let text = String::from_utf8_lossy(&input_bytes[start..pos]).to_string();
                    write_cstr(core, addr, &text, text.len() + 1);
                    assigned += 1;
                }
            }
            'd' | 'i' | 'u' | 'x' | 'X' | 'o' => {
                skip_ws(&mut pos);
                let slice = &input[pos.min(input.len())..];
                let base = match conv {
                    'x' | 'X' => 16,
                    'o' => 8,
                    'i' => 0,
                    _ => 10,
                };
                let (value, consumed, any) = parse_int_prefix(slice, base);
                if !any {
                    break;
                }
                pos += consumed.min(width);
                if !suppress {
                    let addr = va.next_u64(core);
                    if long >= 2 {
                        put_bytes(core, addr, &(value as i64).to_le_bytes());
                    } else if long == 1 {
                        put_bytes(core, addr, &(value as i64).to_le_bytes());
                    } else {
                        put_bytes(core, addr, &(value as i32).to_le_bytes());
                    }
                    assigned += 1;
                }
            }
            'f' | 'e' | 'E' | 'g' | 'G' | 'a' => {
                skip_ws(&mut pos);
                let slice = &input[pos.min(input.len())..];
                let (value, consumed) = parse_float_prefix(slice);
                if consumed == 0 {
                    break;
                }
                pos += consumed;
                if !suppress {
                    let addr = va.next_u64(core);
                    if long >= 1 {
                        put_bytes(core, addr, &value.to_le_bytes());
                    } else {
                        put_bytes(core, addr, &(value as f32).to_le_bytes());
                    }
                    assigned += 1;
                }
            }
            'p' => {
                skip_ws(&mut pos);
                let slice = &input[pos.min(input.len())..];
                let (value, consumed, any) = parse_int_prefix(slice, 0);
                if !any {
                    break;
                }
                pos += consumed;
                if !suppress {
                    let addr = va.next_u64(core);
                    core.write_u64(addr, value as u64);
                    assigned += 1;
                }
            }
            _ => break,
        }
    }
    if assigned == 0 && pos == 0 {
        -1
    } else {
        assigned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipe2_dup3_indices_clear_of_bridges_and_math() {
        // call_c_fn checks the bridge gates before the
        // libSystem range, and call_libsys_fn checks the
        // math range before its match: a libsys index on
        // either would dispatch to the wrong handler.
        for index in [libsys_fn::PIPE2, libsys_fn::DUP3] {
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "index {index} inside the libSystem range"
            );
            assert!(
                !(libsys_fn::MATH_BASE..libsys_fn::MATH_BASE + 160).contains(&index),
                "index {index} outside the math kinds"
            );
            for bridge in [
                crate::guest_xpc::XPC_BRIDGE,
                crate::guest_nib::NIB_BRIDGE,
                crate::guest_media::MEDIA_BRIDGE,
                crate::guest_metal::METAL_BRIDGE,
                crate::guest_uikit::guest_fn::GESTURE_BRIDGE,
            ] {
                assert_ne!(index, bridge, "index {index} is a bridge gate");
            }
        }
        assert_eq!(libsys_fn_for_symbol("_pipe2"), Some(libsys_fn::PIPE2));
        assert_eq!(libsys_fn_for_symbol("_dup3"), Some(libsys_fn::DUP3));
    }

    #[test]
    fn wall_clock_setters_resolve_inside_dispatch_range() {
        // call_c_fn routes FIRST..=LAST to call_libsys_fn:
        // the round 83 setters (and strtok just below them)
        // must sit inside that range or they never dispatch.
        for (symbol, index) in [
            ("_settimeofday", libsys_fn::SETTIMEOFDAY),
            ("_clock_settime", libsys_fn::CLOCK_SETTIME),
            ("_adjtime", libsys_fn::ADJTIME),
            ("_strtok", libsys_fn::STRTOK),
            ("_strtok_r", libsys_fn::STRTOK_R),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "index {index} inside the libSystem range"
            );
        }
        // A fresh session starts automatic with no offset.
        let state = LibSysState::new();
        assert!(state.wall_clock.is_automatic());
        assert_eq!(state.wall_clock.offset_ns(), 0);
    }

    #[test]
    fn cache_maintenance_dispatch_reaches_core() {
        // Symbol routing and index reachability: both calls
        // sit inside FIRST..=LAST, which call_c_fn checks
        // before dispatching here (the strtok family at
        // 1054-1055 was unreachable while LAST stayed 1053).
        for (symbol, index) in [
            ("_sys_icache_invalidate", libsys_fn::SYS_ICACHE_INVALIDATE),
            ("_sys_dcache_flush", libsys_fn::SYS_DCACHE_FLUSH),
            ("_strtok", libsys_fn::STRTOK),
            ("_strtok_r", libsys_fn::STRTOK_R),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "{symbol} index {index} inside the libSystem range"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let mut call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
        };

        // A mapped guest range is served; null, zero-length,
        // and unmapped ranges refuse. All return void.
        let buf = core.data_alloc(256, 8);
        call(
            &mut core,
            libsys_fn::SYS_ICACHE_INVALIDATE,
            [buf, 128, 0, 0, 0, 0, 0, 0, 0],
        );
        call(
            &mut core,
            libsys_fn::SYS_DCACHE_FLUSH,
            [buf, 128, 0, 0, 0, 0, 0, 0, 0],
        );
        assert_eq!(core.cache_maintenance_count, 2);
        assert_eq!(core.cache_refusal_count, 0);
        call(
            &mut core,
            libsys_fn::SYS_ICACHE_INVALIDATE,
            [0, 128, 0, 0, 0, 0, 0, 0, 0],
        );
        call(
            &mut core,
            libsys_fn::SYS_ICACHE_INVALIDATE,
            [buf, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        call(
            &mut core,
            libsys_fn::SYS_DCACHE_FLUSH,
            [0xdead_0000, 128, 0, 0, 0, 0, 0, 0, 0],
        );
        assert_eq!(core.cache_maintenance_count, 2);
        assert_eq!(core.cache_refusal_count, 3);
    }

    #[test]
    fn mmap_mprotect_munmap_real_mapping_lifecycle() {
        use guest_memory::rx_ranges::rx_range_contains;
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let mut call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> u64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0]
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        const PROT_NONE: u64 = 0;
        const PROT_READ: u64 = 1;
        const PROT_WRITE: u64 = 2;
        const PROT_EXEC: u64 = 4;
        const MAP_PRIVATE: u64 = 0x0002;
        const MAP_ANON: u64 = 0x1000;

        // Whole-mapping lifecycle: RW -> RX -> RW -> munmap,
        // RX table and core spans following each step.
        let addr = call(
            &mut core,
            libsys_fn::MMAP,
            [0, 8192, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, u64::MAX, 0, 0, 0, 0],
        );
        assert_ne!(addr, u64::MAX, "mmap RW succeeds");
        assert_eq!(addr % 4096, 0, "page aligned");
        assert!(!rx_range_contains(addr as usize), "RW is not guest RX");
        core.write_bytes(addr, &[0x2a; 16]).unwrap();
        assert_eq!(core.read_bytes(addr, 4).unwrap(), vec![0x2a; 4]);

        let rc = call(
            &mut core,
            libsys_fn::MPROTECT,
            [addr, 8192, PROT_READ | PROT_EXEC, 0, 0, 0, 0, 0, 0],
        );
        assert_eq!(rc, 0, "mprotect RX succeeds");
        assert!(rx_range_contains(addr as usize), "RX registered");
        assert!(rx_range_contains(addr as usize + 8191));
        assert!(
            core.write_bytes(addr, &[0]).is_err(),
            "host write refuses RX span instead of faulting"
        );
        assert_eq!(core.read_bytes(addr, 4).unwrap(), vec![0x2a; 4]);

        let rc = call(
            &mut core,
            libsys_fn::MPROTECT,
            [addr, 8192, PROT_READ | PROT_WRITE, 0, 0, 0, 0, 0, 0],
        );
        assert_eq!(rc, 0);
        assert!(!rx_range_contains(addr as usize), "protect away forgets");
        core.write_bytes(addr, &[0x11]).unwrap();

        let rc = call(&mut core, libsys_fn::MSYNC, [addr, 8192, 0x10, 0, 0, 0, 0, 0, 0]);
        assert_eq!(rc, 0, "msync on live mapping succeeds");
        let rc = call(&mut core, libsys_fn::MUNMAP, [addr, 8192, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(rc, 0, "munmap succeeds");
        assert!(!rx_range_contains(addr as usize));
        assert!(core.read_bytes(addr, 4).is_err(), "resolver forgot unmapped span");
        let rc = call(
            &mut core,
            libsys_fn::MPROTECT,
            [addr, 8192, PROT_READ, 0, 0, 0, 0, 0, 0],
        );
        assert_eq!(rc, u64::MAX, "mprotect after munmap fails, not a no-op");
        assert_eq!(errno(&cell, &mut core), ENOMEM);

        // JIT pattern: PROT_NONE reservation, subrange RW,
        // subrange RX registers exactly that subrange.
        let base = call(
            &mut core,
            libsys_fn::MMAP,
            [0, 49152, PROT_NONE, MAP_PRIVATE | MAP_ANON, u64::MAX, 0, 0, 0, 0],
        );
        assert_ne!(base, u64::MAX, "PROT_NONE reservation succeeds");
        assert!(core.read_bytes(base, 4).is_err(), "PROT_NONE not resolver-readable");
        let mid = base + 16384;
        let rc = call(
            &mut core,
            libsys_fn::MPROTECT,
            [mid, 16384, PROT_READ | PROT_WRITE, 0, 0, 0, 0, 0, 0],
        );
        assert_eq!(rc, 0);
        core.write_bytes(mid, &[0xc0, 0x03, 0x5f, 0xd6]).unwrap();
        assert!(!rx_range_contains(mid as usize));
        let rc = call(
            &mut core,
            libsys_fn::MPROTECT,
            [mid, 16384, PROT_READ | PROT_EXEC, 0, 0, 0, 0, 0, 0],
        );
        assert_eq!(rc, 0);
        assert!(rx_range_contains(mid as usize), "exec subrange registered");
        assert!(!rx_range_contains(base as usize), "reservation head not covered");
        assert!(!rx_range_contains(mid as usize + 16384), "tail not covered");
        let rc = call(
            &mut core,
            libsys_fn::MPROTECT,
            [mid, 16384, PROT_NONE, 0, 0, 0, 0, 0, 0],
        );
        assert_eq!(rc, 0);
        assert!(!rx_range_contains(mid as usize), "subrange protect away forgets");
        let rc = call(&mut core, libsys_fn::MUNMAP, [base, 49152, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(rc, 0);

        // Failure paths carry errno, never silent success.
        let bad = call(
            &mut core,
            libsys_fn::MMAP,
            [0, 0, PROT_READ, MAP_PRIVATE | MAP_ANON, u64::MAX, 0, 0, 0, 0],
        );
        assert_eq!(bad, u64::MAX);
        assert_eq!(errno(&cell, &mut core), EINVAL, "len 0");
        let bad = call(
            &mut core,
            libsys_fn::MMAP,
            [
                0,
                4096,
                PROT_READ | PROT_WRITE | PROT_EXEC,
                MAP_PRIVATE | MAP_ANON,
                u64::MAX,
                0,
                0,
                0,
                0,
            ],
        );
        assert_eq!(bad, u64::MAX);
        assert_eq!(errno(&cell, &mut core), EACCES, "W+X refused");
        let bad = call(
            &mut core,
            libsys_fn::MMAP,
            [0x10000, 4096, PROT_READ, MAP_PRIVATE | MAP_ANON | 0x10, u64::MAX, 0, 0, 0, 0],
        );
        assert_eq!(bad, u64::MAX);
        assert_eq!(errno(&cell, &mut core), EINVAL, "MAP_FIXED refused");
        let bad = call(
            &mut core,
            libsys_fn::MMAP,
            [0, 4096, PROT_READ, MAP_PRIVATE, 4242, 0, 0, 0, 0],
        );
        assert_eq!(bad, u64::MAX);
        assert_eq!(errno(&cell, &mut core), EBADF, "file mmap on unknown fd");

        let live = call(
            &mut core,
            libsys_fn::MMAP,
            [0, 16384, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, u64::MAX, 0, 0, 0, 0],
        );
        assert_ne!(live, u64::MAX);
        let rc = call(
            &mut core,
            libsys_fn::MPROTECT,
            [live + 1, 4096, PROT_READ, 0, 0, 0, 0, 0, 0],
        );
        assert_eq!(rc, u64::MAX);
        assert_eq!(errno(&cell, &mut core), EINVAL, "unaligned mprotect");
        let rc = call(
            &mut core,
            libsys_fn::MPROTECT,
            [live, 16384, PROT_WRITE | PROT_EXEC, 0, 0, 0, 0, 0, 0],
        );
        assert_eq!(rc, u64::MAX);
        assert_eq!(errno(&cell, &mut core), EACCES, "W+X mprotect refused");
        core.write_bytes(live, &[0x77]).unwrap();
        let rc = call(&mut core, libsys_fn::MUNMAP, [live, 4096, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(rc, u64::MAX, "partial munmap refused, not faked");
        assert_eq!(errno(&cell, &mut core), EINVAL);
        assert_eq!(core.read_bytes(live, 1).unwrap(), vec![0x77], "mapping still live");
        let rc = call(&mut core, libsys_fn::MSYNC, [0xdead_0000, 4096, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(rc, u64::MAX);
        assert_eq!(errno(&cell, &mut core), ENOMEM, "msync unmapped");
        let rc = call(&mut core, libsys_fn::MUNMAP, [live, 16384, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(rc, 0);

        // File-backed snapshot honours prot.
        let path = std::env::temp_dir().join(format!(
            "ios-runtime-hle-mmap-test-{}",
            std::process::id()
        ));
        std::fs::write(&path, b"guest-file-bytes").unwrap();
        let file = std::fs::File::open(&path).unwrap();
        cell.borrow_mut().libsys.fds.insert(4243, Fd::File(file));
        let faddr = call(
            &mut core,
            libsys_fn::MMAP,
            [0, 4096, PROT_READ, MAP_PRIVATE, 4243, 0, 0, 0, 0],
        );
        assert_ne!(faddr, u64::MAX, "file mmap succeeds");
        assert_eq!(
            core.read_bytes(faddr, 16).unwrap(),
            b"guest-file-bytes".to_vec()
        );
        assert!(core.write_bytes(faddr, &[0]).is_err(), "read-only file mapping");
        let rc = call(&mut core, libsys_fn::MUNMAP, [faddr, 4096, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(rc, 0);
        let _ = std::fs::remove_file(&path);
    }

    fn write_cstr(core: &mut BridgeCore, text: &str) -> u64 {
        let addr = core.data_alloc(text.len() + 1, 1);
        core.write_bytes(addr, text.as_bytes()).unwrap();
        core.write_bytes(addr + text.len() as u64, &[0]).unwrap();
        addr
    }

    fn make_typeinfo(core: &mut BridgeCore, vptr: u64, name: &str, base: u64) -> u64 {
        let ti = core.data_alloc(24, 8);
        core.write_u64(ti, vptr);
        let n = write_cstr(core, name);
        core.write_u64(ti + 8, n);
        core.write_u64(ti + 16, base);
        ti
    }

    fn make_vmi_typeinfo(
        core: &mut BridgeCore,
        vptr: u64,
        name: &str,
        bases: &[(u64, i64)],
    ) -> u64 {
        let ti = core.data_alloc(24 + bases.len() * 16, 8);
        core.write_u64(ti, vptr);
        let n = write_cstr(core, name);
        core.write_u64(ti + 8, n);
        core.write_u64(ti + 16, (bases.len() as u64) << 32);
        for (i, (base, of)) in bases.iter().enumerate() {
            let e = ti + 24 + (i as u64) * 16;
            core.write_u64(e, *base);
            core.write_u64(e + 8, *of as u64);
        }
        ti
    }

    fn make_vtable(core: &mut BridgeCore, rtti: u64, offset_to_top: i64) -> u64 {
        let base = core.data_alloc(64, 8);
        core.write_u64(base, offset_to_top as u64);
        core.write_u64(base + 8, rtti);
        base + 16
    }

    fn make_object(core: &mut BridgeCore, vptr: u64) -> u64 {
        let obj = core.data_alloc(64, 8);
        core.write_u64(obj, vptr);
        obj
    }

    /// The guest synchronization fast stubs in
    /// objc-runtime test the guest control word before
    /// trapping. Their index table and done values must
    /// match these handlers exactly; this test pins both.
    /// Done-state calls use a null initializer: the done
    /// path must return without entering guest code.
    #[test]
    fn once_fastpath_encodings_match_host_handlers() {
        use objc_runtime::direct::once_fastpath as fp;
        assert_eq!(libsys_fn::CXA_GUARD_ACQUIRE as u64, fp::CXA_GUARD_ACQUIRE);
        assert_eq!(libsys_fn::PTHREAD_ONCE as u64, fp::PTHREAD_ONCE);
        assert_eq!(libsys_fn::DISPATCH_ONCE_F as u64, fp::DISPATCH_ONCE_F);
        assert_eq!(libsys_fn::CXX_CALL_ONCE as u64, fp::CXX_CALL_ONCE);
        assert_eq!(libsys_fn::SWIFT_ONCE as u64, fp::SWIFT_ONCE);

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let mut call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            let result = call_libsys_fn(&cell, core, index, &mut gate);
            (result, gate.x[0])
        };

        // Guard: byte 0 -> acquire returns 1 and sets the
        // byte; byte nonzero -> returns 0. Abort clears,
        // release sets. The fast stub tests byte != 0.
        let guard = core.data_alloc(8, 8);
        let (r, ret) = call(&mut core, libsys_fn::CXA_GUARD_ACQUIRE, [guard, 0, 0, 0, 0, 0, 0, 0, 0]);
        r.unwrap();
        assert_eq!(ret, 1);
        assert_eq!(core.read_bytes(guard, 1).unwrap(), vec![1u8]);
        let (r, ret) = call(&mut core, libsys_fn::CXA_GUARD_ACQUIRE, [guard, 0, 0, 0, 0, 0, 0, 0, 0]);
        r.unwrap();
        assert_eq!(ret, 0, "nonzero guard byte is the done state");
        let (r, _) = call(&mut core, libsys_fn::CXA_GUARD_ABORT, [guard, 0, 0, 0, 0, 0, 0, 0, 0]);
        r.unwrap();
        assert_eq!(core.read_bytes(guard, 1).unwrap(), vec![0u8]);
        let (r, ret) = call(&mut core, libsys_fn::CXA_GUARD_ACQUIRE, [guard, 0, 0, 0, 0, 0, 0, 0, 0]);
        r.unwrap();
        assert_eq!(ret, 1, "post-abort acquire re-enters initialization");
        let (r, _) = call(&mut core, libsys_fn::CXA_GUARD_RELEASE, [guard, 0, 0, 0, 0, 0, 0, 0, 0]);
        r.unwrap();
        assert_eq!(core.read_bytes(guard, 1).unwrap(), vec![1u8]);

        // pthread_once: the host sets and the guest word 1
        // mark completion. The first call tries to enter
        // the (null) initializer and fails, but the handler
        // still records done and writes 1, the value the
        // fast stub tests; the second call returns cleanly.
        let pred = core.data_alloc(16, 8);
        let _ = call(&mut core, libsys_fn::PTHREAD_ONCE, [pred, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(core.read_u64(pred).unwrap(), 1, "host writes 1 when done");
        let (r, ret) = call(&mut core, libsys_fn::PTHREAD_ONCE, [pred, 0, 0, 0, 0, 0, 0, 0, 0]);
        r.unwrap();
        assert_eq!(ret, 0);

        // dispatch_once_f: done word is -1.
        let dispatch_pred = core.data_alloc(8, 8);
        core.write_u64(dispatch_pred, u64::MAX);
        let (r, ret) = call(
            &mut core,
            libsys_fn::DISPATCH_ONCE_F,
            [dispatch_pred, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        r.unwrap();
        assert_eq!(ret, 0, "predicate -1 returns without running the fn");
        core.write_u64(dispatch_pred, 0);
        let (r, _) = call(
            &mut core,
            libsys_fn::DISPATCH_ONCE_F,
            [dispatch_pred, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        assert!(r.is_err(), "predicate 0 takes the initializer path");

        // __call_once: done flag is nonzero (host writes 1).
        let flag = core.data_alloc(8, 8);
        core.write_u64(flag, 1);
        let (r, ret) = call(&mut core, libsys_fn::CXX_CALL_ONCE, [flag, 0, 0, 0, 0, 0, 0, 0, 0]);
        r.unwrap();
        assert_eq!(ret, 0);
        core.write_u64(flag, 0);
        let (r, _) = call(&mut core, libsys_fn::CXX_CALL_ONCE, [flag, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(r.is_err(), "flag 0 takes the initializer path");

        // swift_once: done token is -1; token 0 runs the fn.
        let token = core.data_alloc(8, 8);
        core.write_u64(token, u64::MAX);
        let (r, ret) = call(&mut core, libsys_fn::SWIFT_ONCE, [token, 0, 0, 0, 0, 0, 0, 0, 0]);
        r.unwrap();
        assert_eq!(ret, 0, "token -1 returns without running the fn");
        core.write_u64(token, 0);
        let (r, _) = call(&mut core, libsys_fn::SWIFT_ONCE, [token, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(r.is_err(), "token 0 takes the initializer path");
    }

    #[test]
    fn mach_timebase_is_24mhz() {
        let clock = MachClock::new();
        assert_eq!(clock.timebase(), (125, 3));
        // 125/3 ns per tick at 24 MHz is exactly 1 s.
        assert_eq!(mach_ns_from_ticks(MACH_TICKS_PER_SECOND), 1_000_000_000);
        assert_eq!(mach_ticks_from_ns(1_000_000_000), MACH_TICKS_PER_SECOND);
        // The pre-slice 1/1 timebase misconverts the
        // hardcoded 24 MHz constant by 41.67x; one second
        // of ticks must read as one second both ways.
        let ticks = mach_ticks_from_ns(1_000_000_000);
        assert_eq!(ticks as f64 / 24_000_000.0, 1.0);
        assert_eq!(mach_ns_from_ticks(ticks) as f64 / 1e9, 1.0);
    }

    #[test]
    fn mach_clock_virtual_advance_moves_ticks_at_24mhz() {
        let clock = MachClock::new();
        let before = clock.ticks();
        clock.advance_virtual_ns(250_000_000);
        let after = clock.ticks();
        let delta = after - before;
        // 250 ms at 24 MHz is 6,000,000 ticks; the real
        // elapsed between the two reads only adds.
        assert!(delta >= 6_000_000, "delta {delta}");
        assert!(delta <= 6_000_000 + 240_000, "delta {delta}");
    }

    #[test]
    fn mach_clock_is_monotonic_and_guarded() {
        let clock = MachClock::new();
        let mut last = clock.ticks();
        for _ in 0..10_000 {
            let now = clock.ticks();
            assert!(now >= last, "ticks went backwards {last} -> {now}");
            last = now;
        }
        // Guard: a raw reading below the last handed-out
        // value never surfaces.
        clock.last_ns.set(u64::MAX / 2);
        assert!(clock.elapsed_ns() >= u64::MAX / 2);
    }

    #[test]
    fn mach_clock_media_and_monotonic_agree() {
        let clock = MachClock::new();
        clock.advance_virtual_ns(1_500_000_000);
        let media = clock.media_time_secs();
        let (sec, nsec) = clock.monotonic_timespec();
        let mono = sec as f64 + nsec as f64 / 1e9;
        // Same elapsed source: agreement to one tick
        // (41.67 ns) plus the gap between the two calls.
        assert!((media - mono).abs() < 0.01, "media {media} mono {mono}");
        // Tick truncation can land media exactly on the
        // 1.5 s advance.
        assert!(media >= 1.5, "media {media}");
    }

    fn write_raw(core: &mut BridgeCore, bytes: &[u8]) -> u64 {
        let addr = core.data_alloc(bytes.len().max(1), 1);
        core.write_bytes(addr, bytes).unwrap();
        addr
    }

    #[test]
    fn guest_strcmp_unsigned_prefix_and_empty() {
        let mut core = BridgeCore::new().unwrap();
        let hi = write_raw(&mut core, &[0xff, 0]);
        let lo = write_raw(&mut core, &[0x01, 0]);
        // Unsigned: 0xff sorts after 0x01 (signed char
        // compare would invert this).
        assert_eq!(guest_strcmp(&core, hi, lo, usize::MAX, false), 0xfe);
        assert_eq!(guest_strcmp(&core, lo, hi, usize::MAX, false), -0xfe);
        let ab = write_raw(&mut core, b"ab\0");
        let abc = write_raw(&mut core, b"abc\0");
        assert!(guest_strcmp(&core, ab, abc, usize::MAX, false) < 0);
        assert!(guest_strcmp(&core, abc, ab, usize::MAX, false) > 0);
        assert_eq!(guest_strcmp(&core, abc, abc, usize::MAX, false), 0);
        let empty = write_raw(&mut core, &[0]);
        assert_eq!(guest_strcmp(&core, empty, abc, usize::MAX, false), -97);
        assert_eq!(guest_strcmp(&core, empty, empty, usize::MAX, false), 0);
        // Null and unreadable read as the empty string.
        assert_eq!(guest_strcmp(&core, 0, abc, usize::MAX, false), -97);
        assert_eq!(guest_strcmp(&core, 0, 0, usize::MAX, false), 0);
        let unreadable = 0x0000_7fff_ffff_0000u64;
        assert!(core.guest_span(unreadable).is_none());
        assert_eq!(
            guest_strcmp(&core, unreadable, abc, usize::MAX, false),
            -97
        );
        assert_eq!(guest_strcmp(&core, unreadable, empty, usize::MAX, false), 0);
    }

    #[test]
    fn guest_strncmp_bound_and_case_fold() {
        let mut core = BridgeCore::new().unwrap();
        let x = write_raw(&mut core, b"abcX\0");
        let y = write_raw(&mut core, b"abcY\0");
        // Never reads past the bound, even into differing
        // bytes that follow a non-terminated buffer.
        assert_eq!(guest_strcmp(&core, x, y, 3, false), 0);
        assert!(guest_strcmp(&core, x, y, 4, false) < 0);
        assert_eq!(guest_strcmp(&core, x, y, 0, false), 0);
        let upper = write_raw(&mut core, b"AbC\0");
        let lower = write_raw(&mut core, b"aBc\0");
        assert_eq!(guest_strcmp(&core, upper, lower, 3, true), 0);
        assert_ne!(guest_strcmp(&core, upper, lower, 3, false), 0);
        // Fold is ASCII only: 0xff stays 0xff.
        let hi = write_raw(&mut core, &[0xff, 0]);
        let lo = write_raw(&mut core, &[0x01, 0]);
        assert_eq!(guest_strcmp(&core, hi, lo, 1, true), 0xfe);
    }

    #[test]
    fn guest_strcmp_past_4k_no_cap() {
        let mut core = BridgeCore::new().unwrap();
        let mut a = vec![b'a'; 5000];
        a.push(b'b');
        a.push(0);
        let mut b = vec![b'a'; 5000];
        b.push(b'c');
        b.push(0);
        let pa = write_raw(&mut core, &a);
        let pb = write_raw(&mut core, &b);
        assert_eq!(guest_strcmp(&core, pa, pb, usize::MAX, false), -1);
    }

    #[test]
    fn ca_async_off_env_set_on_cpu_fallback() {
        let libsys = LibSysState::with_guest_env(metal_compat::EffectiveDriver::CpuFallback, None);
        assert_eq!(
            libsys.env_value(metal_compat::CA_DISABLE_ASYNCHRONOUS),
            Some("1")
        );
    }

    #[test]
    fn ca_async_off_env_absent_on_gpu_verdict() {
        for driver in [
            metal_compat::EffectiveDriver::System,
            metal_compat::EffectiveDriver::Turnip,
        ] {
            let libsys = LibSysState::with_guest_env(driver, None);
            assert_eq!(
                libsys.env_value(metal_compat::CA_DISABLE_ASYNCHRONOUS),
                None
            );
        }
    }

    #[test]
    fn ca_async_off_env_override_zero_wins_on_cpu_path() {
        let libsys =
            LibSysState::with_guest_env(metal_compat::EffectiveDriver::CpuFallback, Some("0"));
        assert_eq!(
            libsys.env_value(metal_compat::CA_DISABLE_ASYNCHRONOUS),
            Some("0")
        );
    }

    #[test]
    fn ca_async_off_env_override_one_wins_on_gpu_path() {
        for driver in [
            metal_compat::EffectiveDriver::System,
            metal_compat::EffectiveDriver::Turnip,
        ] {
            let libsys = LibSysState::with_guest_env(driver, Some("1"));
            assert_eq!(
                libsys.env_value(metal_compat::CA_DISABLE_ASYNCHRONOUS),
                Some("1")
            );
        }
    }

    #[test]
    fn ca_async_off_reaches_guest_environ_on_cpu_path() {
        let mut core = BridgeCore::new().unwrap();
        let mut libsys =
            LibSysState::with_guest_env(metal_compat::EffectiveDriver::CpuFallback, None);
        let slot = libsys.ensure_environ(&mut core);
        let array = core.read_u64(slot).unwrap();
        let mut entries = Vec::new();
        for i in 0..64u64 {
            let addr = core.read_u64(array + i * 8).unwrap();
            if addr == 0 {
                break;
            }
            entries.push(read_cstr_lossy(&core, addr));
        }
        assert!(entries.iter().any(|e| e == "CA_DISABLE_ASYNCHRONOUS=1"));
    }

    #[test]
    fn dotdot_lookup_table_against_sandbox() {
        let root = std::env::temp_dir().join(format!("dotdot-libsys-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for dir in ["dir/sub", "other/dir"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        std::fs::write(root.join("dir/file"), b"dir").unwrap();
        std::fs::write(root.join("file"), b"root").unwrap();
        std::fs::write(root.join("other/file"), b"other").unwrap();
        std::os::unix::fs::symlink("/other/dir", root.join("link")).unwrap();
        let mut libsys = LibSysState::new();
        libsys.sandbox_dir = Some(root.clone());
        let ok = |libsys: &mut LibSysState, path: &str| {
            libsys.resolve_path_checked(path, true).map(|(host, _)| {
                host.strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .to_string()
            })
        };
        assert_eq!(ok(&mut libsys, "/dir/file/.."), Err(ENOTDIR));
        assert_eq!(ok(&mut libsys, "/file/."), Err(ENOTDIR));
        assert_eq!(ok(&mut libsys, "/missing/../dir"), Err(ENOENT));
        assert_eq!(ok(&mut libsys, "/dir/sub/../file").unwrap(), "dir/file");
        assert_eq!(ok(&mut libsys, "/dir/.").unwrap(), "dir");
        // The symlink's parent wins over the lexical parent.
        assert_eq!(ok(&mut libsys, "/link/../file").unwrap(), "other/file");
        assert_eq!(ok(&mut libsys, "/link").unwrap(), "other/dir");
        // `..` at the sandbox root stays inside the sandbox.
        assert_eq!(ok(&mut libsys, "/../file").unwrap(), "file");
        assert_eq!(ok(&mut libsys, "/../../other/file").unwrap(), "other/file");
        // lstat shape: the final symlink stands.
        let (host, _) = libsys.resolve_path_checked("/link", false).unwrap();
        assert_eq!(host, root.join("link"));
        // Escape attempts stay inside the sandbox: a symlink
        // naming a host file outside the root resolves as a
        // guest path under the root, and a relative symlink
        // climbing past the root clamps at the root.
        let outside = std::env::temp_dir().join(format!("dotdot-outside-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&outside);
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("secret"), b"SECRET").unwrap();
        std::os::unix::fs::symlink(outside.join("secret"), root.join("escape")).unwrap();
        std::os::unix::fs::symlink(
            format!("../../{}", outside.file_name().unwrap().to_string_lossy()),
            root.join("relescape"),
        )
        .unwrap();
        // The host-absolute target names a guest path under
        // the root; its missing intermediates are ENOENT.
        // Either way the outside file is never reached.
        match libsys.resolve_path_checked("/escape", true) {
            Ok((host, _)) => {
                assert!(host.starts_with(&root), "escape stays in sandbox: {host:?}");
                assert_ne!(std::fs::read(&host).ok().as_deref(), Some(b"SECRET".as_slice()));
            }
            Err(e) => assert_eq!(e, ENOENT),
        }
        assert_eq!(ok(&mut libsys, "/relescape/secret"), Err(ENOENT));
        let _ = std::fs::remove_dir_all(&outside);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn cxx_vtable_symbol_is_stable_per_kind() {
        let mut core = BridgeCore::new().unwrap();
        let mut libsys = LibSysState::new();
        let a = libsys.cxx_vtable(&mut core, CxxVtableKind::SiTypeInfo);
        let b = libsys.cxx_vtable(&mut core, CxxVtableKind::SiTypeInfo);
        assert_eq!(a, b);
        let c = libsys.cxx_vtable(&mut core, CxxVtableKind::VmiTypeInfo);
        assert_ne!(a, c);
    }

    #[test]
    fn dynamic_cast_fails_for_derived_during_base_construction() {
        let mut core = BridgeCore::new().unwrap();
        let mut libsys = LibSysState::new();
        let (class_ap, si_ap, vmi_ap) = libsys.cxx_typeinfo_address_points(&mut core);
        let uobject = make_typeinfo(&mut core, class_ap, "N3icu7UObjectE", 0);
        let calendar = make_typeinfo(&mut core, si_ap, "N3icu8CalendarE", uobject);
        let gregorian = make_typeinfo(&mut core, si_ap, "N3icu17GregorianCalendarE", calendar);
        let buddhist = make_typeinfo(&mut core, si_ap, "N3icu16BuddhistCalendarE", gregorian);
        let construction_vptr = make_vtable(&mut core, calendar, 0);
        let obj = make_object(&mut core, construction_vptr);
        assert_eq!(
            dynamic_cast(&core, obj, calendar, gregorian, -1, class_ap, si_ap, vmi_ap),
            0
        );
        let greg_vptr = make_vtable(&mut core, gregorian, 0);
        core.write_u64(obj, greg_vptr);
        assert_eq!(
            dynamic_cast(&core, obj, calendar, gregorian, -1, class_ap, si_ap, vmi_ap),
            obj
        );
        assert_eq!(
            dynamic_cast(&core, obj, gregorian, calendar, -1, class_ap, si_ap, vmi_ap),
            obj
        );
        assert_eq!(
            dynamic_cast(&core, obj, gregorian, buddhist, -1, class_ap, si_ap, vmi_ap),
            0
        );
        assert_eq!(
            dynamic_cast(&core, 0, calendar, gregorian, -1, class_ap, si_ap, vmi_ap),
            0
        );
    }

    #[test]
    fn dynamic_cast_cross_cast_multiple_inheritance() {
        let mut core = BridgeCore::new().unwrap();
        let mut libsys = LibSysState::new();
        let (class_ap, si_ap, vmi_ap) = libsys.cxx_typeinfo_address_points(&mut core);
        let a = make_typeinfo(&mut core, class_ap, "1A", 0);
        let b = make_typeinfo(&mut core, class_ap, "1B", 0);
        let d = make_vmi_typeinfo(&mut core, vmi_ap, "1D", &[(a, 2), (b, (16 << 8) | 2)]);
        let primary = make_vtable(&mut core, d, 0);
        let secondary = make_vtable(&mut core, d, -16);
        let obj = make_object(&mut core, primary);
        core.write_u64(obj + 16, secondary);
        assert_eq!(
            dynamic_cast(&core, obj + 16, b, a, -1, class_ap, si_ap, vmi_ap),
            obj
        );
        assert_eq!(
            dynamic_cast(&core, obj, d, b, -1, class_ap, si_ap, vmi_ap),
            obj + 16
        );
        assert_eq!(
            dynamic_cast(&core, obj + 16, b, d, -1, class_ap, si_ap, vmi_ap),
            obj
        );
    }

    fn write_bytes_nul(core: &mut BridgeCore, bytes: &[u8]) -> u64 {
        let addr = core.data_alloc(bytes.len() + 1, 1);
        core.write_bytes(addr, bytes).unwrap();
        core.write_bytes(addr + bytes.len() as u64, &[0]).unwrap();
        addr
    }

    fn token_bytes(core: &BridgeCore, addr: u64) -> Vec<u8> {
        read_cstr_bytes(core, addr, 4096)
    }

    #[test]
    fn strtok_high_bytes_tokenize_with_continuation() {
        // Bytes >= 0x80 in tokens and in the delimiter set:
        // raw-byte tokenizing, never a UTF-8 decode.
        let mut core = BridgeCore::new().unwrap();
        let text = write_bytes_nul(&mut core, &[0xff, 0xfe, b',', 0x80, 0x81, b';', b'x']);
        let delims = write_bytes_nul(&mut core, b",;");
        let mut save = 0u64;
        let d = read_cstr_bytes(&core, delims, 4096);
        let t1 = strtok_step(&mut core, text, &d, &mut save);
        assert_eq!(token_bytes(&core, t1), vec![0xff, 0xfe]);
        let t2 = strtok_step(&mut core, 0, &d, &mut save);
        assert_eq!(token_bytes(&core, t2), vec![0x80, 0x81]);
        let t3 = strtok_step(&mut core, 0, &d, &mut save);
        assert_eq!(token_bytes(&core, t3), b"x");
        assert_eq!(strtok_step(&mut core, 0, &d, &mut save), 0);
        // Exhausted stays exhausted.
        assert_eq!(strtok_step(&mut core, 0, &d, &mut save), 0);
    }

    #[test]
    fn strtok_delimiter_set_changes_between_calls() {
        let mut core = BridgeCore::new().unwrap();
        let text = write_bytes_nul(&mut core, b"a,b;c");
        let mut save = 0u64;
        let t1 = strtok_step(&mut core, text, b",", &mut save);
        assert_eq!(token_bytes(&core, t1), b"a");
        // New delimiter set applies to the remainder only:
        // "b;c" splits on ';', and ',' would be data now.
        let t2 = strtok_step(&mut core, 0, b";", &mut save);
        assert_eq!(token_bytes(&core, t2), b"b");
        let t3 = strtok_step(&mut core, 0, b";", &mut save);
        assert_eq!(token_bytes(&core, t3), b"c");
        assert_eq!(strtok_step(&mut core, 0, b";", &mut save), 0);
    }

    #[test]
    fn strtok_r_independent_saveptrs() {
        let mut core = BridgeCore::new().unwrap();
        let a = write_bytes_nul(&mut core, b"a1,a2");
        let b = write_bytes_nul(&mut core, b"b1;b2");
        let comma = write_bytes_nul(&mut core, b",");
        let semi = write_bytes_nul(&mut core, b";");
        let save_a = core.data_alloc(8, 8);
        let save_b = core.data_alloc(8, 8);
        core.write_u64(save_a, 0);
        core.write_u64(save_b, 0);
        let t = strtok_r_impl(&mut core, a, comma, save_a);
        assert_eq!(token_bytes(&core, t), b"a1");
        let t = strtok_r_impl(&mut core, b, semi, save_b);
        assert_eq!(token_bytes(&core, t), b"b1");
        // Interleaved continuation: neither saveptr disturbs
        // the other string.
        let t = strtok_r_impl(&mut core, 0, comma, save_a);
        assert_eq!(token_bytes(&core, t), b"a2");
        let t = strtok_r_impl(&mut core, 0, semi, save_b);
        assert_eq!(token_bytes(&core, t), b"b2");
        assert_eq!(strtok_r_impl(&mut core, 0, comma, save_a), 0);
        assert_eq!(strtok_r_impl(&mut core, 0, semi, save_b), 0);
        assert_eq!(strtok_r_impl(&mut core, a, comma, 0), 0);
    }

    #[test]
    fn strtok_empty_and_all_delimiter_input() {
        let mut core = BridgeCore::new().unwrap();
        let empty = write_bytes_nul(&mut core, b"");
        let mut save = 0u64;
        assert_eq!(strtok_step(&mut core, empty, b",;", &mut save), 0);
        assert_eq!(strtok_step(&mut core, 0, b",;", &mut save), 0);
        let delims_only = write_bytes_nul(&mut core, b",,;;,");
        assert_eq!(strtok_step(&mut core, delims_only, b",;", &mut save), 0);
        // Empty delimiter set: the whole string is one token.
        let whole = write_bytes_nul(&mut core, b"a,b");
        let t = strtok_step(&mut core, whole, b"", &mut save);
        assert_eq!(token_bytes(&core, t), b"a,b");
        assert_eq!(strtok_step(&mut core, 0, b"", &mut save), 0);
        // Leading/trailing delimiter runs collapse.
        let padded = write_bytes_nul(&mut core, b",,a,,b,,");
        let t = strtok_step(&mut core, padded, b",", &mut save);
        assert_eq!(token_bytes(&core, t), b"a");
        let t = strtok_step(&mut core, 0, b",", &mut save);
        assert_eq!(token_bytes(&core, t), b"b");
        assert_eq!(strtok_step(&mut core, 0, b",", &mut save), 0);
    }

    #[test]
    fn reachability_flags_offline_vs_online() {
        let mut libsys = LibSysState::new();
        libsys.set_network_online(Some(false));
        let offline = libsys.reachability_flags(false);
        assert!(!networking::is_reachable(offline));
        // Loopback stays reachable with networking off.
        assert!(networking::is_reachable(libsys.reachability_flags(true)));
        libsys.set_network_online(Some(true));
        assert!(networking::is_reachable(libsys.reachability_flags(false)));
    }

    #[test]
    fn reachability_target_locality() {
        let mut core = BridgeCore::new().unwrap();
        let localhost = write_bytes_nul(&mut core, b"localhost");
        assert!(reachability_target_is_local(&core, localhost));
        let host = write_bytes_nul(&mut core, b"example.com");
        assert!(!reachability_target_is_local(&core, host));
        // sockaddr_in 127.0.0.1 (Darwin: len, family=2).
        let mut sa = [0u8; 16];
        sa[0] = 16;
        sa[1] = 2;
        sa[4] = 127;
        sa[7] = 1;
        let loopback = write_bytes_nul(&mut core, &sa);
        assert!(reachability_target_is_local(&core, loopback));
        // sockaddr_in 0.0.0.0: default route, not local.
        sa[4] = 0;
        sa[7] = 0;
        let any = write_bytes_nul(&mut core, &sa);
        assert!(!reachability_target_is_local(&core, any));
        assert!(!reachability_target_is_local(&core, 0));
    }

    #[test]
    fn strtok_and_reachability_symbols_resolve() {
        assert_eq!(libsys_fn_for_symbol("_strtok"), Some(libsys_fn::STRTOK));
        assert_eq!(
            libsys_fn_for_symbol("_strtok_r"),
            Some(libsys_fn::STRTOK_R)
        );
        assert_eq!(
            libsys_fn_for_symbol("_SCNetworkReachabilityCreateWithName"),
            Some(libsys_fn::SC_REACH_CREATE_NAME)
        );
        assert_eq!(
            libsys_fn_for_symbol("_SCNetworkReachabilityGetFlags"),
            Some(libsys_fn::SC_REACH_GET_FLAGS)
        );
    }

    #[test]
    fn cxx_exception_family_symbols_resolve() {
        // The whole forwarding family (cxx_eh) must dispatch
        // to its own arms; rethrow split out of TERMINATE so
        // it can forward instead of ending the session.
        assert_eq!(
            libsys_fn_for_symbol("___cxa_throw"),
            Some(libsys_fn::CXA_THROW)
        );
        assert_eq!(
            libsys_fn_for_symbol("___cxa_allocate_exception"),
            Some(libsys_fn::CXA_ALLOCATE_EXCEPTION)
        );
        assert_eq!(
            libsys_fn_for_symbol("___cxa_begin_catch"),
            Some(libsys_fn::CXA_BEGIN_CATCH)
        );
        assert_eq!(
            libsys_fn_for_symbol("___cxa_end_catch"),
            Some(libsys_fn::CXA_END_CATCH)
        );
        assert_eq!(
            libsys_fn_for_symbol("___cxa_rethrow"),
            Some(libsys_fn::CXA_RETHROW)
        );
        assert_eq!(
            libsys_fn_for_symbol("___gxx_personality_v0"),
            Some(libsys_fn::GXX_PERSONALITY)
        );
        assert_eq!(
            libsys_fn_for_symbol("___cxa_pure_virtual"),
            Some(libsys_fn::TERMINATE)
        );
        assert!(
            (libsys_fn::FIRST..=libsys_fn::LAST).contains(&libsys_fn::CXA_RETHROW),
            "rethrow index inside the libSystem range"
        );
        assert_eq!(
            libsys_fn_for_symbol("_mach_msg"),
            Some(libsys_fn::MACH_MSG)
        );
        assert_eq!(
            libsys_fn_for_symbol("_mach_msg_trap"),
            Some(libsys_fn::MACH_MSG)
        );
        assert_eq!(
            libsys_fn_for_symbol("_mach_port_allocate"),
            Some(libsys_fn::MACH_PORT_ALLOCATE)
        );
        assert!(
            (libsys_fn::FIRST..=libsys_fn::LAST).contains(&libsys_fn::MACH_HOST_SELF),
            "mach ipc indices inside the libSystem range"
        );
        // Trap-route names that used to answer ENOSYS.
        for (symbol, index) in [
            ("_mach_vm_allocate", libsys_fn::VM_ALLOCATE),
            ("_mach_vm_deallocate", libsys_fn::VM_DEALLOCATE),
            ("_mach_vm_protect", libsys_fn::VM_PROTECT),
            (
                "_mach_port_get_attributes",
                libsys_fn::MACH_PORT_GET_ATTRIBUTES,
            ),
            (
                "_mach_port_request_notification",
                libsys_fn::MACH_PORT_REQUEST_NOTIFICATION,
            ),
            ("_semaphore_create", libsys_fn::SEMAPHORE_CREATE),
            ("_semaphore_destroy", libsys_fn::SEMAPHORE_DESTROY),
            ("_semaphore_signal_trap", libsys_fn::SEMAPHORE_SIGNAL),
            (
                "_semaphore_signal_all_trap",
                libsys_fn::SEMAPHORE_SIGNAL_ALL,
            ),
            (
                "_semaphore_signal_thread_trap",
                libsys_fn::SEMAPHORE_SIGNAL_THREAD,
            ),
            ("_semaphore_wait_trap", libsys_fn::SEMAPHORE_WAIT),
            (
                "_semaphore_wait_signal_trap",
                libsys_fn::SEMAPHORE_WAIT_SIGNAL,
            ),
            ("_semaphore_timedwait", libsys_fn::SEMAPHORE_TIMEDWAIT),
            (
                "_semaphore_timedwait_trap",
                libsys_fn::SEMAPHORE_TIMEDWAIT_TRAP,
            ),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index), "{symbol}");
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "{symbol} index inside the libSystem range"
            );
        }
        // mach_vm_map needs eleven arguments, past the svc
        // gate's six: still unmapped, never guessed.
        assert_eq!(libsys_fn_for_symbol("_mach_vm_map"), None);
    }

    #[test]
    fn at_family_symbols_resolve_with_darwin_constants() {
        // The BSD *at family (463-475) used to answer
        // ENOSYS on the svc route for want of a symbol
        // alias; every member now resolves inside the
        // libSystem range.
        for (symbol, index) in [
            ("_openat", libsys_fn::OPENAT),
            ("_renameat", libsys_fn::RENAMEAT),
            ("_faccessat", libsys_fn::FACCESSAT),
            ("_fchmodat", libsys_fn::FCHMODAT),
            ("_fchownat", libsys_fn::FCHOWNAT),
            ("_fstatat", libsys_fn::FSTATAT),
            ("_linkat", libsys_fn::LINKAT),
            ("_unlinkat", libsys_fn::UNLINKAT),
            ("_readlinkat", libsys_fn::READLINKAT),
            ("_symlinkat", libsys_fn::SYMLINKAT),
            ("_mkdirat", libsys_fn::MKDIRAT),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index), "{symbol}");
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "{symbol} index inside the libSystem range"
            );
        }
        // Darwin AT_* values the guest passes (sys/fcntl.h),
        // pinned against the Linux values this bridge used
        // to carry (-100, 0x2000).
        assert_eq!(darwin_kernel::files::AT_FDCWD, -2);
        assert_eq!(darwin_kernel::files::AT_EACCESS, 0x0010);
        assert_eq!(darwin_kernel::files::AT_SYMLINK_NOFOLLOW, 0x0020);
        assert_eq!(darwin_kernel::files::AT_SYMLINK_FOLLOW, 0x0040);
        assert_eq!(darwin_kernel::files::AT_REMOVEDIR, 0x0080);
        // Deliberately still ENOSYS: kevent_qos takes eight
        // arguments past the svc gate's six, getattrlistat's
        // attrlist surface is unmodelled on this bridge,
        // and the fstatat64/stat64 legacy stat layout is
        // unverified. None is guessed.
        for name in ["kevent_qos", "getattrlistat", "fstatat64", "stat64"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }
    }

    #[test]
    fn vector_io_symbols_and_guest_round_trip() {
        // readv/writev/preadv/pwritev (120/121/540/541)
        // used to answer ENOSYS on the svc route for want
        // of a symbol alias; all four now resolve inside
        // the libSystem range.
        for (symbol, index) in [
            ("_readv", libsys_fn::READV),
            ("_writev", libsys_fn::WRITEV),
            ("_preadv", libsys_fn::PREADV),
            ("_pwritev", libsys_fn::PWRITEV),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index), "{symbol}");
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "{symbol} index inside the libSystem range"
            );
        }
        // Deliberately still ENOSYS, never guessed:
        // kevent_qos takes eight arguments past the svc
        // gate's six, mach_vm_map eleven, getattrlistat's
        // attrlist surface is unmodelled on this bridge,
        // and the fstatat64/stat64 legacy stat layout is
        // unverified.
        for name in [
            "kevent_qos",
            "mach_vm_map",
            "getattrlistat",
            "fstatat64",
            "stat64",
        ] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let mut call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        // Lay out an iovec array in guest memory.
        let iov_array = |core: &mut BridgeCore, entries: &[(u64, u64)]| -> u64 {
            let addr = core.data_alloc(entries.len() * 16, 8);
            for (i, (base, len)) in entries.iter().enumerate() {
                core.write_bytes(addr + (i as u64) * 16, &base.to_le_bytes())
                    .unwrap();
                core.write_bytes(addr + (i as u64) * 16 + 8, &len.to_le_bytes())
                    .unwrap();
            }
            addr
        };

        let path = std::env::temp_dir().join(format!(
            "ios-runtime-vector-io-{}",
            std::process::id()
        ));
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
            .unwrap();
        let mut probe = file.try_clone().unwrap();
        cell.borrow_mut().libsys.fds.insert(42, Fd::File(file));

        // writev: two real iovecs around a zero-length
        // null-base entry move in order.
        let a = core.data_alloc(64, 8);
        let b = core.data_alloc(64, 8);
        core.write_bytes(a, b"hello ").unwrap();
        core.write_bytes(b, b"vector").unwrap();
        let iov = iov_array(&mut core, &[(a, 6), (0, 0), (b, 6)]);
        assert_eq!(
            call(&mut core, libsys_fn::WRITEV, [42, iov, 3, 0, 0, 0, 0, 0, 0]),
            12
        );
        use std::io::{Read, Seek, SeekFrom};
        probe.seek(SeekFrom::Start(0)).unwrap();
        let mut contents = String::new();
        probe.read_to_string(&mut contents).unwrap();
        assert_eq!(contents, "hello vector");

        // readv from the start: the second iovec asks for
        // more than remains, so the count is the partial
        // total and the vector stops there.
        probe.seek(SeekFrom::Start(0)).unwrap();
        let c = core.data_alloc(64, 8);
        let d = core.data_alloc(64, 8);
        let iov = iov_array(&mut core, &[(c, 5), (d, 64)]);
        assert_eq!(
            call(&mut core, libsys_fn::READV, [42, iov, 2, 0, 0, 0, 0, 0, 0]),
            12
        );
        assert_eq!(core.read_bytes(c, 5).unwrap(), b"hello");
        assert_eq!(core.read_bytes(d, 7).unwrap(), b" vector");

        // pwritev/preadv move bytes at the offset and leave
        // the descriptor position where it was (3).
        probe.seek(SeekFrom::Start(3)).unwrap();
        core.write_bytes(a, b"WORLD").unwrap();
        let iov = iov_array(&mut core, &[(a, 2), (a + 2, 3)]);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::PWRITEV,
                [42, iov, 2, 6, 0, 0, 0, 0, 0]
            ),
            5
        );
        assert_eq!(probe.stream_position().unwrap(), 3);
        let iov = iov_array(&mut core, &[(c, 6), (d, 6)]);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::PREADV,
                [42, iov, 2, 0, 0, 0, 0, 0, 0]
            ),
            12
        );
        assert_eq!(core.read_bytes(c, 6).unwrap(), b"hello ");
        assert_eq!(core.read_bytes(d, 6).unwrap(), b"WORLDr".as_slice());
        assert_eq!(probe.stream_position().unwrap(), 3);

        // Edges: bad counts and a negative offset are
        // EINVAL, an unknown fd EBADF, a null/unmapped
        // iovec array or null nonzero base EFAULT, and a
        // positioned call on stdin ESPIPE.
        let iov = iov_array(&mut core, &[(c, 4)]);
        for (index, x, want) in [
            (libsys_fn::READV, [42, iov, 0, 0, 0, 0, 0, 0, 0], EINVAL),
            (
                libsys_fn::READV,
                [42, iov, (IOV_MAX + 1) as u64, 0, 0, 0, 0, 0, 0],
                EINVAL,
            ),
            (
                libsys_fn::PREADV,
                [42, iov, 1, (-1i64) as u64, 0, 0, 0, 0, 0],
                EINVAL,
            ),
            (libsys_fn::READV, [999, iov, 1, 0, 0, 0, 0, 0, 0], EBADF),
            (
                libsys_fn::PWRITEV,
                [999, iov, 1, 0, 0, 0, 0, 0, 0],
                EBADF,
            ),
            (libsys_fn::READV, [42, 0, 1, 0, 0, 0, 0, 0, 0], EFAULT),
            (
                libsys_fn::WRITEV,
                [42, 0xdead_0000, 1, 0, 0, 0, 0, 0, 0],
                EFAULT,
            ),
            (libsys_fn::PREADV, [0, iov, 1, 0, 0, 0, 0, 0, 0], ESPIPE),
        ] {
            assert_eq!(call(&mut core, index, x), -1, "index {index}");
            assert_eq!(errno(&cell, &mut core), want, "index {index}");
        }
        let bad = iov_array(&mut core, &[(0, 4)]);
        assert_eq!(
            call(&mut core, libsys_fn::READV, [42, bad, 1, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EFAULT);

        drop(probe);
        cell.borrow_mut().libsys.fds.remove(&42);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn xattr_family_symbols_and_guest_round_trip() {
        // The xattr family (234-241) answered ENOSYS:
        // five aliased to ENOSYS_FAIL, three unmapped.
        // All eight now resolve inside the libSystem range.
        for (symbol, index) in [
            ("_getxattr", libsys_fn::GETXATTR),
            ("_fgetxattr", libsys_fn::FGETXATTR),
            ("_setxattr", libsys_fn::SETXATTR),
            ("_fsetxattr", libsys_fn::FSETXATTR),
            ("_removexattr", libsys_fn::REMOVEXATTR),
            ("_fremovexattr", libsys_fn::FREMOVEXATTR),
            ("_listxattr", libsys_fn::LISTXATTR),
            ("_flistxattr", libsys_fn::FLISTXATTR),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index), "{symbol}");
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "{symbol} index inside the libSystem range"
            );
        }
        // Darwin constants pinned (sys/xattr.h, sys/errno.h).
        assert_eq!(XATTR_NOFOLLOW, 0x0001);
        assert_eq!(XATTR_CREATE, 0x0002);
        assert_eq!(XATTR_REPLACE, 0x0004);
        assert_eq!(ENOATTR, 93);
        assert_eq!(ERANGE, 34);
        // Deliberately still ENOSYS, never guessed.
        for name in ["kevent_qos", "mach_vm_map", "getattrlistat", "fstatat64"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let mut call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let cstr = |core: &mut BridgeCore, text: &str| -> u64 {
            let addr = core.data_alloc(text.len() + 1, 8);
            core.write_bytes(addr, text.as_bytes()).unwrap();
            core.write_bytes(addr + text.len() as u64, &[0]).unwrap();
            addr
        };

        let dir =
            std::env::temp_dir().join(format!("ios-runtime-xattr-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let host = dir.join("probe.txt");
        std::fs::write(&host, b"probe").unwrap();
        cell.borrow_mut().libsys.sandbox_dir = Some(dir.clone());
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&host)
            .unwrap();
        cell.borrow_mut().libsys.fds.insert(42, Fd::File(file));

        let path = cstr(&mut core, "/probe.txt");
        let name = cstr(&mut core, "com.apple.test");
        let value = core.data_alloc(64, 8);
        core.write_bytes(value, b"blue").unwrap();
        let buf = core.data_alloc(256, 8);

        // Missing attribute: ENOATTR, not host ENODATA.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::GETXATTR,
                [path, name, buf, 256, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ENOATTR);
        // XATTR_REPLACE on a missing attribute: ENOATTR.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETXATTR,
                [path, name, value, 4, 0, XATTR_REPLACE as u64, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ENOATTR);

        // Set by path, read back by fd: one store.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETXATTR,
                [path, name, value, 4, 0, XATTR_CREATE as u64, 0, 0, 0]
            ),
            0
        );
        // XATTR_CREATE again: EEXIST.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::FSETXATTR,
                [42, name, value, 4, 0, XATTR_CREATE as u64, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EEXIST);
        // Size 0 reports the length and writes nothing.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::FGETXATTR,
                [42, name, 0, 0, 0, 0, 0, 0, 0]
            ),
            4
        );
        // A short buffer is ERANGE.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::GETXATTR,
                [path, name, buf, 3, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ERANGE);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::FGETXATTR,
                [42, name, buf, 256, 0, 0, 0, 0, 0]
            ),
            4
        );
        assert_eq!(core.read_bytes(buf, 4).unwrap(), b"blue");

        // A second attribute, then list by fd and path:
        // NUL-joined Darwin names, no host `user.` prefix.
        let name2 = cstr(&mut core, "user.tag");
        core.write_bytes(value, b"red").unwrap();
        assert_eq!(
            call(
                &mut core,
                libsys_fn::FSETXATTR,
                [42, name2, value, 3, 0, 0, 0, 0, 0]
            ),
            0
        );
        let want = b"com.apple.test\0user.tag\0";
        assert_eq!(
            call(
                &mut core,
                libsys_fn::FLISTXATTR,
                [42, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            want.len() as i64
        );
        assert_eq!(
            call(
                &mut core,
                libsys_fn::LISTXATTR,
                [path, buf, 4, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ERANGE);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::LISTXATTR,
                [path, buf, 256, 0, 0, 0, 0, 0, 0]
            ),
            want.len() as i64
        );
        assert_eq!(core.read_bytes(buf, want.len()).unwrap(), want);

        // Remove by fd, then removing again is ENOATTR.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::FREMOVEXATTR,
                [42, name, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(
            call(
                &mut core,
                libsys_fn::REMOVEXATTR,
                [path, name, 0, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ENOATTR);

        // Edges: unknown option bit, CREATE|REPLACE, a
        // nonzero position, and an empty name are EINVAL;
        // an unknown fd EBADF; stdin ENOTSUP; a missing
        // path ENOENT.
        let empty = cstr(&mut core, "");
        let missing = cstr(&mut core, "/nope.txt");
        for (index, x, want_errno) in [
            (
                libsys_fn::GETXATTR,
                [path, name2, buf, 256, 0, 0x8000, 0, 0, 0],
                EINVAL,
            ),
            (
                libsys_fn::SETXATTR,
                [
                    path,
                    name2,
                    value,
                    3,
                    0,
                    (XATTR_CREATE | XATTR_REPLACE) as u64,
                    0,
                    0,
                    0,
                ],
                EINVAL,
            ),
            (
                libsys_fn::GETXATTR,
                [path, name2, buf, 256, 1, 0, 0, 0, 0],
                EINVAL,
            ),
            (
                libsys_fn::GETXATTR,
                [path, empty, buf, 256, 0, 0, 0, 0, 0],
                EINVAL,
            ),
            (
                libsys_fn::FGETXATTR,
                [999, name2, buf, 256, 0, 0, 0, 0, 0],
                EBADF,
            ),
            (
                libsys_fn::FGETXATTR,
                [0, name2, buf, 256, 0, 0, 0, 0, 0],
                ENOTSUP,
            ),
            (
                libsys_fn::GETXATTR,
                [missing, name2, buf, 256, 0, 0, 0, 0, 0],
                ENOENT,
            ),
        ] {
            assert_eq!(call(&mut core, index, x), -1, "index {index}");
            assert_eq!(errno(&cell, &mut core), want_errno, "index {index}");
        }

        cell.borrow_mut().libsys.fds.remove(&42);
        let _ = std::fs::remove_dir_all(&dir);
    }
    #[test]
    fn posix_sem_family_symbols_and_guest_round_trip() {
        // POSIX named semaphores (268-273): sem_open,
        // sem_close, sem_wait, and sem_post answered
        // ENOSYS behind their indices; sem_unlink and
        // sem_trywait had no alias. All six now resolve
        // inside the libSystem range.
        for (symbol, index) in [
            ("_sem_open", libsys_fn::SEM_OPEN),
            ("_sem_close", libsys_fn::SEM_CLOSE),
            ("_sem_unlink", libsys_fn::SEM_UNLINK),
            ("_sem_wait", libsys_fn::SEM_WAIT),
            ("_sem_trywait", libsys_fn::SEM_TRYWAIT),
            ("_sem_post", libsys_fn::SEM_POST),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index), "{symbol}");
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "{symbol} index inside the libSystem range"
            );
        }
        // Darwin constants pinned (sys/fcntl.h,
        // sys/semaphore.h, sys/errno.h).
        assert_eq!(darwin_kernel::files::O_CREAT, 0x0200);
        assert_eq!(darwin_kernel::files::O_EXCL, 0x0800);
        assert_eq!(darwin_kernel::round5::PSEMNAMLEN, 31);
        assert_eq!(darwin_kernel::round5::SEM_VALUE_MAX, 32767);
        assert_eq!(EOVERFLOW, 75);
        // Deliberately still ENOSYS, never guessed.
        for name in ["kevent_qos", "mach_vm_map", "getattrlistat", "fstatat64"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call_sp = |core: &mut BridgeCore, index: u32, x: [u64; 9], sp: u64| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            call_sp(core, index, x, 0)
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let cstr = |core: &mut BridgeCore, text: &str| -> u64 {
            let addr = core.data_alloc(text.len() + 1, 8);
            core.write_bytes(addr, text.as_bytes()).unwrap();
            core.write_bytes(addr + text.len() as u64, &[0]).unwrap();
            addr
        };
        const O_CREAT: u64 = 0x0200;
        const O_EXCL: u64 = 0x0800;

        let name = cstr(&mut core, "/gate");
        // No O_CREAT on a missing name: SEM_FAILED, ENOENT.
        assert_eq!(
            call(&mut core, libsys_fn::SEM_OPEN, [name, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ENOENT);
        // Create at value 1 (svc route: mode/value in
        // x2/x3, no stack).
        let h1 = call(
            &mut core,
            libsys_fn::SEM_OPEN,
            [name, O_CREAT, 0o600, 1, 0, 0, 0, 0, 0],
        );
        assert!(h1 > 0, "sem_open handle {h1}");
        // O_CREAT|O_EXCL on the live name: EEXIST.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SEM_OPEN,
                [name, O_CREAT | O_EXCL, 0o600, 9, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EEXIST);
        // A second handle on the same object; the create
        // value is ignored for an existing semaphore.
        let h2 = call(
            &mut core,
            libsys_fn::SEM_OPEN,
            [name, O_CREAT, 0o600, 9, 0, 0, 0, 0, 0],
        );
        assert!(h2 > 0 && h2 != h1, "second handle {h2}");
        // One shared count: h1 takes the unit, h2 sees 0.
        assert_eq!(
            call(&mut core, libsys_fn::SEM_TRYWAIT, [h1 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::SEM_TRYWAIT, [h2 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EAGAIN);
        // sem_wait at zero records the waiter and reports
        // would-block; the next post wakes that waiter
        // instead of raising the count.
        assert_eq!(
            call(&mut core, libsys_fn::SEM_WAIT, [h1 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EAGAIN);
        assert_eq!(
            call(&mut core, libsys_fn::SEM_POST, [h2 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::SEM_TRYWAIT, [h2 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EAGAIN);
        // Post with no waiters raises the count; wait
        // then takes it.
        assert_eq!(
            call(&mut core, libsys_fn::SEM_POST, [h2 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::SEM_WAIT, [h1 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        // Close drops one handle; closing again, or using
        // an unknown handle, is EINVAL.
        assert_eq!(
            call(&mut core, libsys_fn::SEM_CLOSE, [h2 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        for index in [libsys_fn::SEM_CLOSE, libsys_fn::SEM_POST] {
            assert_eq!(
                call(&mut core, index, [h2 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
                -1,
                "index {index}"
            );
            assert_eq!(errno(&cell, &mut core), EINVAL, "index {index}");
        }
        // Unlink frees the name at once: open without
        // O_CREAT misses, unlink again is ENOENT, and the
        // still-open h1 keeps its object.
        assert_eq!(
            call(&mut core, libsys_fn::SEM_UNLINK, [name, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::SEM_OPEN, [name, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ENOENT);
        assert_eq!(
            call(&mut core, libsys_fn::SEM_UNLINK, [name, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ENOENT);
        assert_eq!(
            call(&mut core, libsys_fn::SEM_POST, [h1 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::SEM_CLOSE, [h1 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        // Symbol route: variadic mode/value ride the
        // stack slots, not x2/x3 (garbage 999 here). A
        // fresh create at stack value 0 proves it.
        let slots = core.data_alloc(16, 8);
        core.write_u64(slots, 0o600);
        core.write_u64(slots + 8, 0);
        let h3 = call_sp(
            &mut core,
            libsys_fn::SEM_OPEN,
            [name, O_CREAT, 999, 999, 0, 0, 0, 0, 0],
            slots,
        );
        assert!(h3 > 0, "stack-route handle {h3}");
        assert_eq!(
            call(&mut core, libsys_fn::SEM_TRYWAIT, [h3 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EAGAIN);
        assert_eq!(
            call(&mut core, libsys_fn::SEM_CLOSE, [h3 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::SEM_UNLINK, [name, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        // Edges: value past SEM_VALUE_MAX is EINVAL, post
        // at SEM_VALUE_MAX is EOVERFLOW, a name past
        // PSEMNAMLEN is ENAMETOOLONG, NULL name EFAULT.
        let full = cstr(&mut core, "/full");
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SEM_OPEN,
                [full, O_CREAT, 0o600, 32768, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
        let h4 = call(
            &mut core,
            libsys_fn::SEM_OPEN,
            [full, O_CREAT, 0o600, 32767, 0, 0, 0, 0, 0],
        );
        assert!(h4 > 0, "full handle {h4}");
        assert_eq!(
            call(&mut core, libsys_fn::SEM_POST, [h4 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EOVERFLOW);
        let long = cstr(&mut core, "/0123456789012345678901234567890");
        for index in [libsys_fn::SEM_OPEN, libsys_fn::SEM_UNLINK] {
            assert_eq!(
                call(&mut core, index, [long, O_CREAT, 0o600, 0, 0, 0, 0, 0, 0]),
                -1,
                "index {index}"
            );
            assert_eq!(errno(&cell, &mut core), ENAMETOOLONG, "index {index}");
            assert_eq!(
                call(&mut core, index, [0, O_CREAT, 0o600, 0, 0, 0, 0, 0, 0]),
                -1,
                "index {index} NULL"
            );
            assert_eq!(errno(&cell, &mut core), EFAULT, "index {index} NULL");
        }
    }
    #[test]
    fn rlimit_pathconf_family_symbols_and_guest_round_trip() {
        // getdtablesize/pathconf/fpathconf/getrlimit/
        // setrlimit (89/191/192/194/195) had no alias and
        // answered ENOSYS; all five now resolve inside the
        // libSystem range.
        for (symbol, index) in [
            ("_getdtablesize", libsys_fn::GETDTABLESIZE),
            ("_pathconf", libsys_fn::PATHCONF),
            ("_fpathconf", libsys_fn::FPATHCONF),
            ("_getrlimit", libsys_fn::GETRLIMIT),
            ("_setrlimit", libsys_fn::SETRLIMIT),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index), "{symbol}");
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "{symbol} index inside the libSystem range"
            );
        }
        // Darwin constants pinned (sys/resource.h,
        // unistd.h, sys/errno.h).
        assert_eq!(darwin_kernel::round4::RLIMIT_NOFILE, 8);
        assert_eq!(darwin_kernel::round4::RLIM_INFINITY, u64::MAX);
        assert_eq!(darwin_kernel::round4::pathconf_value_for(4), 255);
        assert_eq!(darwin_kernel::round4::pathconf_value_for(5), 1024);
        assert_eq!(EPERM, 1);
        // Deliberately still ENOSYS, never guessed.
        for name in ["kevent_qos", "mach_vm_map", "getattrlistat", "fstatat64"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let rl = core.data_alloc(16, 8);
        let read_rl = |core: &BridgeCore| -> (u64, u64) {
            (
                core.read_u64(rl).unwrap(),
                core.read_u64(rl + 8).unwrap(),
            )
        };
        let write_rl = |core: &mut BridgeCore, soft: u64, hard: u64| {
            core.write_u64(rl, soft);
            core.write_u64(rl + 8, hard);
        };
        const STACK: u64 = 3;
        const NOFILE: u64 = 8;

        // A non-NOFILE resource starts at RLIM_INFINITY.
        assert_eq!(
            call(&mut core, libsys_fn::GETRLIMIT, [STACK, rl, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(read_rl(&core), (u64::MAX, u64::MAX));
        // Lower soft and hard; the pair reads back.
        write_rl(&mut core, 8 << 20, 64 << 20);
        assert_eq!(
            call(&mut core, libsys_fn::SETRLIMIT, [STACK, rl, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::GETRLIMIT, [STACK, rl, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(read_rl(&core), (8 << 20, 64 << 20));
        // Soft past hard is EINVAL; raising hard back is
        // EPERM and leaves the pair untouched.
        write_rl(&mut core, 128 << 20, 64 << 20);
        assert_eq!(
            call(&mut core, libsys_fn::SETRLIMIT, [STACK, rl, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
        write_rl(&mut core, 8 << 20, 128 << 20);
        assert_eq!(
            call(&mut core, libsys_fn::SETRLIMIT, [STACK, rl, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EPERM);
        assert_eq!(
            call(&mut core, libsys_fn::GETRLIMIT, [STACK, rl, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(read_rl(&core), (8 << 20, 64 << 20));
        // Unknown resource EINVAL, NULL pointer EFAULT.
        for index in [libsys_fn::GETRLIMIT, libsys_fn::SETRLIMIT] {
            assert_eq!(
                call(&mut core, index, [9, rl, 0, 0, 0, 0, 0, 0, 0]),
                -1,
                "index {index}"
            );
            assert_eq!(errno(&cell, &mut core), EINVAL, "index {index}");
            assert_eq!(
                call(&mut core, index, [STACK, 0, 0, 0, 0, 0, 0, 0, 0]),
                -1,
                "index {index} NULL"
            );
            assert_eq!(errno(&cell, &mut core), EFAULT, "index {index} NULL");
        }
        // NOFILE is host-grounded: a real finite pair, and
        // getdtablesize is its soft limit capped at 10240.
        assert_eq!(
            call(&mut core, libsys_fn::GETRLIMIT, [NOFILE, rl, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        let (soft, hard) = read_rl(&core);
        assert!(soft > 0 && soft <= hard, "nofile pair {soft}/{hard}");
        assert_eq!(
            call(&mut core, libsys_fn::GETDTABLESIZE, [0; 9]),
            soft.min(10240) as i64
        );
        // Lowering NOFILE soft moves getdtablesize with it
        // (only when the grounded soft is above the probe).
        if soft > 64 {
            write_rl(&mut core, 64, hard);
            assert_eq!(
                call(
                    &mut core,
                    libsys_fn::SETRLIMIT,
                    [NOFILE, rl, 0, 0, 0, 0, 0, 0, 0]
                ),
                0
            );
            assert_eq!(call(&mut core, libsys_fn::GETDTABLESIZE, [0; 9]), 64);
        }
        // pathconf on the guest root, fpathconf on an open
        // fd: NAME_MAX/PATH_MAX/PIPE_BUF from the table.
        let root = core.data_alloc(2, 8);
        core.write_bytes(root, b"/\0").unwrap();
        for (name, want) in [(4u64, 255i64), (5, 1024), (6, 512)] {
            assert_eq!(
                call(
                    &mut core,
                    libsys_fn::PATHCONF,
                    [root, name, 0, 0, 0, 0, 0, 0, 0]
                ),
                want,
                "_PC_ {name}"
            );
        }
        cell.borrow_mut().libsys.fds.insert(42, Fd::Stdin);
        assert_eq!(
            call(&mut core, libsys_fn::FPATHCONF, [42, 4, 0, 0, 0, 0, 0, 0, 0]),
            255
        );
        cell.borrow_mut().libsys.fds.remove(&42);
        // Edges: unknown _PC_ name EINVAL on both routes,
        // missing path ENOENT, NULL path EFAULT, closed
        // fd EBADF.
        assert_eq!(
            call(&mut core, libsys_fn::PATHCONF, [root, 999, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
        assert_eq!(
            call(&mut core, libsys_fn::FPATHCONF, [42, 4, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EBADF);
        let missing = core.data_alloc(24, 8);
        core.write_bytes(missing, b"/no-such-guest-path-xyz\0").unwrap();
        assert_eq!(
            call(
                &mut core,
                libsys_fn::PATHCONF,
                [missing, 4, 0, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ENOENT);
        assert_eq!(
            call(&mut core, libsys_fn::PATHCONF, [0, 4, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EFAULT);
    }

    #[test]
    fn procgroup_session_family_symbols_and_guest_round_trip() {
        // getgroups/setgroups/getpgrp/setpgid/setsid/
        // getpgid/getsid (79/80/81/82/147/151/310) had
        // no alias and answered ENOSYS; all seven now
        // resolve inside the libSystem range.
        for (symbol, index) in [
            ("_getgroups", libsys_fn::GETGROUPS),
            ("_setgroups", libsys_fn::SETGROUPS),
            ("_getpgrp", libsys_fn::GETPGRP),
            ("_setpgid", libsys_fn::SETPGID),
            ("_setsid", libsys_fn::SETSID),
            ("_getpgid", libsys_fn::GETPGID),
            ("_getsid", libsys_fn::GETSID),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index), "{symbol}");
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "{symbol} index inside the libSystem range"
            );
        }
        // Darwin constants pinned (sys/errno.h, limits.h).
        assert_eq!(EPERM, 1);
        assert_eq!(ESRCH, 3);
        // Deliberately still ENOSYS, never guessed.
        for name in ["kevent_qos", "mach_vm_map", "getattrlistat", "fstatat64"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let pid = std::process::id() as i64;
        assert!(pid > 1, "guest pid {pid} is not pid 1");
        let pid = pid as u64;
        const UNKNOWN: u64 = i32::MAX as u64;

        // Seeded under pid 1: parent group and session,
        // neither leader, consistent with getppid == 1.
        assert_eq!(call(&mut core, libsys_fn::GETPGRP, [0; 9]), 1);
        assert_eq!(
            call(&mut core, libsys_fn::GETPGID, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            1
        );
        assert_eq!(
            call(&mut core, libsys_fn::GETPGID, [pid, 0, 0, 0, 0, 0, 0, 0, 0]),
            1
        );
        assert_eq!(
            call(&mut core, libsys_fn::GETPGID, [1, 0, 0, 0, 0, 0, 0, 0, 0]),
            1
        );
        assert_eq!(
            call(&mut core, libsys_fn::GETSID, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            1
        );
        assert_eq!(
            call(&mut core, libsys_fn::GETSID, [1, 0, 0, 0, 0, 0, 0, 0, 0]),
            1
        );
        // Unknown pids are ESRCH on both queries.
        for index in [libsys_fn::GETPGID, libsys_fn::GETSID] {
            assert_eq!(
                call(&mut core, index, [UNKNOWN, 0, 0, 0, 0, 0, 0, 0, 0]),
                -1,
                "index {index}"
            );
            assert_eq!(errno(&cell, &mut core), ESRCH, "index {index}");
        }
        // setpgid edges before any move: negative pgid
        // EINVAL, unknown target and moving the parent
        // ESRCH, joining a group that does not exist in
        // the session EPERM.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETPGID,
                [0, u64::MAX, 0, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
        for target in [UNKNOWN, 1] {
            assert_eq!(
                call(
                    &mut core,
                    libsys_fn::SETPGID,
                    [target, 0, 0, 0, 0, 0, 0, 0, 0]
                ),
                -1,
                "target {target}"
            );
            assert_eq!(errno(&cell, &mut core), ESRCH, "target {target}");
        }
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETPGID,
                [0, 424242, 0, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EPERM);
        // Own group, then setsid is refused for a group
        // leader; rejoining pid 1's group in the same
        // session works, and setsid then succeeds once.
        assert_eq!(
            call(&mut core, libsys_fn::SETPGID, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(call(&mut core, libsys_fn::GETPGRP, [0; 9]), pid as i64);
        assert_eq!(call(&mut core, libsys_fn::SETSID, [0; 9]), -1);
        assert_eq!(errno(&cell, &mut core), EPERM);
        assert_eq!(
            call(&mut core, libsys_fn::SETPGID, [0, 1, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(call(&mut core, libsys_fn::GETPGRP, [0; 9]), 1);
        assert_eq!(call(&mut core, libsys_fn::SETSID, [0; 9]), pid as i64);
        assert_eq!(call(&mut core, libsys_fn::GETPGRP, [0; 9]), pid as i64);
        assert_eq!(
            call(&mut core, libsys_fn::GETSID, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            pid as i64
        );
        // A session leader can neither setsid again nor
        // be moved to another group.
        assert_eq!(call(&mut core, libsys_fn::SETSID, [0; 9]), -1);
        assert_eq!(errno(&cell, &mut core), EPERM);
        assert_eq!(
            call(&mut core, libsys_fn::SETPGID, [0, 1, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EPERM);

        // Supplementary groups: size 0 answers the count
        // with a NULL pointer, a full buffer reads the
        // round2 identity set back as u32 gid_t values.
        let buf = core.data_alloc(64, 8);
        assert_eq!(
            call(&mut core, libsys_fn::GETGROUPS, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            3
        );
        assert_eq!(
            call(
                &mut core,
                libsys_fn::GETGROUPS,
                [3, buf, 0, 0, 0, 0, 0, 0, 0]
            ),
            3
        );
        let bytes = guest_bytes(&core, buf, 12);
        let groups: Vec<u32> = bytes
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
            .collect();
        assert_eq!(groups, vec![20, 12, 61]);
        // Undersized and negative sizes EINVAL, NULL
        // with a usable size EFAULT.
        for (size, want) in [(2u64, EINVAL), (u64::MAX, EINVAL)] {
            assert_eq!(
                call(
                    &mut core,
                    libsys_fn::GETGROUPS,
                    [size, buf, 0, 0, 0, 0, 0, 0, 0]
                ),
                -1,
                "size {size}"
            );
            assert_eq!(errno(&cell, &mut core), want, "size {size}");
        }
        assert_eq!(
            call(&mut core, libsys_fn::GETGROUPS, [3, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EFAULT);
        // setgroups validates then refuses: the guest
        // identity is not the superuser, so even an
        // empty set is EPERM and the groups never move.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETGROUPS,
                [1, buf, 0, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EPERM);
        assert_eq!(
            call(&mut core, libsys_fn::SETGROUPS, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EPERM);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETGROUPS,
                [17, buf, 0, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
        assert_eq!(
            call(&mut core, libsys_fn::SETGROUPS, [1, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EFAULT);
        assert_eq!(
            call(&mut core, libsys_fn::GETGROUPS, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            3
        );
    }

    #[test]
    fn itimer_family_symbols_and_guest_round_trip() {
        // setitimer/getitimer (83/86) had no alias and
        // answered ENOSYS; both now resolve inside the
        // libSystem range.
        for (symbol, index) in [
            ("_setitimer", libsys_fn::SETITIMER),
            ("_getitimer", libsys_fn::GETITIMER),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index), "{symbol}");
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "{symbol} index inside the libSystem range"
            );
        }
        // Deliberately still ENOSYS, never guessed.
        for name in ["kevent_qos", "mach_vm_map", "getattrlistat", "fstatat64"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        // itimerval helpers: interval then value, each
        // (i64 sec, i32 usec, i32 padding).
        let put_ival = |core: &mut BridgeCore,
                        addr: u64,
                        interval: (i64, i32),
                        value: (i64, i32),
                        padding: i32| {
            let mut b = [0u8; 32];
            b[0..8].copy_from_slice(&interval.0.to_le_bytes());
            b[8..12].copy_from_slice(&interval.1.to_le_bytes());
            b[12..16].copy_from_slice(&padding.to_le_bytes());
            b[16..24].copy_from_slice(&value.0.to_le_bytes());
            b[24..28].copy_from_slice(&value.1.to_le_bytes());
            b[28..32].copy_from_slice(&padding.to_le_bytes());
            put_bytes(core, addr, &b);
        };
        let get_ival = |core: &BridgeCore, addr: u64| -> ((i64, i32), (i64, i32)) {
            let b = guest_bytes(core, addr, 32);
            assert_eq!(b.len(), 32);
            assert_eq!(&b[12..16], &[0, 0, 0, 0], "interval padding zeroed");
            assert_eq!(&b[28..32], &[0, 0, 0, 0], "value padding zeroed");
            (
                (
                    i64::from_le_bytes(b[0..8].try_into().unwrap()),
                    i32::from_le_bytes(b[8..12].try_into().unwrap()),
                ),
                (
                    i64::from_le_bytes(b[16..24].try_into().unwrap()),
                    i32::from_le_bytes(b[24..28].try_into().unwrap()),
                ),
            )
        };
        let buf = core.data_alloc(256, 8);
        let (new, old, out) = (buf, buf + 64, buf + 128);
        const REAL: u64 = 0;
        const VIRTUAL: u64 = 1;
        const PROF: u64 = 2;

        // Fresh timers read back disarmed and zero.
        for which in [REAL, VIRTUAL, PROF] {
            assert_eq!(
                call(&mut core, libsys_fn::GETITIMER, [which, out, 0, 0, 0, 0, 0, 0, 0]),
                0
            );
            assert_eq!(get_ival(&core, out), ((0, 0), (0, 0)));
        }
        // Selector checked before any copy: bad and
        // negative selectors are EINVAL even with a
        // NULL out pointer; a good selector with NULL
        // is EFAULT.
        for which in [3u64, u64::MAX] {
            assert_eq!(
                call(&mut core, libsys_fn::GETITIMER, [which, 0, 0, 0, 0, 0, 0, 0, 0]),
                -1
            );
            assert_eq!(errno(&cell, &mut core), EINVAL);
            assert_eq!(
                call(
                    &mut core,
                    libsys_fn::SETITIMER,
                    [which, new, old, 0, 0, 0, 0, 0, 0]
                ),
                -1
            );
            assert_eq!(errno(&cell, &mut core), EINVAL);
        }
        assert_eq!(
            call(&mut core, libsys_fn::GETITIMER, [REAL, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EFAULT);

        // Arm REAL: interval 2.5s, value 5.25s, padding
        // garbage ignored. Old value is the disarmed
        // zero; getitimer shows the exact interval and
        // a remaining value just under 5.25s.
        put_ival(&mut core, new, (2, 500_000), (5, 250_000), -1);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETITIMER,
                [REAL, new, old, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(get_ival(&core, old), ((0, 0), (0, 0)));
        assert_eq!(
            call(&mut core, libsys_fn::GETITIMER, [REAL, out, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        let (interval, value) = get_ival(&core, out);
        assert_eq!(interval, (2, 500_000));
        let remaining_us = value.0 * 1_000_000 + value.1 as i64;
        assert!(
            (5_000_000..=5_250_000).contains(&remaining_us),
            "remaining {remaining_us}us"
        );
        // NULL new value is a pure query: old returned,
        // timer not disarmed.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETITIMER,
                [REAL, 0, old, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(get_ival(&core, old).0, (2, 500_000));
        assert!(get_ival(&core, old).1 .0 >= 5);
        // Invalid new value (usec at the bound) is
        // EINVAL, old already returned, timer unchanged.
        put_ival(&mut core, new, (9, 0), (9, 1_000_000), 0);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETITIMER,
                [REAL, new, old, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
        assert_eq!(get_ival(&core, old).0, (2, 500_000));
        assert_eq!(
            call(&mut core, libsys_fn::GETITIMER, [REAL, out, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(get_ival(&core, out).0, (2, 500_000));
        // Unmapped new pointer faults before the old
        // buffer is touched: sentinel survives.
        put_bytes(&mut core, old, &[0x5a; 32]);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETITIMER,
                [REAL, 0xdead_0000, old, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EFAULT);
        assert_eq!(guest_bytes(&core, old, 32), vec![0x5a; 32]);

        // Expiry past the deadline reschedules the
        // periodic timer: armed 5.25s with a 2.5s
        // interval, advancing the session clock 6s
        // leaves roughly 1.75s to the next period, not
        // a stale zero. (Signal delivery is the
        // documented limit; the state is real.)
        cell.borrow_mut()
            .libsys
            .clock
            .advance_virtual_ns(6_000_000_000);
        assert_eq!(
            call(&mut core, libsys_fn::GETITIMER, [REAL, out, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        let (interval, value) = get_ival(&core, out);
        assert_eq!(interval, (2, 500_000));
        let remaining_us = value.0 * 1_000_000 + value.1 as i64;
        assert!(
            (1_500_000..=1_750_000).contains(&remaining_us),
            "rescheduled remaining {remaining_us}us"
        );
        // One-shot VIRTUAL disarms at expiry.
        put_ival(&mut core, new, (0, 0), (1, 0), 0);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETITIMER,
                [VIRTUAL, new, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        cell.borrow_mut()
            .libsys
            .clock
            .advance_virtual_ns(2_000_000_000);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::GETITIMER,
                [VIRTUAL, out, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(get_ival(&core, out), ((0, 0), (0, 0)));
        // Zero it_value disarms REAL whatever the
        // interval says.
        put_ival(&mut core, new, (7, 0), (0, 0), 0);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETITIMER,
                [REAL, new, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::GETITIMER, [REAL, out, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(get_ival(&core, out).1, (0, 0));
    }

    #[test]
    fn audit_family_symbols_and_guest_round_trip() {
        // getauid/setauid/getaudit_addr/setaudit_addr
        // (353/354/357/358) had no alias and answered
        // ENOSYS; all four now resolve inside the
        // libSystem range.
        for (symbol, index) in [
            ("_getauid", libsys_fn::GETAUID),
            ("_setauid", libsys_fn::SETAUID),
            ("_getaudit_addr", libsys_fn::GETAUDIT_ADDR),
            ("_setaudit_addr", libsys_fn::SETAUDIT_ADDR),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index), "{symbol}");
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "{symbol} index inside the libSystem range"
            );
        }
        // Deliberately still ENOSYS, never guessed: no
        // audit daemon or record sink, and the legacy
        // getaudit/setaudit slots are enosys.
        for name in [
            "audit",
            "auditon",
            "auditctl",
            "getaudit",
            "setaudit",
            "kevent_qos",
            "mach_vm_map",
            "getattrlistat",
            "fstatat64",
        ] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let word_at = |core: &BridgeCore, addr: u64| -> u32 {
            u32::from_le_bytes(guest_bytes(core, addr, 4).try_into().unwrap())
        };
        let buf = core.data_alloc(256, 8);
        let (auid_buf, info_buf) = (buf, buf + 64);

        // Unset audit uid reads -1 through getauid and
        // as word 0 of auditinfo_addr; the other nine
        // words (masks, terminal, asid, flags) are 0.
        put_bytes(&mut core, auid_buf, &123u32.to_le_bytes());
        assert_eq!(
            call(&mut core, libsys_fn::GETAUID, [auid_buf, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(word_at(&core, auid_buf), u32::MAX);
        put_bytes(&mut core, info_buf, &[0x5a; 40]);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::GETAUDIT_ADDR,
                [info_buf, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        let info = guest_bytes(&core, info_buf, 40);
        assert_eq!(&info[0..4], &u32::MAX.to_le_bytes());
        assert_eq!(&info[4..40], &[0u8; 36]);

        // Pointer validation first on every call:
        // NULL, misaligned, and unmapped are EFAULT,
        // including on the setters (not EPERM).
        for index in [
            libsys_fn::GETAUID,
            libsys_fn::SETAUID,
            libsys_fn::GETAUDIT_ADDR,
            libsys_fn::SETAUDIT_ADDR,
        ] {
            for addr in [0u64, buf + 2, 0xdead_0000] {
                assert_eq!(
                    call(&mut core, index, [addr, 0, 0, 0, 0, 0, 0, 0, 0]),
                    -1,
                    "index {index} addr {addr:#x}"
                );
                assert_eq!(errno(&cell, &mut core), EFAULT);
            }
        }

        // The guest identity (501) is not the
        // superuser: both setters answer EPERM with a
        // readable pointer and change nothing, even
        // setting the value already held.
        put_bytes(&mut core, auid_buf, &777u32.to_le_bytes());
        assert_eq!(
            call(&mut core, libsys_fn::SETAUID, [auid_buf, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EPERM);
        put_bytes(&mut core, auid_buf, &u32::MAX.to_le_bytes());
        assert_eq!(
            call(&mut core, libsys_fn::SETAUID, [auid_buf, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EPERM);
        let mut wanted = [0u8; 40];
        wanted[0..4].copy_from_slice(&777u32.to_le_bytes());
        wanted[4..8].copy_from_slice(&5u32.to_le_bytes());
        put_bytes(&mut core, info_buf, &wanted);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETAUDIT_ADDR,
                [info_buf, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EPERM);

        // State untouched by the refused setters.
        assert_eq!(
            call(&mut core, libsys_fn::GETAUID, [auid_buf, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(word_at(&core, auid_buf), u32::MAX);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::GETAUDIT_ADDR,
                [info_buf, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        let info = guest_bytes(&core, info_buf, 40);
        assert_eq!(&info[0..4], &u32::MAX.to_le_bytes());
        assert_eq!(&info[4..40], &[0u8; 36]);
    }

    #[test]
    fn getfsstat_family_symbols_and_guest_round_trip() {
        // getfsstat/getfsstat64 (18/347) and the
        // getmntinfo family had no alias and answered
        // ENOSYS; statfs/fstatfs were already wired.
        for (symbol, index) in [
            ("_getfsstat", libsys_fn::GETFSSTAT),
            ("_getfsstat64", libsys_fn::GETFSSTAT64),
            ("_getmntinfo", libsys_fn::GETMNTINFO),
            ("_getmntinfo64", libsys_fn::GETMNTINFO64),
            ("_getmntinfo_r_np", libsys_fn::GETMNTINFO_R_NP),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index), "{symbol}");
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "{symbol} index inside the libSystem range"
            );
        }
        // Deliberately still ENOSYS, never guessed:
        // the guest cannot mount or unmount, and
        // there is no file-handle mount lookup.
        for name in ["mount", "unmount", "getfh", "fsgetpath", "audit", "kevent_qos"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let buf = core.data_alloc(8192, 8);

        // NULL buffer is the count query: one guest
        // volume. Bad flags are EINVAL.
        assert_eq!(
            call(&mut core, libsys_fn::GETFSSTAT, [0, 0, 2, 0, 0, 0, 0, 0, 0]),
            1
        );
        assert_eq!(
            call(&mut core, libsys_fn::GETFSSTAT64, [0, 0, 9, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);

        // One entry fits and matches the statfs view:
        // fstype apfs at 64, mount point "/" at 80,
        // nonzero block size and total blocks.
        put_bytes(&mut core, buf, &[0x5a; 2168]);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::GETFSSTAT,
                [buf, 2168, 1, 0, 0, 0, 0, 0, 0]
            ),
            1
        );
        let entry = guest_bytes(&core, buf, 2168);
        assert_eq!(&entry[64..69], b"apfs\0");
        assert_eq!(&entry[80..82], b"/\0");
        assert!(u32::from_le_bytes(entry[0..4].try_into().unwrap()) > 0);
        assert!(u64::from_le_bytes(entry[8..16].try_into().unwrap()) > 0);

        // Too-small buffer returns 0 entries;
        // negative bufsize EINVAL; misaligned and
        // unmapped buffers EFAULT.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::GETFSSTAT,
                [buf, 100, 2, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(
            call(
                &mut core,
                libsys_fn::GETFSSTAT,
                [buf, u64::MAX, 2, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
        for addr in [buf + 2, 0xdead_0000] {
            assert_eq!(
                call(
                    &mut core,
                    libsys_fn::GETFSSTAT64,
                    [addr, 2168, 2, 0, 0, 0, 0, 0, 0]
                ),
                -1
            );
            assert_eq!(errno(&cell, &mut core), EFAULT);
        }

        // getmntinfo hands back the same one entry
        // through its out-pointer; bad out-pointers
        // are EFAULT before flags are read.
        for index in [
            libsys_fn::GETMNTINFO,
            libsys_fn::GETMNTINFO64,
            libsys_fn::GETMNTINFO_R_NP,
        ] {
            let out = buf + 4096;
            put_bytes(&mut core, out, &0u64.to_le_bytes());
            assert_eq!(call(&mut core, index, [out, 2, 0, 0, 0, 0, 0, 0, 0]), 1);
            let ptr = u64::from_le_bytes(
                guest_bytes(&core, out, 8).try_into().unwrap(),
            );
            assert_ne!(ptr, 0);
            let entry = guest_bytes(&core, ptr, 2168);
            assert_eq!(&entry[64..69], b"apfs\0");
            assert_eq!(&entry[80..82], b"/\0");
            for addr in [0u64, buf + 2, 0xdead_0000] {
                assert_eq!(
                    call(&mut core, index, [addr, 9, 0, 0, 0, 0, 0, 0, 0]),
                    -1
                );
                assert_eq!(errno(&cell, &mut core), EFAULT);
            }
        }
    }

    #[test]
    fn fsctl_quotactl_symbols_and_guest_round_trip() {
        // fsctl (242) / quotactl (165) were aliased
        // to ENOSYS_FAIL; now they validate like
        // Darwin and answer honestly: no fsctl
        // surface and no quota system exist here, so
        // known commands on the guest volume are
        // ENOTSUP, never faked success, never EDQUOT.
        for (symbol, index) in [
            ("_fsctl", libsys_fn::FSCTL),
            ("_quotactl", libsys_fn::QUOTACTL),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index), "{symbol}");
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index),
                "{symbol} index inside the libSystem range"
            );
        }
        // Neighbors stay ENOSYS, never guessed: the
        // guest cannot mount or unmount, and there
        // is no file-handle mount lookup.
        for name in ["mount", "unmount", "getfh", "fsgetpath"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let buf = core.data_alloc(8192, 8);
        let root = buf;
        put_bytes(&mut core, root, b"/\0");
        let missing = buf + 64;
        put_bytes(&mut core, missing, b"/no-such-volume-xyz\0");
        let data = buf + 128;

        // fsctl: pointer validation first (NULL and
        // unmapped path, unmapped buffer), missing
        // path ENOENT, any request on the guest
        // volume ENOTSUP.
        for (x, want) in [
            ([0, 0, 0, 0, 0, 0, 0, 0, 0], EFAULT),
            ([0xdead_0000, 0, 0, 0, 0, 0, 0, 0, 0], EFAULT),
            ([root, 0, 0xdead_0000, 0, 0, 0, 0, 0, 0], EFAULT),
            ([missing, 0, 0, 0, 0, 0, 0, 0, 0], ENOENT),
            ([root, 0, 0, 0, 0, 0, 0, 0, 0], ENOTSUP),
            ([root, 0xdead_beef, data, 0, 0, 0, 0, 0, 0], ENOTSUP),
        ] {
            assert_eq!(call(&mut core, libsys_fn::FSCTL, x), -1);
            assert_eq!(errno(&cell, &mut core), want);
        }

        // quotactl: pointers first even with an
        // unknown command, missing path ENOENT,
        // unknown command/type EINVAL, data commands
        // need addr, known commands ENOTSUP (and
        // never EDQUOT 69: no quota system here).
        for (x, want) in [
            ([0, 0x7f00, 501, 0, 0, 0, 0, 0, 0], EFAULT),
            ([0xdead_0000, 0x0300, 501, data, 0, 0, 0, 0, 0], EFAULT),
            ([root, 0x0300, 501, 0xdead_0000, 0, 0, 0, 0, 0], EFAULT),
            ([missing, 0x0300, 501, data, 0, 0, 0, 0, 0], ENOENT),
            ([root, 0x7f00, 501, data, 0, 0, 0, 0, 0], EINVAL),
            ([root, 0x0307, 501, data, 0, 0, 0, 0, 0], EINVAL),
            ([root, 0x0300, 501, 0, 0, 0, 0, 0, 0], EFAULT),
            ([root, 0x0300, 501, data, 0, 0, 0, 0, 0], ENOTSUP),
            ([root, 0x0401, 501, data, 0, 0, 0, 0, 0], ENOTSUP),
            ([root, 0x0100, 0, data, 0, 0, 0, 0, 0], ENOTSUP),
            ([root, 0x0600, 0, 0, 0, 0, 0, 0, 0], ENOTSUP),
        ] {
            assert_eq!(call(&mut core, libsys_fn::QUOTACTL, x), -1);
            let got = errno(&cell, &mut core);
            assert_eq!(got, want);
            assert_ne!(got, 69, "never EDQUOT");
        }
    }
    #[test]
    fn kevent64_symbol_and_guest_round_trip() {
        // kevent64 (369) had no alias and answered
        // ENOSYS; the svc gate's six carry kq through
        // flags and timeout is never waited on.
        // kevent_qos/kevent_id stay ENOSYS: flags is
        // the eighth argument and kevent_qos_s is
        // unverified on this bridge.
        assert_eq!(
            libsys_fn_for_symbol("_kevent64"),
            Some(libsys_fn::KEVENT64)
        );
        assert!(
            (libsys_fn::FIRST..=libsys_fn::LAST).contains(&libsys_fn::KEVENT64),
            "kevent64 index inside the libSystem range"
        );
        for name in ["kevent_qos", "kevent_id"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        use darwin_kernel::events::{EVFILT_READ, EVFILT_USER, EV_ADD, EV_ERROR, EV_RECEIPT};
        use darwin_kernel::round8::Kevent64;
        let buf = core.data_alloc(8192, 8);
        let changes = buf;
        let events = buf + 1024;
        let put_change = |core: &mut BridgeCore, at: u64, ev: Kevent64| {
            put_bytes(core, at, &ev.encode8());
        };
        let get_event = |core: &BridgeCore, at: u64| -> Kevent64 {
            Kevent64::decode8(&guest_bytes(core, at, 48)).unwrap()
        };
        let kq = call(&mut core, libsys_fn::KQUEUE, [0; 9]) as u64;
        assert!(kq > 0);

        // Pointer validation first, even with bad
        // flags: NULL/misaligned/unmapped changelist,
        // eventlist, and timeout are EFAULT.
        put_change(
            &mut core,
            changes,
            Kevent64 {
                ext: [11, 22],
                ..Kevent64::new(7, EVFILT_USER, EV_ADD | EV_RECEIPT)
            },
        );
        for (x, want) in [
            ([kq, 0, 1, events, 4, 0x200, 0, 0, 0], EFAULT),
            ([kq, changes + 2, 1, events, 4, 0, 0, 0, 0], EFAULT),
            ([kq, 0xdead_0000, 1, events, 4, 0, 0, 0, 0], EFAULT),
            ([kq, changes, 1, 0, 4, 0, 0, 0, 0], EFAULT),
            ([kq, changes, 1, events + 2, 4, 0, 0, 0, 0], EFAULT),
            ([kq, changes, 1, 0xdead_0000, 4, 0, 0, 0, 0], EFAULT),
            ([kq, changes, 1, events, 4, 0, 0xdead_0000, 0, 0], EFAULT),
            // Bad flags and counts are EINVAL: outside
            // KEVENT_FLAG_USER, both dynamic bits,
            // MUST_NOT_EXIST, WORKQ on a plain queue,
            // negative counts.
            ([kq, changes, 1, events, 4, 0x200, 0, 0, 0], EINVAL),
            ([kq, changes, 1, events, 4, 0x60_000, 0, 0, 0], EINVAL),
            ([kq, changes, 1, events, 4, 0x40_000, 0, 0, 0], EINVAL),
            ([kq, changes, 1, events, 4, 0x20, 0, 0, 0], EINVAL),
            ([kq, changes, u64::MAX, events, 4, 0, 0, 0, 0], EINVAL),
            ([kq, changes, 1, events, u64::MAX, 0, 0, 0, 0], EINVAL),
            // Then the kqueue: unknown fd EBADF.
            ([9999, changes, 1, events, 4, 0, 0, 0, 0], EBADF),
        ] {
            assert_eq!(call(&mut core, libsys_fn::KEVENT64, x), -1);
            assert_eq!(errno(&cell, &mut core), want);
        }

        // Receipt round trip: EV_ERROR, udata and ext
        // echo the changelist; no event is invented
        // for the untriggered user filter.
        let mut change = Kevent64::new(7, EVFILT_USER, EV_ADD | EV_RECEIPT);
        change.udata = 0x1234;
        change.ext = [11, 22];
        put_change(&mut core, changes, change);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::KEVENT64,
                [kq, changes, 1, events, 4, 0x20_000, 0, 0, 0]
            ),
            1
        );
        let ev = get_event(&core, events);
        assert_eq!((ev.ident, ev.filter, ev.flags), (7, EVFILT_USER, EV_ERROR));
        assert_eq!((ev.data, ev.udata, ev.ext), (0, 0x1234, [11, 22]));
        assert_eq!(
            call(
                &mut core,
                libsys_fn::KEVENT64,
                [kq, 0, 0, events, 4, 1, 0, 0, 0]
            ),
            0
        );

        // Real readiness: a pipe with 3 bytes fires
        // EVFILT_READ with data 3 through the same
        // core kevent uses; delivered ext is zero
        // (the core does not retain it).
        let pipefds = buf + 2048;
        assert_eq!(
            call(&mut core, libsys_fn::PIPE, [pipefds, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        let pair = u64::from_le_bytes(guest_bytes(&core, pipefds, 8).try_into().unwrap());
        let (read_fd, write_fd) = (pair & 0xffff_ffff, pair >> 32);
        let payload = buf + 2112;
        put_bytes(&mut core, payload, b"abc");
        assert_eq!(
            call(
                &mut core,
                libsys_fn::WRITE,
                [write_fd, payload, 3, 0, 0, 0, 0, 0, 0]
            ),
            3
        );
        // A non-kqueue descriptor is EINVAL.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::KEVENT64,
                [read_fd, 0, 0, events, 4, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
        let mut change = Kevent64::new(read_fd, EVFILT_READ, EV_ADD);
        change.udata = 0x99;
        change.ext = [5, 6];
        put_change(&mut core, changes, change);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::KEVENT64,
                [kq, changes, 1, events, 4, 0, 0, 0, 0]
            ),
            1
        );
        let ev = get_event(&core, events);
        assert_eq!((ev.ident, ev.filter, ev.data), (read_fd, EVFILT_READ, 3));
        assert_eq!((ev.udata, ev.ext), (0x99, [0, 0]));

        // ERROR_EVENTS returns receipts only, even
        // with the pipe still readable; STACK_DATA
        // reverses the output order.
        let mut change = Kevent64::new(8, EVFILT_USER, EV_ADD | EV_RECEIPT);
        change.udata = 8;
        put_change(&mut core, changes, change);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::KEVENT64,
                [kq, changes, 1, events, 4, 2, 0, 0, 0]
            ),
            1
        );
        assert_eq!(get_event(&core, events).ident, 8);
        for (i, ident) in [9u64, 10].iter().enumerate() {
            put_change(
                &mut core,
                changes + (i as u64) * 48,
                Kevent64::new(*ident, EVFILT_USER, EV_ADD | EV_RECEIPT),
            );
        }
        assert_eq!(
            call(
                &mut core,
                libsys_fn::KEVENT64,
                [kq, changes, 2, events, 2, 8, 0, 0, 0]
            ),
            2
        );
        assert_eq!(get_event(&core, events).ident, 10);
        assert_eq!(get_event(&core, events + 48).ident, 9);
    }

    #[test]
    fn proc_pidinfo_symbol_and_guest_round_trip() {
        // proc_pidinfo had no alias and answered
        // ENOSYS despite the darwin-kernel proc_info
        // core. The other libproc entry points stay
        // ENOSYS: their flavors are unmodelled.
        assert_eq!(
            libsys_fn_for_symbol("_proc_pidinfo"),
            Some(libsys_fn::PROC_PIDINFO)
        );
        assert!(
            (libsys_fn::FIRST..=libsys_fn::LAST)
                .contains(&libsys_fn::PROC_PIDINFO),
            "proc_pidinfo index inside the libSystem range"
        );
        for name in [
            "proc_name",
            "proc_pidpath",
            "proc_listpids",
            "proc_pidfdinfo",
            "mount",
            "unmount",
            "getfh",
            "fsgetpath",
        ] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let buf = core.data_alloc(8192, 8);
        let pid = std::process::id() as u64;
        // Identity agrees with the bridge getpid.
        assert_eq!(call(&mut core, libsys_fn::GETPID, [0; 9]), pid as i64);
        let u32_at = |core: &BridgeCore, at: u64| -> u32 {
            u32::from_le_bytes(guest_bytes(core, at, 4).try_into().unwrap())
        };

        // Pointer validation first, even for a bad
        // pid/flavor: NULL/misaligned/unmapped buffer
        // with a positive buffersize is EFAULT.
        for x in [
            [999_999, 99, 0, 0, 232, 0, 0, 0, 0],
            [pid, 3, 0, buf + 2, 232, 0, 0, 0, 0],
            [pid, 3, 0, 0xdead_0000, 232, 0, 0, 0, 0],
        ] {
            assert_eq!(call(&mut core, libsys_fn::PROC_PIDINFO, x), -1);
            assert_eq!(errno(&cell, &mut core), EFAULT);
        }
        // Then kernel order: unknown pid ESRCH,
        // unknown flavor EINVAL, short buffer ENOMEM
        // with nothing written.
        put_bytes(&mut core, buf, &[0xa5u8; 232]);
        for (x, want) in [
            ([999_999, 3, 0, buf, 232, 0, 0, 0, 0], ESRCH),
            ([pid, 99, 0, buf, 232, 0, 0, 0, 0], EINVAL),
            ([pid, 3, 0, buf, 135, 0, 0, 0, 0], ENOMEM),
            ([pid, 2, 0, buf, 0, 0, 0, 0, 0], ENOMEM),
            ([pid, 2, 0, buf, u64::MAX, 0, 0, 0, 0], ENOMEM),
        ] {
            assert_eq!(call(&mut core, libsys_fn::PROC_PIDINFO, x), -1);
            assert_eq!(errno(&cell, &mut core), want);
        }
        assert!(
            guest_bytes(&core, buf, 232).iter().all(|b| *b == 0xa5),
            "refusals write nothing"
        );

        // Round trip, all three flavors; the combined
        // flavor agrees byte for byte with the singles
        // and a larger buffer keeps its tail.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::PROC_PIDINFO,
                [pid, 3, 0, buf, 4096, 0, 0, 0, 0]
            ),
            136
        );
        let bsd = guest_bytes(&core, buf, 136);
        assert_eq!(u32_at(&core, buf + 12), pid as u32, "pbi_pid");
        assert_eq!(u32_at(&core, buf + 16), 1, "pbi_ppid");
        assert_eq!(u32_at(&core, buf + 20), 501, "pbi_uid");
        assert_eq!(u32_at(&core, buf + 24), 20, "pbi_gid");
        assert_eq!(guest_bytes(&core, buf + 136, 8), vec![0xa5; 8]);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::PROC_PIDINFO,
                [pid, 4, 0, buf + 1024, 96, 0, 0, 0, 0]
            ),
            96
        );
        let task = guest_bytes(&core, buf + 1024, 96);
        assert_eq!(u32_at(&core, buf + 1024 + 84), 1, "pti_threadnum");
        assert_eq!(
            call(
                &mut core,
                libsys_fn::PROC_PIDINFO,
                [pid, 2, 0, buf + 2048, 232, 0, 0, 0, 0]
            ),
            232
        );
        assert_eq!(guest_bytes(&core, buf + 2048, 136), bsd);
        assert_eq!(guest_bytes(&core, buf + 2048 + 136, 96), task);
    }

    #[test]
    fn memorystatus_get_level_symbol_and_guest_round_trip() {
        // memorystatus_get_level had no alias and
        // answered ENOSYS despite the jetsam core.
        // memorystatus_control stays ENOSYS: its
        // flavors control other processes.
        assert_eq!(
            libsys_fn_for_symbol("_memorystatus_get_level"),
            Some(libsys_fn::MEMORYSTATUS_GET_LEVEL)
        );
        assert!(
            (libsys_fn::FIRST..=libsys_fn::LAST)
                .contains(&libsys_fn::MEMORYSTATUS_GET_LEVEL),
            "memorystatus index inside the libSystem range"
        );
        for name in [
            "memorystatus_control",
            "proc_name",
            "proc_pidpath",
            "mount",
            "unmount",
        ] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let buf = core.data_alloc(256, 8);

        // Pointer validation first: NULL, misaligned,
        // and unmapped level pointers are EFAULT.
        for x in [
            [0, 0, 0, 0, 0, 0, 0, 0, 0],
            [buf + 2, 0, 0, 0, 0, 0, 0, 0, 0],
            [0xdead_0000, 0, 0, 0, 0, 0, 0, 0, 0],
        ] {
            assert_eq!(
                call(&mut core, libsys_fn::MEMORYSTATUS_GET_LEVEL, x),
                -1
            );
            assert_eq!(errno(&cell, &mut core), EFAULT);
        }

        // Round trip: returns 0, writes a u32 level
        // in 0..=100, tail untouched. The value is
        // sampled live from the host, so only the
        // range is asserted, never an exact figure.
        put_bytes(&mut core, buf, &[0xa5u8; 16]);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::MEMORYSTATUS_GET_LEVEL,
                [buf, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        let level = u32::from_le_bytes(
            guest_bytes(&core, buf, 4).try_into().unwrap(),
        );
        assert!(level <= 100, "level {level} in 0..=100");
        assert_eq!(guest_bytes(&core, buf + 4, 8), vec![0xa5; 8]);
    }

    #[test]
    fn priority_symbols_and_guest_round_trip() {
        // getpriority/setpriority/nice had no alias
        // and answered ENOSYS. ledger stays ENOSYS:
        // its pointer-argument flavors are not the
        // darwin-kernel credit/debit core.
        for (symbol, index) in [
            ("_getpriority", libsys_fn::GETPRIORITY),
            ("_setpriority", libsys_fn::SETPRIORITY),
            ("_nice", libsys_fn::NICE),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        for name in ["ledger", "memorystatus_control", "kevent_qos"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let args = |a: i32, b: i32, c: i32| -> [u64; 9] {
            [a as i64 as u64, b as i64 as u64, c as i64 as u64, 0, 0, 0, 0, 0, 0]
        };

        // Seeded from the host: in Darwin range.
        let start = call(&mut core, libsys_fn::GETPRIORITY, args(0, 0, 0));
        assert!((-20..=20).contains(&start), "nice {start}");
        // Same target by pid, group, and user.
        let pid = std::process::id() as i32;
        assert_eq!(call(&mut core, libsys_fn::GETPRIORITY, args(0, pid, 0)), start);
        assert_eq!(call(&mut core, libsys_fn::GETPRIORITY, args(1, 0, 0)), start);
        assert_eq!(call(&mut core, libsys_fn::GETPRIORITY, args(2, 501, 0)), start);
        // Invalid which is EINVAL; unknown who ESRCH.
        assert_eq!(call(&mut core, libsys_fn::GETPRIORITY, args(3, 0, 0)), -1);
        assert_eq!(errno(&cell, &mut core), EINVAL);
        assert_eq!(call(&mut core, libsys_fn::GETPRIORITY, args(0, pid + 999_999, 0)), -1);
        assert_eq!(errno(&cell, &mut core), ESRCH);

        // Raising the value (lowering priority) works
        // and clamps at 20; lowering it back needs
        // privilege, so EACCES and no movement.
        assert_eq!(call(&mut core, libsys_fn::SETPRIORITY, args(0, 0, 99)), 0);
        assert_eq!(call(&mut core, libsys_fn::GETPRIORITY, args(0, 0, 0)), 20);
        assert_eq!(call(&mut core, libsys_fn::SETPRIORITY, args(0, 0, 0)), -1);
        assert_eq!(errno(&cell, &mut core), EACCES);
        assert_eq!(call(&mut core, libsys_fn::GETPRIORITY, args(0, 0, 0)), 20);
        // nice(0) reads back; nice(-1) is EACCES.
        assert_eq!(call(&mut core, libsys_fn::NICE, args(0, 0, 0)), 20);
        assert_eq!(call(&mut core, libsys_fn::NICE, args(-1, 0, 0)), -1);
        assert_eq!(errno(&cell, &mut core), EACCES);
    }

    #[test]
    fn login_symbols_and_guest_round_trip() {
        // getlogin/getlogin_r/setlogin had no alias
        // and answered ENOSYS. Load and process-time
        // accounting stay ENOSYS: no such model.
        for (symbol, index) in [
            ("_getlogin", libsys_fn::GETLOGIN),
            ("_getlogin_r", libsys_fn::GETLOGIN_R),
            ("_setlogin", libsys_fn::SETLOGIN),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        for name in ["ledger", "memorystatus_control"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let args = |a: u64, b: u64| -> [u64; 9] {
            [a, b, 0, 0, 0, 0, 0, 0, 0]
        };

        // getlogin: static buffer, same pointer on
        // repeat, holds the guest identity mobile.
        let addr = call(&mut core, libsys_fn::GETLOGIN, args(0, 0));
        assert!(addr > 0, "getlogin addr {addr}");
        assert_eq!(
            guest_bytes(&core, addr as u64, 7),
            b"mobile\0".to_vec()
        );
        assert_eq!(call(&mut core, libsys_fn::GETLOGIN, args(0, 0)), addr);

        // getlogin_r: 0 and the name in a roomy
        // buffer with its tail untouched; ERANGE
        // returned (not -1) when too small, EFAULT
        // for NULL.
        let buf = {
            let mut state = cell.borrow_mut();
            state.libsys.heap_alloc(&core, 64, 16)
        };
        put_bytes(&mut core, buf, &[0xa5; 64]);
        assert_eq!(
            call(&mut core, libsys_fn::GETLOGIN_R, args(buf, 64)),
            0
        );
        assert_eq!(guest_bytes(&core, buf, 7), b"mobile\0".to_vec());
        assert_eq!(guest_bytes(&core, buf + 7, 8), vec![0xa5; 8]);
        assert_eq!(
            call(&mut core, libsys_fn::GETLOGIN_R, args(buf, 6)),
            ERANGE as i64
        );
        assert_eq!(
            call(&mut core, libsys_fn::GETLOGIN_R, args(0, 64)),
            EFAULT as i64
        );

        // setlogin: EPERM for uid 501 and the name
        // does not move; NULL name is EFAULT first.
        let name = {
            let mut state = cell.borrow_mut();
            state.libsys.heap_alloc(&core, 16, 16)
        };
        put_bytes(&mut core, name, b"root\0");
        assert_eq!(call(&mut core, libsys_fn::SETLOGIN, args(name, 0)), -1);
        assert_eq!(errno(&cell, &mut core), EPERM);
        assert_eq!(call(&mut core, libsys_fn::SETLOGIN, args(0, 0)), -1);
        assert_eq!(errno(&cell, &mut core), EFAULT);
        assert_eq!(
            call(&mut core, libsys_fn::GETLOGIN_R, args(buf, 64)),
            0
        );
        assert_eq!(guest_bytes(&core, buf, 7), b"mobile\0".to_vec());
    }

    #[test]
    fn host_identity_symbols_and_guest_round_trip() {
        // sethostname, the domain-name pair and the
        // host-id pair had no alias and answered
        // ENOSYS.
        for (symbol, index) in [
            ("_sethostname", libsys_fn::SETHOSTNAME),
            ("_getdomainname", libsys_fn::GETDOMAINNAME),
            ("_setdomainname", libsys_fn::SETDOMAINNAME),
            ("_gethostid", libsys_fn::GETHOSTID),
            ("_sethostid", libsys_fn::SETHOSTID),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        for name in ["ledger", "memorystatus_control"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let args = |a: u64, b: u64| -> [u64; 9] {
            [a, b, 0, 0, 0, 0, 0, 0, 0]
        };
        let buf = {
            let mut state = cell.borrow_mut();
            state.libsys.heap_alloc(&core, 64, 16)
        };

        // gethostname now validates: iphone in a
        // roomy buffer, ENAMETOOLONG (nothing
        // written) when too small, EFAULT for NULL.
        put_bytes(&mut core, buf, &[0xa5; 64]);
        assert_eq!(call(&mut core, libsys_fn::GETHOSTNAME, args(buf, 64)), 0);
        assert_eq!(guest_bytes(&core, buf, 7), b"iphone\0".to_vec());
        put_bytes(&mut core, buf, &[0xa5; 64]);
        assert_eq!(call(&mut core, libsys_fn::GETHOSTNAME, args(buf, 6)), -1);
        assert_eq!(errno(&cell, &mut core), ENAMETOOLONG);
        assert_eq!(guest_bytes(&core, buf, 8), vec![0xa5; 8]);
        assert_eq!(call(&mut core, libsys_fn::GETHOSTNAME, args(0, 64)), -1);
        assert_eq!(errno(&cell, &mut core), EFAULT);

        // No NIS domain: empty name, one byte fits,
        // zero-length buffer is ENAMETOOLONG.
        assert_eq!(call(&mut core, libsys_fn::GETDOMAINNAME, args(buf, 1)), 0);
        assert_eq!(guest_bytes(&core, buf, 1), vec![0]);
        assert_eq!(call(&mut core, libsys_fn::GETDOMAINNAME, args(buf, 0)), -1);
        assert_eq!(errno(&cell, &mut core), ENAMETOOLONG);

        // Setters: EPERM for uid 501 after
        // validation; NULL is EFAULT, overlong is
        // EINVAL; the hostname does not move.
        put_bytes(&mut core, buf, b"evilhost");
        for index in [libsys_fn::SETHOSTNAME, libsys_fn::SETDOMAINNAME] {
            assert_eq!(call(&mut core, index, args(buf, 8)), -1);
            assert_eq!(errno(&cell, &mut core), EPERM);
            assert_eq!(call(&mut core, index, args(0, 8)), -1);
            assert_eq!(errno(&cell, &mut core), EFAULT);
            assert_eq!(call(&mut core, index, args(buf, 256)), -1);
            assert_eq!(errno(&cell, &mut core), EINVAL);
        }
        assert_eq!(call(&mut core, libsys_fn::GETHOSTNAME, args(buf, 64)), 0);
        assert_eq!(guest_bytes(&core, buf, 7), b"iphone\0".to_vec());

        // Host id: stable, positive, same on repeat;
        // sethostid is EPERM and it does not move.
        let id = call(&mut core, libsys_fn::GETHOSTID, args(0, 0));
        assert!(id > 0, "host id {id}");
        assert_eq!(call(&mut core, libsys_fn::GETHOSTID, args(0, 0)), id);
        assert_eq!(call(&mut core, libsys_fn::SETHOSTID, args(12345, 0)), -1);
        assert_eq!(errno(&cell, &mut core), EPERM);
        assert_eq!(call(&mut core, libsys_fn::GETHOSTID, args(0, 0)), id);
    }

    #[test]
    fn loadavg_times_symbols_and_guest_round_trip() {
        // getloadavg/times had no alias and answered
        // ENOSYS for want of a model; the host
        // /proc is the model now. ledger and
        // memorystatus_control stay ENOSYS.
        for (symbol, index) in [
            ("_getloadavg", libsys_fn::GETLOADAVG),
            ("_times", libsys_fn::TIMES),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        for name in ["ledger", "memorystatus_control"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let args = |a: u64, b: u64| -> [u64; 9] {
            [a, b, 0, 0, 0, 0, 0, 0, 0]
        };
        let buf = {
            let mut state = cell.borrow_mut();
            state.libsys.heap_alloc(&core, 64, 16)
        };

        // getloadavg: three finite non-negative
        // doubles, tail untouched; nelem clamps to
        // 3, nelem <= 0 writes nothing, NULL is
        // EFAULT.
        put_bytes(&mut core, buf, &[0xa5; 64]);
        assert_eq!(call(&mut core, libsys_fn::GETLOADAVG, args(buf, 3)), 3);
        for slot in 0..3u64 {
            let bytes = guest_bytes(&core, buf + slot * 8, 8);
            let value = f64::from_le_bytes(bytes.try_into().unwrap());
            assert!(value.is_finite() && value >= 0.0, "load {value}");
        }
        assert_eq!(guest_bytes(&core, buf + 24, 8), vec![0xa5; 8]);
        assert_eq!(call(&mut core, libsys_fn::GETLOADAVG, args(buf, 99)), 3);
        assert_eq!(call(&mut core, libsys_fn::GETLOADAVG, args(buf, 1)), 1);
        put_bytes(&mut core, buf, &[0xa5; 64]);
        assert_eq!(call(&mut core, libsys_fn::GETLOADAVG, args(buf, 0)), 0);
        assert_eq!(guest_bytes(&core, buf, 8), vec![0xa5; 8]);
        assert_eq!(call(&mut core, libsys_fn::GETLOADAVG, args(0, 3)), -1);
        assert_eq!(errno(&cell, &mut core), EFAULT);

        // times: four non-negative tick values,
        // elapsed return positive and non-decreasing,
        // NULL buffer allowed, misaligned is EFAULT.
        put_bytes(&mut core, buf, &[0xa5; 64]);
        let first = call(&mut core, libsys_fn::TIMES, args(buf, 0));
        assert!(first > 0, "elapsed ticks {first}");
        for slot in 0..4u64 {
            let bytes = guest_bytes(&core, buf + slot * 8, 8);
            let value = i64::from_le_bytes(bytes.try_into().unwrap());
            assert!(value >= 0, "tms slot {slot} {value}");
        }
        assert_eq!(guest_bytes(&core, buf + 32, 8), vec![0xa5; 8]);
        let second = call(&mut core, libsys_fn::TIMES, args(0, 0));
        assert!(second >= first, "elapsed {second} >= {first}");
        assert_eq!(call(&mut core, libsys_fn::TIMES, args(buf + 4, 0)), -1);
        assert_eq!(errno(&cell, &mut core), EFAULT);
    }

    #[test]
    fn statvfs_symbols_and_guest_round_trip() {
        // statvfs/fstatvfs had no alias and answered
        // ENOSYS while statfs answered from the host
        // sandbox filesystem; both share that answer
        // now. mount/unmount/getfh stay ENOSYS.
        for (symbol, index) in [
            ("_statvfs", libsys_fn::STATVFS),
            ("_fstatvfs", libsys_fn::FSTATVFS),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        for name in ["mount", "unmount", "getfh", "ledger"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let args = |a: u64, b: u64| -> [u64; 9] {
            [a, b, 0, 0, 0, 0, 0, 0, 0]
        };
        let (buf, root, missing) = {
            let mut state = cell.borrow_mut();
            (
                state.libsys.heap_alloc(&core, 128, 16),
                state.libsys.heap_alloc(&core, 16, 16),
                state.libsys.heap_alloc(&core, 32, 16),
            )
        };
        put_bytes(&mut core, root, b"/\0");
        put_bytes(&mut core, missing, b"/no-such-statvfs-path\0");

        let check = |core: &BridgeCore| {
            let field = |slot: u64| -> u64 {
                u64::from_le_bytes(
                    guest_bytes(core, buf + slot * 8, 8)
                        .try_into()
                        .unwrap(),
                )
            };
            assert!(field(0) > 0, "f_bsize");
            assert_eq!(field(1), field(0), "f_frsize");
            assert!(field(2) >= field(3) && field(3) >= field(4));
            assert!(field(5) >= field(6));
            assert_eq!(field(7), field(6), "f_favail");
            assert_eq!(field(9), 0, "f_flag");
            assert_eq!(field(10), 255, "f_namemax");
            assert_eq!(guest_bytes(core, buf + 88, 8), vec![0xa5; 8]);
        };
        put_bytes(&mut core, buf, &[0xa5; 128]);
        assert_eq!(call(&mut core, libsys_fn::STATVFS, args(root, buf)), 0);
        check(&core);
        put_bytes(&mut core, buf, &[0xa5; 128]);
        assert_eq!(call(&mut core, libsys_fn::FSTATVFS, args(1, buf)), 0);
        check(&core);

        assert_eq!(call(&mut core, libsys_fn::STATVFS, args(0, buf)), -1);
        assert_eq!(errno(&cell, &mut core), EFAULT);
        assert_eq!(call(&mut core, libsys_fn::STATVFS, args(root, 0)), -1);
        assert_eq!(errno(&cell, &mut core), EFAULT);
        assert_eq!(
            call(&mut core, libsys_fn::STATVFS, args(missing, buf)),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ENOENT);
        assert_eq!(
            call(&mut core, libsys_fn::FSTATVFS, args(9999, buf)),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EBADF);
    }

    #[test]
    fn proc_list_symbols_and_guest_round_trip() {
        // proc_name/proc_listpids had no alias and
        // answered ENOSYS while proc_pidinfo answered
        // for the one guest process; both share that
        // model now. proc_pidpath/proc_pidfdinfo
        // stay ENOSYS: no guest executable path or
        // fd flavor is modelled.
        for (symbol, index) in [
            ("_proc_name", libsys_fn::PROC_NAME),
            ("_proc_listpids", libsys_fn::PROC_LISTPIDS),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        for name in ["proc_pidpath", "proc_pidfdinfo", "ledger"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let pid = std::process::id() as u64;
        let buf = {
            let mut state = cell.borrow_mut();
            state.libsys.heap_alloc(&core, 64, 16)
        };

        // Default progname, full and truncated.
        put_bytes(&mut core, buf, &[0xa5; 64]);
        assert_eq!(
            call(&mut core, libsys_fn::PROC_NAME, [pid, buf, 64, 0, 0, 0, 0, 0, 0]),
            8
        );
        assert_eq!(guest_bytes(&core, buf, 9), b"GuestApp\0");
        assert_eq!(
            call(&mut core, libsys_fn::PROC_NAME, [pid, buf, 4, 0, 0, 0, 0, 0, 0]),
            3
        );
        assert_eq!(guest_bytes(&core, buf, 4), b"Gue\0");

        // Errors return 0 with errno.
        assert_eq!(
            call(&mut core, libsys_fn::PROC_NAME, [pid + 1, buf, 64, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(errno(&cell, &mut core), ESRCH);
        assert_eq!(
            call(&mut core, libsys_fn::PROC_NAME, [pid, 0, 64, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
        assert_eq!(
            call(&mut core, libsys_fn::PROC_NAME, [pid, buf, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);

        // Listing: all/uid match, tty/other-uid do not.
        put_bytes(&mut core, buf, &[0xa5; 64]);
        assert_eq!(
            call(&mut core, libsys_fn::PROC_LISTPIDS, [1, 0, buf, 64, 0, 0, 0, 0, 0]),
            4
        );
        assert_eq!(
            i32::from_le_bytes(guest_bytes(&core, buf, 4).try_into().unwrap()),
            pid as i32
        );
        assert_eq!(
            call(&mut core, libsys_fn::PROC_LISTPIDS, [4, 501, buf, 64, 0, 0, 0, 0, 0]),
            4
        );
        assert_eq!(
            call(&mut core, libsys_fn::PROC_LISTPIDS, [4, 502, buf, 64, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::PROC_LISTPIDS, [3, 0, buf, 64, 0, 0, 0, 0, 0]),
            0
        );
        // NULL buffer reports the needed count.
        assert_eq!(
            call(&mut core, libsys_fn::PROC_LISTPIDS, [1, 0, 0, 0, 0, 0, 0, 0, 0]),
            4
        );
        assert_eq!(
            call(&mut core, libsys_fn::PROC_LISTPIDS, [99, 0, buf, 64, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
    }

    #[test]
    fn setid_family_symbols_and_guest_round_trip() {
        // setuid/seteuid/setreuid/setgid/setegid/
        // setregid had no alias and answered ENOSYS
        // while the getters answer uid/euid 501 and
        // gid/egid 20. Non-root setters naming the
        // current id succeed; any other id is EPERM.
        // chroot stays ENOSYS (no root-directory
        // model), as do the non-Darwin
        // setresuid/setresgid. initgroups is wired
        // with getgrouplist (1343-1344).
        for (symbol, index) in [
            ("_setuid", libsys_fn::SETUID),
            ("_seteuid", libsys_fn::SETEUID),
            ("_setreuid", libsys_fn::SETREUID),
            ("_setgid", libsys_fn::SETGID),
            ("_setegid", libsys_fn::SETEGID),
            ("_setregid", libsys_fn::SETREGID),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        for name in ["chroot", "setresuid", "setresgid"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let minus_one = u32::MAX as u64;

        // Same-id setters succeed as no-ops.
        for (index, id) in [
            (libsys_fn::SETUID, 501),
            (libsys_fn::SETEUID, 501),
            (libsys_fn::SETGID, 20),
            (libsys_fn::SETEGID, 20),
        ] {
            assert_eq!(
                call(&mut core, index, [id, 0, 0, 0, 0, 0, 0, 0, 0]),
                0
            );
        }
        // setre* pairs: current ids and -1 halves.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETREUID,
                [501, 501, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETREUID,
                [minus_one, minus_one, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(
            call(
                &mut core,
                libsys_fn::SETREGID,
                [minus_one, 20, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );

        // Any other id is EPERM, including root and
        // a bare -1 to a single-id setter.
        for (index, x) in [
            (libsys_fn::SETUID, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            (libsys_fn::SETEUID, [502, 0, 0, 0, 0, 0, 0, 0, 0]),
            (libsys_fn::SETUID, [minus_one, 0, 0, 0, 0, 0, 0, 0, 0]),
            (libsys_fn::SETGID, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            (libsys_fn::SETEGID, [21, 0, 0, 0, 0, 0, 0, 0, 0]),
            (libsys_fn::SETREUID, [501, 0, 0, 0, 0, 0, 0, 0, 0]),
            (libsys_fn::SETREUID, [0, minus_one, 0, 0, 0, 0, 0, 0, 0]),
            (libsys_fn::SETREGID, [20, 0, 0, 0, 0, 0, 0, 0, 0]),
        ] {
            assert_eq!(call(&mut core, index, x), -1);
            assert_eq!(errno(&cell, &mut core), EPERM);
        }

        // Identity is unmoved after every attempt.
        assert_eq!(
            call(&mut core, libsys_fn::GETUID, [0; 9]),
            501
        );
        assert_eq!(
            call(&mut core, libsys_fn::GETEGID, [0; 9]),
            20
        );
    }

    #[test]
    fn sigmask_alarm_family_symbols_and_guest_round_trip() {
        // Sigset ops, sigprocmask/pthread_sigmask/
        // sigpending, and alarm/ualarm had no alias
        // and answered ENOSYS. The mask is modelled
        // state, pending is empty (nothing posts a
        // signal here), and alarm rides ITIMER_REAL.
        // sigsuspend/sigwait stay ENOSYS: no delivery
        // exists to wait for.
        for (symbol, index) in [
            ("_sigemptyset", libsys_fn::SIGEMPTYSET),
            ("_sigfillset", libsys_fn::SIGFILLSET),
            ("_sigaddset", libsys_fn::SIGADDSET),
            ("_sigdelset", libsys_fn::SIGDELSET),
            ("_sigismember", libsys_fn::SIGISMEMBER),
            ("_sigprocmask", libsys_fn::SIGPROCMASK),
            ("_pthread_sigmask", libsys_fn::PTHREAD_SIGMASK),
            ("_sigpending", libsys_fn::SIGPENDING),
            ("_alarm", libsys_fn::ALARM),
            ("_ualarm", libsys_fn::UALARM),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        for name in ["sigsuspend", "sigwait", "sigwaitinfo", "pause"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }

        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let buf = core.data_alloc(256, 8);
        let (set, old, out) = (buf, buf + 64, buf + 128);
        let get_set = |core: &BridgeCore, addr: u64| -> u32 {
            u32::from_le_bytes(
                guest_bytes(core, addr, 4).as_slice().try_into().unwrap(),
            )
        };
        // SIGINT 2, SIGKILL 9, SIGALRM 14, SIGTERM
        // 15, SIGSTOP 17; bit is signo-1.
        let (int, kill, alrm, term, stop) =
            (1u32 << 1, 1u32 << 8, 1u32 << 13, 1u32 << 14, 1u32 << 16);

        // Set ops round-trip through guest memory.
        put_bytes(&mut core, set, &u32::MAX.to_le_bytes());
        assert_eq!(call(&mut core, libsys_fn::SIGEMPTYSET, [set, 0, 0, 0, 0, 0, 0, 0, 0]), 0);
        assert_eq!(get_set(&core, set), 0);
        assert_eq!(call(&mut core, libsys_fn::SIGADDSET, [set, 2, 0, 0, 0, 0, 0, 0, 0]), 0);
        assert_eq!(call(&mut core, libsys_fn::SIGADDSET, [set, 15, 0, 0, 0, 0, 0, 0, 0]), 0);
        assert_eq!(get_set(&core, set), int | term);
        assert_eq!(call(&mut core, libsys_fn::SIGISMEMBER, [set, 2, 0, 0, 0, 0, 0, 0, 0]), 1);
        assert_eq!(call(&mut core, libsys_fn::SIGISMEMBER, [set, 14, 0, 0, 0, 0, 0, 0, 0]), 0);
        assert_eq!(call(&mut core, libsys_fn::SIGDELSET, [set, 2, 0, 0, 0, 0, 0, 0, 0]), 0);
        assert_eq!(get_set(&core, set), term);
        // Bad signo EINVAL, NULL set EFAULT.
        for signo in [0u64, 32, u64::MAX] {
            assert_eq!(
                call(&mut core, libsys_fn::SIGADDSET, [set, signo, 0, 0, 0, 0, 0, 0, 0]),
                -1
            );
            assert_eq!(errno(&cell, &mut core), EINVAL);
        }
        assert_eq!(call(&mut core, libsys_fn::SIGEMPTYSET, [0; 9]), -1);
        assert_eq!(errno(&cell, &mut core), EFAULT);

        // Mask: BLOCK then query (how ignored with a
        // NULL set), UNBLOCK, then SETMASK with a
        // full set keeps everything but KILL/STOP.
        put_bytes(&mut core, set, &(int | term).to_le_bytes());
        assert_eq!(
            call(&mut core, libsys_fn::SIGPROCMASK, [1, set, old, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(get_set(&core, old), 0);
        assert_eq!(
            call(&mut core, libsys_fn::SIGPROCMASK, [99, 0, old, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(get_set(&core, old), int | term);
        put_bytes(&mut core, set, &int.to_le_bytes());
        assert_eq!(
            call(&mut core, libsys_fn::SIGPROCMASK, [2, set, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(call(&mut core, libsys_fn::SIGFILLSET, [set, 0, 0, 0, 0, 0, 0, 0, 0]), 0);
        assert_eq!(get_set(&core, set), u32::MAX);
        assert_eq!(
            call(&mut core, libsys_fn::SIGPROCMASK, [3, set, old, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(get_set(&core, old), term);
        assert_eq!(
            call(&mut core, libsys_fn::SIGPROCMASK, [99, 0, old, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(get_set(&core, old), u32::MAX & !(kill | stop));
        // Invalid how with a set: EINVAL, mask unmoved.
        assert_eq!(
            call(&mut core, libsys_fn::SIGPROCMASK, [99, set, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
        // pthread_sigmask returns the error number.
        put_bytes(&mut core, set, &alrm.to_le_bytes());
        assert_eq!(
            call(&mut core, libsys_fn::PTHREAD_SIGMASK, [3, set, old, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(get_set(&core, old), u32::MAX & !(kill | stop));
        assert_eq!(
            call(&mut core, libsys_fn::PTHREAD_SIGMASK, [99, set, 0, 0, 0, 0, 0, 0, 0]),
            i64::from(EINVAL)
        );
        // Nothing ever pends on this bridge.
        put_bytes(&mut core, out, &u32::MAX.to_le_bytes());
        assert_eq!(call(&mut core, libsys_fn::SIGPENDING, [out, 0, 0, 0, 0, 0, 0, 0, 0]), 0);
        assert_eq!(get_set(&core, out), 0);

        // alarm arms ITIMER_REAL: getitimer sees it,
        // alarm(0) cancels and reports the previous
        // remaining seconds rounded up.
        assert_eq!(call(&mut core, libsys_fn::ALARM, [60, 0, 0, 0, 0, 0, 0, 0, 0]), 0);
        assert_eq!(
            call(&mut core, libsys_fn::GETITIMER, [0, out, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        let ival = guest_bytes(&core, out, 32);
        let value_sec = i64::from_le_bytes(ival[16..24].try_into().unwrap());
        assert!((59..=60).contains(&value_sec), "value_sec {value_sec}");
        assert_eq!(call(&mut core, libsys_fn::ALARM, [0; 9]), 60);
        assert_eq!(call(&mut core, libsys_fn::ALARM, [0; 9]), 0);
        // ualarm arms with an interval and reports
        // previous remaining microseconds on cancel.
        assert_eq!(
            call(&mut core, libsys_fn::UALARM, [5_000_000, 1_000_000, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::GETITIMER, [0, out, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        let ival = guest_bytes(&core, out, 32);
        assert_eq!(i64::from_le_bytes(ival[0..8].try_into().unwrap()), 1);
        let remaining = call(&mut core, libsys_fn::UALARM, [0; 9]);
        assert!(
            (4_000_000..=5_000_000).contains(&remaining),
            "remaining {remaining}"
        );
        assert_eq!(call(&mut core, libsys_fn::UALARM, [0; 9]), 0);
    }

    #[test]
    fn tc_tty_family_symbols_and_enotty_model() {
        // tc* had no alias and answered ENOSYS.
        // No fd is a terminal (isatty answers 0),
        // so open fds are ENOTTY, unknown EBADF,
        // and the termios buffer stays untouched.
        for (symbol, index) in [
            ("_tcgetattr", libsys_fn::TCGETATTR),
            ("_tcsetattr", libsys_fn::TCSETATTR),
            ("_tcdrain", libsys_fn::TCDRAIN),
            ("_tcflush", libsys_fn::TCFLUSH),
            ("_tcflow", libsys_fn::TCFLOW),
            ("_tcsendbreak", libsys_fn::TCSENDBREAK),
            ("_tcgetpgrp", libsys_fn::TCGETPGRP),
            ("_tcsetpgrp", libsys_fn::TCSETPGRP),
            ("_tcgetsid", libsys_fn::TCGETSID),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let buf = core.data_alloc(256, 8);
        put_bytes(&mut core, buf, &[0xa5u8; 64]);
        let family = [
            libsys_fn::TCGETATTR,
            libsys_fn::TCSETATTR,
            libsys_fn::TCDRAIN,
            libsys_fn::TCFLUSH,
            libsys_fn::TCFLOW,
            libsys_fn::TCSENDBREAK,
            libsys_fn::TCGETPGRP,
            libsys_fn::TCSETPGRP,
            libsys_fn::TCGETSID,
        ];
        // Open stdio fds: ENOTTY, consistent with
        // isatty answering 0 for the same fds.
        for fd in [0u64, 1, 2] {
            assert_eq!(call(&mut core, libsys_fn::ISATTY, [fd, 0, 0, 0, 0, 0, 0, 0, 0]), 0);
            for index in family {
                assert_eq!(
                    call(&mut core, index, [fd, 0, buf, 0, 0, 0, 0, 0, 0]),
                    -1
                );
                assert_eq!(errno(&cell, &mut core), ENOTTY);
            }
        }
        // Unknown and negative fds: EBADF.
        for fd in [999u64, u64::MAX] {
            for index in family {
                assert_eq!(
                    call(&mut core, index, [fd, 0, buf, 0, 0, 0, 0, 0, 0]),
                    -1
                );
                assert_eq!(errno(&cell, &mut core), EBADF);
            }
        }
        // Failure never writes a fake termios.
        assert_eq!(guest_bytes(&core, buf, 64), vec![0xa5u8; 64]);
    }

    #[test]
    fn wait_family_symbols_and_echild_model() {
        // wait family had no alias and answered
        // ENOSYS. The guest has no children and no
        // way to make one, so every form is -1
        // ECHILD with status/rusage untouched.
        for (symbol, index) in [
            ("_wait", libsys_fn::WAIT),
            ("_waitpid", libsys_fn::WAITPID),
            ("_wait3", libsys_fn::WAIT3),
            ("_wait4", libsys_fn::WAIT4),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        // Child creation and waitid stay unmapped
        // ENOSYS, which is what makes ECHILD true.
        for symbol in [
            "_fork",
            "_vfork",
            "_posix_spawn",
            "_system",
            "_popen",
            "_waitid",
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), None, "{symbol}");
        }
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let status = core.data_alloc(256, 8);
        let rusage = core.data_alloc(256, 8);
        put_bytes(&mut core, status, &[0xa5u8; 64]);
        put_bytes(&mut core, rusage, &[0x5au8; 64]);
        // wait: status pointer, NULL, and unmapped
        // all answer ECHILD, never EFAULT.
        for ptr in [status, 0, 0xdead_0000] {
            assert_eq!(
                call(&mut core, libsys_fn::WAIT, [ptr, 0, 0, 0, 0, 0, 0, 0, 0]),
                -1
            );
            assert_eq!(errno(&cell, &mut core), ECHILD);
        }
        // waitpid: every pid selector, WNOHANG and
        // WUNTRACED/WCONTINUED included, is ECHILD,
        // never the 0 that would claim a live child.
        for pid in [u64::MAX, 0, 1, 501, u64::MAX - 500] {
            for options in [0u64, 1, 2, 0x10, 0x13] {
                assert_eq!(
                    call(
                        &mut core,
                        libsys_fn::WAITPID,
                        [pid, status, options, 0, 0, 0, 0, 0, 0]
                    ),
                    -1
                );
                assert_eq!(errno(&cell, &mut core), ECHILD);
            }
        }
        // wait3/wait4 carry rusage, also untouched.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::WAIT3,
                [status, 1, rusage, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ECHILD);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::WAIT4,
                [u64::MAX, status, 0, rusage, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ECHILD);
        // Unknown option bits are EINVAL, checked
        // before the child search.
        for (index, x) in [
            (libsys_fn::WAITPID, [u64::MAX, status, 4, 0, 0, 0, 0, 0, 0]),
            (libsys_fn::WAIT3, [status, 0x20, rusage, 0, 0, 0, 0, 0, 0]),
            (
                libsys_fn::WAIT4,
                [u64::MAX, status, u64::MAX, rusage, 0, 0, 0, 0, 0],
            ),
        ] {
            assert_eq!(call(&mut core, index, x), -1);
            assert_eq!(errno(&cell, &mut core), EINVAL);
        }
        // Failure never writes status or rusage.
        assert_eq!(guest_bytes(&core, status, 64), vec![0xa5u8; 64]);
        assert_eq!(guest_bytes(&core, rusage, 64), vec![0x5au8; 64]);
    }

    #[test]
    fn session_completion_setpgrp_killpg_kill_selectors() {
        // getpgid/getsid/setpgid/setsid/getpgrp were
        // already wired; setpgrp/killpg answered
        // ENOSYS and kill ignored group selectors.
        for (symbol, index) in [
            ("_setpgrp", libsys_fn::SETPGRP),
            ("_killpg", libsys_fn::KILLPG),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let pid = std::process::id() as u64;
        let neg = |v: i64| v as u64;
        // Seeded in pid 1's group/session: killpg to
        // own group (0 or 1) and kill selectors for
        // self/own-group/broadcast post nothing, 0.
        assert_eq!(call(&mut core, libsys_fn::GETPGRP, [0; 9]), 1);
        for pgrp in [0u64, 1] {
            assert_eq!(
                call(&mut core, libsys_fn::KILLPG, [pgrp, 0, 0, 0, 0, 0, 0, 0, 0]),
                0
            );
        }
        for target in [0u64, pid, neg(-1), neg(-1) ] {
            assert_eq!(
                call(&mut core, libsys_fn::KILL, [target, 0, 0, 0, 0, 0, 0, 0, 0]),
                0,
                "kill {target}"
            );
        }
        // kill(-1 group) while own group is 1: same.
        assert_eq!(
            call(&mut core, libsys_fn::KILL, [neg(-1), 15, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        // Bad signo and unknown group/pid.
        for (index, x, want) in [
            (libsys_fn::KILLPG, [0u64, 32, 0, 0, 0, 0, 0, 0, 0], EINVAL),
            (libsys_fn::KILLPG, [neg(-5), 0, 0, 0, 0, 0, 0, 0, 0], EINVAL),
            (libsys_fn::KILLPG, [424242, 0, 0, 0, 0, 0, 0, 0, 0], ESRCH),
            (libsys_fn::KILL, [pid, 99, 0, 0, 0, 0, 0, 0, 0], EINVAL),
            (libsys_fn::KILL, [424242, 0, 0, 0, 0, 0, 0, 0, 0], ESRCH),
            (libsys_fn::KILL, [neg(-424242), 0, 0, 0, 0, 0, 0, 0, 0], ESRCH),
            (libsys_fn::KILL, [1, 0, 0, 0, 0, 0, 0, 0, 0], EPERM),
        ] {
            assert_eq!(call(&mut core, index, x), -1, "index {index}");
            assert_eq!(errno(&cell, &mut core), want, "index {index}");
        }
        // setpgrp == setpgid(0,0): own group becomes
        // pid, session unchanged; setsid then EPERM
        // (group leader), setpgrp again is a no-op 0.
        assert_eq!(call(&mut core, libsys_fn::SETPGRP, [0; 9]), 0);
        assert_eq!(call(&mut core, libsys_fn::GETPGRP, [0; 9]), pid as i64);
        assert_eq!(
            call(&mut core, libsys_fn::GETPGID, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            pid as i64
        );
        assert_eq!(
            call(&mut core, libsys_fn::GETSID, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            1
        );
        assert_eq!(call(&mut core, libsys_fn::SETPGRP, [0; 9]), 0);
        assert_eq!(call(&mut core, libsys_fn::SETSID, [0; 9]), -1);
        assert_eq!(errno(&cell, &mut core), EPERM);
        // Now pid 1's group is foreign: EPERM, while
        // own group by 0, pid, and kill(-pid) is 0.
        assert_eq!(
            call(&mut core, libsys_fn::KILLPG, [1, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EPERM);
        assert_eq!(
            call(&mut core, libsys_fn::KILL, [neg(-1), 0, 0, 0, 0, 0, 0, 0, 0]),
            0,
            "kill(-1) is broadcast, not group 1"
        );
        for pgrp in [0u64, pid] {
            assert_eq!(
                call(&mut core, libsys_fn::KILLPG, [pgrp, 15, 0, 0, 0, 0, 0, 0, 0]),
                0
            );
        }
        assert_eq!(
            call(
                &mut core,
                libsys_fn::KILL,
                [neg(-(pid as i64)), 15, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
    }

    #[test]
    fn mktemp_family_symbols_and_guest_round_trip() {
        // mkstemp/mkdtemp/mkstemps had no alias and
        // answered ENOSYS; mktemp was ENOSYS_FAIL.
        // The _np at-variants and mkostemp stay
        // ENOSYS, never guessed.
        for (symbol, index) in [
            ("_mkstemp", libsys_fn::MKSTEMP),
            ("_mkdtemp", libsys_fn::MKDTEMP),
            ("_mkstemps", libsys_fn::MKSTEMPS),
            ("_mktemp", libsys_fn::MKTEMP),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        for name in [
            "mkostemp",
            "mkdtempat_np",
            "mkstempsat_np",
            "mkstemp_dprotected_np",
        ] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let put = |core: &mut BridgeCore, text: &str| -> u64 {
            let addr = core.data_alloc(256, 8);
            let mut bytes = text.as_bytes().to_vec();
            bytes.push(0);
            core.write_bytes(addr, &bytes).unwrap();
            addr
        };
        let host_mode = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                         guest: &str|
         -> u32 {
            use std::os::unix::fs::PermissionsExt;
            let (host, _) = cell
                .borrow_mut()
                .libsys
                .resolve_path_checked(guest, false)
                .unwrap();
            std::fs::metadata(&host).unwrap().permissions().mode() & 0o777
        };

        // mkstemp: real 0600 file, fd writes and reads
        // back, template rewritten in place.
        let tmpl = put(&mut core, "/tmp/mktemp-test-XXXXXX");
        let fd = call(&mut core, libsys_fn::MKSTEMP, [tmpl, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(fd >= 3, "mkstemp fd {fd}");
        let name = read_cstr_lossy(&core, tmpl);
        assert!(name.starts_with("/tmp/mktemp-test-"), "{name}");
        assert!(!name.ends_with("XXXXXX"), "{name}");
        assert_eq!(host_mode(&cell, &name), 0o600);
        let payload = put(&mut core, "hello");
        assert_eq!(
            call(
                &mut core,
                libsys_fn::WRITE,
                [fd as u64, payload, 5, 0, 0, 0, 0, 0, 0]
            ),
            5
        );
        assert_eq!(
            call(&mut core, libsys_fn::ACCESS, [tmpl, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        // A second mkstemp never reuses the live name.
        let tmpl2 = put(&mut core, "/tmp/mktemp-test-XXXXXX");
        let fd2 = call(
            &mut core,
            libsys_fn::MKSTEMP,
            [tmpl2, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        assert!(fd2 >= 3 && fd2 != fd);
        assert_ne!(read_cstr_lossy(&core, tmpl2), name);
        call(&mut core, libsys_fn::CLOSE, [fd as u64, 0, 0, 0, 0, 0, 0, 0, 0]);
        call(&mut core, libsys_fn::CLOSE, [fd2 as u64, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            call(&mut core, libsys_fn::UNLINK, [tmpl, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::UNLINK, [tmpl2, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );

        // mkstemps keeps the suffix after the X run.
        let tmpl = put(&mut core, "/tmp/mkstemps-test-XXXXXX.log");
        let fd = call(
            &mut core,
            libsys_fn::MKSTEMPS,
            [tmpl, 4, 0, 0, 0, 0, 0, 0, 0],
        );
        assert!(fd >= 3, "mkstemps fd {fd}");
        let name = read_cstr_lossy(&core, tmpl);
        assert!(name.ends_with(".log"), "{name}");
        assert!(!name.contains("XXXXXX"), "{name}");
        call(&mut core, libsys_fn::CLOSE, [fd as u64, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            call(&mut core, libsys_fn::UNLINK, [tmpl, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );

        // mkdtemp: returns the template, real 0700 dir.
        let tmpl = put(&mut core, "/tmp/mkdtemp-test-XXXXXX");
        assert_eq!(
            call(&mut core, libsys_fn::MKDTEMP, [tmpl, 0, 0, 0, 0, 0, 0, 0, 0]),
            tmpl as i64
        );
        let name = read_cstr_lossy(&core, tmpl);
        assert!(!name.ends_with("XXXXXX"), "{name}");
        assert_eq!(host_mode(&cell, &name), 0o700);
        assert_eq!(
            call(&mut core, libsys_fn::RMDIR, [tmpl, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );

        // mktemp: name only, nothing created.
        let tmpl = put(&mut core, "/tmp/mktemp-only-XXXXXX");
        assert_eq!(
            call(&mut core, libsys_fn::MKTEMP, [tmpl, 0, 0, 0, 0, 0, 0, 0, 0]),
            tmpl as i64
        );
        assert!(!read_cstr_lossy(&core, tmpl).ends_with("XXXXXX"));
        assert_eq!(
            call(&mut core, libsys_fn::ACCESS, [tmpl, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ENOENT);

        // Bad templates: EINVAL, template unchanged,
        // pointer forms return NULL not -1.
        for (index, text, extra) in [
            (libsys_fn::MKSTEMP, "/tmp/no-x-run", 0u64),
            (libsys_fn::MKSTEMP, "/tmp/short-XXX", 0),
            (libsys_fn::MKDTEMP, "/tmp/no-x-run", 0),
            (libsys_fn::MKTEMP, "", 0),
            (libsys_fn::MKSTEMPS, "/tmp/no-x.log", 4),
            (libsys_fn::MKSTEMPS, "/tmp/x-XXXXXX.log", u64::MAX),
            (libsys_fn::MKSTEMPS, "/tmp/x-XXXXXX.log", 99),
        ] {
            let tmpl = put(&mut core, text);
            let want = if index == libsys_fn::MKDTEMP || index == libsys_fn::MKTEMP {
                0
            } else {
                -1
            };
            assert_eq!(
                call(
                    &mut core,
                    index,
                    [tmpl, extra, 0, 0, 0, 0, 0, 0, 0]
                ),
                want,
                "{text}"
            );
            assert_eq!(errno(&cell, &mut core), EINVAL, "{text}");
            assert_eq!(read_cstr_lossy(&core, tmpl), text);
        }
        // NULL template is EFAULT; missing parent ENOENT.
        assert_eq!(
            call(&mut core, libsys_fn::MKSTEMP, [0; 9]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EFAULT);
        assert_eq!(call(&mut core, libsys_fn::MKTEMP, [0; 9]), 0);
        assert_eq!(errno(&cell, &mut core), EFAULT);
        let tmpl = put(&mut core, "/tmp/no-such-dir-mktemp/XXXXXX");
        assert_eq!(
            call(&mut core, libsys_fn::MKSTEMP, [tmpl, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ENOENT);
    }

    #[test]
    fn tmpfile_family_symbols_and_guest_round_trip() {
        // tmpfile/tmpnam/tempnam had no alias and
        // answered ENOSYS. tmpnam_r is not Darwin
        // and stays ENOSYS, never guessed.
        for (symbol, index) in [
            ("_tmpfile", libsys_fn::TMPFILE),
            ("_tmpnam", libsys_fn::TMPNAM),
            ("_tempnam", libsys_fn::TEMPNAM),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        assert_eq!(libsys_fn_for_symbol("_tmpnam_r"), None);
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let put = |core: &mut BridgeCore, text: &str| -> u64 {
            let addr = core.data_alloc(256, 8);
            let mut bytes = text.as_bytes().to_vec();
            bytes.push(0);
            core.write_bytes(addr, &bytes).unwrap();
            addr
        };

        // tmpfile: real FILE, write/seek/read back,
        // fclose clean, second tmpfile distinct.
        let file = call(&mut core, libsys_fn::TMPFILE, [0; 9]);
        assert!(file != 0, "tmpfile NULL");
        let payload = put(&mut core, "hello");
        assert_eq!(
            call(
                &mut core,
                libsys_fn::FWRITE,
                [payload, 1, 5, file as u64, 0, 0, 0, 0, 0]
            ),
            5
        );
        assert_eq!(
            call(
                &mut core,
                libsys_fn::FSEEK,
                [file as u64, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        let buf = core.data_alloc(64, 8);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::FREAD,
                [buf, 1, 5, file as u64, 0, 0, 0, 0, 0]
            ),
            5
        );
        assert_eq!(core.read_bytes(buf, 5).unwrap(), b"hello");
        let file2 = call(&mut core, libsys_fn::TMPFILE, [0; 9]);
        assert!(file2 != 0 && file2 != file);
        assert_eq!(
            call(&mut core, libsys_fn::FCLOSE, [file as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::FCLOSE, [file2 as u64, 0, 0, 0, 0, 0, 0, 0, 0]),
            0
        );

        // tmpnam(NULL): static buffer, same pointer
        // each call, name unused and nothing made.
        let first = call(&mut core, libsys_fn::TMPNAM, [0; 9]);
        assert!(first != 0);
        let name = read_cstr_lossy(&core, first as u64);
        assert!(name.starts_with("/tmp/tmp."), "{name}");
        assert_eq!(name.len(), "/tmp/tmp.".len() + 6, "{name}");
        let probe = put(&mut core, &name);
        assert_eq!(
            call(&mut core, libsys_fn::ACCESS, [probe, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ENOENT);
        let second = call(&mut core, libsys_fn::TMPNAM, [0; 9]);
        assert_eq!(second, first);
        // tmpnam(s) writes in place and returns s.
        let slot = core.data_alloc(1024, 8);
        assert_eq!(
            call(&mut core, libsys_fn::TMPNAM, [slot, 0, 0, 0, 0, 0, 0, 0, 0]),
            slot as i64
        );
        assert!(read_cstr_lossy(&core, slot).starts_with("/tmp/tmp."));

        // tempnam: heap string, caller directory and
        // five-char prefix honoured, freeable.
        let dir = put(&mut core, "/tmp");
        let prefix = put(&mut core, "abcdefg");
        let made = call(
            &mut core,
            libsys_fn::TEMPNAM,
            [dir, prefix, 0, 0, 0, 0, 0, 0, 0],
        );
        assert!(made != 0);
        let name = read_cstr_lossy(&core, made as u64);
        assert!(name.starts_with("/tmp/abcde"), "{name}");
        assert_eq!(name.len(), "/tmp/abcde".len() + 6, "{name}");
        call(&mut core, libsys_fn::FREE, [made as u64, 0, 0, 0, 0, 0, 0, 0, 0]);
        // NULL dir/prefix fall back to TMPDIR/tmp.
        let made = call(&mut core, libsys_fn::TEMPNAM, [0; 9]);
        assert!(made != 0);
        assert!(read_cstr_lossy(&core, made as u64).starts_with("/tmp/tmp."));
        call(&mut core, libsys_fn::FREE, [made as u64, 0, 0, 0, 0, 0, 0, 0, 0]);

        // Failures are NULL with errno: missing
        // directory ENOENT, file as directory
        // ENOTDIR, slash in prefix EINVAL.
        let missing = put(&mut core, "/tmp/no-such-dir-tempnam");
        assert_eq!(
            call(
                &mut core,
                libsys_fn::TEMPNAM,
                [missing, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(errno(&cell, &mut core), ENOENT);
        let slash = put(&mut core, "a/b");
        assert_eq!(
            call(
                &mut core,
                libsys_fn::TEMPNAM,
                [dir, slash, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
    }

    #[test]
    fn ttyname_ctermid_fchdir_getwd_symbols_and_guest_round_trip() {
        // ttyname/ttyname_r/ctermid/ctermid_r and
        // fchdir/getwd had no alias and answered
        // ENOSYS. No fd is a terminal and there is
        // no controlling terminal, so the tty names
        // are ENOTTY, never a fabricated /dev/tty.
        for (symbol, index) in [
            ("_ttyname", libsys_fn::TTYNAME),
            ("_ttyname_r", libsys_fn::TTYNAME_R),
            ("_ctermid", libsys_fn::CTERMID),
            ("_ctermid_r", libsys_fn::CTERMID_R),
            ("_fchdir", libsys_fn::FCHDIR),
            ("_getwd", libsys_fn::GETWD),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let put = |core: &mut BridgeCore, text: &str| -> u64 {
            let addr = core.data_alloc(256, 8);
            let mut bytes = text.as_bytes().to_vec();
            bytes.push(0);
            core.write_bytes(addr, &bytes).unwrap();
            addr
        };

        // ttyname: stdio is open but not a terminal.
        for fd in [0u64, 1, 2] {
            assert_eq!(
                call(&mut core, libsys_fn::TTYNAME, [fd, 0, 0, 0, 0, 0, 0, 0, 0]),
                0
            );
            assert_eq!(errno(&cell, &mut core), ENOTTY);
        }
        // Unknown and negative fds are EBADF.
        for fd in [9999u64, u64::MAX] {
            assert_eq!(
                call(&mut core, libsys_fn::TTYNAME, [fd, 0, 0, 0, 0, 0, 0, 0, 0]),
                0
            );
            assert_eq!(errno(&cell, &mut core), EBADF);
        }
        // ttyname_r returns the error number itself,
        // leaves errno and the buffer alone.
        let buf = core.data_alloc(64, 8);
        core.write_bytes(buf, b"untouched\0").unwrap();
        assert_eq!(
            call(
                &mut core,
                libsys_fn::TTYNAME_R,
                [1, buf, 64, 0, 0, 0, 0, 0, 0]
            ),
            i64::from(ENOTTY)
        );
        assert_eq!(errno(&cell, &mut core), EBADF);
        assert_eq!(read_cstr_lossy(&core, buf), "untouched");
        assert_eq!(
            call(
                &mut core,
                libsys_fn::TTYNAME_R,
                [9999, buf, 64, 0, 0, 0, 0, 0, 0]
            ),
            i64::from(EBADF)
        );

        // ctermid/ctermid_r: no controlling terminal,
        // NULL with ENOTTY, buffer untouched.
        for index in [libsys_fn::CTERMID, libsys_fn::CTERMID_R] {
            assert_eq!(call(&mut core, index, [0; 9]), 0);
            assert_eq!(errno(&cell, &mut core), ENOTTY);
            assert_eq!(
                call(&mut core, index, [buf, 0, 0, 0, 0, 0, 0, 0, 0]),
                0
            );
            assert_eq!(errno(&cell, &mut core), ENOTTY);
            assert_eq!(read_cstr_lossy(&core, buf), "untouched");
        }

        // fchdir: directory fd succeeds, file and
        // stdio are ENOTDIR, unknown is EBADF.
        let tmp = put(&mut core, "/tmp");
        let dirfd = call(
            &mut core,
            libsys_fn::OPEN,
            [tmp, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        assert!(dirfd >= 0, "open /tmp {dirfd}");
        assert_eq!(
            call(
                &mut core,
                libsys_fn::FCHDIR,
                [dirfd as u64, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        // ttyname on the directory fd is still ENOTTY.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::TTYNAME,
                [dirfd as u64, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(errno(&cell, &mut core), ENOTTY);
        let name = put(&mut core, "/tmp/ttyname-fchdir-test");
        // Darwin O_RDWR|O_CREAT = 0x0002|0x0200.
        let filefd = call(
            &mut core,
            libsys_fn::OPEN,
            [name, 0x0202, 0o600, 0, 0, 0, 0, 0, 0],
        );
        assert!(filefd >= 0, "open file {filefd}");
        for fd in [filefd as u64, 1] {
            assert_eq!(
                call(&mut core, libsys_fn::FCHDIR, [fd, 0, 0, 0, 0, 0, 0, 0, 0]),
                -1
            );
            assert_eq!(errno(&cell, &mut core), ENOTDIR);
        }
        assert_eq!(
            call(&mut core, libsys_fn::FCHDIR, [9999, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EBADF);
        // Closed fd is EBADF for both families.
        assert_eq!(
            call(
                &mut core,
                libsys_fn::CLOSE,
                [filefd as u64, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(
            call(
                &mut core,
                libsys_fn::FCHDIR,
                [filefd as u64, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EBADF);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::TTYNAME,
                [filefd as u64, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        assert_eq!(errno(&cell, &mut core), EBADF);
        call(
            &mut core,
            libsys_fn::UNLINK,
            [name, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        call(
            &mut core,
            libsys_fn::CLOSE,
            [dirfd as u64, 0, 0, 0, 0, 0, 0, 0, 0],
        );

        // getwd: same cwd getcwd reports (fchdir
        // moved nothing, the chdir model), returns
        // the buffer; NULL is NULL with EINVAL.
        let cwd_buf = core.data_alloc(1024, 8);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::GETCWD,
                [cwd_buf, 1024, 0, 0, 0, 0, 0, 0, 0]
            ),
            cwd_buf as i64
        );
        let wd_buf = core.data_alloc(1024, 8);
        assert_eq!(
            call(&mut core, libsys_fn::GETWD, [wd_buf, 0, 0, 0, 0, 0, 0, 0, 0]),
            wd_buf as i64
        );
        assert_eq!(
            read_cstr_lossy(&core, wd_buf),
            read_cstr_lossy(&core, cwd_buf)
        );
        assert!(!read_cstr_lossy(&core, wd_buf).is_empty());
        assert_eq!(call(&mut core, libsys_fn::GETWD, [0; 9]), 0);
        assert_eq!(errno(&cell, &mut core), EINVAL);
    }

    #[test]
    fn rand48_arc4random_uniform_rand_r_symbols_and_guest_round_trip() {
        // arc4random_uniform, rand48 family, rand_r
        // had no alias and answered ENOSYS. rand48
        // is the exact POSIX LCG, so seeded values
        // below are Darwin's own sequence.
        for (symbol, index) in [
            ("_arc4random_uniform", libsys_fn::ARC4RANDOM_UNIFORM),
            ("_drand48", libsys_fn::DRAND48),
            ("_erand48", libsys_fn::ERAND48),
            ("_lrand48", libsys_fn::LRAND48),
            ("_mrand48", libsys_fn::MRAND48),
            ("_nrand48", libsys_fn::NRAND48),
            ("_jrand48", libsys_fn::JRAND48),
            ("_srand48", libsys_fn::SRAND48),
            ("_seed48", libsys_fn::SEED48),
            ("_lcong48", libsys_fn::LCONG48),
            ("_rand_r", libsys_fn::RAND_R),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        assert_eq!(libsys_fn_for_symbol("_arc4random_stir"), None);
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let call_f = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> f64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            f64::from_bits(gate.v[0] as u64)
        };

        // arc4random_uniform: <2 is 0, else in range.
        for upper in [0u64, 1] {
            assert_eq!(
                call(
                    &mut core,
                    libsys_fn::ARC4RANDOM_UNIFORM,
                    [upper, 0, 0, 0, 0, 0, 0, 0, 0]
                ),
                0
            );
        }
        for _ in 0..64 {
            let v = call(
                &mut core,
                libsys_fn::ARC4RANDOM_UNIFORM,
                [10, 0, 0, 0, 0, 0, 0, 0, 0],
            );
            assert!((0..10).contains(&v), "uniform {v}");
        }

        // srand48(1) exact POSIX sequence.
        call(&mut core, libsys_fn::SRAND48, [1, 0, 0, 0, 0, 0, 0, 0, 0]);
        for want in [89400484i64, 976015093, 1792756325] {
            assert_eq!(
                call(&mut core, libsys_fn::LRAND48, [0; 9]),
                want
            );
        }
        call(&mut core, libsys_fn::SRAND48, [1, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            call_f(&mut core, libsys_fn::DRAND48, [0; 9]),
            0.041630344771878214
        );
        call(&mut core, libsys_fn::SRAND48, [1, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            call(&mut core, libsys_fn::MRAND48, [0; 9]),
            0x0aa8_4949
        );

        // xsubi forms: X=(1<<16)|0x330e steps to
        // 0x0aa8_4949_5101, written back.
        let xsubi = core.data_alloc(6, 2);
        let seed_words = |core: &mut BridgeCore| {
            let mut b = [0u8; 6];
            for (i, w) in [0x330eu16, 1, 0].iter().enumerate() {
                b[2 * i..2 * i + 2].copy_from_slice(&w.to_le_bytes());
            }
            core.write_bytes(xsubi, &b).unwrap();
        };
        seed_words(&mut core);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::NRAND48,
                [xsubi, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            89400484
        );
        let back = guest_bytes(&core, xsubi, 6);
        assert_eq!(
            u16::from_le_bytes([back[0], back[1]]),
            0x5101
        );
        assert_eq!(
            u16::from_le_bytes([back[4], back[5]]),
            0x0aa8
        );
        seed_words(&mut core);
        assert_eq!(
            call_f(
                &mut core,
                libsys_fn::ERAND48,
                [xsubi, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            0.041630344771878214
        );
        seed_words(&mut core);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::JRAND48,
                [xsubi, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            0x0aa8_4949
        );
        // NULL xsubi is 0, no crash.
        assert_eq!(call(&mut core, libsys_fn::NRAND48, [0; 9]), 0);
        assert_eq!(call_f(&mut core, libsys_fn::ERAND48, [0; 9]), 0.0);

        // seed48 returns the old seed, installs new.
        call(&mut core, libsys_fn::SRAND48, [42, 0, 0, 0, 0, 0, 0, 0, 0]);
        seed_words(&mut core);
        let old = call(
            &mut core,
            libsys_fn::SEED48,
            [xsubi, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        assert!(old != 0);
        let old_bytes = guest_bytes(&core, old as u64, 6);
        assert_eq!(
            u16::from_le_bytes([old_bytes[2], old_bytes[3]]),
            42
        );
        assert_eq!(
            call(&mut core, libsys_fn::LRAND48, [0; 9]),
            89400484
        );
        assert_eq!(call(&mut core, libsys_fn::SEED48, [0; 9]), 0);

        // lcong48 with POSIX a/c reproduces srand48(1);
        // custom a=1,c=7,X=0 steps 7,14,...
        let param = core.data_alloc(14, 2);
        let mut b = [0u8; 14];
        for (i, w) in [0x330eu16, 1, 0, 0xe66d, 0xdeec, 5, 0xb]
            .iter()
            .enumerate()
        {
            b[2 * i..2 * i + 2].copy_from_slice(&w.to_le_bytes());
        }
        core.write_bytes(param, &b).unwrap();
        call(
            &mut core,
            libsys_fn::LCONG48,
            [param, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        assert_eq!(
            call(&mut core, libsys_fn::LRAND48, [0; 9]),
            89400484
        );
        let mut b = [0u8; 14];
        for (i, w) in [0u16, 0, 0, 1, 0, 0, 7].iter().enumerate() {
            b[2 * i..2 * i + 2].copy_from_slice(&w.to_le_bytes());
        }
        core.write_bytes(param, &b).unwrap();
        call(
            &mut core,
            libsys_fn::LCONG48,
            [param, 0, 0, 0, 0, 0, 0, 0, 0],
        );
        // X=7 then 14: lrand48 is X>>17 = 0 both,
        // drand48 proves the step: X=21 after.
        call(&mut core, libsys_fn::LRAND48, [0; 9]);
        call(&mut core, libsys_fn::LRAND48, [0; 9]);
        assert_eq!(
            call_f(&mut core, libsys_fn::DRAND48, [0; 9]),
            21.0 / (1u64 << 48) as f64
        );
        // srand48 restores default a/c after lcong48.
        call(&mut core, libsys_fn::SRAND48, [1, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(
            call(&mut core, libsys_fn::LRAND48, [0; 9]),
            89400484
        );

        // rand_r: caller seed stepped in place.
        let seed = core.data_alloc(4, 4);
        core.write_bytes(seed, &1u32.to_le_bytes()).unwrap();
        assert_eq!(
            call(
                &mut core,
                libsys_fn::RAND_R,
                [seed, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            16838
        );
        let sb = guest_bytes(&core, seed, 4);
        assert_eq!(
            u32::from_le_bytes([sb[0], sb[1], sb[2], sb[3]]),
            1103527590
        );
        assert_eq!(
            call(
                &mut core,
                libsys_fn::RAND_R,
                [seed, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            38526
        );
        assert_eq!(call(&mut core, libsys_fn::RAND_R, [0; 9]), 0);
    }

    #[test]
    fn clock_host_page_size_cpuclockid_symbols_and_guest_round_trip() {
        for (symbol, index) in [
            ("_clock", libsys_fn::CLOCK_FN),
            ("_host_page_size", libsys_fn::HOST_PAGE_SIZE),
            (
                "_clock_getcpuclockid",
                libsys_fn::CLOCK_GETCPUCLOCKID,
            ),
            (
                "_pthread_getcpuclockid",
                libsys_fn::PTHREAD_GETCPUCLOCKID,
            ),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };

        // clock(): non-negative, non-decreasing,
        // whole 10ms ticks in CLOCKS_PER_SEC units.
        let c1 = call(&mut core, libsys_fn::CLOCK_FN, [0; 9]);
        let c2 = call(&mut core, libsys_fn::CLOCK_FN, [0; 9]);
        assert!(c1 >= 0 && c2 >= c1, "clock {c1} {c2}");
        assert_eq!(c1 % 10_000, 0);

        // host_page_size: 16384, the getpagesize
        // model; NULL host/out is KERN_INVALID_ARGUMENT.
        let out = core.data_alloc(8, 8);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::HOST_PAGE_SIZE,
                [1, out, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        let b = guest_bytes(&core, out, 8);
        assert_eq!(u64::from_le_bytes(b.try_into().unwrap()), 16384);
        assert_eq!(
            call(&mut core, libsys_fn::GETPAGESIZE, [0; 9]),
            16384
        );
        for x in [[0, out], [1, 0]] {
            assert_eq!(
                call(
                    &mut core,
                    libsys_fn::HOST_PAGE_SIZE,
                    [x[0], x[1], 0, 0, 0, 0, 0, 0, 0]
                ),
                4
            );
        }

        // cpuclockid: Darwin 12/16, errors returned
        // as the error number itself, out untouched.
        let id = core.data_alloc(4, 4);
        core.write_bytes(id, &(-1i32).to_le_bytes()).unwrap();
        assert_eq!(
            call(
                &mut core,
                libsys_fn::CLOCK_GETCPUCLOCKID,
                [0, id, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        let b = guest_bytes(&core, id, 4);
        assert_eq!(i32::from_le_bytes(b.try_into().unwrap()), 12);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::CLOCK_GETCPUCLOCKID,
                [
                    u64::from(std::process::id()),
                    id,
                    0, 0, 0, 0, 0, 0, 0
                ]
            ),
            0
        );
        core.write_bytes(id, &(-1i32).to_le_bytes()).unwrap();
        assert_eq!(
            call(
                &mut core,
                libsys_fn::CLOCK_GETCPUCLOCKID,
                [999_999, id, 0, 0, 0, 0, 0, 0, 0]
            ),
            i64::from(ESRCH)
        );
        let b = guest_bytes(&core, id, 4);
        assert_eq!(i32::from_le_bytes(b.try_into().unwrap()), -1);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::CLOCK_GETCPUCLOCKID,
                [0, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            i64::from(EINVAL)
        );
        assert_eq!(
            call(
                &mut core,
                libsys_fn::PTHREAD_GETCPUCLOCKID,
                [1, id, 0, 0, 0, 0, 0, 0, 0]
            ),
            0
        );
        let b = guest_bytes(&core, id, 4);
        assert_eq!(i32::from_le_bytes(b.try_into().unwrap()), 16);
        assert_eq!(
            call(
                &mut core,
                libsys_fn::PTHREAD_GETCPUCLOCKID,
                [0, id, 0, 0, 0, 0, 0, 0, 0]
            ),
            i64::from(ESRCH)
        );
        assert_eq!(
            call(
                &mut core,
                libsys_fn::PTHREAD_GETCPUCLOCKID,
                [1, 0, 0, 0, 0, 0, 0, 0, 0]
            ),
            i64::from(EINVAL)
        );
        // The handed-back ids are servable.
        let ts = core.data_alloc(16, 8);
        for clk in [12u64, 16] {
            assert_eq!(
                call(
                    &mut core,
                    libsys_fn::CLOCK_GETTIME,
                    [clk, ts, 0, 0, 0, 0, 0, 0, 0]
                ),
                0
            );
        }
    }

    #[test]
    fn sched_priority_scheduler_symbols_and_guest_round_trip() {
        for (symbol, index) in [
            ("_sched_get_priority_max", libsys_fn::SCHED_GET_PRIORITY_MAX),
            ("_sched_get_priority_min", libsys_fn::SCHED_GET_PRIORITY_MIN),
            ("_sched_getscheduler", libsys_fn::SCHED_GETSCHEDULER),
            ("_sched_setscheduler", libsys_fn::SCHED_SETSCHEDULER),
            ("_sched_getparam", libsys_fn::SCHED_GETPARAM),
            ("_sched_setparam", libsys_fn::SCHED_SETPARAM),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        // Neighbors stay ENOSYS, never guessed.
        for name in ["sched_rr_get_interval"] {
            assert_eq!(
                libsys_fn_for_symbol(&format!("_{name}")),
                None,
                "{name} stays ENOSYS"
            );
        }
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let param = core.data_alloc(4, 4);
        let prio_at = |core: &BridgeCore| -> i32 {
            let b = guest_bytes(core, param, 4);
            i32::from_le_bytes(b.try_into().unwrap())
        };

        // Darwin band 15..=47, policy unvalidated.
        for policy in [1u64, 2, 4, 99] {
            assert_eq!(
                call(&mut core, libsys_fn::SCHED_GET_PRIORITY_MAX, [policy, 0, 0, 0, 0, 0, 0, 0, 0]),
                47
            );
            assert_eq!(
                call(&mut core, libsys_fn::SCHED_GET_PRIORITY_MIN, [policy, 0, 0, 0, 0, 0, 0, 0, 0]),
                15
            );
        }
        // Default OTHER/31 for self and pid 1.
        assert_eq!(call(&mut core, libsys_fn::SCHED_GETSCHEDULER, [0; 9]), 1);
        assert_eq!(
            call(&mut core, libsys_fn::SCHED_GETSCHEDULER, [1, 0, 0, 0, 0, 0, 0, 0, 0]),
            1
        );
        assert_eq!(
            call(&mut core, libsys_fn::SCHED_GETPARAM, [0, param, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(prio_at(&core), 31);
        assert_eq!(
            call(&mut core, libsys_fn::SCHED_GETSCHEDULER, [999_999, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), ESRCH);

        // setparam moves priority inside the band only.
        core.write_bytes(param, &40i32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::SCHED_SETPARAM, [0, param, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::SCHED_GETPARAM, [0, param, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(prio_at(&core), 40);
        for bad in [14i32, 48] {
            core.write_bytes(param, &bad.to_le_bytes()).unwrap();
            assert_eq!(
                call(&mut core, libsys_fn::SCHED_SETPARAM, [0, param, 0, 0, 0, 0, 0, 0, 0]),
                -1
            );
            assert_eq!(errno(&cell, &mut core), EINVAL);
        }
        assert_eq!(
            call(&mut core, libsys_fn::SCHED_SETPARAM, [1, param, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EPERM);
        assert_eq!(
            call(&mut core, libsys_fn::SCHED_GETPARAM, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EFAULT);

        // setscheduler OTHER returns previous policy
        // and stores priority; RR/FIFO are EPERM and
        // change nothing; unknown policy is EINVAL.
        core.write_bytes(param, &20i32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::SCHED_SETSCHEDULER, [0, 1, param, 0, 0, 0, 0, 0, 0]),
            1
        );
        assert_eq!(
            call(&mut core, libsys_fn::SCHED_GETPARAM, [0, param, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(prio_at(&core), 20);
        for policy in [2u64, 4] {
            core.write_bytes(param, &47i32.to_le_bytes()).unwrap();
            assert_eq!(
                call(&mut core, libsys_fn::SCHED_SETSCHEDULER, [0, policy, param, 0, 0, 0, 0, 0, 0]),
                -1
            );
            assert_eq!(errno(&cell, &mut core), EPERM);
        }
        assert_eq!(call(&mut core, libsys_fn::SCHED_GETSCHEDULER, [0; 9]), 1);
        core.write_bytes(param, &31i32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::SCHED_SETSCHEDULER, [0, 3, param, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EINVAL);
        assert_eq!(
            call(&mut core, libsys_fn::SCHED_SETSCHEDULER, [0, 1, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EFAULT);
    }

    #[test]
    fn grouplist_initgroups_symbols_and_guest_round_trip() {
        for (symbol, index) in [
            ("_getgrouplist", libsys_fn::GETGROUPLIST),
            ("_initgroups", libsys_fn::INITGROUPS),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!(
                (libsys_fn::FIRST..=libsys_fn::LAST).contains(&index)
            );
        }
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let errno = |cell: &Rc<crate::hle_dispatch::StateCell<HleState>>,
                     core: &mut BridgeCore|
         -> i32 { cell.borrow_mut().libsys.errno_value(core) };
        let name = write_cstr(&mut core, "mobile");
        let nobody = write_cstr(&mut core, "nobody");
        let groups = core.data_alloc(64, 4);
        let ngroups = core.data_alloc(4, 4);
        let set_cap = |core: &mut BridgeCore, cap: i32| {
            core.write_bytes(ngroups, &cap.to_le_bytes()).unwrap();
        };
        let read_ngroups = |core: &BridgeCore| -> i32 {
            let b = guest_bytes(core, ngroups, 4);
            i32::from_le_bytes(b.try_into().unwrap())
        };
        let read_groups = |core: &BridgeCore, n: usize| -> Vec<u32> {
            guest_bytes(core, groups, n * 4)
                .chunks_exact(4)
                .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
                .collect()
        };

        // mobile/20: basegid first, then the
        // identity set without repeating 20; the
        // same set getgroups answers.
        set_cap(&mut core, 16);
        assert_eq!(
            call(&mut core, libsys_fn::GETGROUPLIST, [name, 20, groups, ngroups, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(read_ngroups(&core), 3);
        assert_eq!(read_groups(&core, 3), vec![20, 12, 61]);
        // A different basegid leads, 20 follows.
        set_cap(&mut core, 16);
        assert_eq!(
            call(&mut core, libsys_fn::GETGROUPLIST, [name, 80, groups, ngroups, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(read_ngroups(&core), 4);
        assert_eq!(read_groups(&core, 4), vec![80, 20, 12, 61]);
        // Unknown name: basegid alone.
        set_cap(&mut core, 16);
        assert_eq!(
            call(&mut core, libsys_fn::GETGROUPLIST, [nobody, 20, groups, ngroups, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(read_ngroups(&core), 1);
        assert_eq!(read_groups(&core, 1), vec![20]);

        // Short array: -1, fills what fits,
        // *ngroups is the full count, errno
        // untouched.
        core.write_bytes(groups, &[0xffu8; 16]).unwrap();
        set_cap(&mut core, 2);
        let before = errno(&cell, &mut core);
        assert_eq!(
            call(&mut core, libsys_fn::GETGROUPLIST, [name, 20, groups, ngroups, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(read_ngroups(&core), 3);
        assert_eq!(read_groups(&core, 2), vec![20, 12]);
        assert_eq!(errno(&cell, &mut core), before);
        // Zero capacity is the count query shape.
        set_cap(&mut core, 0);
        assert_eq!(
            call(&mut core, libsys_fn::GETGROUPLIST, [name, 20, 0, ngroups, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(read_ngroups(&core), 3);

        // NULL pointers are EFAULT.
        for x in [
            [0, 20, groups, ngroups, 0, 0, 0, 0, 0],
            [name, 20, groups, 0, 0, 0, 0, 0, 0],
        ] {
            assert_eq!(call(&mut core, libsys_fn::GETGROUPLIST, x), -1);
            assert_eq!(errno(&cell, &mut core), EFAULT);
        }
        set_cap(&mut core, 16);
        assert_eq!(
            call(&mut core, libsys_fn::GETGROUPLIST, [name, 20, 0, ngroups, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EFAULT);

        // initgroups: EPERM for uid 501, and the
        // supplementary set does not move.
        assert_eq!(
            call(&mut core, libsys_fn::INITGROUPS, [name, 20, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EPERM);
        assert_eq!(
            call(&mut core, libsys_fn::INITGROUPS, [0, 20, 0, 0, 0, 0, 0, 0, 0]),
            -1
        );
        assert_eq!(errno(&cell, &mut core), EFAULT);
        assert_eq!(
            call(&mut core, libsys_fn::GETGROUPS, [0, 0, 0, 0, 0, 0, 0, 0, 0]),
            3
        );
    }

    #[test]
    fn pthread_schedparam_symbols_and_shared_state_round_trip() {
        for (symbol, index) in [
            ("_pthread_getschedparam", libsys_fn::PTHREAD_GETSCHEDPARAM),
            ("_pthread_setschedparam", libsys_fn::PTHREAD_SETSCHEDPARAM),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!((libsys_fn::FIRST..=libsys_fn::LAST).contains(&index));
        }
        // No modeled RR quantum: stays ENOSYS.
        assert_eq!(libsys_fn_for_symbol("_sched_rr_get_interval"), None);
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let policy = core.data_alloc(4, 4);
        let param = core.data_alloc(4, 4);
        let read_i32 = |core: &BridgeCore, at: u64| -> i32 {
            i32::from_le_bytes(guest_bytes(core, at, 4).try_into().unwrap())
        };
        // Default OTHER/31, pthread_self is 1.
        assert_eq!(
            call(&mut core, libsys_fn::PTHREAD_GETSCHEDPARAM,
                 [1, policy, param, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(read_i32(&core, policy), 1);
        assert_eq!(read_i32(&core, param), 31);
        // Errors return the number itself.
        for (index, x, want) in [
            (libsys_fn::PTHREAD_GETSCHEDPARAM,
             [0, policy, param, 0, 0, 0, 0, 0, 0], i64::from(ESRCH)),
            (libsys_fn::PTHREAD_GETSCHEDPARAM,
             [1, 0, param, 0, 0, 0, 0, 0, 0], i64::from(EINVAL)),
            (libsys_fn::PTHREAD_GETSCHEDPARAM,
             [1, policy, 0, 0, 0, 0, 0, 0, 0], i64::from(EINVAL)),
            (libsys_fn::PTHREAD_SETSCHEDPARAM,
             [0, 1, param, 0, 0, 0, 0, 0, 0], i64::from(ESRCH)),
            (libsys_fn::PTHREAD_SETSCHEDPARAM,
             [1, 99, param, 0, 0, 0, 0, 0, 0], i64::from(EINVAL)),
            (libsys_fn::PTHREAD_SETSCHEDPARAM,
             [1, 1, 0, 0, 0, 0, 0, 0, 0], i64::from(EINVAL)),
            (libsys_fn::PTHREAD_SETSCHEDPARAM,
             [1, 2, param, 0, 0, 0, 0, 0, 0], i64::from(EPERM)),
            (libsys_fn::PTHREAD_SETSCHEDPARAM,
             [1, 4, param, 0, 0, 0, 0, 0, 0], i64::from(EPERM)),
        ] {
            assert_eq!(call(&mut core, index, x), want);
        }
        // Out-of-band priority is EINVAL, state unmoved.
        core.write_bytes(param, &48i32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::PTHREAD_SETSCHEDPARAM,
                 [1, 1, param, 0, 0, 0, 0, 0, 0]),
            i64::from(EINVAL)
        );
        // In-band set moves the shared state: the
        // sched_* family reads the same priority.
        core.write_bytes(param, &40i32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::PTHREAD_SETSCHEDPARAM,
                 [1, 1, param, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::SCHED_GETPARAM,
                 [0, param, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(read_i32(&core, param), 40);
        assert_eq!(
            call(&mut core, libsys_fn::PTHREAD_GETSCHEDPARAM,
                 [1, policy, param, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(read_i32(&core, policy), 1);
        assert_eq!(read_i32(&core, param), 40);
    }

    #[test]
    fn host_task_info_symbols_and_sysctl_consistent_values() {
        for (symbol, index) in [
            ("_host_info", libsys_fn::HOST_INFO),
            ("_task_info", libsys_fn::TASK_INFO),
        ] {
            assert_eq!(libsys_fn_for_symbol(symbol), Some(index));
            assert!((libsys_fn::FIRST..=libsys_fn::LAST).contains(&index));
        }
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let out = core.data_alloc(48, 8);
        let countp = core.data_alloc(4, 4);
        let set_count = |core: &mut BridgeCore, n: u32| {
            core.write_bytes(countp, &n.to_le_bytes()).unwrap();
        };
        let count = |core: &BridgeCore| -> u32 {
            u32::from_le_bytes(guest_bytes(core, countp, 4).try_into().unwrap())
        };
        let word = |core: &BridgeCore, i: u64| -> u32 {
            u32::from_le_bytes(
                guest_bytes(core, out + i * 4, 4).try_into().unwrap(),
            )
        };
        // HOST_BASIC_INFO full form: sysctl model
        // 4 cpus / 8 GiB, ARM64E, memory_size the
        // 32-bit truncation (0), max_mem exact.
        set_count(&mut core, 12);
        assert_eq!(
            call(&mut core, libsys_fn::HOST_INFO,
                 [3, 1, out, countp, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(count(&core), 12);
        let words: Vec<u32> = (0..10).map(|i| word(&core, i)).collect();
        assert_eq!(
            words,
            vec![4, 4, 0, 0x0100_000c, 2, 0, 4, 4, 4, 4]
        );
        assert_eq!(
            u64::from_le_bytes(
                guest_bytes(&core, out + 40, 8).try_into().unwrap()
            ),
            8 * 1024 * 1024 * 1024
        );
        // Old 5-word form, then short-count failure.
        set_count(&mut core, 5);
        assert_eq!(
            call(&mut core, libsys_fn::HOST_INFO,
                 [3, 1, out, countp, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(count(&core), 5);
        set_count(&mut core, 4);
        assert_eq!(
            call(&mut core, libsys_fn::HOST_INFO,
                 [3, 1, out, countp, 0, 0, 0, 0, 0]),
            5
        );
        // Bad port/flavor/nulls.
        set_count(&mut core, 12);
        for (index, x, want) in [
            (libsys_fn::HOST_INFO, [0, 1, out, countp, 0, 0, 0, 0, 0], 4),
            (libsys_fn::HOST_INFO, [1, 1, out, countp, 0, 0, 0, 0, 0], 22),
            (libsys_fn::HOST_INFO, [3, 2, out, countp, 0, 0, 0, 0, 0], 4),
            (libsys_fn::HOST_INFO, [3, 1, 0, countp, 0, 0, 0, 0, 0], 4),
            (libsys_fn::HOST_INFO, [3, 1, out, 0, 0, 0, 0, 0, 0], 4),
            (libsys_fn::TASK_INFO, [0, 20, out, countp, 0, 0, 0, 0, 0], 4),
            (libsys_fn::TASK_INFO, [3, 20, out, countp, 0, 0, 0, 0, 0], 16),
            (libsys_fn::TASK_INFO, [1, 5, out, countp, 0, 0, 0, 0, 0], 4),
            (libsys_fn::TASK_INFO, [1, 20, 0, countp, 0, 0, 0, 0, 0], 4),
        ] {
            assert_eq!(call(&mut core, index, x), want);
        }
        set_count(&mut core, 11);
        assert_eq!(
            call(&mut core, libsys_fn::TASK_INFO,
                 [1, 20, out, countp, 0, 0, 0, 0, 0]),
            4
        );
        // MACH_TASK_BASIC_INFO: real /proc sizes,
        // resident within virtual, policy/suspend 0.
        set_count(&mut core, 12);
        assert_eq!(
            call(&mut core, libsys_fn::TASK_INFO,
                 [1, 20, out, countp, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(count(&core), 12);
        let size = |core: &BridgeCore, off: u64| -> u64 {
            u64::from_le_bytes(
                guest_bytes(core, out + off, 8).try_into().unwrap(),
            )
        };
        assert!(size(&core, 0) >= size(&core, 8));
        assert!(size(&core, 8) > 0);
        assert!(size(&core, 16) >= size(&core, 8));
        assert_eq!(word(&core, 10), 0);
        assert_eq!(word(&core, 11), 0);
        // TASK_AUDIT_TOKEN (15): auid unset (-1),
        // guest credentials 501/20, pid the host
        // process getpid answers, asid 0,
        // pidversion 1. Short capacity writes
        // nothing, reports 0, still succeeds.
        set_count(&mut core, 8);
        assert_eq!(
            call(&mut core, libsys_fn::TASK_INFO,
                 [1, 15, out, countp, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(count(&core), 8);
        let token: Vec<u32> = (0..8).map(|i| word(&core, i)).collect();
        assert_eq!(
            token,
            vec![
                u32::MAX, 501, 20, 501, 20,
                std::process::id(), 0, 1,
            ]
        );
        set_count(&mut core, 7);
        assert_eq!(
            call(&mut core, libsys_fn::TASK_INFO,
                 [1, 15, out, countp, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(count(&core), 0);
        assert_eq!(word(&core, 0), u32::MAX);
    }

    #[test]
    fn thread_info_symbols_and_proc_consistent_values() {
        assert_eq!(
            libsys_fn_for_symbol("_thread_info"),
            Some(libsys_fn::THREAD_INFO)
        );
        assert!(
            (libsys_fn::FIRST..=libsys_fn::LAST)
                .contains(&libsys_fn::THREAD_INFO)
        );
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: libsys_fn::THREAD_INFO as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(
                &cell, core, libsys_fn::THREAD_INFO, &mut gate,
            )
            .unwrap();
            gate.x[0] as i64
        };
        let out = core.data_alloc(112, 8);
        let countp = core.data_alloc(4, 4);
        let set_count = |core: &mut BridgeCore, n: u32| {
            core.write_bytes(countp, &n.to_le_bytes()).unwrap();
        };
        let count = |core: &BridgeCore| -> u32 {
            u32::from_le_bytes(guest_bytes(core, countp, 4).try_into().unwrap())
        };
        let word = |core: &BridgeCore, i: u64| -> i32 {
            i32::from_le_bytes(
                guest_bytes(core, out + i * 4, 4).try_into().unwrap(),
            )
        };
        // THREAD_BASIC_INFO: usage within scale,
        // policy timeshare, running, rest 0.
        set_count(&mut core, 10);
        assert_eq!(call(&mut core, [2, 3, out, countp, 0, 0, 0, 0, 0]), 0);
        assert_eq!(count(&core), 10);
        assert!((0..=1000).contains(&word(&core, 4)));
        assert_eq!(
            [word(&core, 5), word(&core, 6), word(&core, 7),
             word(&core, 8), word(&core, 9)],
            [1, 1, 0, 0, 0]
        );
        // THREAD_IDENTIFIER_INFO: id 1, rest 0.
        set_count(&mut core, 6);
        assert_eq!(call(&mut core, [2, 4, out, countp, 0, 0, 0, 0, 0]), 0);
        assert_eq!(count(&core), 6);
        assert_eq!(
            u64::from_le_bytes(
                guest_bytes(&core, out, 8).try_into().unwrap()
            ),
            1
        );
        assert_eq!(guest_bytes(&core, out + 8, 16), vec![0u8; 16]);
        // THREAD_EXTENDED_INFO: sched priorities,
        // name "main" at offset 48.
        set_count(&mut core, 28);
        assert_eq!(call(&mut core, [2, 5, out, countp, 0, 0, 0, 0, 0]), 0);
        assert_eq!(count(&core), 28);
        assert_eq!(
            [word(&core, 5), word(&core, 6), word(&core, 9),
             word(&core, 10), word(&core, 11)],
            [1, 1, 31, 31, 47]
        );
        assert_eq!(guest_bytes(&core, out + 48, 5), b"main\0");
        // Bad port/flavor/null/short capacity.
        set_count(&mut core, 28);
        for x in [
            [0, 3, out, countp, 0, 0, 0, 0, 0],
            [1, 3, out, countp, 0, 0, 0, 0, 0],
            [2, 6, out, countp, 0, 0, 0, 0, 0],
            [2, 3, 0, countp, 0, 0, 0, 0, 0],
            [2, 3, out, 0, 0, 0, 0, 0, 0],
        ] {
            assert_eq!(call(&mut core, x), 4);
        }
        set_count(&mut core, 9);
        assert_eq!(call(&mut core, [2, 3, out, countp, 0, 0, 0, 0, 0]), 4);
    }

    #[test]
    fn host_statistics_cpu_load_from_proc_stat() {
        assert_eq!(
            libsys_fn_for_symbol("_host_statistics"),
            Some(libsys_fn::HOST_STATISTICS)
        );
        assert!(
            (libsys_fn::FIRST..=libsys_fn::LAST)
                .contains(&libsys_fn::HOST_STATISTICS)
        );
        // Unserved flavors are not symbols, they are
        // flavors: LOAD/VM answer invalid argument
        // below, never invented counts.
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: libsys_fn::HOST_STATISTICS as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(
                &cell, core, libsys_fn::HOST_STATISTICS, &mut gate,
            )
            .unwrap();
            gate.x[0] as i64
        };
        let out = core.data_alloc(16, 8);
        let countp = core.data_alloc(4, 4);
        let set_count = |core: &mut BridgeCore, n: u32| {
            core.write_bytes(countp, &n.to_le_bytes()).unwrap();
        };
        let count = |core: &BridgeCore| -> u32 {
            u32::from_le_bytes(guest_bytes(core, countp, 4).try_into().unwrap())
        };
        let word = |core: &BridgeCore, i: u64| -> u32 {
            u32::from_le_bytes(
                guest_bytes(core, out + i * 4, 4).try_into().unwrap(),
            )
        };
        // HOST_CPU_LOAD_INFO: real /proc/stat ticks,
        // idle and user nonzero on a booted host,
        // NICE 0 as XNU leaves it, count 4. A second
        // read never goes backwards (wrapping aside,
        // same-boot deltas are small).
        set_count(&mut core, 4);
        assert_eq!(call(&mut core, [3, 3, out, countp, 0, 0, 0, 0, 0]), 0);
        assert_eq!(count(&core), 4);
        let first: Vec<u32> = (0..4).map(|i| word(&core, i)).collect();
        assert!(first[0] > 0 && first[2] > 0);
        assert_eq!(first[3], 0);
        set_count(&mut core, 16);
        assert_eq!(call(&mut core, [3, 3, out, countp, 0, 0, 0, 0, 0]), 0);
        assert_eq!(count(&core), 4);
        for i in 0..3 {
            assert!(word(&core, i as u64) >= first[i]);
        }
        // Short capacity KERN_FAILURE (XNU rule);
        // LOAD/VM/unknown flavors, nulls invalid
        // argument; null/non-host port invalid host.
        set_count(&mut core, 3);
        assert_eq!(call(&mut core, [3, 3, out, countp, 0, 0, 0, 0, 0]), 5);
        set_count(&mut core, 16);
        for (x, want) in [
            ([3, 1, out, countp, 0, 0, 0, 0, 0], 4),
            ([3, 2, out, countp, 0, 0, 0, 0, 0], 4),
            ([3, 99, out, countp, 0, 0, 0, 0, 0], 4),
            ([3, 3, 0, countp, 0, 0, 0, 0, 0], 4),
            ([3, 3, out, 0, 0, 0, 0, 0, 0], 4),
            ([0, 3, out, countp, 0, 0, 0, 0, 0], 22),
            ([1, 3, out, countp, 0, 0, 0, 0, 0], 22),
        ] {
            assert_eq!(call(&mut core, x), want);
        }
    }

    #[test]
    fn task_threads_single_self_thread_array() {
        assert_eq!(
            libsys_fn_for_symbol("_task_threads"),
            Some(libsys_fn::TASK_THREADS)
        );
        assert!(
            (libsys_fn::FIRST..=libsys_fn::LAST)
                .contains(&libsys_fn::TASK_THREADS)
        );
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let arrayp = core.data_alloc(8, 8);
        let countp = core.data_alloc(4, 4);
        // One thread: the self port thread_info
        // serves, count 1, array vm_deallocate-able
        // as Mach requires of the caller.
        assert_eq!(
            call(&mut core, libsys_fn::TASK_THREADS,
                 [1, arrayp, countp, 0, 0, 0, 0, 0, 0]),
            0
        );
        let array = u64::from_le_bytes(
            guest_bytes(&core, arrayp, 8).try_into().unwrap(),
        );
        assert!(array != 0);
        assert_eq!(
            u32::from_le_bytes(
                guest_bytes(&core, countp, 4).try_into().unwrap()
            ),
            1
        );
        let port = u32::from_le_bytes(
            guest_bytes(&core, array, 4).try_into().unwrap(),
        );
        assert_eq!(port, darwin_kernel::mach_ipc::THREAD_SELF_PORT);
        // The returned right is usable: identifier
        // info on it answers thread_id 1.
        let out = core.data_alloc(24, 8);
        core.write_bytes(countp, &6u32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::THREAD_INFO,
                 [port as u64, 4, out, countp, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            u64::from_le_bytes(
                guest_bytes(&core, out, 8).try_into().unwrap()
            ),
            1
        );
        // Caller cleanup shape: vm_deallocate the
        // array, then a fresh call still succeeds
        // with its own array.
        assert_eq!(
            call(&mut core, libsys_fn::VM_DEALLOCATE,
                 [1, array, 4, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::TASK_THREADS,
                 [1, arrayp, countp, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            u32::from_le_bytes(
                guest_bytes(&core, countp, 4).try_into().unwrap()
            ),
            1
        );
        // Null task/outs invalid argument, non-self
        // task invalid task.
        for (x, want) in [
            ([0, arrayp, countp, 0, 0, 0, 0, 0, 0], 4),
            ([1, 0, countp, 0, 0, 0, 0, 0, 0], 4),
            ([1, arrayp, 0, 0, 0, 0, 0, 0, 0], 4),
            ([3, arrayp, countp, 0, 0, 0, 0, 0, 0], 16),
            ([2, arrayp, countp, 0, 0, 0, 0, 0, 0], 16),
        ] {
            assert_eq!(
                call(&mut core, libsys_fn::TASK_THREADS, x),
                want
            );
        }
    }

    #[test]
    fn host_processor_info_basic_and_load() {
        assert_eq!(
            libsys_fn_for_symbol("_host_processor_info"),
            Some(libsys_fn::HOST_PROCESSOR_INFO)
        );
        assert!(
            (libsys_fn::FIRST..=libsys_fn::LAST)
                .contains(&libsys_fn::HOST_PROCESSOR_INFO)
        );
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let countp = core.data_alloc(4, 4);
        let arrayp = core.data_alloc(8, 8);
        let infocountp = core.data_alloc(4, 4);
        let rd32 = |core: &BridgeCore, addr: u64| -> u32 {
            u32::from_le_bytes(
                guest_bytes(core, addr, 4).try_into().unwrap(),
            )
        };
        let array = |core: &BridgeCore| -> u64 {
            u64::from_le_bytes(
                guest_bytes(core, arrayp, 8).try_into().unwrap(),
            )
        };
        // BASIC: 4 cpus (the hw.ncpu model), 20 words,
        // slot/is_master shape, array vm_deallocate-able.
        assert_eq!(
            call(&mut core, libsys_fn::HOST_PROCESSOR_INFO,
                 [3, 1, countp, arrayp, infocountp, 0, 0, 0, 0]),
            0
        );
        assert_eq!(rd32(&core, countp), 4);
        assert_eq!(rd32(&core, infocountp), 20);
        let a = array(&core);
        assert!(a != 0);
        for slot in 0..4u64 {
            let base = a + slot * 20;
            assert_eq!(rd32(&core, base), 0x0100_000c);
            assert_eq!(rd32(&core, base + 4), 2);
            assert_eq!(rd32(&core, base + 8), 1);
            assert_eq!(rd32(&core, base + 12), slot as u32);
            assert_eq!(
                rd32(&core, base + 16),
                u32::from(slot == 0)
            );
        }
        assert_eq!(
            call(&mut core, libsys_fn::VM_DEALLOCATE,
                 [1, a, 80, 0, 0, 0, 0, 0, 0]),
            0
        );
        // CPU_LOAD: 16 words, per-cpu idle/user nonzero
        // on a booted host, NICE 0, second read never
        // goes backwards per cpu.
        assert_eq!(
            call(&mut core, libsys_fn::HOST_PROCESSOR_INFO,
                 [3, 2, countp, arrayp, infocountp, 0, 0, 0, 0]),
            0
        );
        assert_eq!(rd32(&core, countp), 4);
        assert_eq!(rd32(&core, infocountp), 16);
        let a = array(&core);
        let first: Vec<u32> =
            (0..16).map(|i| rd32(&core, a + i * 4)).collect();
        for cpu in 0..4 {
            assert!(first[cpu * 4] > 0);
            assert!(first[cpu * 4 + 2] > 0);
            assert_eq!(first[cpu * 4 + 3], 0);
        }
        assert_eq!(
            call(&mut core, libsys_fn::HOST_PROCESSOR_INFO,
                 [3, 2, countp, arrayp, infocountp, 0, 0, 0, 0]),
            0
        );
        let a2 = array(&core);
        for i in 0..16u64 {
            assert!(rd32(&core, a2 + i * 4) >= first[i as usize]);
        }
        // Unknown flavor/null outs invalid argument,
        // null/non-host port invalid host.
        for (x, want) in [
            ([3, 3, countp, arrayp, infocountp, 0, 0, 0, 0], 4),
            ([3, 99, countp, arrayp, infocountp, 0, 0, 0, 0], 4),
            ([3, 1, 0, arrayp, infocountp, 0, 0, 0, 0], 4),
            ([3, 1, countp, 0, infocountp, 0, 0, 0, 0], 4),
            ([3, 1, countp, arrayp, 0, 0, 0, 0, 0], 4),
            ([0, 1, countp, arrayp, infocountp, 0, 0, 0, 0], 22),
            ([1, 1, countp, arrayp, infocountp, 0, 0, 0, 0], 22),
        ] {
            assert_eq!(
                call(&mut core, libsys_fn::HOST_PROCESSOR_INFO, x),
                want
            );
        }
    }

    #[test]
    fn host_processors_and_processor_info_slots() {
        assert_eq!(
            libsys_fn_for_symbol("_host_processors"),
            Some(libsys_fn::HOST_PROCESSORS)
        );
        assert_eq!(
            libsys_fn_for_symbol("_processor_info"),
            Some(libsys_fn::PROCESSOR_INFO)
        );
        assert!(
            (libsys_fn::FIRST..=libsys_fn::LAST)
                .contains(&libsys_fn::PROCESSOR_INFO)
        );
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let listp = core.data_alloc(8, 8);
        let countp = core.data_alloc(4, 4);
        let hostp = core.data_alloc(4, 4);
        let out = core.data_alloc(20, 8);
        let rd32 = |core: &BridgeCore, addr: u64| -> u32 {
            u32::from_le_bytes(
                guest_bytes(core, addr, 4).try_into().unwrap(),
            )
        };
        // processor_info before any port is handed out:
        // no name is a processor yet.
        core.write_bytes(countp, &5u32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::PROCESSOR_INFO,
                 [3, 1, hostp, out, countp, 0, 0, 0, 0]),
            4
        );
        // 4 distinct nonzero ports, count 4, list
        // vm_deallocate-able; a second call hands back
        // the same names.
        assert_eq!(
            call(&mut core, libsys_fn::HOST_PROCESSORS,
                 [3, listp, countp, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(rd32(&core, countp), 4);
        let list = u64::from_le_bytes(
            guest_bytes(&core, listp, 8).try_into().unwrap(),
        );
        let ports: Vec<u32> =
            (0..4).map(|i| rd32(&core, list + i * 4)).collect();
        assert!(ports.iter().all(|&name| name != 0));
        let mut sorted = ports.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 4);
        assert_eq!(
            call(&mut core, libsys_fn::VM_DEALLOCATE,
                 [1, list, 16, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::HOST_PROCESSORS,
                 [3, listp, countp, 0, 0, 0, 0, 0, 0]),
            0
        );
        let list2 = u64::from_le_bytes(
            guest_bytes(&core, listp, 8).try_into().unwrap(),
        );
        for i in 0..4u64 {
            assert_eq!(rd32(&core, list2 + i * 4), ports[i as usize]);
        }
        // BASIC per slot agrees with host_processor_info
        // shape; host written back is the host port.
        for (slot, &name) in ports.iter().enumerate() {
            core.write_bytes(countp, &5u32.to_le_bytes())
                .unwrap();
            assert_eq!(
                call(&mut core, libsys_fn::PROCESSOR_INFO,
                     [name as u64, 1, hostp, out, countp,
                      0, 0, 0, 0]),
                0
            );
            assert_eq!(rd32(&core, hostp), 3);
            assert_eq!(rd32(&core, countp), 5);
            assert_eq!(rd32(&core, out), 0x0100_000c);
            assert_eq!(rd32(&core, out + 12), slot as u32);
            assert_eq!(
                rd32(&core, out + 16),
                u32::from(slot == 0)
            );
        }
        // CPU_LOAD for slot 0: real ticks, NICE 0.
        core.write_bytes(countp, &4u32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::PROCESSOR_INFO,
                 [ports[0] as u64, 2, hostp, out, countp,
                  0, 0, 0, 0]),
            0
        );
        assert_eq!(rd32(&core, countp), 4);
        assert!(rd32(&core, out) > 0);
        assert!(rd32(&core, out + 8) > 0);
        assert_eq!(rd32(&core, out + 12), 0);
        // Short capacity KERN_FAILURE; unknown flavor,
        // unknown/null processor, null outs invalid
        // argument; host_processors null/non-host rules.
        core.write_bytes(countp, &3u32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::PROCESSOR_INFO,
                 [ports[0] as u64, 2, hostp, out, countp,
                  0, 0, 0, 0]),
            5
        );
        core.write_bytes(countp, &5u32.to_le_bytes()).unwrap();
        for (x, want) in [
            ([ports[0] as u64, 99, hostp, out, countp,
              0, 0, 0, 0], 4),
            ([9999, 1, hostp, out, countp, 0, 0, 0, 0], 4),
            ([0, 1, hostp, out, countp, 0, 0, 0, 0], 4),
            ([ports[0] as u64, 1, 0, out, countp,
              0, 0, 0, 0], 4),
            ([ports[0] as u64, 1, hostp, 0, countp,
              0, 0, 0, 0], 4),
            ([ports[0] as u64, 1, hostp, out, 0,
              0, 0, 0, 0], 4),
        ] {
            assert_eq!(
                call(&mut core, libsys_fn::PROCESSOR_INFO, x),
                want
            );
        }
        for (x, want) in [
            ([3, 0, countp, 0, 0, 0, 0, 0, 0], 4),
            ([3, listp, 0, 0, 0, 0, 0, 0, 0], 4),
            ([0, listp, countp, 0, 0, 0, 0, 0, 0], 22),
            ([1, listp, countp, 0, 0, 0, 0, 0, 0], 22),
        ] {
            assert_eq!(
                call(&mut core, libsys_fn::HOST_PROCESSORS, x),
                want
            );
        }
    }

    #[test]
    fn processor_set_family_one_default_set() {
        for (name, index) in [
            ("_processor_set_default", libsys_fn::PROCESSOR_SET_DEFAULT),
            ("_host_processor_sets", libsys_fn::HOST_PROCESSOR_SETS),
            ("_host_processor_set_priv", libsys_fn::HOST_PROCESSOR_SET_PRIV),
            ("_processor_set_info", libsys_fn::PROCESSOR_SET_INFO),
            ("_processor_set_tasks", libsys_fn::PROCESSOR_SET_TASKS),
            ("_processor_set_threads", libsys_fn::PROCESSOR_SET_THREADS),
        ] {
            assert_eq!(libsys_fn_for_symbol(name), Some(index), "{name}");
            assert!((libsys_fn::FIRST..=libsys_fn::LAST).contains(&index));
        }
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let listp = core.data_alloc(8, 8);
        let countp = core.data_alloc(4, 4);
        let portp = core.data_alloc(4, 4);
        let hostp = core.data_alloc(4, 4);
        let out = core.data_alloc(20, 8);
        let rd32 = |core: &BridgeCore, addr: u64| -> u32 {
            u32::from_le_bytes(guest_bytes(core, addr, 4).try_into().unwrap())
        };
        // Info/tasks before any port is handed out.
        core.write_bytes(countp, &2u32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::PROCESSOR_SET_INFO,
                 [3, 2, hostp, out, countp, 0, 0, 0, 0]),
            4
        );
        assert_eq!(
            call(&mut core, libsys_fn::PROCESSOR_SET_TASKS,
                 [3, listp, countp, 0, 0, 0, 0, 0, 0]),
            4
        );
        // Default set: one nonzero port, stable.
        assert_eq!(
            call(&mut core, libsys_fn::PROCESSOR_SET_DEFAULT,
                 [3, portp, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        let pset = rd32(&core, portp);
        assert_ne!(pset, 0);
        // host_processor_sets lists that same one set.
        assert_eq!(
            call(&mut core, libsys_fn::HOST_PROCESSOR_SETS,
                 [3, listp, countp, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(rd32(&core, countp), 1);
        let list = u64::from_le_bytes(
            guest_bytes(&core, listp, 8).try_into().unwrap(),
        );
        assert_eq!(rd32(&core, list), pset);
        assert_eq!(
            call(&mut core, libsys_fn::VM_DEALLOCATE,
                 [1, list, 4, 0, 0, 0, 0, 0, 0]),
            0
        );
        // Priv returns the same port (XNU neutering).
        assert_eq!(
            call(&mut core, libsys_fn::HOST_PROCESSOR_SET_PRIV,
                 [3, pset as u64, portp, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(rd32(&core, portp), pset);
        // SCHED_INFO: timeshare only, max 47, host back.
        core.write_bytes(countp, &2u32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::PROCESSOR_SET_INFO,
                 [pset as u64, 2, hostp, out, countp, 0, 0, 0, 0]),
            0
        );
        assert_eq!(rd32(&core, hostp), 3);
        assert_eq!(rd32(&core, countp), 2);
        assert_eq!(rd32(&core, out), 1);
        assert_eq!(rd32(&core, out + 4), 47);
        // Tasks/threads: the one guest task/thread.
        for (index, member) in [
            (libsys_fn::PROCESSOR_SET_TASKS, 1),
            (libsys_fn::PROCESSOR_SET_THREADS, 2),
        ] {
            assert_eq!(
                call(&mut core, index,
                     [pset as u64, listp, countp, 0, 0, 0, 0, 0, 0]),
                0
            );
            assert_eq!(rd32(&core, countp), 1);
            let list = u64::from_le_bytes(
                guest_bytes(&core, listp, 8).try_into().unwrap(),
            );
            assert_eq!(rd32(&core, list), member);
            assert_eq!(
                call(&mut core, libsys_fn::VM_DEALLOCATE,
                     [1, list, 4, 0, 0, 0, 0, 0, 0]),
                0
            );
        }
        // BASIC flavor unserved, short cap failure,
        // unknown port/flavor and null outs invalid.
        core.write_bytes(countp, &5u32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::PROCESSOR_SET_INFO,
                 [pset as u64, 1, hostp, out, countp, 0, 0, 0, 0]),
            4
        );
        core.write_bytes(countp, &1u32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::PROCESSOR_SET_INFO,
                 [pset as u64, 2, hostp, out, countp, 0, 0, 0, 0]),
            5
        );
        core.write_bytes(countp, &2u32.to_le_bytes()).unwrap();
        for (index, x, want) in [
            (libsys_fn::PROCESSOR_SET_INFO,
             [9999, 2, hostp, out, countp, 0, 0, 0, 0], 4),
            (libsys_fn::PROCESSOR_SET_INFO,
             [pset as u64, 99, hostp, out, countp, 0, 0, 0, 0], 4),
            (libsys_fn::PROCESSOR_SET_INFO,
             [pset as u64, 2, 0, out, countp, 0, 0, 0, 0], 4),
            (libsys_fn::PROCESSOR_SET_TASKS,
             [9999, listp, countp, 0, 0, 0, 0, 0, 0], 4),
            (libsys_fn::PROCESSOR_SET_THREADS,
             [pset as u64, 0, countp, 0, 0, 0, 0, 0, 0], 4),
            (libsys_fn::PROCESSOR_SET_DEFAULT,
             [0, portp, 0, 0, 0, 0, 0, 0, 0], 22),
            (libsys_fn::PROCESSOR_SET_DEFAULT,
             [3, 0, 0, 0, 0, 0, 0, 0, 0], 4),
            (libsys_fn::HOST_PROCESSOR_SETS,
             [1, listp, countp, 0, 0, 0, 0, 0, 0], 22),
            (libsys_fn::HOST_PROCESSOR_SET_PRIV,
             [3, 9999, portp, 0, 0, 0, 0, 0, 0], 4),
            (libsys_fn::HOST_PROCESSOR_SET_PRIV,
             [0, pset as u64, portp, 0, 0, 0, 0, 0, 0], 4),
        ] {
            assert_eq!(call(&mut core, index, x), want);
        }
        // Priv failure wrote 0 to the out port.
        assert_eq!(rd32(&core, portp), 0);
    }

    #[test]
    fn mach_policy_priority_moves_sched_state() {
        for (name, index) in [
            ("_task_policy", libsys_fn::TASK_POLICY),
            ("_thread_policy", libsys_fn::THREAD_POLICY),
            ("_task_priority", libsys_fn::TASK_PRIORITY),
            ("_thread_priority", libsys_fn::THREAD_PRIORITY),
        ] {
            assert_eq!(libsys_fn_for_symbol(name), Some(index), "{name}");
            assert!((libsys_fn::FIRST..=libsys_fn::LAST).contains(&index));
        }
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let base = core.data_alloc(8, 8);
        let out = core.data_alloc(8, 8);
        let sched_prio = |core: &mut BridgeCore| -> i32 {
            assert_eq!(
                call(core, libsys_fn::SCHED_GETPARAM,
                     [0, out, 0, 0, 0, 0, 0, 0, 0]),
                0
            );
            i32::from_le_bytes(
                guest_bytes(core, out, 4).try_into().unwrap(),
            )
        };
        assert_eq!(sched_prio(&mut core), 31);
        // task_policy timeshare base_priority 40.
        core.write_bytes(base, &40i32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::TASK_POLICY,
                 [1, 1, base, 1, 0, 1, 0, 0, 0]),
            0
        );
        assert_eq!(sched_prio(&mut core), 40);
        // thread_policy / priorities move the same state.
        core.write_bytes(base, &20i32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::THREAD_POLICY,
                 [2, 1, base, 1, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(sched_prio(&mut core), 20);
        assert_eq!(
            call(&mut core, libsys_fn::TASK_PRIORITY,
                 [1, 47, 1, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(
            call(&mut core, libsys_fn::THREAD_PRIORITY,
                 [2, 15, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(sched_prio(&mut core), 15);
        // RR/FIFO not offered by pset0: KERN_FAILURE,
        // state unmoved. Unknown/short/null/out-of-band
        // and wrong ports invalid, state unmoved.
        for (index, x, want) in [
            (libsys_fn::TASK_POLICY, [1, 2, base, 2, 0, 0, 0, 0, 0], 5),
            (libsys_fn::THREAD_POLICY, [2, 3, base, 1, 0, 0, 0, 0, 0], 5),
            (libsys_fn::TASK_POLICY, [1, 99, base, 1, 0, 0, 0, 0, 0], 4),
            (libsys_fn::TASK_POLICY, [1, 1, 0, 1, 0, 0, 0, 0, 0], 4),
            (libsys_fn::THREAD_POLICY, [2, 1, base, 0, 0, 0, 0, 0, 0], 4),
            (libsys_fn::TASK_POLICY, [9999, 1, base, 1, 0, 0, 0, 0, 0], 16),
            (libsys_fn::THREAD_POLICY, [1, 1, base, 1, 0, 0, 0, 0, 0], 4),
            (libsys_fn::TASK_PRIORITY, [2, 31, 0, 0, 0, 0, 0, 0, 0], 16),
            (libsys_fn::THREAD_PRIORITY, [1, 31, 0, 0, 0, 0, 0, 0, 0], 4),
            (libsys_fn::TASK_PRIORITY, [1, 48, 0, 0, 0, 0, 0, 0, 0], 4),
            (libsys_fn::THREAD_PRIORITY,
             [2, (-1i32) as u32 as u64, 0, 0, 0, 0, 0, 0, 0], 4),
        ] {
            assert_eq!(call(&mut core, index, x), want);
        }
        core.write_bytes(base, &14i32.to_le_bytes()).unwrap();
        assert_eq!(
            call(&mut core, libsys_fn::TASK_POLICY,
                 [1, 1, base, 1, 0, 0, 0, 0, 0]),
            4
        );
        assert_eq!(sched_prio(&mut core), 15);
    }

    #[test]
    fn mach_clock_service_and_port_names() {
        for (name, index) in [
            ("_host_get_clock_service",
             libsys_fn::HOST_GET_CLOCK_SERVICE),
            ("_clock_get_time", libsys_fn::CLOCK_GET_TIME),
            ("_mach_port_names", libsys_fn::MACH_PORT_NAMES),
            ("_mach_port_get_set_status",
             libsys_fn::MACH_PORT_GET_SET_STATUS),
        ] {
            assert_eq!(libsys_fn_for_symbol(name), Some(index), "{name}");
            assert!((libsys_fn::FIRST..=libsys_fn::LAST).contains(&index));
        }
        let mut core = BridgeCore::new().unwrap();
        let cell = Rc::new(crate::hle_dispatch::StateCell::new(HleState::new()));
        let call = |core: &mut BridgeCore, index: u32, x: [u64; 9]| -> i64 {
            let mut gate = DirectGate {
                kind: objc_runtime::direct::kind::C_FN,
                index: index as u64,
                x,
                _pad: 0,
                v: [0; 8],
                sp: 0,
                lr: 0,
            };
            call_libsys_fn(&cell, core, index, &mut gate).unwrap();
            gate.x[0] as i64
        };
        let rd32 = |core: &BridgeCore, addr: u64| -> u32 {
            u32::from_le_bytes(
                guest_bytes(core, addr, 4).try_into().unwrap(),
            )
        };
        let rd64 = |core: &BridgeCore, addr: u64| -> u64 {
            u64::from_le_bytes(
                guest_bytes(core, addr, 8).try_into().unwrap(),
            )
        };
        let out = core.data_alloc(64, 8);
        // SYSTEM_CLOCK (0) and CALENDAR_CLOCK (1)
        // hand out distinct stable ports.
        assert_eq!(
            call(&mut core, libsys_fn::HOST_GET_CLOCK_SERVICE,
                 [3, 0, out, 0, 0, 0, 0, 0, 0]),
            0
        );
        let sys_clock = rd32(&core, out);
        assert!(sys_clock > 3);
        assert_eq!(
            call(&mut core, libsys_fn::HOST_GET_CLOCK_SERVICE,
                 [3, 0, out + 4, 0, 0, 0, 0, 0, 0]),
            0
        );
        assert_eq!(rd32(&core, out + 4), sys_clock);
        assert_eq!(
            call(&mut core, libsys_fn::HOST_GET_CLOCK_SERVICE,
                 [3, 1, out + 8, 0, 0, 0, 0, 0, 0]),
            0
        );
        let cal_clock = rd32(&core, out + 8);
        assert!(cal_clock > 3 && cal_clock != sys_clock);
        // System time is session elapsed (small,
        // nsec in range, non-decreasing); calendar
        // is wall epoch seconds.
        let ts = core.data_alloc(16, 8);
        assert_eq!(
            call(&mut core, libsys_fn::CLOCK_GET_TIME,
                 [u64::from(sys_clock), ts, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        let (sec1, nsec1) = (rd32(&core, ts), rd32(&core, ts + 4));
        assert!(sec1 < 86_400 && nsec1 < 1_000_000_000);
        assert_eq!(
            call(&mut core, libsys_fn::CLOCK_GET_TIME,
                 [u64::from(sys_clock), ts, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        let total = |s: u32, n: u32| u64::from(s) * 1_000_000_000 + u64::from(n);
        assert!(total(rd32(&core, ts), rd32(&core, ts + 4))
            >= total(sec1, nsec1));
        assert_eq!(
            call(&mut core, libsys_fn::CLOCK_GET_TIME,
                 [u64::from(cal_clock), ts, 0, 0, 0, 0, 0, 0, 0]),
            0
        );
        // After 2020-01-01 epoch seconds.
        assert!(rd32(&core, ts) > 1_577_836_800);
        assert!(rd32(&core, ts + 4) < 1_000_000_000);
        // Bad id/null/non-host/unknown clock port.
        for (index, x, want) in [
            (libsys_fn::HOST_GET_CLOCK_SERVICE,
             [3, 2, out, 0, 0, 0, 0, 0, 0], 4),
            (libsys_fn::HOST_GET_CLOCK_SERVICE,
             [3, 0, 0, 0, 0, 0, 0, 0, 0], 4),
            (libsys_fn::HOST_GET_CLOCK_SERVICE,
             [1, 0, out, 0, 0, 0, 0, 0, 0], 22),
            (libsys_fn::CLOCK_GET_TIME,
             [9999, ts, 0, 0, 0, 0, 0, 0, 0], 4),
            (libsys_fn::CLOCK_GET_TIME,
             [1, ts, 0, 0, 0, 0, 0, 0, 0], 4),
            (libsys_fn::CLOCK_GET_TIME,
             [u64::from(sys_clock), 0, 0, 0, 0, 0, 0, 0, 0], 4),
        ] {
            assert_eq!(call(&mut core, index, x), want);
        }
        // Port set with one member for get_set_status.
        // allocate(task, right, &name): set right 3,
        // receive right 1; insert_member(task, port, set).
        assert_eq!(
            call(&mut core, libsys_fn::MACH_PORT_ALLOCATE,
                 [1, 3, out, 0, 0, 0, 0, 0, 0]),
            0
        );
        let set = rd32(&core, out);
        assert_eq!(
            call(&mut core, libsys_fn::MACH_PORT_ALLOCATE,
                 [1, 1, out + 4, 0, 0, 0, 0, 0, 0]),
            0
        );
        let member = rd32(&core, out + 4);
        assert_eq!(
            call(&mut core, libsys_fn::MACH_PORT_INSERT_MEMBER,
                 [1, u64::from(member), u64::from(set), 0, 0, 0, 0, 0, 0]),
            0
        );
        // mach_port_names: sorted live names incl.
        // self 1/2/3, both clocks, set, member;
        // types carry send/receive/set bits.
        let slots = core.data_alloc(64, 8);
        assert_eq!(
            call(&mut core, libsys_fn::MACH_PORT_NAMES,
                 [1, slots, slots + 8, slots + 16, slots + 24,
                  0, 0, 0, 0]),
            0
        );
        let names_arr = rd64(&core, slots);
        let ncount = rd32(&core, slots + 8);
        let types_arr = rd64(&core, slots + 16);
        let tcount = rd32(&core, slots + 24);
        assert_eq!(ncount, tcount);
        assert!(names_arr != 0 && types_arr != 0);
        let names: Vec<u32> = (0..ncount)
            .map(|i| rd32(&core, names_arr + u64::from(i) * 4))
            .collect();
        let types: Vec<u32> = (0..tcount)
            .map(|i| rd32(&core, types_arr + u64::from(i) * 4))
            .collect();
        let mut sorted = names.clone();
        sorted.sort_unstable();
        assert_eq!(names, sorted);
        for want in [1, 2, 3, sys_clock, cal_clock, set, member] {
            assert!(names.contains(&want), "{want} in {names:?}");
        }
        let ty_of = |name: u32| types[names.iter().position(|n| *n == name).unwrap()];
        // SEND 0x10000 | RECEIVE 0x20000 on self/clock.
        assert_eq!(ty_of(1), 0x0003_0000);
        assert_eq!(ty_of(sys_clock), 0x0003_0000);
        // PORT_SET 0x80000; member RECEIVE only.
        assert_eq!(ty_of(set) & 0x0008_0000, 0x0008_0000);
        assert_eq!(ty_of(member), 0x0002_0000);
        // get_set_status lists the one member.
        assert_eq!(
            call(&mut core, libsys_fn::MACH_PORT_GET_SET_STATUS,
                 [1, u64::from(set), slots, slots + 8, 0, 0, 0, 0, 0]),
            0
        );
        let members_arr = rd64(&core, slots);
        assert_eq!(rd32(&core, slots + 8), 1);
        assert_eq!(rd32(&core, members_arr), member);
        // Non-self task, non-set name, null outs.
        for (index, x, want) in [
            (libsys_fn::MACH_PORT_NAMES,
             [9999, slots, slots + 8, slots + 16, slots + 24,
              0, 0, 0, 0], 16),
            (libsys_fn::MACH_PORT_NAMES,
             [1, 0, slots + 8, slots + 16, slots + 24,
              0, 0, 0, 0], 4),
            (libsys_fn::MACH_PORT_GET_SET_STATUS,
             [9999, u64::from(set), slots, slots + 8, 0, 0, 0, 0, 0], 16),
            (libsys_fn::MACH_PORT_GET_SET_STATUS,
             [1, u64::from(member), slots, slots + 8, 0, 0, 0, 0, 0], 15),
            (libsys_fn::MACH_PORT_GET_SET_STATUS,
             [1, 9999, slots, slots + 8, 0, 0, 0, 0, 0], 15),
            (libsys_fn::MACH_PORT_GET_SET_STATUS,
             [1, u64::from(set), 0, slots + 8, 0, 0, 0, 0, 0], 4),
        ] {
            assert_eq!(call(&mut core, index, x), want);
        }
    }
}
