//! Embed the original app icon as standard Windows resources on MSVC.
use std::{env, fs, path::PathBuf};

fn u16_bytes(b: &mut Vec<u8>, v: u16) { b.extend(v.to_le_bytes()); }
fn u32_bytes(b: &mut Vec<u8>, v: u32) { b.extend(v.to_le_bytes()); }
fn read16(b: &[u8], at: usize) -> u16 { u16::from_le_bytes(b[at..at + 2].try_into().unwrap()) }
fn read32(b: &[u8], at: usize) -> usize { u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize }

fn resource(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    u32_bytes(out, data.len().try_into().unwrap());
    u32_bytes(out, 32);
    for value in [0xffff, kind, 0xffff, id] { u16_bytes(out, value); }
    u32_bytes(out, 0);
    u16_bytes(out, if kind == 0 { 0 } else { 0x1030 });
    u16_bytes(out, 0); // language neutral
    u32_bytes(out, 0);
    u32_bytes(out, 0);
    out.extend(data);
    while out.len() % 4 != 0 { out.push(0); }
}

fn main() {
    println!("cargo:rerun-if-changed=assets/NexosOptimatus.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") { return; }
    let ico = fs::read("assets/NexosOptimatus.ico").expect("NexosOptimatus.ico");
    assert_eq!(&ico[..4], &[0, 0, 1, 0]);
    let count = read16(&ico, 4);
    assert!((1..=16).contains(&count));
    let mut group = ico[..6].to_vec();
    let mut output = Vec::new();
    resource(&mut output, 0, 0, &[]);
    for n in 0..count {
        let start = 6 + usize::from(n) * 16;
        let size = read32(&ico, start + 8);
        let offset = read32(&ico, start + 12);
        let id = n + 1;
        resource(&mut output, 3, id, &ico[offset..offset + size]);
        group.extend(&ico[start..start + 12]);
        u16_bytes(&mut group, id);
    }
    resource(&mut output, 14, 1, &group);
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("nexos.res");
    fs::write(&path, output).expect("nexos.res");
    println!("cargo:rustc-link-arg-bin=nexos-optimatus={}", path.display());
}
