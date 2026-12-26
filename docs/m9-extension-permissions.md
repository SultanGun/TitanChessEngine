# M9 extension permissions

Requested: `sidePanel`, `storage`. Nothing else.
- No `host_permissions`, no `activeTab`, no content scripts: the
  extension cannot read, observe, or inject into any web page,
  including chess sites. This is deliberate and structural.
- Background service worker receives only typed runtime messages from
  the extension's own pages (validated shape checks); it holds no
  engine state and performs no network I/O.
