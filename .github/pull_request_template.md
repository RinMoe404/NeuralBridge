## Summary

Describe the change and the problem it solves. English only for code, commits and PR text.

## Verification

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo test -p neuralbridge-core -p neuralbridge-cli -p dlss5-mcp`
- [ ] `cargo run -p xtask -- all`
- [ ] Real hardware/evidence recorded when claiming GPU, game or license behavior

## Internationalization and documentation

- [ ] New human-facing strings added to both `locales/en-US.json` and `locales/zh-CN.json`
- [ ] `docs/en` and `docs/zh-CN` updated together, with matching `doc-id`, headings and hashes
- [ ] No machine-readable contract (tool name, field, error code or enum) was localized

## Safety and licensing

- [ ] No NVIDIA proprietary DLLs, weights, leaked runtimes or game assets are added
- [ ] No anti-cheat bypass, system DLL modification or unsafe path
- [ ] Provider licenses and redistribution policies are respected
- [ ] Game writes go through `DeploymentService` and transactions
- [ ] All Rust files remain ≤400 lines (hard failure above 500)

## Compatibility claims

List the exact GPU/driver/game and evidence. If a vendor capability is unavailable, state the primary-source blocker instead of claiming support.
