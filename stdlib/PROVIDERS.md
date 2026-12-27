# Which files does a single procedure need?

Look up your **entry name** below. Read every path as `stdlib/<path>.trame`. The last column is one working sequence of providers for that entry alone, from prerequisites to consumers. Give them to [focus](SELECTION.md#select-one-operation-across-modules) in the order shown. A dash means no provider. This is a lookup table, **not an automatic import list**.

The table covers the documented entries of the tracked procedure modules that declare imports. A module with **no** imports needs no providers. Private helpers have their own entry conditions and are not a public API. If a name is missing, a source changes, or you supply a different implementation, inspect the projection and resolve its actual imports before proceeding. Never add a guessed provider to silence a failure. The [walk policies](algorithms/WALK.md#provider-contract) in particular are deliberate choices, not defaults imposed by the language.

## Example: same file, different dependencies

To encode a single pointer token, do not bring in the JSON reader:

```text
focus stdlib/records/pointer.trame --bundle stdlib/text/utf8.trame --entry pointer_token > token.trc
focus stdlib/records/pointer.trame --compose token.trc stdlib/text/utf8.trame --entry pointer_token > token.trame
focus stdlib/records/pointer.trame --compose token.trc stdlib/text/utf8.trame --entry pointer_token --check token.trame
```

By contrast, `json_pointer` resolves a path against a document. It needs all five providers in its row. For an HTTP status line or header, the chunk decoder is unnecessary. To locate the end of a full response it is required, **even if a particular input uses a fixed length**. The selector keeps all possible calls, not just those exercised by one input.

## Single-entry recipes

| Entry file | Choose one name | Provider files in order |
|---|---|---|
| [algorithms/choices](algorithms/choices.trame) | `combination_at_u64` `combination_rank_u64` | `algorithms/iterate` `numbers/combinatorics` |
| [algorithms/permute](algorithms/permute.trame) | `permutation_at_u64` `permutation_next_u64` `permutation_rank_u64` | `numbers/mask` |
| [algorithms/select](algorithms/select.trame) | `median_u64` `partial_sort_u64` `quantile_u64` `select_nth_u64` | `algorithms/sort` |
| [algorithms/walk](algorithms/walk.trame) | `fold_u64` `map_filter_u64` | `algorithms/policy` |
| [archive/zipstore](archive/zipstore.trame) | `zip_catalog` `zip_member` `zip_write` | `binary/endian` `compression/checksum` |
| [archive/zipstore](archive/zipstore.trame) | `zip_size` | — |
| [binary/cbor](binary/cbor.trame) | `cbor_head` `cbor_write_head` | — |
| [binary/cbor](binary/cbor.trame) | `cbor_token` `cbor_write_bytes` | `text/utf8` |
| [bytes/decode](bytes/decode.trame) | `key_equal` `key_reserved` `key_scalar` | `bytes/scan` |
| [bytes/lex](bytes/lex.trame) | `next_token` | `bytes/scan` |
| [bytes/multimatch](bytes/multimatch.trame) | `match_set_next` | `bytes/shift` |
| [bytes/multimatch](bytes/multimatch.trame) | `match_set_step` | — |
| [compression/pack](compression/pack.trame) | `gzip_write` `zlib_write` | `binary/endian` `compression/checksum` `compression/deflate` |
| [compression/unpack](compression/unpack.trame) | `gzip_header` | `binary/endian` `compression/checksum` |
| [compression/unpack](compression/unpack.trame) | `gzip_read` `zlib_read` | `binary/endian` `compression/checksum` `compression/inflate` |
| [compression/unpack](compression/unpack.trame) | `zlib_header` | `binary/endian` |
| [diagnostics/event](diagnostics/event.trame) | `diagnostic_event` | `text/integer` `text/utf8` `records/string` |
| [diagnostics/source](diagnostics/source.trame) | `source_offset` `source_position` | `text/utf8` |
| [identifiers/ipv6](identifiers/ipv6.trame) | `ipv6_read` `ipv6_write` | `identifiers/ipv4` |
| [identifiers/percent](identifiers/percent.trame) | `percent_decode` `percent_encode` `percent_size` | `binary/hex` |
| [identifiers/resolve](identifiers/resolve.trame) | `uri_remove_dots` | — |
| [identifiers/resolve](identifiers/resolve.trame) | `uri_resolve` | `identifiers/ipv4` `identifiers/ipv6` `identifiers/uri` |
| [identifiers/uri](identifiers/uri.trame) | `query_next` `uri_port` | — |
| [identifiers/uri](identifiers/uri.trame) | `uri_authority` `uri_reference` | `identifiers/ipv4` `identifiers/ipv6` |
| [identifiers/uuid](identifiers/uuid.trame) | `uuid_layout` | — |
| [identifiers/uuid](identifiers/uuid.trame) | `uuid_read` `uuid_write` | `binary/hex` |
| [filesystem/names](filesystem/names.trame) | `path_edit` | `filesystem/path` `memory/bytes` |
| [filesystem/names](filesystem/names.trame) | `path_edit_plan` `path_names` | `filesystem/path` |
| [io/flush](io/flush.trame) | `flush_progress` | `io/memory_flush` |
| [io/flush](io/flush.trame) | `write_flush` | `io/memory_flush` `memory/bytes` `io/memory_port` `io/progress` |
| [io/memory_port](io/memory_port.trame) | `pull_bytes` `push_bytes` | `memory/bytes` |
| [io/peer](io/peer.trame) | `deadline_ms` | — |
| [io/peer](io/peer.trame) | `peer_pump` | `memory/bytes` |
| [io/progress](io/progress.trame) | `io_decide` | — |
| [io/progress](io/progress.trame) | `read_progress` `write_progress` | `memory/bytes` `io/memory_port` |
| [io/stream](io/stream.trame) | `cursor_read` `cursor_resize` `cursor_write` | `memory/bytes` |
| [io/vectors](io/vectors.trame) | `gather_bytes` `scatter_bytes` | `memory/bytes` |
| [io/vectors](io/vectors.trame) | `vector_extent` `vector_position` | — |
| [locale/translations](locale/translations.trame) | `mo_lookup` `mo_translate` `mo_validate` | `binary/endian` `bytes/search` `locale/mo` |
| [locale/mo](locale/mo.trame) | `mo_entry` `mo_header` | `binary/endian` |
| [locale/mo](locale/mo.trame) | `mo_form` | `bytes/search` |
| [numbers/limbs](numbers/limbs.trame) | `limb_add` `limb_mac` `limb_scale` `limb_sub` | `numbers/word` |
| [numbers/limbs](numbers/limbs.trame) | `limb_compare` `limb_div` `limb_used` | — |
| [packages/features](packages/features.trame) | `feature_conflict` `feature_plan` `feature_ready` `feature_why` | `algorithms/dense` |
| [protocol/frames](protocol/frames.trame) | `frame_peek` `frame_prefix` | `binary/endian` |
| [protocol/response](protocol/response.trame) | `http_response` | `protocol/chunks` `protocol/http` |
| [protocol/response](protocol/response.trame) | `http_response_head` `http_status_line` | `protocol/http` |
| [random/sample](random/sample.trame) | `pcg32_below` `shuffle_u64` | `random/pcg` |
| [random/sample](random/sample.trame) | `sample_u32` | — |
| [records/cbor_scan](records/cbor_scan.trame) | `cbor_skip` | `text/utf8` `binary/cbor` |
| [records/compact_scan](records/compact_scan.trame) | `trc_at` `trc_document` `trc_field` `trc_span` | `text/utf8` `records/compact_text` |
| [records/compact_scan](records/compact_scan.trame) | `trc_uint` | — |
| [records/compact_text](records/compact_text.trame) | `trc_decode` `trc_encode` `trc_order` `trc_text` | `text/utf8` |
| [records/json](records/json.trame) | `json_validate` | `text/utf8` `records/string` `records/token` |
| [records/jsonkeys](records/jsonkeys.trame) | `json_key_space` `json_unique` | `text/utf8` `records/string` `records/token` `records/json` |
| [records/pointer](records/pointer.trame) | `json_pointer` | `text/utf8` `records/string` `records/token` `records/json` `records/jsonkeys` |
| [records/pointer](records/pointer.trame) | `pointer_token` | `text/utf8` |
| [records/string](records/string.trame) | `json_quote` `json_string` `json_unquote` | `text/utf8` |
| [records/token](records/token.trame) | `json_token` | `text/utf8` `records/string` |
| [records/xml](records/xml.trame) | `xml_char` `xml_reference` | — |
| [records/xml](records/xml.trame) | `xml_escape` `xml_unescape` | `text/utf8` |
| [records/xmldoc](records/xmldoc.trame) | `xml_document` | `records/xml` `text/utf8` `records/xmlnames` `records/xmlevents` |
| [records/xmlevents](records/xmlevents.trame) | `xml_event` | `records/xml` `text/utf8` `records/xmlnames` |
| [records/xmlnames](records/xmlnames.trame) | `xml_name` | `text/utf8` |
| [records/xmlnames](records/xmlnames.trame) | `xml_name_char` `xml_name_start` | — |
| [tasks/scope](tasks/scope.trame) | `scope_finish` `scope_ready` `scope_signal` `scope_start` | `numbers/mask` |
| [testing/shrink](testing/shrink.trame) | `failure_boundary_u64` `shrink_bits_u64` | `testing/probe` |
| [text/grouping](text/grouping.trame) | `grouped_read_u64` | `text/utf8` |
| [text/grouping](text/grouping.trame) | `grouped_size_u64` `grouped_write_u64` | `text/integer` `text/utf8` |
| [text/message](text/message.trame) | `message_piece` `message_size` | `text/integer` `text/present` |
| [text/message](text/message.trame) | `message_write` | `memory/bytes` `text/integer` `text/present` |
| [text/present](text/present.trame) | `word_field` `word_field_size` | `text/integer` |
| [text/present](text/present.trame) | `word_style` | — |
| [text/runes](text/runes.trame) | `unicode_space` | — |
| [text/runes](text/runes.trame) | `utf8_field` `utf8_pad` `utf8_reverse` `utf8_slice` `utf8_trim` `utf8_word` | `text/utf8` |
| [text/seek](text/seek.trame) | `utf8_bounds` `utf8_locate` `utf8_previous` `utf8_steps` | `text/utf8` |
| [text/signed](text/signed.trame) | `format_i64` `i64_width` `parse_i64` | `text/integer` |
| [text/transcode](text/transcode.trame) | `utf16_to_utf8` `utf8_to_utf16` | `text/utf16` `text/utf8` |
| [time/recurrence](time/recurrence.trame) | `day_ordinal` `ordinal_day` `rule_day` `rule_stamp` `shift_month` `weekday_in_month` | `time/civil` |
| [time/stamp](time/stamp.trame) | `date_read` `date_write` | `time/civil` |
| [time/stamp](time/stamp.trame) | `stamp_read` `stamp_write` | `time/civil` `time/clock` |
| [time/tzif](time/tzif.trame) | `tzif_rows` `tzif_window` | `binary/endian` |

## Check before using

Use a fresh output directory and stop on any command failure. Verify the input names and pins and review the plan **before** composing. With several roots, a different client or an alternate provider the needed set can change; make one plan for the actual consumer. An unused provider is an error. For a strict allowance start with [source limits](SELECTION.md#start-from-the-measured-closure), review the draft separately, then apply those limits to both commands. Selection does not compile, authenticate code or bound the final executable. [Check the actual artifact separately](SELECTION.md#account-for-the-actual-executable).

To maintain the table, enumerate the procedure modules with imports. For each documented root follow the calls and spawns in its retained functions; resolve each imported name and contract, including the providers’ own dependencies. Check the original file with `--entry` and the individually projected client with its default entry. Require the same composed program and no unneeded provider. Review new public names and policy providers explicitly.
