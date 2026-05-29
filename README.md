# Mlejhas

Windows kernel-mode telemetry driver and userland agent for defensive security research. Monitors process creation, thread activity, image loads, and registry operations using documented Microsoft callback APIs.

## Architecture

```
┌─────────────────────────────────────────┐
│  Windows Kernel                          │
│  ┌─────────────────────────────────────┐ │
│  │ driver (WDF + wdk-sys)              │ │
│  │  • PsSetCreateProcessNotifyRoutineEx│ │
│  │  • PsSetCreateThreadNotifyRoutine   │ │
│  │  • PsSetLoadImageNotifyRoutine      │ │
│  │  • Ring buffer (shared memory)      │ │
│  └──────────────┬──────────────────────┘ │
└─────────────────┼───────────────────────-┘
                  │ IOCTL
┌─────────────────┼───────────────────────-┐
│  User Mode      │                         │
│  ┌──────────────▼──────────────────────┐ │
│  │ agent (tokio async)                 │ │
│  │  • Event collector                  │ │
│  │  • JSON structured output           │ │
│  │  • Future: Azure Sentinel ingestion │ │
│  └─────────────────────────────────────┘ │
└───────────────────────────────────────────┘
```

## Crate Structure

| Crate    | Purpose                                     |
|----------|---------------------------------------------|
| `driver` | Kernel-mode WDF driver (`no_std`, `cdylib`)  |
| `agent`  | Userland collector and forwarder (`std`)     |
| `shared` | Event types and ring buffer (`no_std`-compatible) |

## Requirements

- Rust nightly with WDK toolchain
- Windows Driver Kit (WDK) 10+
- Visual Studio 2022 Build Tools
- cargo-make (`cargo install cargo-make`)
- A Windows VM with test-signing enabled

## Building

```powershell
# Install cargo-make if needed
cargo install cargo-make

# Build driver (requires VS 2022 Developer Command Prompt)
cargo make build-driver

# Build agent
cargo make build-agent

# Build everything
cargo make build-all
```

## Loading the Driver (Test VM)

```powershell
# Enable test signing (reboot required)
bcdedit /set testsigning on

# Create the service
sc create Mlejhas type= kernel binPath= C:\path\to\driver.sys

# Start the driver
sc start Mlejhas

# Verify it's running
sc query Mlejhas

# View debug output with DbgView or WinDbg
```

## Running the Agent

```powershell
# Set log level
$env:RUST_LOG = "mlejhas_agent=debug"

# Run
.\mlejhas-agent.exe
```

## Roadmap

- [x] Process creation/termination callbacks
- [x] Thread creation callbacks
- [x] Image load callbacks
- [x] Shared ring buffer (lock-free)
- [ ] ETW provider (EtwRegister + EtwWrite for structured kernel events)
- [ ] Minifilter driver (file system monitoring, ransomware entropy heuristic)
- [ ] WFP callout (network connection telemetry)
- [ ] Object callbacks (ObRegisterCallbacks — LSASS access protection)
- [ ] Azure Sentinel integration (Log Analytics ingestion API, KQL analytics rules)

## License

MIT
