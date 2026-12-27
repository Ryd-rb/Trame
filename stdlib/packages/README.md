# Offline version inspection

Once candidates and identities are fixed, [plan the required features for one build](FEATURES.md).

[versions.trame](versions.trame) parses [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html) and ranks a caller-supplied list. No registry access, solving a dependency graph, installation or execution. This is **not** [Cargo requirement syntax](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html) or the [Python packaging version scheme](https://packaging.python.org/en/latest/specifications/version-specifiers/).

Use read-only byte spans; shared input is fine. All offsets are zero-based, lengths and numeric results `u64` except status `s:u16` and comparison `order:i64`. Memory faults remain faults. There is no conversion of version components to machine integers.

* `semver_parts(p,n) → s, major_end, minor_end, patch_end, pre_end` checks one complete spelling. Each core field starts at 0 or just after the preceding dot and ends **before** its returned offset. If `pre_end > patch_end`, borrow the prerelease label from `patch_end + 1` up to `pre_end`. If `pre_end < n`, the build label starts one byte later.
* `semver_compare(p,n,q,m) → s, order` checks both versions, left first. Return −1, 0 or 1 for lower, equal or higher precedence. Core numbers and numeric prerelease identifiers compare by digit count then digits. Numeric identifiers rank below nonnumeric ones; other comparisons use ASCII order. When all prior identifiers agree, a longer prerelease list wins. Release beats prerelease for equal cores. Build labels are validated but never break ties.
* `semver_pick(p,n,l,a,h,b,pre,quota) → s, index, begin, end, ties` inspects an offline list. The lower bound at `l,a` is inclusive; upper at `h,b` is exclusive. Set `pre:bool` to include prereleases, otherwise skip them. Supply one version per LF-delimited line at `p,n`; the last LF is optional. No CR, blank lines, trimming or leading `v`. The empty span has no candidates. Every line counts toward the quota and is validated, even after an apparent winner.

Return the **first** highest eligible version's ordinal among all lines, its byte span `[begin,end)` excluding LF and the number of records tied at that highest precedence, including itself. If builds matter, inspect the ties and require an independent pin before using any candidate. Precedence is not identity. For example, with `1.9.9+a`, `2.0.0-rc.3`, `1.9.9+b` in that order and range `[1.0.0,3.0.0)`, the stable-only result is index 0 with two ties; including prereleases gives index 1 with one match at the winning precedence.

Status 0 succeeds. Refusals zero the other outputs. Malformed input (4) includes empty individual versions, noncanonical leading zeros in a numeric core or numeric prerelease field, and malformed build labels. An all-digit **build** identifier may have leading zeros. Check both endpoints before scanning. Equal or reversed bounds give 3. Exhausting the record quota before another line gives 5. No eligible record gives 1.

The list reader keeps just the endpoint positions of the bounds, current item and current best, not a parsed list. Comparisons can revisit earlier identifiers, especially long nonnumeric prerelease labels; the quota limits record count, not bytes or instructions. Bound the total input and individual record sizes separately when necessary.

[Native caller](../../bootstrap/verify/cases/versions.trame) · [independent controls](../../bootstrap/recovery/trame/library_versions_controls.trame) (`library-versions stdlib`).
