//! FFI declarations for macOS getattrlistbulk system call.
//!
//! Reference: /usr/include/sys/attr.h
//!
//! # Safety
//!
//! All FFI functions in this module are unsafe. The safe wrappers
//! are provided in the parent module.

#![allow(non_camel_case_types)]
#![allow(dead_code)]

use bitflags::bitflags;

/// Attribute list structure for getattrlistbulk
#[repr(C)]
pub struct attrlist {
    pub bitmapcount: u16,
    pub reserved: u16,
    pub commonattr: u32,
    pub volattr: u32,
    pub dirattr: u32,
    pub fileattr: u32,
    pub forkattr: u32,
}

/// Returned attribute set - indicates which attributes were actually returned
#[repr(C)]
pub struct attribute_set {
    pub commonattr: u32,
    pub volattr: u32,
    pub dirattr: u32,
    pub fileattr: u32,
    pub forkattr: u32,
}

/// Reference to variable-length attribute data
#[repr(C)]
pub struct attrreference {
    pub attr_dataoffset: i32,
    pub attr_length: u32,
}

pub const ATTR_BIT_MAP_COUNT: u16 = 5;

bitflags! {
    /// Common attributes (commonattr field).
    ///
    /// Values from `<sys/attr.h>`. These appear in the returned buffer in
    /// ascending bit order, except `GEN_COUNT`/`DOCUMENT_ID` which occupy the
    /// bits historically used by the (now removed) named-attribute attributes
    /// and require `FSOPT_ATTR_CMN_EXTENDED` to be interpreted as such.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct CommonAttr: u32 {
        const NAME               = 0x00000001;
        const DEVID              = 0x00000002;
        const FSID               = 0x00000004;
        const OBJTYPE            = 0x00000008;
        const OBJTAG             = 0x00000010;
        const OBJID              = 0x00000020;
        const OBJPERMANENTID     = 0x00000040;
        const PAROBJID           = 0x00000080;
        const SCRIPT             = 0x00000100;
        const CRTIME             = 0x00000200;
        const MODTIME            = 0x00000400;
        const CHGTIME            = 0x00000800;
        const ACCTIME            = 0x00001000;
        const BKUPTIME           = 0x00002000;
        const FNDRINFO           = 0x00004000;
        const OWNERID            = 0x00008000;
        const GRPID              = 0x00010000;
        const ACCESSMASK         = 0x00020000;
        const FLAGS              = 0x00040000;
        const GEN_COUNT          = 0x00080000;
        const DOCUMENT_ID        = 0x00100000;
        const USERACCESS         = 0x00200000;
        const EXTENDED_SECURITY  = 0x00400000;
        const UUID               = 0x00800000;
        const GRPUUID            = 0x01000000;
        const FILEID             = 0x02000000;
        const PARENTID           = 0x04000000;
        const FULLPATH           = 0x08000000;
        const ADDEDTIME          = 0x10000000;
        const DATA_PROTECT_FLAGS = 0x40000000;
        const RETURNED_ATTRS     = 0x80000000;
    }

    /// File-specific attributes (fileattr field).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct FileAttr: u32 {
        const LINKCOUNT     = 0x00000001;
        const TOTALSIZE     = 0x00000002;
        const ALLOCSIZE     = 0x00000004;
        const IOBLOCKSIZE   = 0x00000008;
        const CLUMPSIZE     = 0x00000010; // obsolete
        const DEVTYPE       = 0x00000020;
        const FILETYPE      = 0x00000040; // always zero
        const FORKCOUNT     = 0x00000080;
        const FORKLIST      = 0x00000100; // deprecated (attrreference)
        const DATALENGTH    = 0x00000200;
        const DATAALLOCSIZE = 0x00000400;
        const DATAEXTENTS   = 0x00000800; // obsolete, HFS-specific
        const RSRCLENGTH    = 0x00001000;
        const RSRCALLOCSIZE = 0x00002000;
        const RSRCEXTENTS   = 0x00004000; // obsolete, HFS-specific
    }

    /// Directory-specific attributes (dirattr field).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct DirAttr: u32 {
        const LINKCOUNT   = 0x00000001;
        const ENTRYCOUNT  = 0x00000002;
        const MOUNTSTATUS = 0x00000004;
        const ALLOCSIZE   = 0x00000008;
        const IOBLOCKSIZE = 0x00000010;
        const DATALENGTH  = 0x00000020;
    }

    /// Options for getattrlistbulk
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct FsOptions: u64 {
        const NOFOLLOW = 0x00000001;
        const PACK_INVAL_ATTRS = 0x00000008;
        /// Interpret the `GEN_COUNT`/`DOCUMENT_ID` common-attribute bits as
        /// such (rather than the legacy named-attribute meanings).
        const ATTR_CMN_EXTENDED = 0x00000020;
    }
}

extern "C" {
    /// Bulk directory enumeration with attribute retrieval.
    ///
    /// # Safety
    ///
    /// - `dirfd` must be a valid open directory file descriptor
    /// - `alist` must point to a valid attrlist structure
    /// - `attribute_buffer` must point to a buffer of at least `buffer_size` bytes
    pub fn getattrlistbulk(
        dirfd: libc::c_int,
        alist: *mut attrlist,
        attribute_buffer: *mut libc::c_void,
        buffer_size: libc::size_t,
        options: u64,
    ) -> libc::ssize_t;
}
