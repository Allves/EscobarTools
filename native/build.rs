use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let repo_root = manifest_dir.parent().unwrap().to_path_buf();
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    // Read self-contained native/icons_manifest.txt (`key=assets/...`) so we embed ONLY active icons!
    let manifest_path = manifest_dir.join("icons_manifest.txt");
    println!("cargo:rerun-if-changed={}", manifest_path.display());

    let manifest_text =
        fs::read_to_string(&manifest_path).expect("Failed to read native/icons_manifest.txt");

    let mut code = String::new();
    code.push_str("pub fn get_icon_bytes(key: &str) -> Option<&'static [u8]> {\n");
    code.push_str("    match key {\n");

    for raw_line in manifest_text.lines() {
        let line = raw_line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, rel)) = line.split_once('=') {
            let key = key.trim();
            let rel = rel.trim().replace('\\', "/");
            let full = repo_root.join(&rel);
            assert!(
                full.exists(),
                "Icon '{}' listed in icons_manifest.txt not found at {}",
                key,
                full.display()
            );
            let abs_str = full.to_string_lossy().replace('\\', "/");
            code.push_str(&format!(
                "        {:?} => Some(include_bytes!({:?})),\n",
                key, abs_str
            ));
        }
    }

    code.push_str("        _ => None,\n");
    code.push_str("    }\n");
    code.push_str("}\n");

    fs::write(out_dir.join("icons_gen.rs"), code).expect("Failed to write icons_gen.rs");

    // Generate Windows .res file embedding app icon + requireAdministrator manifest
    embed_windows_resources(&repo_root, &out_dir);
}

/// Builds a valid Win32 `.res` file (RT_MANIFEST=24 with requireAdministrator + RT_GROUP_ICON/RT_ICON)
/// in pure Rust and converts/links it via COFF so the final .exe has both the EscobarTools icon and UAC elevation!
fn embed_windows_resources(repo_root: &PathBuf, out_dir: &PathBuf) {
    let ico_path = repo_root.join("EscobarIcon.ico");
    let manifest_path = repo_root.join("app.manifest");
    println!("cargo:rerun-if-changed={}", ico_path.display());
    println!("cargo:rerun-if-changed={}", manifest_path.display());

    let Ok(ico_bytes) = fs::read(&ico_path) else { return };
    let Ok(manifest_bytes) = fs::read(&manifest_path) else { return };

    // Build a standard 32-bit Win32 .res file in memory
    let mut res = Vec::new();
    // Empty 32-byte header record required at start of every Win32 .res file
    res.extend_from_slice(&[
        0x00, 0x00, 0x00, 0x00, // DataSize = 0
        0x20, 0x00, 0x00, 0x00, // HeaderSize = 32
        0xFF, 0xFF, 0x00, 0x00, // Type = 0
        0xFF, 0xFF, 0x00, 0x00, // Name = 0
        0x00, 0x00, 0x00, 0x00, // DataVersion
        0x00, 0x00, 0x00, 0x00, // MemoryFlags + LanguageId
        0x00, 0x00, 0x00, 0x00, // Version
        0x00, 0x00, 0x00, 0x00, // Characteristics
    ]);

    // Parse ICO directory & emit RT_ICON (type=3) + RT_GROUP_ICON (type=14, id=1)
    if ico_bytes.len() >= 6 {
        let count = u16::from_le_bytes([ico_bytes[4], ico_bytes[5]]) as usize;
        if ico_bytes.len() >= 6 + count * 16 && count > 0 {
            let mut group = Vec::with_capacity(6 + count * 14);
            group.extend_from_slice(&ico_bytes[0..6]);
            for i in 0..count {
                let off = 6 + i * 16;
                let entry = &ico_bytes[off..off + 16];
                let bytes_in_res = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
                let img_offset = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
                let icon_id = (i + 1) as u16;
                if img_offset + bytes_in_res <= ico_bytes.len() {
                    append_res_entry(&mut res, 3, icon_id, &ico_bytes[img_offset..img_offset + bytes_in_res]);
                    group.extend_from_slice(&entry[0..12]);
                    group.extend_from_slice(&icon_id.to_le_bytes());
                }
            }
            append_res_entry(&mut res, 14, 1, &group);
        }
    }

    // Emit RT_MANIFEST (type=24, id=1) with requireAdministrator in release builds
    if std::env::var("PROFILE").as_deref() == Ok("release") {
        append_res_entry(&mut res, 24, 1, &manifest_bytes);
    }

    // RT_VERSION (type=16, id=1): name and version shown in the file's Properties
    append_res_entry(&mut res, 16, 1, &version_info());

    let res_path = out_dir.join("escobar.res");
    if fs::write(&res_path, &res).is_ok() {
        // GNU ld / lld-link on Windows natively accepts .res OR we can check if rust-lld links .res cleanly!
        // We emit it only when linking with lld-link or if windres exists; otherwise let's test lld support cleanly.
        let obj_path = out_dir.join("escobar_res.o");
        if build_rsrc_coff_obj(&res, &obj_path).is_ok() {
            println!("cargo:rustc-link-arg-bin=EscobarTools={}", obj_path.display());
        }
    }
}

/// One node of the VS_VERSIONINFO tree: length, value length, type, key, value, children.
fn version_node(key: &str, value: &[u8], value_len: usize, is_text: bool, children: &[Vec<u8>]) -> Vec<u8> {
    let pad = |v: &mut Vec<u8>| while v.len() % 4 != 0 { v.push(0) };
    let mut out = vec![0u8; 2];
    out.extend_from_slice(&(value_len as u16).to_le_bytes());
    out.extend_from_slice(&(is_text as u16).to_le_bytes());
    out.extend(utf16z(key));
    pad(&mut out);
    out.extend_from_slice(value);
    for child in children {
        pad(&mut out);
        out.extend_from_slice(child);
    }
    let len = out.len() as u16;
    out[..2].copy_from_slice(&len.to_le_bytes());
    out
}

fn utf16z(s: &str) -> Vec<u8> {
    s.encode_utf16().chain(Some(0)).flat_map(u16::to_le_bytes).collect()
}

fn version_info() -> Vec<u8> {
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let part = |i: usize| -> u32 {
        version.split(['.', '-', '+']).nth(i).and_then(|p| p.parse().ok()).unwrap_or(0)
    };
    let (high, low) = (part(0) << 16 | part(1), part(2) << 16);

    // VS_FIXEDFILEINFO: signature, struct version, file version, product version, flags mask,
    // flags, OS (NT_WINDOWS32), type (APP), subtype, date
    let fixed: Vec<u8> = [
        0xFEEF_04BD, 0x0001_0000, high, low, high, low, 0x3F, 0, 0x0004_0004, 1, 0, 0, 0,
    ]
    .iter()
    .flat_map(|v: &u32| v.to_le_bytes())
    .collect();

    let strings: Vec<Vec<u8>> = [
        ("Comments", "https://github.com/Allves/EscobarTools"),
        ("CompanyName", "EscobarTools"),
        ("FileDescription", "EscobarTools"),
        ("FileVersion", version.as_str()),
        ("InternalName", "EscobarTools"),
        ("LegalCopyright", "Licença MIT. Baseado no 4RTools."),
        ("OriginalFilename", "EscobarTools.exe"),
        ("ProductName", "EscobarTools"),
        ("ProductVersion", version.as_str()),
    ]
    .iter()
    .map(|(k, v)| {
        let value = utf16z(v);
        version_node(k, &value, value.len() / 2, true, &[])
    })
    .collect();

    let table = version_node("041604B0", &[], 0, true, &strings);
    let string_info = version_node("StringFileInfo", &[], 0, true, &[table]);
    let translation = version_node("Translation", &[0x16, 0x04, 0xB0, 0x04], 4, false, &[]);
    let var_info = version_node("VarFileInfo", &[], 0, true, &[translation]);
    version_node("VS_VERSION_INFO", &fixed, fixed.len(), false, &[string_info, var_info])
}

fn append_res_entry(out: &mut Vec<u8>, res_type: u16, res_id: u16, data: &[u8]) {
    let data_size = data.len() as u32;
    let header_size: u32 = 32;
    out.extend_from_slice(&data_size.to_le_bytes());
    out.extend_from_slice(&header_size.to_le_bytes());
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&res_type.to_le_bytes());
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&res_id.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
    out.extend_from_slice(&0x1030u16.to_le_bytes()); // MemoryFlags
    out.extend_from_slice(&0x0409u16.to_le_bytes()); // LanguageId (en-US)
    out.extend_from_slice(&0u32.to_le_bytes()); // Version
    out.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    out.extend_from_slice(data);
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

/// Converts a Win32 `.res` byte stream into a minimal x86_64 COFF `.o` containing a `.rsrc` section,
/// so GNU `ld` / `rust-lld` links the icon + UAC manifest with zero external tools!
fn build_rsrc_coff_obj(res_bytes: &[u8], obj_path: &PathBuf) -> std::io::Result<()> {
    // Parse entries from our .res stream
    #[derive(Clone)]
    struct Entry {
        res_type: u16,
        res_id: u16,
        lang: u16,
        data: Vec<u8>,
    }

    let mut entries = Vec::new();
    let mut pos = 32; // skip empty header
    while pos + 32 <= res_bytes.len() {
        let data_size = u32::from_le_bytes(res_bytes[pos..pos + 4].try_into().unwrap()) as usize;
        let header_size = u32::from_le_bytes(res_bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
        let res_type = u16::from_le_bytes(res_bytes[pos + 10..pos + 12].try_into().unwrap());
        let res_id = u16::from_le_bytes(res_bytes[pos + 14..pos + 16].try_into().unwrap());
        let lang = u16::from_le_bytes(res_bytes[pos + 22..pos + 24].try_into().unwrap());
        let data_start = pos + header_size;
        if data_start + data_size > res_bytes.len() {
            break;
        }
        entries.push(Entry {
            res_type,
            res_id,
            lang,
            data: res_bytes[data_start..data_start + data_size].to_vec(),
        });
        pos = (data_start + data_size + 3) & !3;
    }

    // Group by (type -> id -> lang) sorted ascending (required by PE .rsrc spec)
    let mut types: Vec<u16> = entries.iter().map(|e| e.res_type).collect();
    types.sort_unstable();
    types.dedup();

    // Calculate sizes of directory tables:
    // Level 1: 1 root dir (16 + 8 * types.len())
    // Level 2: types.len() id dirs (each 16 + 8 * ids_for_type.len())
    // Level 3: total_entries lang dirs (each 16 + 8 * 1)
    // Data entries: total_entries * 16
    // Raw data blobs (4-byte aligned)
    let mut type_groups: Vec<(u16, Vec<Entry>)> = Vec::new();
    for t in types {
        let mut group: Vec<Entry> = entries.iter().filter(|e| e.res_type == t).cloned().collect();
        group.sort_by_key(|e| (e.res_id, e.lang));
        type_groups.push((t, group));
    }

    let level1_size = 16 + 8 * type_groups.len();
    let mut level2_offsets = Vec::new();
    let mut cur = level1_size;
    for (_, grp) in &type_groups {
        level2_offsets.push(cur);
        cur += 16 + 8 * grp.len();
    }
    let level3_start = cur;
    let total_entries: usize = type_groups.iter().map(|(_, g)| g.len()).sum();
    let data_entries_start = level3_start + total_entries * 24; // 16 + 8
    let raw_data_start = data_entries_start + total_entries * 16;

    let mut rsrc = Vec::new();
    // Level 1 (Root)
    write_dir_header(&mut rsrc, type_groups.len() as u16);
    for (idx, (t, _)) in type_groups.iter().enumerate() {
        rsrc.extend_from_slice(&(*t as u32).to_le_bytes());
        rsrc.extend_from_slice(&(0x8000_0000u32 | level2_offsets[idx] as u32).to_le_bytes());
    }

    // Level 2 (IDs per Type)
    let mut flat_idx = 0usize;
    for (_, grp) in &type_groups {
        write_dir_header(&mut rsrc, grp.len() as u16);
        for e in grp {
            let l3_off = level3_start + flat_idx * 24;
            rsrc.extend_from_slice(&(e.res_id as u32).to_le_bytes());
            rsrc.extend_from_slice(&(0x8000_0000u32 | l3_off as u32).to_le_bytes());
            flat_idx += 1;
        }
    }

    // Level 3 (Languages)
    flat_idx = 0;
    for (_, grp) in &type_groups {
        for e in grp {
            let de_off = data_entries_start + flat_idx * 16;
            write_dir_header(&mut rsrc, 1);
            rsrc.extend_from_slice(&(e.lang as u32).to_le_bytes());
            rsrc.extend_from_slice(&(de_off as u32).to_le_bytes());
            flat_idx += 1;
        }
    }

    // Precompute data blob offsets
    let mut blob_offsets = Vec::with_capacity(total_entries);
    let mut blob_cur = raw_data_start;
    for (_, grp) in &type_groups {
        for e in grp {
            blob_offsets.push(blob_cur);
            blob_cur = (blob_cur + e.data.len() + 3) & !3;
        }
    }

    // IMAGE_RESOURCE_DATA_ENTRY table + COFF relocations (IMAGE_REL_AMD64_ADDR32NB = 3)
    // Each data entry's first u32 (OffsetToData) needs a section-relative RVA relocation pointing to `.rsrc` symbol (index 0)!
    let mut relocs = Vec::new();
    flat_idx = 0;
    for (_, grp) in &type_groups {
        for e in grp {
            let entry_off_in_rsrc = rsrc.len() as u32;
            rsrc.extend_from_slice(&(blob_offsets[flat_idx] as u32).to_le_bytes()); // OffsetToData (relocated!)
            rsrc.extend_from_slice(&(e.data.len() as u32).to_le_bytes()); // Size
            rsrc.extend_from_slice(&0u32.to_le_bytes()); // CodePage
            rsrc.extend_from_slice(&0u32.to_le_bytes()); // Reserved

            // COFF Relocation: VirtualAddress (4) + SymbolTableIndex (4) + Type (2)
            relocs.extend_from_slice(&entry_off_in_rsrc.to_le_bytes());
            relocs.extend_from_slice(&0u32.to_le_bytes()); // symbol 0 = .rsrc
            relocs.extend_from_slice(&3u16.to_le_bytes()); // IMAGE_REL_AMD64_ADDR32NB
            flat_idx += 1;
        }
    }

    // Raw data blobs
    for (_, grp) in &type_groups {
        for e in grp {
            rsrc.extend_from_slice(&e.data);
            while rsrc.len() % 4 != 0 {
                rsrc.push(0);
            }
        }
    }

    // Assemble x86_64 COFF Object File:
    // Header (20) + 1 Section Header (40) + .rsrc data + relocs + 1 Symbol (18) + String Table (4)
    let rsrc_file_off: u32 = 60;
    let reloc_file_off: u32 = rsrc_file_off + rsrc.len() as u32;
    let symtab_file_off: u32 = reloc_file_off + relocs.len() as u32;

    let mut coff = Vec::new();
    // COFF File Header (20 bytes)
    coff.extend_from_slice(&0x8664u16.to_le_bytes()); // Machine = AMD64
    coff.extend_from_slice(&1u16.to_le_bytes()); // NumberOfSections = 1
    coff.extend_from_slice(&0u32.to_le_bytes()); // TimeDateStamp
    coff.extend_from_slice(&symtab_file_off.to_le_bytes()); // PointerToSymbolTable
    coff.extend_from_slice(&1u32.to_le_bytes()); // NumberOfSymbols = 1
    coff.extend_from_slice(&0u16.to_le_bytes()); // SizeOfOptionalHeader
    coff.extend_from_slice(&0u16.to_le_bytes()); // Characteristics

    // Section Header ".rsrc" (40 bytes)
    coff.extend_from_slice(b".rsrc\0\0\0");
    coff.extend_from_slice(&0u32.to_le_bytes()); // VirtualSize
    coff.extend_from_slice(&0u32.to_le_bytes()); // VirtualAddress
    coff.extend_from_slice(&(rsrc.len() as u32).to_le_bytes()); // SizeOfRawData
    coff.extend_from_slice(&rsrc_file_off.to_le_bytes()); // PointerToRawData
    coff.extend_from_slice(&reloc_file_off.to_le_bytes()); // PointerToRelocations
    coff.extend_from_slice(&0u32.to_le_bytes()); // PointerToLinenumbers
    coff.extend_from_slice(&(total_entries as u16).to_le_bytes()); // NumberOfRelocations
    coff.extend_from_slice(&0u16.to_le_bytes()); // NumberOfLinenumbers
    // Characteristics: CNT_INITIALIZED_DATA (0x40) | ALIGN_4BYTES (0x00300000) | MEM_READ (0x40000000)
    coff.extend_from_slice(&0x4030_0040u32.to_le_bytes());

    coff.extend_from_slice(&rsrc);
    coff.extend_from_slice(&relocs);

    // Symbol Table: 1 section symbol ".rsrc" (18 bytes)
    coff.extend_from_slice(b".rsrc\0\0\0");
    coff.extend_from_slice(&0u32.to_le_bytes()); // Value
    coff.extend_from_slice(&1i16.to_le_bytes()); // SectionNumber = 1
    coff.extend_from_slice(&0u16.to_le_bytes()); // Type
    coff.push(3); // StorageClass = IMAGE_SYM_CLASS_STATIC
    coff.push(0); // NumberOfAuxSymbols

    // Empty String Table (4 bytes length = 4)
    coff.extend_from_slice(&4u32.to_le_bytes());

    fs::write(obj_path, coff)
}

fn write_dir_header(out: &mut Vec<u8>, num_id_entries: u16) {
    out.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    out.extend_from_slice(&0u32.to_le_bytes()); // TimeDateStamp
    out.extend_from_slice(&0u16.to_le_bytes()); // MajorVersion
    out.extend_from_slice(&0u16.to_le_bytes()); // MinorVersion
    out.extend_from_slice(&0u16.to_le_bytes()); // NumberOfNamedEntries
    out.extend_from_slice(&num_id_entries.to_le_bytes()); // NumberOfIdEntries
}
