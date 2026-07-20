//! Integration tests for getattrlistbulk crate.

use getattrlistbulk::{read_dir, DirReader, Error, ObjectType, RequestedAttributes};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_read_tmp_directory() {
    // /tmp always exists and has entries
    let attrs = RequestedAttributes {
        name: true,
        ..Default::default()
    };

    let entries: Vec<_> = read_dir("/tmp", attrs)
        .expect("should open /tmp")
        .filter_map(|e| e.ok())
        .collect();

    // /tmp should have at least something
    assert!(!entries.is_empty(), "/tmp should not be empty");
}

#[test]
fn test_read_with_all_attributes() {
    let dir = tempdir().expect("create temp dir");
    let file_path = dir.path().join("test.txt");
    fs::write(&file_path, "hello world").expect("write file");

    let attrs = RequestedAttributes::all();
    let entries: Vec<_> = read_dir(dir.path(), attrs)
        .expect("should open temp dir")
        .filter_map(|e| e.ok())
        .collect();

    let entry = entries
        .iter()
        .find(|e| e.name == "test.txt")
        .expect("should find test.txt");

    assert!(entry.size.is_some(), "size should be present");
    assert_eq!(entry.size.unwrap(), 11, "size should be 11 bytes");
    assert!(entry.object_type.is_some(), "object_type should be present");
}

#[test]
fn test_metadata_matches_std_fs() {
    let dir = tempdir().expect("create temp dir");
    let file_path = dir.path().join("compare.txt");
    fs::write(&file_path, "test content for comparison").expect("write file");

    let attrs = RequestedAttributes::all();
    let entries: Vec<_> = read_dir(dir.path(), attrs)
        .expect("open dir")
        .filter_map(|e| e.ok())
        .collect();

    let entry = entries.iter().find(|e| e.name == "compare.txt").unwrap();
    let std_meta = fs::metadata(&file_path).expect("std metadata");

    assert_eq!(entry.size.unwrap(), std_meta.len());
}

#[test]
fn test_empty_directory() {
    let dir = tempdir().expect("create temp dir");

    let attrs = RequestedAttributes {
        name: true,
        ..Default::default()
    };
    let entries: Vec<_> = read_dir(dir.path(), attrs)
        .expect("open empty dir")
        .collect();

    assert!(entries.is_empty(), "empty dir should have no entries");
}

#[test]
fn test_nonexistent_directory() {
    let attrs = RequestedAttributes::default();
    let result = read_dir("/nonexistent/path/that/does/not/exist", attrs);

    assert!(result.is_err(), "should error on nonexistent path");
    match result {
        Err(Error::Open(_)) => {} // expected
        Err(e) => panic!("expected Error::Open, got {:?}", e),
        Ok(_) => panic!("expected error, got Ok"),
    }
}

#[test]
fn test_permission_denied() {
    // /private/var/root requires root access
    let attrs = RequestedAttributes::default();
    let result = read_dir("/private/var/root", attrs);

    // Should either error on open or during iteration
    assert!(result.is_err() || result.unwrap().any(|e| e.is_err()));
}

#[test]
fn test_builder_api() {
    let dir = tempdir().expect("create temp dir");
    fs::write(dir.path().join("builder_test.txt"), "test").expect("write");

    let entries: Vec<_> = DirReader::new(dir.path())
        .name()
        .size()
        .object_type()
        .buffer_size(32 * 1024)
        .read()
        .expect("read via builder")
        .filter_map(|e| e.ok())
        .collect();

    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "builder_test.txt");
}

#[test]
fn test_unicode_filenames() {
    let dir = tempdir().expect("create temp dir");
    let unicode_name = "日本語ファイル.txt";
    fs::write(dir.path().join(unicode_name), "content").expect("write unicode file");

    let attrs = RequestedAttributes {
        name: true,
        ..Default::default()
    };
    let entries: Vec<_> = read_dir(dir.path(), attrs)
        .expect("open dir")
        .filter_map(|e| e.ok())
        .collect();

    assert!(
        entries.iter().any(|e| e.name == unicode_name),
        "should handle unicode"
    );
}

#[test]
fn test_many_files() {
    let dir = tempdir().expect("create temp dir");

    // Create 100 files
    for i in 0..100 {
        fs::write(
            dir.path().join(format!("file_{:03}.txt", i)),
            format!("content {}", i),
        )
        .expect("write file");
    }

    let attrs = RequestedAttributes {
        name: true,
        size: true,
        ..Default::default()
    };
    let entries: Vec<_> = read_dir(dir.path(), attrs)
        .expect("open dir")
        .filter_map(|e| e.ok())
        .collect();

    assert_eq!(entries.len(), 100, "should read all 100 files");
}

#[test]
fn test_multi_batch_refill_exact_count() {
    // Regression test for the iterator running away on directories that don't
    // fit in a single getattrlistbulk batch. A tiny buffer forces many refills,
    // which previously read stale bytes from earlier batches and yielded
    // duplicate/garbage entries (or looped forever).
    let dir = tempdir().expect("create temp dir");
    for i in 0..2000 {
        fs::write(dir.path().join(format!("f{i:05}.txt")), b"").expect("write file");
    }

    let attrs = RequestedAttributes {
        name: true,
        size: true,
        object_type: true,
        ..Default::default()
    };
    let entries: Vec<_> = DirReader::new(dir.path())
        .attributes(attrs)
        .buffer_size(4096) // tiny buffer => many refills
        .read()
        .expect("read via builder")
        .map(|e| e.expect("entry should parse"))
        .collect();

    assert_eq!(entries.len(), 2000, "must yield exactly the files created");

    // No duplicates and all names accounted for.
    let mut names: Vec<_> = entries.iter().map(|e| e.name.clone()).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 2000, "entries must be unique");
}

#[test]
fn test_all_attributes_populated_for_file() {
    use std::os::unix::fs::MetadataExt;

    let dir = tempdir().expect("create temp dir");
    let content = "0123456789abcdef";
    fs::write(dir.path().join("data.bin"), content).expect("write file");
    let std_meta = fs::metadata(dir.path().join("data.bin")).expect("std metadata");

    let entries: Vec<_> = read_dir(dir.path(), RequestedAttributes::all())
        .expect("read dir")
        .map(|e| e.expect("entry must parse without desync"))
        .collect();

    let f = entries
        .iter()
        .find(|e| e.name == "data.bin")
        .expect("find file");

    // Every requested attribute must be present for a regular file. A single
    // wrong field size/order would desync the whole entry, so this broadly
    // validates the packing layout.
    assert_eq!(f.object_type, Some(ObjectType::Regular));
    assert_eq!(f.size, Some(content.len() as u64));
    assert_eq!(f.data_length, Some(content.len() as u64));
    assert_eq!(f.inode, Some(std_meta.ino()));
    assert_eq!(f.owner_id, Some(std_meta.uid()));
    assert_eq!(f.group_id, Some(std_meta.gid()));
    assert_eq!(f.file_link_count, Some(std_meta.nlink() as u32));
    // Low 12 permission bits must match std's mode.
    assert_eq!(f.permissions.unwrap() & 0o7777, std_meta.mode() & 0o7777);

    for present in [
        f.device_id.is_some(),
        f.fs_id.is_some(),
        f.object_tag.is_some(),
        f.object_id.is_some(),
        f.object_permanent_id.is_some(),
        f.parent_object_id.is_some(),
        f.script.is_some(),
        f.creation_time.is_some(),
        f.modified_time.is_some(),
        f.change_time.is_some(),
        f.access_time.is_some(),
        f.backup_time.is_some(),
        f.added_time.is_some(),
        f.finder_info.is_some(),
        f.flags.is_some(),
        f.generation_count.is_some(),
        f.document_id.is_some(),
        f.user_access.is_some(),
        f.uuid.is_some(),
        f.group_uuid.is_some(),
        f.parent_id.is_some(),
        f.full_path.is_some(),
        f.data_protect_flags.is_some(),
        f.alloc_size.is_some(),
        f.file_io_block_size.is_some(),
        f.clump_size.is_some(),
        f.data_alloc_size.is_some(),
        f.rsrc_length.is_some(),
        f.rsrc_alloc_size.is_some(),
    ] {
        assert!(present, "an all() attribute was unexpectedly absent");
    }

    // The full path should end with the file name.
    assert!(f.full_path.as_ref().unwrap().ends_with("data.bin"));

    // Directory-only attributes must be absent for a file.
    assert!(f.entry_count.is_none());
    assert!(f.dir_link_count.is_none());
    assert!(f.dir_data_length.is_none());
}

#[test]
fn test_all_attributes_populated_for_directory() {
    let dir = tempdir().expect("create temp dir");
    fs::create_dir(dir.path().join("sub")).expect("create subdir");
    fs::write(dir.path().join("sub").join("a"), "x").expect("write child");

    let entries: Vec<_> = read_dir(dir.path(), RequestedAttributes::all())
        .expect("read dir")
        .map(|e| e.expect("entry must parse without desync"))
        .collect();

    let d = entries
        .iter()
        .find(|e| e.name == "sub")
        .expect("find subdir");

    assert_eq!(d.object_type, Some(ObjectType::Directory));
    assert_eq!(d.entry_count, Some(1));
    assert!(d.dir_link_count.is_some());
    assert!(d.dir_data_length.is_some());
    assert!(d.dir_io_block_size.is_some());
    assert!(d.creation_time.is_some());
    assert!(d.inode.is_some());
    assert!(d.full_path.is_some());

    // File-only attributes must be absent for a directory.
    assert!(d.size.is_none());
    assert!(d.data_length.is_none());
    assert!(d.rsrc_length.is_none());
    assert!(d.file_link_count.is_none());
}

#[test]
fn test_request_without_name_terminates() {
    // getattrlistbulk fails with EINVAL if ATTR_CMN_NAME is not requested. The
    // library forces name on, so a request that omits it still succeeds AND the
    // iterator terminates. Previously this spun at 100% CPU forever because the
    // iterator retried the failing syscall on every `next()` call.
    let dir = tempdir().expect("create temp dir");
    fs::write(dir.path().join("only.txt"), "x").expect("write");

    // No name requested; only a timestamp.
    let attrs = RequestedAttributes::default().with_creation_time();
    let entries: Vec<_> = read_dir(dir.path(), attrs)
        .expect("read dir")
        .collect(); // must terminate

    assert_eq!(entries.len(), 1);
    let e = entries[0].as_ref().expect("entry ok");
    assert_eq!(e.name, "only.txt", "name is populated even when not requested");
    assert!(e.creation_time.is_some());
}

#[test]
fn test_creation_and_access_time() {
    let dir = tempdir().expect("create temp dir");
    fs::write(dir.path().join("t.txt"), "x").expect("write");

    let attrs = RequestedAttributes::default()
        .with_creation_time()
        .with_access_time()
        .with_change_time();

    let entries: Vec<_> = read_dir(dir.path(), attrs)
        .expect("read dir")
        .filter_map(|e| e.ok())
        .collect();

    let e = entries
        .iter()
        .find(|e| e.name == "t.txt")
        .expect("find file");
    assert!(e.creation_time.is_some(), "creation time requested");
    assert!(e.access_time.is_some(), "access time requested");
    assert!(e.change_time.is_some(), "change time requested");
    // Not requested -> absent.
    assert!(e.modified_time.is_none());
}

#[test]
fn test_subdirectories() {
    let dir = tempdir().expect("create temp dir");
    fs::create_dir(dir.path().join("subdir")).expect("create subdir");
    fs::write(dir.path().join("file.txt"), "content").expect("write file");

    let attrs = RequestedAttributes {
        name: true,
        object_type: true,
        ..Default::default()
    };
    let entries: Vec<_> = read_dir(dir.path(), attrs)
        .expect("open dir")
        .filter_map(|e| e.ok())
        .collect();

    let subdir = entries
        .iter()
        .find(|e| e.name == "subdir")
        .expect("find subdir");
    let file = entries
        .iter()
        .find(|e| e.name == "file.txt")
        .expect("find file");

    assert!(subdir.is_dir());
    assert!(file.is_file());
}
