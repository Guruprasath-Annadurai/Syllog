# Syllog M2-EXT Independent Review & Differential Qualification Plan

1. **Differential Verification Strategy:** Extend `syllog-spec-tests` to compare Interpreter (`syllog-interpreter`) and Wasm (`syllog-runtime`) across normalized results, exact intended error categories (`AllocError`, `IoError::denied`, `SYL8001`–`SYL8005`, `SYL9001`–`SYL9004`), resource consumption, and cancellation outcomes.
2. **Stage Qualification Protocol:** Each stage (`E1`–`E5`) is frozen on its own commit/tree, verified with 3-OS hosted CI, and handed off to a **separate independent reviewer session** (implementing sessions never self-certify).
3. **AI-Session Independence Disclosure:** Separate AI sessions share no transient context and must verify from raw repository files, command outputs, and CI logs; human founder/CTO sign-off remains final authority.
