# Security Policy

## Scope & Intent

This is a **defensive telemetry and detection research project**. It is designed for security research, blue-team tooling development, and educational purposes only.

## Important Disclaimers

- This driver requires **test-signing mode** and is **NOT intended for production deployment**.
- It does **not** implement SSDT hooks, PatchGuard bypasses, or any kernel-tampering technique.
- It uses only documented Microsoft callback APIs:
  - `PsSetCreateProcessNotifyRoutineEx`
  - `PsSetCreateThreadNotifyRoutine`
  - `PsSetLoadImageNotifyRoutine`
  - `CmRegisterCallbackEx`
  - `ObRegisterCallbacks`
- All kernel interaction is through official WDK interfaces.

## Responsible Disclosure

If you discover a security issue in this project, please report it via [GitHub Issues](../../issues). Since this is a research tool not intended for production use, we handle disclosures openly.

## What This Project Does NOT Do

- No rootkit techniques
- No direct kernel memory patching
- No interrupt descriptor table (IDT) manipulation
- No bypassing of Kernel Patch Protection (PatchGuard)
- No tampering with other drivers or system integrity mechanisms
