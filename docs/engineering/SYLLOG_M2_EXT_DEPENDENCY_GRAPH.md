# Syllog M2-EXT Implementation Dependency Graph

```mermaid
flowchart TD
    F["Frozen 0.1 Core + Security Remediation (f9e55ca)"] --> E1["Stage E1: Aggregates & Projected Ownership (RFC 0003)"]
    E1 --> E2["Stage E2: Bounded Collections & Unified Memory (RFC 0004)"]
    E1 --> E4["Stage E4: Bounded Async State Machines (RFC 0006)"]
    E2 --> E3["Stage E3: Capability-Safe Bounded Host I/O (RFC 0005)"]
    E3 --> E5["Stage E5: Stdlib Integration, APP-EXT-01..04, 3-OS CI & IQ"]
    E4 --> E5
```

- **Hard Gate:** No stage may begin implementation until its RFC is formally ratified after the 14-day review period AND all upstream dependency stages have passed independent qualification (`M2-G21` per stage).
