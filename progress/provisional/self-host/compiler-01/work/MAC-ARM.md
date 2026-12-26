# Apple Silicon · closed development contract 1

Use the [same two originals and ordered descriptor](LINUX.md#reproduce-the-ordered-input).
In an empty work area:

```text
tramec-native build choose.trc --target mac-arm64-c/1 --out mac
tramec-native check mac --expect PIN
tramec-native replay mac --out fresh --expect PIN
```

Substitute the external lowercase SHA-256 of the resulting manifest.
These commands do not execute the product. This is a private producer
for a thin, arm64-only main executable. Not arm64e, a bundle, a universal
binary, iOS, a deployable app, a macOS-hosted compiler, an SDK or a
distribution mechanism. No developer identity, entitlement, certificate
or external signing service. See the [private campaign](../../../../../bootstrap/verify/CROSS.md).

## Scope

* Exact target **mac-arm64-c/1**, ID 80, manifest `trame.mach/1`,
  `target.trc` exactly
  `!1 (format trame.closed/1 id 80 profile mac-arm64-c/1 mode 365)`.
  Use the twelve [closed scalar members](LINUX.md), `program` with
  mode 0555 for execution, original binding, finite instruction subset,
  maps, limits, fault priority and tick rules. Also refuse FoldBytesV1
  and ScanBytesV1 anywhere. Check segment, code and signature lengths
  before emitting; the **entire file** must fit 64 MiB. Require at least
  144 scratch words in addition to meeting the existing workspace bound;
  reuse the first 144 **after** final layout, not while the index is live.
* ARMv8-A little-endian baseline integer, macOS 11 minimum, 16 KiB VM
  pages. Use the [Arm ISA revision](LINUX.md#linux-arm64-c1) and
  [Apple ARM64 conventions](https://developer.apple.com/documentation/xcode/writing-arm64-code-for-apple-platforms).
  The [dyld main](https://github.com/apple-oss-distributions/dyld/blob/dyld-1165.3/dyld/dyldMain.cpp)
  ignores all four arguments and returns a nonnegative int. On success
  return the low byte of the logical u32, on fault store the kind and
  return 5. dyld, not the program, performs process termination.
  Do not infer the result or a fault from this byte alone.
* The entry is a leaf. Leave reserved X18, X19–X30 including the
  caller's frame pointer and LR, 16-byte-aligned SP and SIMD state
  untouched. Do not read arguments or the native stack. No native calls,
  exception handling, authenticated pointers or TLS. No compact unwind
  or exception records. These are restrictions, not a platform unwind
  guarantee. Use the same explicit checked logical frames, register
  roles, 16-byte cells, staged commits, flag lifetimes, fault paths and
  forward ADRP/ADD continuations as the [Windows ARM64 leaf](WINDOWS-ARM.md).
  ADRP always uses **4 KiB** instruction pages, not 16 KiB VM pages.
* Let E=16384, end=first byte after the final site,
  G=round_up(end,16384). Address X2=base+G with one ADRP at E
  (the low twelve bits are zero). Set X11=base+E+128 with ADR at E+32.
  Initialize the synthetic root frame, zero fault storage, register
  bounds and fuel before the branch at E+52. First site E+256.
  Normal exit E+128 uses LDRB W0,[X3] and RET. Fuel, storage,
  arithmetic and shift helpers E+144,160,176,192 branch to E+208:
  store W0 at G, set W0=5 and RET. No imports called by this code.

## Container

Use [XNU 10063.141.1](https://github.com/apple-oss-distributions/xnu/blob/xnu-10063.141.1/EXTERNAL_HEADERS/mach-o/loader.h)
and [dyld 1165.3](https://github.com/apple-oss-distributions/dyld/blob/dyld-1165.3/common/MachOLayout.cpp)
as format references. Offsets and sizes below are bytes. Fixed fields are
little-endian except the trailing code signature. Pad names with NUL.
Zero all unspecified fields and gaps. No overlapping mappings, overlays,
writable executable pages, other load commands, symbol bindings or fixups.

* MH_MAGIC_64, CPU 0x0100000c, subtype 0, MH_EXECUTE, flags 0x200085
  (PIE, TWOLEVEL, DYLDLINK, NOUNDEFS), 13 commands, 776 command bytes.
  Preferred base B=2^32. Segment maximum and initial protections match.
* Four LC_SEGMENT_64 commands. At 32: __PAGEZERO, [0,B) inaccessible
  with no file bytes. At 104: __TEXT RX, file [0,G) at B. One __text
  section [E,end) at B+E, alignment exponent 2, attributes 0x80000400.
  At 256: __DATA RW at B+G, 0x110000 zero bytes, file offset G,
  file size zero. One __bss section covering it, S_ZEROFILL, offset 0,
  alignment exponent 4. At 408: __LINKEDIT R, rest of file starting
  at G, mapped at B+G+0x110000, VM size rounded to a 16 KiB multiple.
* At 480: LC_DYLD_INFO_ONLY, three 8-byte zero sequences at G, G+8
  and G+16 for completed rebase and bind streams and an empty export
  trie. At 528 and 552: LC_SYMTAB and LC_DYSYMTAB, one local N_SECT
  with string index 1, section 1, value B+E at G+24. String table at
  G+40 is NUL, `_main`, two NULs. No external, undefined, indirect or
  relocation entries. Both empty symbol ranges start at index 1.
* At 632: LC_LOAD_DYLINKER `/usr/lib/dyld`. At 664: LC_UUID.
  At 688: LC_BUILD_VERSION, macOS 11.0 minimum, SDK and tools zero.
  At 712: LC_MAIN entryoff E, default stack size. At 736:
  LC_LOAD_DYLIB `/usr/lib/libSystem.B.dylib`, current and compatibility
  1.0, zero timestamp. At 792: LC_CODE_SIGNATURE, dataoff L=G+48
  and datasize S below. The unexecuted loader and library remain
  explicit platform dependencies.

## Final-byte identity

After writing the body and all lengths, calculate SHA-256 of [0,L)
with the 16 bytes at 672 zero. Use the first 16 digest bytes for LC_UUID
with the high nibble of byte 6 set to 8 and the high bits of byte 8
set to binary 10. Only then hash the signed pages, including the UUID.
The UUID is not the package pin.

Use the [XNU signature structures](https://github.com/apple-oss-distributions/xnu/blob/xnu-10063.141.1/osfmk/kern/cs_blobs.h)
and [page validation rules](https://github.com/apple-oss-distributions/xnu/blob/xnu-10063.141.1/bsd/kern/ubc_subr.c).
All multibyte fields in [L,L+S) are big-endian. N=G/4096+1.
S=128+32*N. Total length L+S.

1. Embedded signature superblob, magic 0xfade0cc0, size S, one slot:
   type 0, offset 20. No CMS, nested signing or trust statement.
2. CodeDirectory 0xfade0c02 at relative offset 20, size S−20, version
   0x20400, flags 0x20002 (ad hoc, linker signed). Relative hash and
   identifier offsets 108 and 88 from this directory. No special slots.
   N code slots, limit L, hash size 32, SHA-256 type 2, platform 0,
   page exponent 12. Execution segment base 0, limit G, main flag 1.
   Identifier `trame.arm64.c1` NUL-padded to 20 bytes.
3. At relative offset 128, digest each consecutive 4096-byte chunk
   of [0,L). Hash only the last **48** bytes in the last slot. This
   granularity is separate from the VM page size.

## Independent handoff

Reconstruct both packages from authenticated originals. Check all
headers, limits, mappings, UUID and signature slots without trusting
producer maps or a simulator. Prove the loader assumptions, every leaf
and logical edge, calls, commits, faults, pointer reach, return to dyld
and physical effects including untaken code. A matching ad hoc hash
does not establish identity, loader acceptance, authorization or release.
Require separate macOS loader trials, OS evidence and physical
qualification. Do not change host security policy to obtain a run.
