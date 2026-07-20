//! Rust types and conversions for getattrlistbulk.
//!
//! This module defines the public types used by the crate and implements
//! conversions between Rust types and FFI types.

use crate::ffi;
use std::time::SystemTime;

/// Attributes to request for each directory entry.
///
/// Set fields to `true` to request those attributes. Only requested
/// attributes will be retrieved, which can improve performance.
///
/// # Example
///
/// ```
/// use getattrlistbulk::RequestedAttributes;
///
/// // Request only name and size
/// let attrs = RequestedAttributes {
///     name: true,
///     size: true,
///     ..Default::default()
/// };
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct RequestedAttributes {
    // --- Common attributes (apply to any object) ---
    /// File or directory name (`ATTR_CMN_NAME`).
    ///
    /// Note: the name is always retrieved regardless of this flag, because
    /// `getattrlistbulk` fails with `EINVAL` if the name is not requested.
    pub name: bool,
    /// Device number the object resides on (`ATTR_CMN_DEVID`)
    pub device_id: bool,
    /// File system identifier (`ATTR_CMN_FSID`)
    pub fs_id: bool,
    /// Object type (file, directory, symlink, etc.) (`ATTR_CMN_OBJTYPE`)
    pub object_type: bool,
    /// Object tag — the kind of file system backing the object (`ATTR_CMN_OBJTAG`)
    pub object_tag: bool,
    /// Non-persistent object ID, unique within the volume (`ATTR_CMN_OBJID`)
    pub object_id: bool,
    /// Persistent object ID, unique within the volume (`ATTR_CMN_OBJPERMANENTID`)
    pub object_permanent_id: bool,
    /// Parent directory object ID (`ATTR_CMN_PAROBJID`)
    pub parent_object_id: bool,
    /// Text encoding hint (`ATTR_CMN_SCRIPT`)
    pub script: bool,
    /// Creation time (`ATTR_CMN_CRTIME`)
    pub creation_time: bool,
    /// Last modification time of the data (`ATTR_CMN_MODTIME`)
    pub modified_time: bool,
    /// Last change time of the attributes (`ATTR_CMN_CHGTIME`)
    pub change_time: bool,
    /// Last access time (`ATTR_CMN_ACCTIME`)
    pub access_time: bool,
    /// Last backup time (`ATTR_CMN_BKUPTIME`)
    pub backup_time: bool,
    /// 32 bytes of Finder info (`ATTR_CMN_FNDRINFO`)
    pub finder_info: bool,
    /// Owner user ID (`ATTR_CMN_OWNERID`)
    pub owner_id: bool,
    /// Group ID (`ATTR_CMN_GRPID`)
    pub group_id: bool,
    /// Unix permissions mask (`ATTR_CMN_ACCESSMASK`)
    pub permissions: bool,
    /// File flags (`ATTR_CMN_FLAGS`, see `chflags(2)`)
    pub flags: bool,
    /// Generation count (`ATTR_CMN_GEN_COUNT`; requires the extended option)
    pub generation_count: bool,
    /// Document ID (`ATTR_CMN_DOCUMENT_ID`; requires the extended option)
    pub document_id: bool,
    /// Effective permissions for the calling user (`ATTR_CMN_USERACCESS`)
    pub user_access: bool,
    /// File system UUID for the object owner (`ATTR_CMN_UUID`)
    pub uuid: bool,
    /// File system UUID for the object group (`ATTR_CMN_GRPUUID`)
    pub group_uuid: bool,
    /// Inode number / file ID (`ATTR_CMN_FILEID`)
    pub inode: bool,
    /// Parent directory's file ID (`ATTR_CMN_PARENTID`)
    pub parent_id: bool,
    /// Full path to the object (`ATTR_CMN_FULLPATH`)
    pub full_path: bool,
    /// Time the object was added to its parent directory (`ATTR_CMN_ADDEDTIME`)
    pub added_time: bool,
    /// Data protection class flags (`ATTR_CMN_DATA_PROTECT_FLAGS`)
    pub data_protect_flags: bool,

    // --- Directory attributes (only returned for directories) ---
    /// Hard link count of the directory (`ATTR_DIR_LINKCOUNT`)
    pub dir_link_count: bool,
    /// Number of entries in the directory (`ATTR_DIR_ENTRYCOUNT`)
    pub entry_count: bool,
    /// Directory mount status flags (`ATTR_DIR_MOUNTSTATUS`)
    pub mount_status: bool,
    /// Allocated size of the directory on disk (`ATTR_DIR_ALLOCSIZE`)
    pub dir_alloc_size: bool,
    /// Optimal I/O block size for the directory (`ATTR_DIR_IOBLOCKSIZE`)
    pub dir_io_block_size: bool,
    /// Logical size of the directory (`ATTR_DIR_DATALENGTH`)
    pub dir_data_length: bool,

    // --- File attributes (only returned for files) ---
    /// Hard link count of the file (`ATTR_FILE_LINKCOUNT`)
    pub file_link_count: bool,
    /// Total logical size across all forks (`ATTR_FILE_TOTALSIZE`)
    pub size: bool,
    /// Total allocated size on disk across all forks (`ATTR_FILE_ALLOCSIZE`)
    pub alloc_size: bool,
    /// Optimal I/O block size for the file (`ATTR_FILE_IOBLOCKSIZE`)
    pub file_io_block_size: bool,
    /// Allocation clump size (`ATTR_FILE_CLUMPSIZE`, obsolete)
    pub clump_size: bool,
    /// Device type for a special file (`ATTR_FILE_DEVTYPE`)
    pub dev_type: bool,
    // Note: `ATTR_FILE_FILETYPE` and `ATTR_FILE_FORKCOUNT` are intentionally not
    // exposed. Requesting either causes `getattrlistbulk` to silently return no
    // attributes other than the name (FILETYPE is also reserved/"always zero",
    // and fork enumeration is unsupported by this syscall).
    /// Logical size of the data fork (`ATTR_FILE_DATALENGTH`)
    pub data_length: bool,
    /// Allocated size of the data fork on disk (`ATTR_FILE_DATAALLOCSIZE`)
    pub data_alloc_size: bool,
    /// Logical size of the resource fork (`ATTR_FILE_RSRCLENGTH`)
    pub rsrc_length: bool,
    /// Allocated size of the resource fork on disk (`ATTR_FILE_RSRCALLOCSIZE`)
    pub rsrc_alloc_size: bool,
}

impl RequestedAttributes {
    /// Request all available attributes.
    pub fn all() -> Self {
        Self {
            name: true,
            device_id: true,
            fs_id: true,
            object_type: true,
            object_tag: true,
            object_id: true,
            object_permanent_id: true,
            parent_object_id: true,
            script: true,
            creation_time: true,
            modified_time: true,
            change_time: true,
            access_time: true,
            backup_time: true,
            finder_info: true,
            owner_id: true,
            group_id: true,
            permissions: true,
            flags: true,
            generation_count: true,
            document_id: true,
            user_access: true,
            uuid: true,
            group_uuid: true,
            inode: true,
            parent_id: true,
            full_path: true,
            added_time: true,
            data_protect_flags: true,
            dir_link_count: true,
            entry_count: true,
            mount_status: true,
            dir_alloc_size: true,
            dir_io_block_size: true,
            dir_data_length: true,
            file_link_count: true,
            size: true,
            alloc_size: true,
            file_io_block_size: true,
            clump_size: true,
            dev_type: true,
            data_length: true,
            data_alloc_size: true,
            rsrc_length: true,
            rsrc_alloc_size: true,
        }
    }

    /// Whether any requested attribute needs `FSOPT_ATTR_CMN_EXTENDED` set.
    ///
    /// The `GEN_COUNT` and `DOCUMENT_ID` common-attribute bits are only
    /// interpreted with their modern meaning when this option is enabled.
    pub(crate) fn needs_cmn_extended(&self) -> bool {
        self.generation_count || self.document_id
    }

    /// Builder method to request name.
    pub fn with_name(mut self) -> Self {
        self.name = true;
        self
    }

    /// Builder method to request object type.
    pub fn with_object_type(mut self) -> Self {
        self.object_type = true;
        self
    }

    /// Builder method to request size.
    pub fn with_size(mut self) -> Self {
        self.size = true;
        self
    }

    /// Builder method to request allocation size.
    pub fn with_alloc_size(mut self) -> Self {
        self.alloc_size = true;
        self
    }

    /// Builder method to request modification time.
    pub fn with_modified_time(mut self) -> Self {
        self.modified_time = true;
        self
    }

    /// Builder method to request permissions.
    pub fn with_permissions(mut self) -> Self {
        self.permissions = true;
        self
    }

    /// Builder method to request inode.
    pub fn with_inode(mut self) -> Self {
        self.inode = true;
        self
    }

    /// Builder method to request entry count.
    pub fn with_entry_count(mut self) -> Self {
        self.entry_count = true;
        self
    }

    /// Builder method to request creation time.
    pub fn with_creation_time(mut self) -> Self {
        self.creation_time = true;
        self
    }

    /// Builder method to request access time.
    pub fn with_access_time(mut self) -> Self {
        self.access_time = true;
        self
    }

    /// Builder method to request attribute-change time.
    pub fn with_change_time(mut self) -> Self {
        self.change_time = true;
        self
    }

    /// Builder method to request the added-to-directory time.
    pub fn with_added_time(mut self) -> Self {
        self.added_time = true;
        self
    }

    /// Builder method to request file flags.
    pub fn with_flags(mut self) -> Self {
        self.flags = true;
        self
    }

    /// Builder method to request owner and group IDs.
    pub fn with_ownership(mut self) -> Self {
        self.owner_id = true;
        self.group_id = true;
        self
    }

    /// Builder method to request the full path.
    pub fn with_full_path(mut self) -> Self {
        self.full_path = true;
        self
    }
}

impl From<RequestedAttributes> for ffi::attrlist {
    fn from(req: RequestedAttributes) -> Self {
        use ffi::{CommonAttr, DirAttr, FileAttr};

        // RETURNED_ATTRS is always requested so the parser can tell which
        // attributes are actually present in each entry. NAME is always
        // requested too: getattrlistbulk fails with EINVAL if it is omitted,
        // and every DirEntry needs a name regardless.
        let mut common = CommonAttr::RETURNED_ATTRS | CommonAttr::NAME;
        let mut dir = DirAttr::empty();
        let mut file = FileAttr::empty();

        // Common attributes (NAME is forced on above).
        let _ = req.name;
        common.set(CommonAttr::DEVID, req.device_id);
        common.set(CommonAttr::FSID, req.fs_id);
        common.set(CommonAttr::OBJTYPE, req.object_type);
        common.set(CommonAttr::OBJTAG, req.object_tag);
        common.set(CommonAttr::OBJID, req.object_id);
        common.set(CommonAttr::OBJPERMANENTID, req.object_permanent_id);
        common.set(CommonAttr::PAROBJID, req.parent_object_id);
        common.set(CommonAttr::SCRIPT, req.script);
        common.set(CommonAttr::CRTIME, req.creation_time);
        common.set(CommonAttr::MODTIME, req.modified_time);
        common.set(CommonAttr::CHGTIME, req.change_time);
        common.set(CommonAttr::ACCTIME, req.access_time);
        common.set(CommonAttr::BKUPTIME, req.backup_time);
        common.set(CommonAttr::FNDRINFO, req.finder_info);
        common.set(CommonAttr::OWNERID, req.owner_id);
        common.set(CommonAttr::GRPID, req.group_id);
        common.set(CommonAttr::ACCESSMASK, req.permissions);
        common.set(CommonAttr::FLAGS, req.flags);
        common.set(CommonAttr::GEN_COUNT, req.generation_count);
        common.set(CommonAttr::DOCUMENT_ID, req.document_id);
        common.set(CommonAttr::USERACCESS, req.user_access);
        common.set(CommonAttr::UUID, req.uuid);
        common.set(CommonAttr::GRPUUID, req.group_uuid);
        common.set(CommonAttr::FILEID, req.inode);
        common.set(CommonAttr::PARENTID, req.parent_id);
        common.set(CommonAttr::FULLPATH, req.full_path);
        common.set(CommonAttr::ADDEDTIME, req.added_time);
        common.set(CommonAttr::DATA_PROTECT_FLAGS, req.data_protect_flags);

        // Directory attributes.
        dir.set(DirAttr::LINKCOUNT, req.dir_link_count);
        dir.set(DirAttr::ENTRYCOUNT, req.entry_count);
        dir.set(DirAttr::MOUNTSTATUS, req.mount_status);
        dir.set(DirAttr::ALLOCSIZE, req.dir_alloc_size);
        dir.set(DirAttr::IOBLOCKSIZE, req.dir_io_block_size);
        dir.set(DirAttr::DATALENGTH, req.dir_data_length);

        // File attributes.
        file.set(FileAttr::LINKCOUNT, req.file_link_count);
        file.set(FileAttr::TOTALSIZE, req.size);
        file.set(FileAttr::ALLOCSIZE, req.alloc_size);
        file.set(FileAttr::IOBLOCKSIZE, req.file_io_block_size);
        file.set(FileAttr::CLUMPSIZE, req.clump_size);
        file.set(FileAttr::DEVTYPE, req.dev_type);
        file.set(FileAttr::DATALENGTH, req.data_length);
        file.set(FileAttr::DATAALLOCSIZE, req.data_alloc_size);
        file.set(FileAttr::RSRCLENGTH, req.rsrc_length);
        file.set(FileAttr::RSRCALLOCSIZE, req.rsrc_alloc_size);

        ffi::attrlist {
            bitmapcount: ffi::ATTR_BIT_MAP_COUNT,
            reserved: 0,
            commonattr: common.bits(),
            volattr: 0,
            dirattr: dir.bits(),
            fileattr: file.bits(),
            forkattr: 0,
        }
    }
}

/// Type of filesystem object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectType {
    /// Regular file
    Regular,
    /// Directory
    Directory,
    /// Symbolic link
    Symlink,
    /// Block device
    BlockDevice,
    /// Character device
    CharDevice,
    /// Socket
    Socket,
    /// Named pipe (FIFO)
    Fifo,
    /// Unknown type
    Unknown(u32),
}

impl From<u32> for ObjectType {
    fn from(vtype: u32) -> Self {
        // Values from sys/vnode.h
        match vtype {
            1 => ObjectType::Regular,     // VREG
            2 => ObjectType::Directory,   // VDIR
            5 => ObjectType::Symlink,     // VLNK
            3 => ObjectType::BlockDevice, // VBLK
            4 => ObjectType::CharDevice,  // VCHR
            6 => ObjectType::Socket,      // VSOCK
            7 => ObjectType::Fifo,        // VFIFO
            v => ObjectType::Unknown(v),
        }
    }
}

/// Metadata for a single directory entry.
///
/// # String Handling
///
/// The `name` field uses lossy UTF-8 conversion. If a filename contains
/// invalid UTF-8 sequences (rare on macOS but possible), invalid bytes
/// are replaced with the Unicode replacement character (U+FFFD).
#[derive(Debug, Clone, Default)]
pub struct DirEntry {
    /// File or directory name
    pub name: String,

    // --- Common attributes ---
    /// Device number the object resides on
    pub device_id: Option<u32>,
    /// File system identifier (`fsid_t`, two 32-bit words)
    pub fs_id: Option<[i32; 2]>,
    /// Object type
    pub object_type: Option<ObjectType>,
    /// Object tag — the kind of file system backing the object
    pub object_tag: Option<u32>,
    /// Non-persistent object ID (raw `fsobj_id_t` as a 64-bit value)
    pub object_id: Option<u64>,
    /// Persistent object ID (raw `fsobj_id_t` as a 64-bit value)
    pub object_permanent_id: Option<u64>,
    /// Parent directory object ID (raw `fsobj_id_t` as a 64-bit value)
    pub parent_object_id: Option<u64>,
    /// Text encoding hint
    pub script: Option<u32>,
    /// Creation time
    pub creation_time: Option<SystemTime>,
    /// Last modification time
    pub modified_time: Option<SystemTime>,
    /// Last attribute-change time
    pub change_time: Option<SystemTime>,
    /// Last access time
    pub access_time: Option<SystemTime>,
    /// Last backup time
    pub backup_time: Option<SystemTime>,
    /// 32 bytes of Finder info
    pub finder_info: Option<[u8; 32]>,
    /// Owner user ID
    pub owner_id: Option<u32>,
    /// Group ID
    pub group_id: Option<u32>,
    /// Unix permissions mask
    pub permissions: Option<u32>,
    /// File flags (see `chflags(2)`)
    pub flags: Option<u32>,
    /// Generation count
    pub generation_count: Option<u32>,
    /// Document ID
    pub document_id: Option<u32>,
    /// Effective permissions for the calling user
    pub user_access: Option<u32>,
    /// File system UUID for the object owner
    pub uuid: Option<[u8; 16]>,
    /// File system UUID for the object group
    pub group_uuid: Option<[u8; 16]>,
    /// Inode number / file ID
    pub inode: Option<u64>,
    /// Parent directory's file ID
    pub parent_id: Option<u64>,
    /// Full path to the object
    pub full_path: Option<String>,
    /// Time the object was added to its parent directory
    pub added_time: Option<SystemTime>,
    /// Data protection class flags
    pub data_protect_flags: Option<u32>,

    // --- Directory attributes (present only for directories) ---
    /// Hard link count of the directory
    pub dir_link_count: Option<u32>,
    /// Entry count (directories only)
    pub entry_count: Option<u32>,
    /// Directory mount status flags
    pub mount_status: Option<u32>,
    /// Allocated size of the directory on disk
    pub dir_alloc_size: Option<u64>,
    /// Optimal I/O block size for the directory
    pub dir_io_block_size: Option<u32>,
    /// Logical size of the directory
    pub dir_data_length: Option<u64>,

    // --- File attributes (present only for files) ---
    /// Hard link count of the file
    pub file_link_count: Option<u32>,
    /// Total logical size across all forks
    pub size: Option<u64>,
    /// Total allocated size on disk across all forks
    pub alloc_size: Option<u64>,
    /// Optimal I/O block size for the file
    pub file_io_block_size: Option<u32>,
    /// Allocation clump size (obsolete)
    pub clump_size: Option<u32>,
    /// Device type for a special file
    pub dev_type: Option<u32>,
    /// Logical size of the data fork
    pub data_length: Option<u64>,
    /// Allocated size of the data fork on disk
    pub data_alloc_size: Option<u64>,
    /// Logical size of the resource fork
    pub rsrc_length: Option<u64>,
    /// Allocated size of the resource fork on disk
    pub rsrc_alloc_size: Option<u64>,
}

impl DirEntry {
    /// Check if this entry is a directory.
    pub fn is_dir(&self) -> bool {
        self.object_type == Some(ObjectType::Directory)
    }

    /// Check if this entry is a regular file.
    pub fn is_file(&self) -> bool {
        self.object_type == Some(ObjectType::Regular)
    }

    /// Check if this entry is a symbolic link.
    pub fn is_symlink(&self) -> bool {
        self.object_type == Some(ObjectType::Symlink)
    }
}
