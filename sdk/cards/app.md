# app | !a2 CPU state + Vulkan drawing (Windows x64)

Start from the directory `bootstrap/surface/sample/`. Read `main.trame`
first. Its `!a2 (` ... `)` map wires together `clock.trame` (!k2 CPU,
card cpu) and `dial.trame` (!g2 shaders, card graphics). For device-owned
state use !d2 instead (card compute). This is not a browser profile.

Example fields from main:

```text
graphics dial
images :0
init :3 call init time
kernels :1 clock
labels :0
loop ::
  poll input; call tick input time; quit :2 time 3; draw triangle face display 3 1 opaque always
  present
memory ::
  events input; words time 4
```

- Match filenames, module names and references without extensions. Order
  kernels before their callers. Use spaces, no tabs. `:N` consumes N values
  (including `call` and function name); `:0` means empty. `::` opens rows
  indented equally; a semicolon separates rows on one line.
- Memory starts zeroed. Here `events input` is read-only and `words time 4`
  allocates four writable i32s. Lend disjoint arrays at a CPU call.
  `tick` receives `input:r t:m`. Read width, height, elapsed microseconds
  from input words 0,1,2. Word 12 counts records (max 1024); record j
  starts at 16+6*j. Code 9 means close.
- Poll first, update before drawing, present last. A nonzero time[3]
  here exits before drawing. `idle` with the same pair repolls instead.
  `draw` arguments: vertex, fragment, target, vertex count, instances,
  mode, refresh key. First write opaque; later display overlays blend.
  Use `always` to avoid stale cached output.
- Keep name/title, init (void), check (zero = success), bench (signed
  count), state (replay arrays) and nonempty proofs. Update predicates
  and finite extents to match the objective. If present, `README.trame`
  (!b2) must match linked sources and verification workloads. Its prose
  is data, not a build command. Do not copy obsolete exporter commands.

For authorized development builds use the `--application DIRECTORY`
route in `bootstrap/verify/DEVELOPMENT-KIT.md`; see
`bootstrap/surface/README.md` for platform requirements and event layout.
Check initialization, predicates, workload totals, close and zero size.
CPU observations and shader validation do not establish rendered images,
physical behavior or approval to release.
