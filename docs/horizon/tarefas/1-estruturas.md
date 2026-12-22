You are one of 4 workers porting the SandStorm Java/Fabric mod to the Horizon launcher as native Rust. Goal: 100% behavioural equivalence with the Java version.

Workspace: C:\Users\fhgam\Documents\GitHub\SandStorm-horizon (branch feat/horizon-compat). Java source of truth: src/main/java and src/client/java. Rust crate: horizon/ (cargo test and cargo horizon-mod check inside horizon/; cargo is in %USERPROFILE%\.cargo\bin). Native SDK API source: horizon/.horizon/sdk/api/crates (read it before using any host API; do not invent APIs). Generated data (horizon/data, horizon/assets) comes from tools/horizon_sync.py; never hand-edit generated output.

Rules:
- Never modify Java files, never commit, never push, never launch the game, never touch C:\Users\fhgam\curseforge.
- Other workers edit this same worktree at the same time. Edit only the files of your area. In horizon/src/lib.rs make only small targeted edits that add your own mod lines and your own registration or hook calls; never rewrite the file. Ignore compile errors coming from files you do not own, and retry the build a little later.
- No fake parity: no empty or ignored tests presented as done, no assertions on literals alone presented as behaviour. If the Horizon API cannot express a Java behaviour, say exactly which behaviour and which missing API.
- Done means: your code is wired into registration or hooks so it runs in game, tests for its rules pass, and cargo horizon-mod check still passes.

Final report: what was ported, what could not be and why (with the missing API), files changed, test results.

Your area:
STRUCTURES. You own ruins.rs, spaceship.rs, castle/silo/dungeon/loot modules. Port what Java generates and Horizon does not yet: colossal castle, fuel silo, chests and furniture inside castle and dungeons, and the rest of the crashed spaceship (foundation, cabin carve, workstations, chest contents, player spawn/respawn there). Compare each Java generator and manager class with the Rust one.
