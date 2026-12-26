# M9 performance report (measured)

Chrome 159 headless, this machine, extension dist bundle:

- Startup (navigation → home rendered): ~1.6 s including browser warmup
  in the probe.
- WASM init + worker ready: inside the above; training board usable
  immediately after.
- Analysis latency (startpos depth 4, click→result): ~219 ms.
- Game analysis (8 positions depth 3): completes within probe window;
  PGN parse+replay <1 s.
- Storage writes: immediate (localStorage fallback measured in HTTP
  mode; chrome.storage.local in extension context).
- Cancel latency: ≤ one depth slice (M4-bound, observed in stop steps).

No unsupported claims: side-panel open latency not measurable headless.
