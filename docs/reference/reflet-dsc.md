# Reflet dyld shared cache reader (oracle)

Source: https://docs.reflet.sh/re/features/dyld-shared-cache/
License not stated on page; oracle only, no code copied.

Slide info versions 1-5 all read; a version outside is refused
with its number, nothing guessed. Authenticated pointers are
rewritten to the plain target while key (IA/IB/DA/DB), 16-bit
diversity, and address-blend flag stay on the relocation
(DSC_AUTH_REBASE_*/DSC_AUTH_BIND_*). Patch table versions 1-4,
including uniqued GOT slots. A pointer landing outside every
mapping is kept as-is and counted, not silently fixed.

## Round 83 update (2026-12-13): slide-chain bounds

Source: https://gracecondition.github.io/posts/dirtyslide/
Defensive semantics only.

XNU's vm_shared_region_slide_page_v5 walked the slide chain
with no per-step page bound. page_starts[i] is a raw u16 first
hop and each step's stride is decoded from the word just read,
so both are cache/caller-controlled; the walk could step past
the page end and read-modify-write outside it. v1-v4 and the
chained-fixup pager check, on every step, that the chain
location plus 8 bytes stays inside the page contents, and fail
typed otherwise.

Rule for our chain application (follow-up to
verify/slide-info-versions): bounds-check the first hop and
every stride before any read or write; location+8 must stay
within the page; refuse typed on violation, never walk past
the end. Adopted: verify/slide-chain-bounds.
