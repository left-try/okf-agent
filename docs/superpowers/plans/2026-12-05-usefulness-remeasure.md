# Usefulness remasure (proxy scorecard)

Generated: 2026-12-05T13:36:21.1395657+06:00
CLI: `C:\Users\Ivan\AppData\Local\Temp\cursor-sandbox-cache\f6b31d141f9399a257d2220fd6ff9019\cargo-target\release\repo-brief.exe`

## Summary
- Mode A hits: **8 / 10**
- Mode C hits: **10 / 10**
- Mode C strong: **10 / 10**

## Product checks
- lobby_line_budget: False
- decisions_section: True
- failures_section_or_absent: True
- topic_mcp: True
- topic_fts: True
- topic_boundaries: True
- start_here_not_run_flood: True

## Scorecard

| ID | Type | A | C | Winner |
|---|---|---|---|---|
| O1 | keyword | hit / steps=1 noise=12 | strong | **C** |
| O2 | keyword | hit / steps=2 noise=14 | strong | **C** |
| O3 | mixed | hit / steps=2 noise=17 | strong | **C** |
| O4 | fuzzy | miss / steps=3 noise=16 | strong | **C** |
| O5 | fuzzy | hit / steps=1 noise=14 | strong | **C** |
| O6 | durable | miss / steps=2 noise=11 | strong-policy | **C+policy** |
| E1 | orientation | hit / steps=1 noise=3 | strong | **C** |
| E2 | keyword | hit / steps=1 noise=20 | strong | **C** |
| E3 | fuzzy | hit / steps=1 noise=5 | strong | **C** |
| E4 | orientation | hit / steps=1 noise=23 | strong | **C** |

## Notes
- Mode A = ripgrep/Select-String proxy (not a live agent).
- Mode C = gold path appears in generated `lobby.md` (or boundaries for O6).
- Re-run after lobby/hooks/lessons changes: `.\scripts\eval-usefulness.ps1`
