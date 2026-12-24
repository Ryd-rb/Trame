//! Player contracts over sizes, scheduling and input. No device or presentation required.
use super::*;

fn b(value: bool) -> Slot {
    Slot::flag(value)
}

fn dwords(a: &[u32]) -> Vec<u8> {
    a.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn run(name: &str, a: &[Slot], src: &[u8], out: &[Slot]) {
    call(name, a, &mut [Region::input(src, 8)], out);
}

#[test]
fn memory_and_presentation_selection() {
    let absent = u32::MAX as u64;
    let mut flags = [2u64; 32];
    for (n, mask, required, want) in [
        (32, 1 << 31, 2, 31),
        (7, 0x7f, 6, absent),
        (4, 0xf, 2, 3),
        (0, 0, 0, absent),
        (33, 1, 0, absent),
    ] {
        let f = if n > 32 { vec![] } else { words(&flags) };
        run(
            "wp_memory_type",
            &[base(0), w(n), w(mask), w(required)],
            &f,
            &[w(want)],
        );
    }
    flags[1] = 3;
    flags[3] = 3;
    run(
        "wp_memory_type",
        &[base(0), w(4), w(15), w(2)],
        &words(&flags),
        &[w(1)],
    );
    run(
        "wp_surface_format",
        &[base(0), w(3)],
        &dwords(&[44, 1, 37, 0, 44, 0]),
        &[w(37)],
    );
    run("wp_surface_format", &[base(0), w(4097)], &[], &[w(0)]);
    let mut caps = [1, 0, u32::MAX, u32::MAX, 80, 60, 800, 600, 0, 0, 0, 10];
    let chain = |fields: &[u32], ok, x, y, n, alpha| {
        run(
            "wp_chain_size",
            &[base(0), w(845), w(280)],
            &dwords(fields),
            &[b(ok), w(x), w(y), w(n), w(alpha)],
        );
    };
    chain(&caps, true, 800, 280, 3, 8);
    caps[1..4].copy_from_slice(&[2, 300, 240]);
    chain(&caps, true, 300, 240, 2, 8);
    caps[11] = 0;
    chain(&caps, false, 0, 0, 0, 0);
    caps[11] = 1;
    caps[4] = 801;
    chain(&caps, false, 0, 0, 0, 0);
}

#[test]
fn extension_termination_and_bounds() {
    let mut record = [b'x'; 260];
    let name = [b'x'; 255];
    for (len, zero, found) in [
        (255, 256, false),
        (255, 255, true),
        (254, 255, false),
        (0, 0, false),
    ] {
        record.fill(b'x');
        record[zero] = 0;
        call(
            "wp_ext",
            &[base(0), w(1), base(1), w(len as u64)],
            &mut [Region::input(&record, 1), Region::input(&name[..len], 1)],
            &[b(found)],
        );
    }
}

#[test]
fn synchronization_and_command_selection() {
    run(
        "wp_sync",
        &[w(5), w(2)],
        &[],
        &[b(true), w(65536), w(98304), w(1024), w(384)],
    );
    run(
        "wp_sync",
        &[w(3), w(2)],
        &[],
        &[b(false), w(0), w(0), w(0), w(0)],
    );
    let mut row = [0; 26];
    row[20] = 8;
    row[22] = 1;
    for (compute, cache, key, mode, reuse, take, count) in [
        (true, false, 9, 1, false, true, 8),
        (true, true, 9, 2, true, true, 0),
        (false, true, 9, 0, false, false, 0),
        (false, true, 8, 3, false, false, 0),
    ] {
        run(
            "wp_draw_mode",
            &[base(0), b(compute), b(cache), w(9), w(key), w(9)],
            &words(&row),
            &[w(mode), b(reuse), b(take), w(count)],
        );
    }
    run(
        "wp_sizes",
        &[base(0), w(0), w(1)],
        &words(&[1, 48, 16, 3]),
        &[b(true), w(48), w(16), w(3), w(37), w(7297), w(23)],
    );
    run(
        "wp_sizes",
        &[base(0), w(0), w(1)],
        &words(&[0, 0, 0, 0]),
        &[b(false), w(0), w(0), w(0), w(0), w(0), w(0)],
    );
}

#[test]
fn compute_feature_and_dispatch_bounds() {
    let mut p = [0; 64];
    p[12] = 1;
    p[23] = 32;
    p[41..46].copy_from_slice(&[32, 4, 2, 32, 1]);
    let max = u32::MAX as u64;
    for (x, y, z, invocations, bytes, int64, ok) in [
        (32, 4, 2, 256, 128, true, true),
        (32, 4, 2, 256, 128, false, false),
        (32, 4, 2, 256, 127, true, false),
        (32, 4, 2, 255, 128, true, false),
        (32, 0, 2, 256, 128, true, false),
        (max, max, max, max, max, true, false),
    ] {
        p[41..44].copy_from_slice(&[x, y, z]);
        call(
            "wp_group_limits",
            &[base(0), base(1), b(int64)],
            &mut [
                Region::input(&words(&p), 8),
                Region::input(&words(&[max, max, max, invocations, bytes]), 8),
            ],
            &[b(ok)],
        );
    }
    p[14] = 1;
    p[24] = 46;
    p[25] = 46;
    for (module, y, offset, ok) in [
        (0, 8, 893, true),
        (0, 9, 893, false),
        (1, 8, 893, false),
        (0, 8, 894, false),
        (0, 8, max, true),
    ] {
        p[46..51].copy_from_slice(&[module, 1, y, 2, offset]);
        call(
            "wp_dispatch_limits",
            &[base(0), base(1)],
            &mut [
                Region::input(&words(&p), 8),
                Region::input(&words(&[1, 8, 2]), 8),
            ],
            &[b(ok)],
        );
    }
}

#[test]
fn descriptor_counts_storage_and_allocation_budget() {
    let mut p = [0; 36];
    p[3] = 1;
    p[5] = u32::MAX as u64;
    p[7] = 1;
    p[9] = 2;
    p[17] = 28;
    p[20] = 30;
    p[29..34].copy_from_slice(&[897, 0, 0, 1, 0]);
    for short in 0..=7 {
        let mut limits = [1, 1, 1, 1, 1, 1, 2];
        if short < 7 {
            limits[short] -= 1;
        }
        call(
            "wp_descriptor_limits",
            &[base(0), base(1)],
            &mut [
                Region::input(&words(&p), 8),
                Region::input(&words(&limits), 8),
            ],
            &[b(short == 7)],
        );
    }
    for (metrics, allocations, range, ok) in [
        (false, 7, 3588, true),
        (false, 6, 3588, false),
        (false, 7, 3587, false),
        (true, 8, 3588, false),
        (true, 9, 3588, true),
    ] {
        p[5] = if metrics { 0 } else { u32::MAX as u64 };
        call(
            "wp_buffer_limits",
            &[base(0), base(1), w(2)],
            &mut [
                Region::input(&words(&p), 8),
                Region::input(&words(&[allocations, 2, 2, 2, range]), 8),
            ],
            &[b(ok)],
        );
    }
}

#[test]
fn unsigned_timestamp_carry_and_missing_samples() {
    let mut result = [0xab; 72];
    call(
        "wp_ticks",
        &[base(0), base(1), base(2), w(3), w(3), w(u64::MAX)],
        &mut [
            work(&mut result, &mut [0; 9], 8).unwrap(),
            Region::input(&words(&[2, 0, 2]), 8),
            Region::input(&words(&[1, 0, 1, 1, u64::MAX, 3]), 8),
        ],
        &[b(true)],
    );
    assert_eq!(result.as_slice(), words(&[1, 0, 0, 0, 0, 0, 1, 3, 1]));
    call(
        "wp_ticks",
        &[base(0), base(1), base(2), w(1), w(1), w(255)],
        &mut [
            work(&mut result, &mut [0; 9], 8).unwrap(),
            Region::input(&words(&[0]), 8),
            Region::input(&words(&[254, 1]), 8),
        ],
        &[b(true)],
    );
    assert_eq!(&result[..24], words(&[1, 3, 0]));
}

#[test]
fn unsigned_heap_keeps_duplicates() {
    for mut seq in [
        vec![],
        vec![7],
        vec![7; 43],
        (0..97).rev().collect(),
        vec![u64::MAX, 5, 5, 0, 7, 1, 1 << 63],
    ] {
        let mut bytes = vec![0; seq.len() * 8];
        let mut marks = vec![0; seq.len()];
        let mut memory = [work(&mut bytes, &mut marks, 8).unwrap()];
        for (i, &v) in seq.iter().enumerate() {
            put(&mut memory, 0, i as u64, v);
        }
        call(
            "wp_time_sort",
            &[base(0), w(seq.len() as u64)],
            &mut memory,
            &[],
        );
        seq.sort_unstable();
        assert_eq!(bytes, words(&seq));
    }
}

#[test]
fn option_numeric_limits_and_precedence() {
    for (s, signed, ok, v) in [
        ("+00001", false, true, 1),
        ("200000", false, true, 200000),
        ("-2147483648", true, true, 1 << 31),
        ("-0", true, true, 0),
        ("0", false, false, 0),
        ("200001", false, false, 0),
        ("2147483648", true, false, 0),
        ("-2147483649", true, false, 0),
        ("+", true, false, 0),
        (" 1", true, false, 0),
        ("42x", true, false, 0),
    ] {
        let bytes: Vec<u8> = s.encode_utf16().flat_map(u16::to_le_bytes).collect();
        run(
            "wp_number",
            &[base(0), w(s.len() as u64), b(signed)],
            &bytes,
            &[b(ok), w(v)],
        );
    }
    for (flags, device, code) in [
        (1536, false, 1),
        (1536, true, 2),
        (512, true, 3),
        (10, false, 4),
        (12, false, 0),
        (34, true, 5),
        (18, true, 5),
        (48, true, 0),
    ] {
        run("wp_option_rules", &[w(flags), b(device)], &[], &[w(code)]);
    }
}

#[test]
fn strict_utf8_and_capacity_including_terminator() {
    for (text, cap, ok, units) in [
        (&b""[..], 1, true, 0),
        (b"a", 1, false, 0),
        (b"a", 2, true, 1),
        (b"\xf0\x90\x80\x80", 3, true, 2),
        (b"\xf0\x90\x80\x80", 2, false, 0),
        (b"\xed\xa0\x80", 8, false, 0),
        (b"\xc0\x80", 8, false, 0),
        (b"\xf4\x90\x80\x80", 8, false, 0),
        (b"\xe2\x82", 8, false, 0),
        (b"a\0", 8, false, 0),
    ] {
        let mut buf = [0xaa; 16];
        call(
            "wp_wide_text",
            &[base(0), w(text.len() as u64), base(1), w(cap)],
            &mut [
                Region::input(text, 1),
                work(
                    &mut buf[..cap as usize * 2],
                    &mut [0; 2][..(cap as usize * 2).div_ceil(8)],
                    2,
                )
                .unwrap(),
            ],
            &[b(ok), w(units)],
        );
        if ok {
            let utf16: Vec<u8> = std::str::from_utf8(text)
                .unwrap()
                .encode_utf16()
                .chain([0])
                .flat_map(u16::to_le_bytes)
                .collect();
            assert_eq!(&buf[..utf16.len()], utf16);
        }
    }
}

#[test]
fn placement_and_signed_controller_bits() {
    run(
        "wp_window_box",
        &[w(1917), w(1075), b(true), b(true)],
        &[],
        &[w(1 << 31), w(1920), w(1080), w(0xffffffff), w(0xfffffffe)],
    );
    let raw = [0, 0, 0, 0, 1, 64, 22, 38, 0, 128, 255, 127, 255, 255, 0, 0];
    for (active, probe, input, actions) in [
        (
            true,
            false,
            &raw[..],
            [16385, 0xffff8000, 32767, 0xffffffff, 0, 22, 38],
        ),
        (true, true, &[][..], [0; 7]),
        (false, false, &[][..], [0; 7]),
    ] {
        let mut bytes = [0xa5; 64];
        call(
            "wp_pad_packet",
            &[base(0), base(1), b(true), b(active), b(probe)],
            &mut [
                work(&mut bytes, &mut [0; 8], 4).unwrap(),
                Region::input(input, 1),
            ],
            &[],
        );
        assert_eq!(&bytes[16..44], dwords(&actions));
        assert_eq!(
            &bytes[44..56],
            dwords(&[u32::from(active || probe), 0xa5a5a5a5, 1])
        );
    }
}

#[test]
fn queue_cancel_leave_and_probe_focus() {
    let mut records = [0xa5; 48];
    call(
        "wp_queue_event",
        &[base(0), w(1024), w(10), w(1), w(2), w(3), w(1)],
        &mut [work(&mut records, &mut [0; 6], 4).unwrap()],
        &[w(2)],
    );
    assert_eq!(
        records.as_slice(),
        dwords(&[7, 0, 0, 0, 0, 0, 10, 65536, 0, 0, 0, 0])
    );
    let raw = dwords(&[8, 1, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0]);
    let mut packet = [0xa5; 96];
    call(
        "wp_events",
        &[base(0), base(1), w(3), b(true), b(true)],
        &mut [
            work(&mut packet, &mut [0; 12], 4).unwrap(),
            Region::input(&raw, 4),
        ],
        &[b(false)],
    );
    assert_eq!(&packet[48..52], dwords(&[1]));
    assert_eq!(&packet[64..88], &raw[24..48]);
    assert_eq!(packet[88..], [0xa5; 8]);
}

// Validate CPU-side Win64 argument records. No addresses are followed by the host.
const ADDR: u64 = 0x7ffc_1000_0000;

fn block(name: &str, size: usize, args: &[Slot], src: &[u8], result: &[Slot]) -> Vec<u8> {
    let mut dst = vec![0xa5; size];
    let mut ready = vec![0; size.div_ceil(8)];
    let mut regions = [
        work(&mut dst, &mut ready, 8).unwrap(),
        Region::input(src, 8),
    ];
    let mut inputs = vec![base(0)];
    inputs.extend_from_slice(args);
    call(name, &inputs, &mut regions, result);
    regions[0].initialized(size).unwrap();
    dst
}
fn qword(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}
fn dword(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

#[test]
fn pipeline_stage_names_and_compile_flags() {
    for active in [false, true] {
        let buf = block(
            "wp_graphics_info",
            768,
            &[
                w(ADDR),
                w(ADDR + 1),
                w(ADDR + 2),
                w(ADDR + 3),
                w(ADDR + 4),
                w(37),
                b(!active),
                b(active),
            ],
            &[],
            &[],
        );
        assert_eq!(qword(&buf, 8), ADDR + 672);
        assert_eq!(dword(&buf, 16), if active { 128 } else { 0 });
        assert_eq!(dword(&buf, 552), u32::from(!active));
        assert_eq!(qword(&buf, 104), ADDR + 2);
        for (off, stage, name) in [(160, 1, ADDR + 3), (208, 16, ADDR + 4)] {
            assert_eq!(dword(&buf, off + 20), stage);
            assert_eq!(qword(&buf, off + 24), ADDR + 1);
            assert_eq!(qword(&buf, off + 32), name);
        }
        let info = block(
            "wp_compute_info",
            96,
            &[w(ADDR + 3), w(ADDR + 4), w(ADDR + 5), b(active)],
            &[],
            &[],
        );
        assert_eq!(dword(&info, 16), u32::from(active));
        assert_eq!(dword(&info, 44), 32);
        assert_eq!(qword(&info, 72), ADDR + 4);
        assert_eq!(qword(&info, 80), 0);
    }
}

#[test]
fn descriptor_counts_and_references() {
    let mut plan = [0; 40];
    plan[3] = 32;
    plan[9] = 3;
    plan[20] = 32;
    plan[32..38].copy_from_slice(&[1, 0, 0, 31, 1, 1]);
    let args = [w(ADDR), base(1), b(false), w(2)];
    let buf = block("wp_sets", 1024, &args, &words(&plan), &[b(true)]);
    assert_eq!(qword(&buf, 24), ADDR + 128);
    assert_eq!(dword(&buf, 56), 2);
    assert_eq!(&buf[80..96], dwords(&[7, 2, 1, 4]));
    assert_eq!(&buf[128..144], dwords(&[0, 1, 1, 17]));
    plan[9] = 0;
    let empty = block("wp_sets", 1024, &args, &words(&plan), &[b(true)]);
    assert_eq!((qword(&empty, 24), qword(&empty, 64)), (0, 0));
    let args = [w(ADDR), base(1), b(true), w(2)];
    block("wp_sets", 1024, &args, &words(&plan), &[b(false)]);
    plan[3] = 31;
    let full = block("wp_sets", 1024, &args, &words(&plan), &[b(true)]);
    assert_eq!(&full[80..88], dwords(&[7, 64]));
    assert_eq!(&full[872..888], dwords(&[31, 7, 1, 32]));
    for sampled in [false, true] {
        let buf = block(
            "wp_binding",
            96,
            &[
                w(ADDR),
                w(ADDR + 128),
                w(7),
                b(sampled),
                w(ADDR + 2),
                w(512),
            ],
            &[],
            &[],
        );
        assert_eq!(qword(&buf, if sampled { 40 } else { 48 }), ADDR + 64);
        assert_eq!(qword(&buf, if sampled { 48 } else { 40 }), 0);
        assert_eq!(qword(&buf, if sampled { 72 } else { 64 }), ADDR + 2);
    }
    let sampler = block("wp_sampler_info", 80, &[], &[], &[]);
    assert_eq!(&sampler[20..44], dwords(&[1, 1, 1, 2, 2, 2]));
    assert_eq!(dword(&sampler, 68), 1000f32.to_bits());
}

#[test]
fn recording_dependencies_and_resource_bounds() {
    let dep = block(
        "wp_dependency",
        160,
        &[w(ADDR), w(ADDR + 512), w(1), w(3), w(2), w(5)],
        &[],
        &[b(true)],
    );
    assert_eq!(qword(&dep, 56), ADDR + 64);
    assert_eq!(qword(&dep, 104), 1 << 32);
    assert_eq!(qword(&dep, 120), u64::MAX);
    assert_eq!(qword(&dep, 128), ADDR + 512);
    for extent in [1, 3, 1920, 16777216] {
        let args = [w(ADDR), w(ADDR + 8), w(extent), w(3), b(true)];
        let r = block("wp_render_info", 192, &args, &[], &[b(true)]);
        assert_eq!(dword(&r, 168), (extent as f32).to_bits());
        assert_eq!(dword(&r, 124), 0);
        assert_eq!(qword(&r, 48), ADDR + 80);
    }
    for (x, y, level) in [(1, 1, 1), (4096, 1, 13), (13, 3, 4), (1, 2048, 0)] {
        call(
            "wp_mip_region",
            &[base(0), w(x), w(y), w(level)],
            &mut [Region::input(&[], 8)],
            &[b(false)],
        );
    }
    let m = block("wp_mip_region", 80, &[w(13), w(3), w(3)], &[], &[b(true)]);
    assert_eq!(&m[28..40], dwords(&[3, 1, 1]));
    assert_eq!(&m[68..80], dwords(&[1, 1, 1]));
    let r = block(
        "wp_resource_info",
        168,
        &[w(13), w(3), w(4), w(37), w(23), w(ADDR)],
        &[],
        &[b(true)],
    );
    assert_eq!(qword(&r, 112), ADDR);
    assert_eq!(dword(&r, 152), 4);
    let caps = dwords(&[2, 2, 640, 480, 1, 1, 1024, 1024, 1, 0, 4, 8]);
    let swap = block(
        "wp_swap_info",
        104,
        &[w(ADDR), base(1), w(44), w(800), w(600)],
        &caps,
        &[b(true), w(640), w(480)],
    );
    assert_eq!(&swap[80..96], dwords(&[4, 8, 2, 1]));
    assert_eq!(qword(&swap, 96), 0);
}

#[test]
fn submission_feature_chains_and_families() {
    for enabled in [false, true] {
        let s = block(
            "wp_submit_info",
            192,
            &[w(ADDR), w(1), w(2), w(3), w(4), w(5), b(enabled)],
            &[],
            &[],
        );
        assert_eq!(qword(&s, 48), ADDR + 144);
        assert_eq!(qword(&s, 104), if enabled { ADDR + 168 } else { 0 });
        assert_eq!(dword(&s, 184), if enabled { 5 } else { 0 });
        let i = block(
            "wp_instance_info",
            224,
            &[
                w(ADDR),
                w(11),
                w(12),
                w(13),
                w(14),
                w(15),
                w(16),
                b(enabled),
            ],
            &[],
            &[],
        );
        assert_eq!(dword(&i, 108), (1 << 22) | (3 << 12));
        assert_eq!(qword(&i, 8), if enabled { ADDR + 160 } else { 0 });
        assert_eq!(dword(&i, 48), if enabled { 4 } else { 2 });
        for amd in [0, ADDR + 1] {
            let khr = if enabled { ADDR + 2 } else { 0 };
            let d = block(
                "wp_device_info",
                512,
                &[w(ADDR), w(3), w(ADDR), w(amd), w(khr), b(!enabled)],
                &[],
                &[],
            );
            assert_eq!(qword(&d, 8), ADDR + if enabled { 208 } else { 128 });
            assert_eq!(dword(&d, 48), 1 + u32::from(amd != 0) + u32::from(enabled));
            assert_eq!(qword(&d, 248), if amd == 0 { khr } else { amd });
            assert_eq!(dword(&d, 432), u32::from(!enabled));
        }
    }
    let rows = dwords(&[
        3, 0, 32, 0, 0, 0, 3, 1, 65, 0, 0, 0, 1, 1, 64, 0, 0, 0, 7, 1, 0, 0, 0, 0,
    ]);
    for (compute, family, width) in [(true, 3, 0), (false, 2, 64)] {
        call(
            "wp_queue_family",
            &[base(0), base(1), w(4), b(compute)],
            &mut [
                Region::input(&rows, 4),
                Region::input(&dwords(&[1, 1, 1, 1]), 4),
            ],
            &[w(family), w(width)],
        );
    }
}

#[test]
fn query_budget_and_period_bounds() {
    for (n, width, valid, stride, size, mask) in [
        (2, 64, true, 12, 24, u64::MAX),
        (2, 0, true, 12, 0, 0),
        (1 << 30, 32, false, 0, 0, 0),
        (2, 65, false, 0, 0, 0),
        (2, 36, true, 12, 24, (1 << 36) - 1),
    ] {
        run(
            "wp_query_plan",
            &[w(1), w(n), w(2), w(width), b(true), b(false), b(true)],
            &[],
            &[
                b(valid),
                w(stride),
                w(size),
                w(mask),
                b(valid),
                b(size != 0),
            ],
        );
    }
    for (lo, hi, period, valid, result) in [
        (2001, 0, 0x3f000000, true, 1),
        (1999, 0, 0x3f800000, true, 1),
        (u64::MAX, 8192, 1, true, 0),
        (0, 1, 0x3f800000, true, 18446744073709551),
        (0, 8192, 0x7f7fffff, true, u64::MAX),
        (0, 0, 0x7f800000, false, 0),
        (0, 0, 0xffc00000, false, 0),
        (1, 8193, 0x3f800000, false, 0),
    ] {
        run(
            "wp_micros",
            &[w(lo), w(hi), w(period)],
            &[],
            &[b(valid), w(result)],
        );
    }
}

#[test]
fn formatted_minimum_and_nearest_ranks() {
    for (v, signed, pad, text) in [
        (1 << 63, true, 1, "-9223372036854775808"),
        (u64::MAX, false, 1, "18446744073709551615"),
        (0, true, 3, "000"),
        (u64::MAX, true, 3, "-001"),
    ] {
        for fits in [true, false] {
            let cap = text.len() + usize::from(fits);
            let mut out = vec![0xa5; cap];
            call(
                "wp_format",
                &[base(0), w(cap as u64), w(1), w(v), b(signed), w(pad)],
                &mut [work(&mut out, &mut vec![0; cap.div_ceil(8)], 1).unwrap()],
                &[b(fits), w(if fits { cap as u64 } else { 1 })],
            );
            assert_eq!(out[0], 0xa5);
            if fits {
                assert_eq!(&out[1..], text.as_bytes())
            } else {
                assert!(out.iter().all(|&x| x == 0xa5))
            }
        }
    }
    run(
        "wp_percentiles",
        &[base(0), w(20)],
        &words(&(1..=20).collect::<Vec<_>>()),
        &[b(true), w(10), w(19), w(20), w(20), w(210), w(0)],
    );
    let m = u64::MAX;
    run(
        "wp_percentiles",
        &[base(0), w(2)],
        &words(&[m, m]),
        &[b(true), w(m), w(m), w(m), w(m), w(m - 1), w(1)],
    );
    run(
        "wp_percentiles",
        &[base(0), w(2)],
        &words(&[m, 0]),
        &[b(false), w(0), w(0), w(0), w(0), w(0), w(0)],
    );
}

#[test]
fn win32_message_translation_and_shelf_geometry() {
    for (args, values) in [
        (
            [514, 0, 0x8000ffff, 0],
            [2, 65536, 0xffffffff, 0xffff8000, 0, 3, 3],
        ),
        ([516, 0, 0, 0], [1, 65536, 0, 0, 1, 0, 1]),
        ([512, 0, 0, 0xff5157aa], [0; 7]),
        ([522, 0xff880000, 0, 0], [4, 0xffffff88, 0, 0, 0, 0, 0]),
        ([256, 65, 1 << 30, 0], [0; 7]),
        ([257, 65, 1 << 30, 0], [6, 65, 0, 0, 0, 0, 0]),
        ([2, 0, 0, 0], [0, 0, 0, 0, 0, 0, 4]),
    ] {
        run("wp_translate", &args.map(w), &[], &values.map(w));
    }
    for (input, ok, out) in [
        ([2, 2, 0, 2044, 1], true, [2, 2, 2050, 2, 1]),
        ([2050, 2, 5, 4, 6], true, [2, 11, 10, 11, 6]),
        ([2, 2, 10, 4, 3], true, [2, 2, 10, 2, 10]),
        ([2050, 2, 2044, 1, 1], false, [0; 5]),
        ([2, 2, 0, 0, 1], false, [0; 5]),
    ] {
        let mut values = vec![b(ok)];
        values.extend(out.map(w));
        run("wp_place", &input.map(w), &[], &values);
    }
}
