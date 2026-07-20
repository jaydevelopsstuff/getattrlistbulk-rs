//! Buffer parsing logic for getattrlistbulk results.
//!
//! This module handles parsing the raw byte buffer returned by getattrlistbulk
//! into structured DirEntry values.
//!
//! # Buffer Format
//!
//! Each entry in the buffer has the format:
//! ```text
//! +------------------+
//! | length (u32)     |  Total length of this entry
//! +------------------+
//! | attribute_set    |  Which attributes are present (20 bytes)
//! +------------------+
//! | fixed attrs      |  Fixed-size attributes in order
//! +------------------+
//! | attrreference    |  For names: offset (i32) + length (u32)
//! +------------------+
//! | variable data    |  Variable-length data at end
//! +------------------+
//! ```

use crate::error::ParseError;
use crate::ffi;
use crate::types::{DirEntry, ObjectType, RequestedAttributes};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Parser for getattrlistbulk result buffer.
pub(crate) struct BufferParser<'a> {
    buffer: &'a [u8],
    offset: usize,
    bytes_valid: usize,
    _requested: RequestedAttributes,
}

impl<'a> BufferParser<'a> {
    /// Create a new parser for the given buffer.
    pub fn new(buffer: &'a [u8], bytes_valid: usize, requested: RequestedAttributes) -> Self {
        Self {
            buffer,
            offset: 0,
            bytes_valid,
            _requested: requested,
        }
    }

    /// Parse the next entry from the buffer.
    ///
    /// Returns `None` when the buffer is exhausted.
    /// Returns `Some(Err(...))` on parse errors.
    pub fn next_entry(&mut self) -> Option<Result<DirEntry, ParseError>> {
        if self.offset >= self.bytes_valid {
            return None;
        }

        // Read entry length
        let entry_length = match self.read_u32(self.offset) {
            Ok(len) => len as usize,
            Err(e) => return Some(Err(e)),
        };

        if entry_length == 0 {
            return Some(Err(ParseError::InvalidEntryLength));
        }

        if self.offset + entry_length > self.bytes_valid {
            return Some(Err(ParseError::BufferTooSmall));
        }

        let result = self.parse_entry(self.offset, entry_length);
        self.offset += entry_length;
        Some(result)
    }

    /// Reset parser for a new buffer.
    #[allow(dead_code)]
    pub fn reset(&mut self, buffer: &'a [u8], bytes_valid: usize) {
        self.buffer = buffer;
        self.bytes_valid = bytes_valid;
        self.offset = 0;
    }

    // The final attribute's `offset += N` is never read; that is expected.
    #[allow(unused_assignments)]
    fn parse_entry(&self, entry_start: usize, _entry_length: usize) -> Result<DirEntry, ParseError> {
        let mut offset = entry_start + 4; // Skip length field

        // Read returned attributes bitmap. This tells us exactly which
        // attributes are present in the buffer for this entry, so we can consume
        // the right number of bytes for each in the kernel's packing order.
        let returned = self.read_attribute_set(offset)?;
        offset += std::mem::size_of::<ffi::attribute_set>();

        let cmn = returned.commonattr;
        let dir = returned.dirattr;
        let file = returned.fileattr;

        let mut entry = DirEntry::default();

        // ------------------------------------------------------------------
        // Common attributes, in ascending bit order (== buffer packing order).
        // Each block advances `offset` by exactly the packed size only when the
        // attribute's bit is set; otherwise nothing was written for it.
        // ------------------------------------------------------------------
        macro_rules! cmn_u32 {
            ($bit:ident, $field:ident) => {
                if cmn & ffi::CommonAttr::$bit.bits() != 0 {
                    entry.$field = Some(self.read_u32(offset)?);
                    offset += 4;
                }
            };
        }
        macro_rules! cmn_u64 {
            ($bit:ident, $field:ident) => {
                if cmn & ffi::CommonAttr::$bit.bits() != 0 {
                    entry.$field = Some(self.read_u64(offset)?);
                    offset += 8;
                }
            };
        }
        macro_rules! cmn_time {
            ($bit:ident, $field:ident) => {
                if cmn & ffi::CommonAttr::$bit.bits() != 0 {
                    let (time, next) = self.parse_timespec(offset)?;
                    entry.$field = Some(time);
                    offset = next;
                }
            };
        }

        if cmn & ffi::CommonAttr::NAME.bits() != 0 {
            let (parsed_name, next) = self.parse_attrreference_string(entry_start, offset)?;
            entry.name = parsed_name;
            offset = next;
        }
        cmn_u32!(DEVID, device_id);
        if cmn & ffi::CommonAttr::FSID.bits() != 0 {
            entry.fs_id = Some([self.read_i32(offset)?, self.read_i32(offset + 4)?]);
            offset += 8;
        }
        if cmn & ffi::CommonAttr::OBJTYPE.bits() != 0 {
            entry.object_type = Some(ObjectType::from(self.read_u32(offset)?));
            offset += 4;
        }
        cmn_u32!(OBJTAG, object_tag);
        cmn_u64!(OBJID, object_id);
        cmn_u64!(OBJPERMANENTID, object_permanent_id);
        cmn_u64!(PAROBJID, parent_object_id);
        cmn_u32!(SCRIPT, script);
        cmn_time!(CRTIME, creation_time);
        cmn_time!(MODTIME, modified_time);
        cmn_time!(CHGTIME, change_time);
        cmn_time!(ACCTIME, access_time);
        cmn_time!(BKUPTIME, backup_time);
        if cmn & ffi::CommonAttr::FNDRINFO.bits() != 0 {
            entry.finder_info = Some(self.read_array::<32>(offset)?);
            offset += 32;
        }
        cmn_u32!(OWNERID, owner_id);
        cmn_u32!(GRPID, group_id);
        cmn_u32!(ACCESSMASK, permissions);
        cmn_u32!(FLAGS, flags);
        cmn_u32!(GEN_COUNT, generation_count);
        cmn_u32!(DOCUMENT_ID, document_id);
        cmn_u32!(USERACCESS, user_access);
        // EXTENDED_SECURITY (variable-length ACL) is never requested, so its
        // bit is never set here; nothing to consume.
        if cmn & ffi::CommonAttr::UUID.bits() != 0 {
            entry.uuid = Some(self.read_array::<16>(offset)?);
            offset += 16;
        }
        if cmn & ffi::CommonAttr::GRPUUID.bits() != 0 {
            entry.group_uuid = Some(self.read_array::<16>(offset)?);
            offset += 16;
        }
        cmn_u64!(FILEID, inode);
        cmn_u64!(PARENTID, parent_id);
        if cmn & ffi::CommonAttr::FULLPATH.bits() != 0 {
            let (path, next) = self.parse_attrreference_string(entry_start, offset)?;
            entry.full_path = Some(path);
            offset = next;
        }
        cmn_time!(ADDEDTIME, added_time);
        cmn_u32!(DATA_PROTECT_FLAGS, data_protect_flags);

        // ------------------------------------------------------------------
        // Directory attributes (only present for directory entries).
        // ------------------------------------------------------------------
        macro_rules! dir_u32 {
            ($bit:ident, $field:ident) => {
                if dir & ffi::DirAttr::$bit.bits() != 0 {
                    entry.$field = Some(self.read_u32(offset)?);
                    offset += 4;
                }
            };
        }
        macro_rules! dir_u64 {
            ($bit:ident, $field:ident) => {
                if dir & ffi::DirAttr::$bit.bits() != 0 {
                    entry.$field = Some(self.read_u64(offset)?);
                    offset += 8;
                }
            };
        }
        dir_u32!(LINKCOUNT, dir_link_count);
        dir_u32!(ENTRYCOUNT, entry_count);
        dir_u32!(MOUNTSTATUS, mount_status);
        dir_u64!(ALLOCSIZE, dir_alloc_size);
        dir_u32!(IOBLOCKSIZE, dir_io_block_size);
        dir_u64!(DATALENGTH, dir_data_length);

        // ------------------------------------------------------------------
        // File attributes (only present for non-directory entries).
        // ------------------------------------------------------------------
        macro_rules! file_u32 {
            ($bit:ident, $field:ident) => {
                if file & ffi::FileAttr::$bit.bits() != 0 {
                    entry.$field = Some(self.read_u32(offset)?);
                    offset += 4;
                }
            };
        }
        macro_rules! file_u64 {
            ($bit:ident, $field:ident) => {
                if file & ffi::FileAttr::$bit.bits() != 0 {
                    entry.$field = Some(self.read_u64(offset)?);
                    offset += 8;
                }
            };
        }
        file_u32!(LINKCOUNT, file_link_count);
        file_u64!(TOTALSIZE, size);
        file_u64!(ALLOCSIZE, alloc_size);
        file_u32!(IOBLOCKSIZE, file_io_block_size);
        file_u32!(CLUMPSIZE, clump_size);
        file_u32!(DEVTYPE, dev_type);
        // FILETYPE, FORKCOUNT and FORKLIST are deliberately never requested
        // (see RequestedAttributes); they are unsupported by getattrlistbulk.
        file_u64!(DATALENGTH, data_length);
        file_u64!(DATAALLOCSIZE, data_alloc_size);
        // DATAEXTENTS is never requested.
        file_u64!(RSRCLENGTH, rsrc_length);
        file_u64!(RSRCALLOCSIZE, rsrc_alloc_size);
        // RSRCEXTENTS is never requested.

        Ok(entry)
    }

    fn read_u32(&self, offset: usize) -> Result<u32, ParseError> {
        if offset + 4 > self.buffer.len() {
            return Err(ParseError::UnexpectedEnd);
        }
        let bytes: [u8; 4] = self.buffer[offset..offset + 4]
            .try_into()
            .map_err(|_| ParseError::UnexpectedEnd)?;
        Ok(u32::from_ne_bytes(bytes))
    }

    fn read_u64(&self, offset: usize) -> Result<u64, ParseError> {
        if offset + 8 > self.buffer.len() {
            return Err(ParseError::UnexpectedEnd);
        }
        let bytes: [u8; 8] = self.buffer[offset..offset + 8]
            .try_into()
            .map_err(|_| ParseError::UnexpectedEnd)?;
        Ok(u64::from_ne_bytes(bytes))
    }

    fn read_i32(&self, offset: usize) -> Result<i32, ParseError> {
        if offset + 4 > self.buffer.len() {
            return Err(ParseError::UnexpectedEnd);
        }
        let bytes: [u8; 4] = self.buffer[offset..offset + 4]
            .try_into()
            .map_err(|_| ParseError::UnexpectedEnd)?;
        Ok(i32::from_ne_bytes(bytes))
    }

    fn read_i64(&self, offset: usize) -> Result<i64, ParseError> {
        if offset + 8 > self.buffer.len() {
            return Err(ParseError::UnexpectedEnd);
        }
        let bytes: [u8; 8] = self.buffer[offset..offset + 8]
            .try_into()
            .map_err(|_| ParseError::UnexpectedEnd)?;
        Ok(i64::from_ne_bytes(bytes))
    }

    fn read_array<const N: usize>(&self, offset: usize) -> Result<[u8; N], ParseError> {
        if offset + N > self.buffer.len() {
            return Err(ParseError::UnexpectedEnd);
        }
        self.buffer[offset..offset + N]
            .try_into()
            .map_err(|_| ParseError::UnexpectedEnd)
    }

    fn read_attribute_set(&self, offset: usize) -> Result<ffi::attribute_set, ParseError> {
        let size = std::mem::size_of::<ffi::attribute_set>();
        if offset + size > self.buffer.len() {
            return Err(ParseError::UnexpectedEnd);
        }

        Ok(ffi::attribute_set {
            commonattr: self.read_u32(offset)?,
            volattr: self.read_u32(offset + 4)?,
            dirattr: self.read_u32(offset + 8)?,
            fileattr: self.read_u32(offset + 12)?,
            forkattr: self.read_u32(offset + 16)?,
        })
    }

    fn parse_attrreference_string(
        &self,
        _entry_start: usize,
        ref_offset: usize,
    ) -> Result<(String, usize), ParseError> {
        // Read attrreference: offset (i32) + length (u32)
        let data_offset = self.read_i32(ref_offset)?;
        let data_length = self.read_u32(ref_offset + 4)?;

        // Offset is relative to the attrreference location
        let string_start = (ref_offset as i32 + data_offset) as usize;
        let string_end = string_start + data_length as usize;

        // Bounds check
        if string_end > self.buffer.len() {
            return Err(ParseError::InvalidOffset);
        }

        // Extract string (excluding null terminator if present)
        let mut name_bytes = &self.buffer[string_start..string_end];
        if let Some(null_pos) = name_bytes.iter().position(|&b| b == 0) {
            name_bytes = &name_bytes[..null_pos];
        }

        // Convert to UTF-8, using lossy conversion for invalid sequences
        let name = String::from_utf8_lossy(name_bytes).into_owned();

        // Return the offset after the attrreference (8 bytes)
        Ok((name, ref_offset + 8))
    }

    fn parse_timespec(&self, offset: usize) -> Result<(SystemTime, usize), ParseError> {
        // timespec is: tv_sec (i64) + tv_nsec (i64) on 64-bit
        let tv_sec = self.read_i64(offset)?;
        let tv_nsec = self.read_i64(offset + 8)?;

        // A well-formed tv_nsec is in [0, 1_000_000_000). Clamp defensively so a
        // bogus value can't make `Duration::new` panic on nanosecond carry.
        let nsec = tv_nsec.clamp(0, 999_999_999) as u32;

        // tv_sec may be negative for timestamps before the Unix epoch. Build the
        // time with checked arithmetic in both directions and surface overflow as
        // an error rather than panicking (this is a fully-safe public API).
        let time = if tv_sec >= 0 {
            UNIX_EPOCH.checked_add(Duration::new(tv_sec as u64, nsec))
        } else {
            let secs = (tv_sec as i128).unsigned_abs() as u64;
            UNIX_EPOCH
                .checked_sub(Duration::new(secs, 0))
                .and_then(|t| t.checked_add(Duration::new(0, nsec)))
        }
        .ok_or(ParseError::InvalidTimestamp)?;

        Ok((time, offset + 16))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_u32() {
        let buffer = [0x01, 0x02, 0x03, 0x04];
        let parser = BufferParser::new(&buffer, buffer.len(), RequestedAttributes::default());
        let value = parser.read_u32(0).unwrap();
        assert_eq!(value, u32::from_ne_bytes([0x01, 0x02, 0x03, 0x04]));
    }

    #[test]
    fn test_read_u32_bounds() {
        let buffer = [0x01, 0x02];
        let parser = BufferParser::new(&buffer, buffer.len(), RequestedAttributes::default());
        assert!(parser.read_u32(0).is_err());
    }

    fn timespec_buffer(tv_sec: i64, tv_nsec: i64) -> Vec<u8> {
        let mut buf = Vec::with_capacity(16);
        buf.extend_from_slice(&tv_sec.to_ne_bytes());
        buf.extend_from_slice(&tv_nsec.to_ne_bytes());
        buf
    }

    #[test]
    fn test_parse_timespec_epoch() {
        let buffer = timespec_buffer(0, 0);
        let parser = BufferParser::new(&buffer, buffer.len(), RequestedAttributes::default());
        let (time, next) = parser.parse_timespec(0).unwrap();
        assert_eq!(time, UNIX_EPOCH);
        assert_eq!(next, 16);
    }

    #[test]
    fn test_parse_timespec_positive() {
        let buffer = timespec_buffer(1_600_000_000, 250_000_000);
        let parser = BufferParser::new(&buffer, buffer.len(), RequestedAttributes::default());
        let (time, _) = parser.parse_timespec(0).unwrap();
        let d = time.duration_since(UNIX_EPOCH).unwrap();
        assert_eq!(d.as_secs(), 1_600_000_000);
        assert_eq!(d.subsec_nanos(), 250_000_000);
    }

    #[test]
    fn test_parse_timespec_pre_epoch_does_not_panic() {
        // -1s + 500ms == 0.5s before the epoch. Previously this sign-cast to a
        // huge u64 and panicked on overflow.
        let buffer = timespec_buffer(-1, 500_000_000);
        let parser = BufferParser::new(&buffer, buffer.len(), RequestedAttributes::default());
        let (time, _) = parser.parse_timespec(0).unwrap();
        let d = UNIX_EPOCH.duration_since(time).unwrap();
        assert_eq!(d, Duration::new(0, 500_000_000));
    }

    #[test]
    fn test_parse_timespec_extreme_values_do_not_panic() {
        // Extreme second counts must never panic; out-of-range values surface as
        // an error, in-range ones as Ok. Either is acceptable — the point is that
        // the old sign-cast overflow panic is gone.
        for tv_sec in [i64::MIN, i64::MAX] {
            let buffer = timespec_buffer(tv_sec, 999_999_999);
            let parser = BufferParser::new(&buffer, buffer.len(), RequestedAttributes::default());
            let _ = parser.parse_timespec(0); // must return, not panic
        }
    }
}
