# Scatter and gather in caller memory

Use [vectors.trame](vectors.trame) to treat several ranges of **one** byte span as a logical stream. No device, descriptor ownership, heap or operating system call. Like [Rust read_vectored](https://doc.rust-lang.org/stable/std/io/trait.Read.html#method.read_vectored) and [Python readv](https://docs.python.org/3/library/os.html#os.readv), transfers respect list order and may finish inside a range. Here the flat side is a second byte span, not an open file.

## Define the ranges

Supply `offsets,lengths,c,n`: two aligned read-only arrays of u64 words, each with capacity c and n initialized elements. They may alias. An entry `a,x` names bytes [a,a+x) of a data area with length `extent`. All ordinary numbers are u64. Status s is u16; flags are bool.

* `vector_extent(offsets,lengths,c,n,extent,ordered) → s,total` returns the number of logical bytes. Empty list: zero.
* `vector_position(offsets,lengths,c,n,extent,ordered,skip) → s,index,within` locates the byte at logical position skip. Ignore empty ranges but count their indices. Exact end maps to (n,0); beyond end gives 1.

First require n ≤ c ≤ 2⁶¹−1 (3 before access). Validate descriptors in index order: a ≤ extent (3); x ≤ extent − a (2); if ordered, each **nonempty** range starts no earlier than the previous nonempty end (4); accumulated byte length fits u64 (5). Stop on the first failure. Empty ranges do not reset the ordering bound. Validate the entire list before locating or moving any byte, even for an empty request. A rejection needs only the descriptor prefix through the offending element. All nonzero statuses clear payloads and leave byte spans untouched.

## Transfer

`gather_bytes(offsets,lengths,c,n,data,extent,skip,flat,request,exact) → s,done,next`

`scatter_bytes(offsets,lengths,c,n,data,extent,skip,flat,request,exact) → s,done,next`

* Gather concatenates ranges starting at logical byte skip into the beginning of flat. Repeated, overlapping and out-of-order sources are allowed.
* Scatter goes the other way and requires ordered, non-overlapping destinations. Gaps are not touched.
* Validate descriptors first. Skip beyond end gives 1. When request exceeds the remainder, refuse if exact or no bytes remain (1 for gather, 2 for scatter). Otherwise transfer the lesser of request and remainder. Zero request succeeds at end. Result done is the count, next = skip + done. To resume, pass next and **advance flat** by done. Retain the same range list.
* Supply disjoint data and flat storage, writable spans disjoint from descriptors and inputs. Keep descriptors stable. Only consumed bytes need read and initialization rights; only delivered bytes need write rights. Faults remain faults, not atomic rollbacks.

Example: offsets [1,0,5], lengths [2,0,3] on `ABCDEFGH` describe `BCFGH`. A partial gather with skip 1 and request 5 gives `CFGH`, done 4 and next 5. Scattering those four bytes at skip 0 into `........` gives `.CF..GH.`.

[Select](../SELECTION.md) a calculation without importing any copy code. For transfers supply [copy_bytes](../memory/bytes.trame) first, with its documented behavior. The validation pass proves every selected byte belongs to a descriptor. In the copy pass each step consumes one descriptor, subtracts at most its length from skip and takes at most the remaining count. A pending transfer cannot exhaust the descriptors before reaching its validated end. Time O(n + done), constant extra space.

[Native caller](../../bootstrap/verify/cases/vectors.trame) · [independent controls](../../bootstrap/recovery/trame/library_vectors_controls.trame) (`library-vectors stdlib`).
