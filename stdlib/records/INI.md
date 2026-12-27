# Read a small INI profile

[Reader](ini.trame) · [native example](../../bootstrap/verify/cases/ini.trame) · [operation selection](../SELECTION.md)

Use this for a configuration **already supplied as bytes**. There is no file access, environment lookup, interpolation, include, automatic type conversion, allocation or global configuration state. This is intentionally narrower than [Python configparser](https://docs.python.org/3.15/library/configparser.html). A duplicate policy applies only to the requested key; syntax validation is not a schema check.

## Syntax

Each physical line is blank, a whole-line comment beginning with `#` or `;`, a section such as `[build.x64]`, or an assignment such as `jobs = 2`. Terminate with LF or CRLF; a final line need not have a terminator. A bare CR, DEL or ASCII control other than tab inside a line is malformed, even in a comment.

Ignore surrounding ASCII spaces and tabs on each line, around the name inside brackets, and on both sides of the first equals sign. **Names** are nonempty and case sensitive; allow only ASCII letters, digits, dot, underscore and hyphen. **Values** are otherwise opaque. Empty values are valid; further equals signs, semicolons, hashes, quotes, backslashes and non-ASCII bytes are data. There is no inline comment syntax or continuation. Repeated sections are allowed. The unnamed root ends at the first header.

## Borrowed spans

Use initialized, immutable readable spans for all inputs. They may overlap. All sizes, positions and counts are u64. Offsets are **bytes** relative to the original input, with exclusive ends. This module never writes. Status s is u16; kind and mode are u8.

* `ini_name(p,n) → bool` checks a name as supplied, without trimming.
* `ini_field(p,n,at,value:bool) → (s,kind,start,end,next)` scans exactly one line starting at at. Use false for a name, true for a value. On success (0), resume at next. Kinds: 0 blank/comment, 1 section, 2 assignment. A field that does not apply has both offsets at at. For a present but empty value, both point just before the line ending. At end return (1,0,0,0,n), past end (3,0,0,0,0), malformed line (4,0,0,0,at). No preceding or following line is required. Stop at the first prohibited control byte or DEL; a CR permits just one following byte to test for LF. Other syntax errors can require scanning the current line.
* `ini_check(p,n) → (s,at,sections,pairs)` returns (0,n,counts…) on success. A malformed line returns 4, its starting offset and the two counts from complete earlier lines. It does not reject repeated keys.
* `ini_find(p,n,section,slen,key,klen,mode) → (s,start,end,hits)` uses section length zero for the root. Validate mode and names before reading the configuration. Count matches across all occurrences of the selected section. Mode 0 requires a unique match, 1 takes the first and 2 the last. A duplicate in mode 0 returns (5,0,0,hits). Invalid parameters give 3, malformed input 4, absent key 1, each with zero payloads. Validate to the end even after a match: malformed input takes priority over duplicate or absent keys.

Example: in `a=0\r\n[x]\na= 1 \na=2\n`, looking up `a` in section `x` detects two assignments. The first value occupies [12,13), the last [17,18); a root query finds [2,3). Retrieve the same bytes in a [numeric parser](../text/README.md) only after checking both status and the application's allowed syntax.

Linear time in bytes scanned, constant storage. Query lengths are compared before any bytewise comparison. Use field iteration rather than repeating a whole-document search for each key in a large input.
