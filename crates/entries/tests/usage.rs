use std::fs;

use wnn_entries::{apply_basis_to_files, dir_size, read_dir, SizeBasis, UsageScan};

#[test]
fn dir_size_sums_nested_files() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("a/b")).unwrap();
    fs::write(root.path().join("a/one"), [0u8; 10]).unwrap();
    fs::write(root.path().join("a/b/two"), [0u8; 32]).unwrap();
    assert_eq!(dir_size(root.path(), SizeBasis::Apparent), 42);
}

#[test]
fn allocated_basis_rounds_each_file_up_to_a_cluster() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("one"), [0u8; 10]).unwrap();
    fs::write(root.path().join("two"), [0u8; 5000]).unwrap();
    assert_eq!(dir_size(root.path(), SizeBasis::Allocated), 4096 + 8192);
}

#[test]
fn basis_applies_to_files_only() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("d")).unwrap();
    fs::write(root.path().join("f"), [0u8; 3]).unwrap();

    let mut entries = read_dir(root.path()).unwrap();
    apply_basis_to_files(&mut entries, SizeBasis::Allocated);

    let size_of = |name: &str| entries.iter().find(|e| e.name == name).unwrap().size;
    assert_eq!(size_of("f"), 4096);
    assert_ne!(size_of("d"), 4096);
}

#[test]
fn scan_delivers_every_directory_then_stops() {
    let root = tempfile::tempdir().unwrap();
    let dirs: Vec<_> = ["x", "y"]
        .iter()
        .map(|name| root.path().join(name))
        .collect();
    dirs.iter().for_each(|dir| fs::create_dir(dir).unwrap());
    fs::write(dirs[0].join("f"), [0u8; 7]).unwrap();

    let tagged = dirs.into_iter().enumerate().collect();
    let mut scan = UsageScan::start(tagged, SizeBasis::Apparent);
    let mut sizes = Vec::new();
    while scan.is_running() {
        sizes.extend(scan.step(1));
    }
    sizes.sort();
    assert_eq!(sizes, vec![(0, 7), (1, 0)]);
}

#[test]
fn a_small_step_leaves_a_large_directory_unfinished() {
    let root = tempfile::tempdir().unwrap();
    (0..20).for_each(|index| {
        fs::write(root.path().join(format!("f{index}")), [0u8; 1]).unwrap();
    });

    let mut scan = UsageScan::start(vec![(0, root.path().to_path_buf())], SizeBasis::Apparent);
    assert!(scan.step(5).is_empty());
    assert!(scan.is_running());
    assert_eq!(scan.step(1000), vec![(0, 20)]);
    assert!(!scan.is_running());
}

#[test]
fn basis_cycles_between_both_choices() {
    assert_eq!(SizeBasis::Apparent.next(), SizeBasis::Allocated);
    assert_eq!(SizeBasis::Allocated.next(), SizeBasis::Apparent);
}
