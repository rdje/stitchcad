use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

/// Check the R13 handles and retain the other group codes for the frozen-byte comparison.
pub fn without_handles(text: &str) -> String {
    let mut groups = text.split_inclusive('\n');
    let mut projection = String::new();
    let mut needs_handle = false;
    let mut next = 0x100;
    let mut seed = None;
    while let Some(code) = groups.next() {
        let value = groups.next().expect("a value for every DXF group code");
        match (code.trim(), value.trim()) {
            ("0", kind) => {
                assert!(!needs_handle, "previous record has no handle");
                needs_handle = matches!(
                    kind,
                    "TABLE"
                        | "LAYER"
                        | "BLOCK"
                        | "ENDBLK"
                        | "INSERT"
                        | "POLYLINE"
                        | "VERTEX"
                        | "SEQEND"
                        | "LINE"
                        | "POINT"
                        | "TEXT"
                );
            }
            ("9", "$HANDSEED") => {
                assert_eq!(groups.next().map(str::trim), Some("5"));
                let value = groups.next().expect("$HANDSEED value");
                let value = u64::from_str_radix(value.trim(), 16).expect("hex seed");
                assert!(seed.replace(value).is_none(), "exactly one seed");
                continue;
            }
            ("5", handle) => {
                assert!(needs_handle, "unexpected or repeated handle");
                assert_eq!(u64::from_str_radix(handle, 16).expect("hex handle"), next);
                needs_handle = false;
                next += 1;
                continue;
            }
            _ => {}
        }
        projection.push_str(code);
        projection.push_str(value);
    }
    assert!(!needs_handle, "last record has no handle");
    assert!(next > 0x100, "checked at least one handle");
    assert_eq!(seed, Some(next), "$HANDSEED names the next unused handle");
    projection
}

pub fn write_oracle_input(name: &str, text: &str) {
    let store = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/dxf_oracle")
        .canonicalize()
        .expect("oracle store");
    let directory =
        std::env::var_os("STITCHCAD_DXF_ORACLE_INPUT_DIR").expect("oracle run directory");
    let directory = Path::new(&directory)
        .canonicalize()
        .expect("oracle directory");
    assert_eq!(directory.parent(), Some(store.as_path()));
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory.join(name))
        .expect("fresh oracle input")
        .write_all(text.as_bytes())
        .expect("write oracle input");
}
