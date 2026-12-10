# RTL8125 boot investigation, 2026-11-12

## Current storage/USB patch: bridge preparation and legacy PIC prerequisite

Branch: `fix/storage-bridge-preparation`. Owner requested investigation,
build and USB update. The readable screenshot establishes: no disks found,
NVMe 02:00.0 timeout, several xHCI controllers died, and no persistent USB
log available. Latest extracted log still ends before native USB logging.
Two other supplied PNGs have invalid pixel streams (both viewer and Pillow
fail to decode); conclusions use the readable first screenshot only.

Confirmed code defect #1: `initial::Need::of` classified PCI bridges as
Nothing even though `forward_pci_bridges` requires cold preparation. Shared
DMA-window mode cannot acquire the retained initial IRQ paths / blocked
bridge context that this forwarding implementation requires. A model with
an AMD root port, NVMe and xHCI reproduced old selection `[Window]` where
the supported all-units-off native fallback is needed. The fix classifies
class 0604 bridges as Native prerequisites. Existing policy then leaves
units untranslated only with the complete firmware-off proof. It preserves
the fully blocked fabric case and never takes that fallback without proof.

Hardware qualification: this host's captured IVRS has multiple descriptions
of one IOMMU (types 10/11/40), plus reserved memory blocks. A unit covering
the GPU may already be left untranslated by display policy. Therefore the
window-policy defect alone is NOT confirmed as the observed host failure.

Confirmed missing startup prerequisite #2: InitialPciLines::check requires
both original 8259 IMRs at ports 21/a1 to read FF; IOAPIC ownership alone
does not mask those ports. No native startup code masked them. The fix
explicitly masks both original PICs on the BSP after firmware/AP takeover,
only when MADT declares PC/AT compatibility, before acquiring initial PCI
interrupt paths. It reads the masks back and logs them. Existing qualification
checks still reject any unsuccessful mask; no PIC reset, vector rewrite or
interrupt acknowledgement is issued. Whether firmware left a mask open on
the owner's failing run is not persisted and remains to be verified.

Failure diagnostics now recover the recent buffered IOMMU/IOAPIC/bridge
messages to the storage-error screen, even if neither USB nor NVMe can save
a log. Missing initial interrupt paths also gets an explicit bridge message.

Validation: pre-fix targeted regression failed (Window vs Left Native RID9).
After fix, full boot-core library: 650 passed, 3 ignored; all-target clippy
passed. Final native UEFI/NVK and CLI release builds passed. Deployed image
74b72aaf731e6b17 to the existing USB (previous 42535d3c7b4e98f6), after a
dry run and a hash-matched EFI backup. EFI readback equals the build;
setup status: No problems found. USB and NVMe GPT dumps match before/after,
and both USB volumes are unmounted. Physical success remains unverified
until the owner boots this image. Earlier NIC and AMD LPC fixes remain included.

## New owner test: boot 7 after LPC patch, error not persisted

Read the USB directly and through its read-only mounted filesystem. Both
show seven boots and end boot 7 at 26.268 seconds, `Taking control of the
other processors`, immediately before `output::leave_boot_services` closes
the firmware log. No native-phase LPC/GPU line or new fatal error was
persisted for boot 7. The USB EFI exactly matches deployed image
`42535d3c7b4e98f6`, and setup status reports No problems found.

Also explicitly read the machine-state log in the target partition's tail
using `stela boot-log /dev/nvme0n1p3 --offset 0 --in-target`. Its last boot
is still machine-state boot 3, corresponding to the old USB boot 6 error
at 32.938 seconds (`no GPU started`). It supplies no evidence of the new
screen error. Do not diagnose boot 7 from that older failure.

The latest USB and SSD logs are saved as `bootlog-after-amd-lpc.txt` and
`bootlog-nvme-latest.txt` in this chat's outputs. An all-disk search and a
mounted setup-log extraction found no additional current error record.
Both temporary USB mounts were released. No code or device contents were
changed during this investigation. The owner has been asked for the exact
on-screen error because the available persisted logs do not identify it.

## Current patch: narrowly qualify AMD FCH LPC fixed-BME readback

Branch: `fix/amd-fch-lpc-containment` (includes the earlier RTL8125 MMIO
and timestamp fixes). The owner explicitly requested build and USB deployment.

The compatibility rule applies only to a root-bus, Type-0 function with
vendor/device `1022:790e`, class/prog-if/revision `060100/51`, interrupt pin
zero and no capability list. It allows only an *already-set* BME bit to
remain set after the existing stopped-command write, then requires the
existing seal to repeat that stopped write. Writable BME still clears;
every other command bit, MSI/IRQ/requester check and framebuffer admission
remains in force. There is no blanket containment-failure ignore and no
new write enabling BME. This does not grant engine/DMA ownership or prove
legacy-DMA quiescence; the original resource-retention contracts still apply.

Primary reference: AMD BKDG 52740 rev3.06, section 3.26.9.1,
D14F3x04, printed page 833 (PDF page index 832):
https://www.amd.com/content/dam/amd/en/documents/archived-tech-docs/programmer-references/52740_16h_Models_30h-3Fh_BKDG.pdf
This document describes predecessor ID `780e`, and lists LPC BusMaster as
read-only, reset 1. Applying that behavior to this exact `790e rev51` is a
compatibility inference supported by the owner's repeated 040b->040f boot
readback, not a claim of a public revision-51 register specification.

The regression fixture reproduces the owner's identity and readback:
before the patch, 15 containment tests passed and 1 failed at offset 4,
expected 1035 (`040b`), observed 1039 (`040f`). After the patch all 16 pass.
Negative cases cover other vendors, device IDs, revisions, endpoint/bridge
classes, downstream placement, interrupt pins, header types and capabilities.
The full base library suite passed 1029 tests (23 ignored); all-target
clippy passed with warnings denied. The final extended negative cases were
also rerun in the containment subset and clippy.

The native boot image now logs successful LPC acknowledgement as
`HOST PCI AMD FCH LPC 1022:790e rev=51 sealed command=...`.
Full NVK build passed. The existing USB was updated using the supported
`setup update stela` command after a dry run: image
`8b3d69791056487b` -> `42535d3c7b4e98f6`. Readback exactly matches the built
EFI; `setup status` reports No problems found; USB and internal NVMe GPT
dumps are identical before/after this update. Both USB volumes were
unmounted. A raw EFI-partition backup from before this update is saved as
`outputs/stela-usb-efi-before-amd-lpc.img.gz` and was hash-verified against
the USB before changing it. Physical success remains to be tested after
deployment; the next intended choice is **macOS**, already installed.

## Evidence before LPC patch: installed macOS boot fails at PCI containment / GPU admission

The owner reports installation completed. A fresh read-only extraction of
the USB, saved as `outputs/bootlog-installed-macos.txt` in this chat, confirms
`restore completed (1), requesting reboot [SUCCESS]`. The ring has wrapped,
but the latest two complete boots (5 and 6) are retained and fail identically.

- Both reach RTL8125 `next=ready`; boot 6 publishes the RTL8125D XID 688
  as the guest's network adapter. Initialization regression is resolved on
  the physical host; traffic is not independently verified here.
- Both read 130 MB of installed macOS boot files from the target Preboot
  volume successfully.
- GPU startup is refused because the earlier whole-fabric containment
  failed on `0000:00:14.3`: COMMAND expected `0x040b`, observed `0x040f`.
  The difference is exactly `0x0004`, the Bus Master Enable bit, not INTx.
- Read-only `lspci -nnvv -s 00:14.3` independently identifies this function
  as AMD FCH LPC / ISA bridge, `1022:790e`, class `0601`, revision 51,
  Gigabyte subsystem `1458:b0a1`.
- `engine/start.rs` records the containment failure as a framebuffer
  refusal, then the normal macOS entry refuses to run without a Metal GPU:
  `STELA FATAL macOS cannot run without a GPU: no GPU started`.
- The existing hardwired Bus Master exception in
  `pci/requester/containment.rs::Plan::read` applies only to root-bus host
  bridges (class `0600`); this `0601` LPC function does not qualify.

CONFIRMED immediate blocker: PCI containment failure propagates into GPU
admission, before the NVIDIA GPU driver is allowed to start. These boots
do not establish a failure inside RTX 5070 Ti GSP/Metal initialization.
UNVERIFIED underlying platform mechanism: a truly hardwired Bus Master
bit versus another reason the write does not stick. No raw PCI write was
performed on the running Linux system to distinguish those possibilities.

The diagnosis-only turn was read-only for hardware, USB and application code. Further
compatibility work belongs at the AMD LPC containment boundary; a blanket
ignore of containment failures is not a demonstrated fix.

Base: upstream v0.3.1, 668845a9d08a. Branch: fix/rtl8125-mmio-window.
User goal: a working RTL8125, with installer progress as a fallback.

## Current finding after diagnostic boot 3

The fresh USB report (`outputs/bootlog-boot3-station-stall.txt` in the chat workspace)
contains boot 3 and reaches every checkpoint through `next=read station
address` at 32.670 seconds. It passes PCIe ASPM, D0, BAR sizing, TxConfig,
MSI, modern MAC initialization and the first reset. Firmware and DMA
allocation checkpoints have not yet been reached.

VERIFIED SOFTWARE DEFECT: the physical constructor creates a 256-byte
`Mmio`, then calls `detect_revision` with a mapper that validates the NBASE
aperture but discards the resulting larger `Mmio`. The original 256-byte
view is retained. `read_station` reaches `NBASE_MAC0_BACKUP = 0x19e0`, which
`Mmio::at` rejects before issuing any device read. This matches the latest
persisted checkpoint. The generic protocol model's larger backing register
array bypassed this physical-view size check in earlier tests.

A behavior-preserving extraction of the old constructor into
`mapped_revision` allows tests to use the exact production selection path
with real checked `Mmio` over aligned RAM and the real BAR/handoff mapper.
Before the fix, the tests fail with:

```text
MMIO access of 4 bytes at 0x19e0 outside a 0x100-byte register window
MMIO access of 4 bytes at 0x60b0 outside a 0x100-byte register window
```

The second failure is the same discarded-window bug for the extended
RTL9151AS identity, before revision detection even completes. The fix maps
the extended identity view before reading it and retains the largest
validated view returned for subsequent operations. It never expands an
unchecked BAR: regression tests also reject short BARs and unmapped tails,
and retain the original small view for legacy chips.

This confirms an initialization defect and reproduces the failure at the
observed stage. Working Ethernet on physical Stela still requires the next
boot; there could be subsequent PHY, firmware, DMA or link issues.

Hardware correction from owner: NVIDIA RTX 5070 Ti, not the RTX 5090
stated in the previous agent's handoff. Keep NVK in the boot image.

## Evidence and boundaries

- Read the supplied `~/Sites/Stela/bootlog.txt` and a fresh report from
  `sudo -n ~/Sites/Stela/stela setup boot-log --usb /dev/sda --output <report>`.
  Both contain two boots; boot 2 ends at
  `[   44.857] HOST DEVICE START pci=0000:0e:00.0 id=10ec:8125`.
- This identifies the last recorded PCI initialization, not the exact
  failing instruction. The live machine is running Linux; reproducing a
  native Stela initialization requires a user-controlled reboot.
- Read-only Linux baseline: `lspci -nnk -s 0e:00.0`, kernel journal and
  `ethtool -i enp14s0` show this same NIC works with r8169 on kernel
  7.3.1-1-cachyos. The exact chip is RTL8125D XID 688, with
  `rtl8125d-1_0.0.7 10/15/24`; the journal reports Link Up at 1 Gbps/full.
  Stela's revision table already maps XID 688 to MAC64 and
  `rtl_nic/rtl8125d-1.fw`, and the USB boot log says this file was bundled.
  Thus an unrecognized PCI ID or absent bundled file alone is not a
  sufficient explanation. This baseline does not validate Stela's runtime
  firmware lookup, PHY programming or PCI/DMA services.
- No install or repartitioning command or PCI register poke was performed.
  After the completed build, the existing USB was updated using
  `setup update stela`, following a read-only dry run and an EFI-partition
  backup with matching raw hashes. See the deployment ledger below.
- The supplied handoff's assertion that target NVMe has not started is
  contradicted by the log: it records `0000:02:00.0 144d:a810` starting
  before `0000:0e:00.0`. A start marker alone does not prove usable storage.

## Historical ranked hypotheses before diagnostic boot 3

1. VERIFIED software defect: auto-skip cannot read timestamped start
   markers. `output.rs::stamp` adds `[seconds.millis] `; the original
   `device_starts.rs::boot_skips` matches markers only at byte zero.
   Counterexample attempted: original six tests, all unprefixed, pass.
   The two timestamped regressions fail before the fix and pass after it.
   This explains failed recovery, not the NIC's initial stall.
2. UNVERIFIED: PCIe ASPM, D0 transition, BAR access or first MMIO stalls.
   A persisted checkpoint past these stages disproves that location.
3. UNVERIFIED: revision-specific OCP/PHY/firmware initialization stalls.
   A checkpoint at DMA allocation disproves this location.
4. UNVERIFIED: MSI or DMA allocation/publication stalls. Checkpoints
   surround those stages; no evidence yet selects them.

## Experiment ledger

| Attempt | Change | Outcome |
| --- | --- | --- |
| 0 | Fresh read-only USB boot-log extraction | Same 2-boot RTL8125 tail; no later run available |
| 1 | Original parser plus 2 timestamped regression tests | 6 passed, 2 FAILED: `skips.holds(&lan)` and timestamped skip carry-forward |
| 2 | Normalize only valid output timestamp prefixes | 9 passed, including original 6, 2 regressions, malformed-prefix checks |
| 3 | Run inspector on the freshly extracted USB report | Whole marked boot found, exactly one recorded optional function: 0000:0e:00.0 10ec:8125 |
| 4 | Existing Realtek-filtered network tests | 317 passed, 29 ignored; no physical NIC initialization tested |
| 5 | Full stela-runtime library tests | 246 passed, 8 ignored |
| 6 | clippy for net/drivers/runtime, all targets, warnings denied | Passed |
| 7 | Read-only live Linux baseline | RTL8125D XID 688 works with r8169; wrong-family/unsupported-XID theory weakened |
| 8 | `cargo xtask dist` with NVK | Passed; EFI built in 4m08s, CLI release in 1m03s after source/tool/LLVM/Mesa preparation |
| 9 | Update dry run on mounted existing USB | Only Stela image/cache update and clear the stalled-function record; no bundle-schema change |
| 10 | `setup update stela` | Passed; image version bc3d2ba5a96cf178 -> 6e9604075fc437b0; next boot retries the NIC |
| 11 | Deployment readback | EFI byte-for-byte matches built artifact; USB and internal NVMe GPT dumps match before/after; CLEARED marker is in USB boot log |
| 12 | Read-only `setup status` | Exit 0, No problems found; restore intact, offline install medium complete, firmware bundle complete |
| 13 | Unmount USB volumes | Both temporary mounts released successfully |
| 14 | Fresh USB extraction after owner booted the diagnostic image | Boot 3 ends at 32.670 s, `next=read station address`; earlier PCI/IRQ/reset stages passed |
| 15 | Physical MMIO mapping regressions against the old selection behavior | 1 passed, 2 FAILED; exact 0x19e0/0x60b0 out-of-window assertions |
| 16 | Retain expanded view and rerun Realtek-filtered network tests | 320 passed, 29 ignored, including 3 new physical-view regressions |
| 17 | clippy for net/drivers, all targets, warnings denied | Passed |
| 18 | Full `cargo xtask dist` with NVK | Passed; fixed EFI image version 8b3d69791056487b |
| 19 | Back up current diagnostic EFI, dry-run and supported USB update | Passed; old diagnostic 6e9604075fc437b0 replaced; RTL8125 stall record cleared so the next boot retries it |
| 20 | Readback and `setup status` | EFI exactly matches build; No problems found; USB and internal NVMe GPT unchanged; both USB volumes unmounted |

The CLI's `--usb` update argument requires a mounted volume: `/dev/sda`
worked for direct boot-log extraction, but the update dry run rejected it.
Mounted sda1 and sda2 under this chat's `work/usb-efi` and `work/usb-data`,
then used the EFI mount path. These mounts are released before delivery.

Deployment retains the macOS install files. It also refreshes host firmware
and creates a translation-cache pack, as the supported update command reports.
The 200 MiB EFI backup is in this chat's outputs as
`stela-usb-efi-before-patch.img.gz`; its uncompressed SHA-256 is
`08523934f6d8b39dc9386407bb00f29ef6e7d6e4ea70678fece1135719c5d4d7`.

Diagnostic Stela boot test: boot 3 captured. MMIO-fix boot test: PENDING.
Working Ethernet: NOT YET VERIFIED.

The minimal stalled-boot fixture needs only a boot boundary and a timestamped
START. Removing the timestamp restores the already-passing original case;
removing START removes the only evidence of an unfinished start. An earlier
NVMe START additionally checks that only the final function is selected.

## Run the regression

```sh
cd ~/Sites/Labs/Stela
cargo test --locked -p stela-runtime device_starts --lib
cargo run --locked -p stela-runtime --example device-start-record -- <saved-report.txt>
```

## Diagnostic instrumentation

`Realtek::new_observed` emits checkpoints before initialization stages.
The probe forwards them to its observer; the boot observer stores each as
`HOST REALTEK CHECKPOINT pci=... next=...` on the existing USB log through
the existing `between_drivers`/`HeldLog` path. The constructor has no USB
borrow at those explicit boundaries. The generic `on_work`/`on_wait` hooks
are deliberately not used for storage: their contract forbids driving a device.

The existing 30-second device budget remains in force and includes checkpoint
storage time. These checkpoints may affect timing; they diagnose a stall and
do not constitute a repair of RTL8125. The last persisted `next=` stage is a
suspect, not proof that the stage itself wedged (the subsequent log store may
also fail). Compare the screen, log and a second run before choosing a quirk.

`setup update stela` clears prior skip records and allows the next boot to
try the NIC. With the parser fix, a later boot can skip a failed optional
function; a required USB or storage controller is still retried. A successful
install with a skipped NIC does not demonstrate working Ethernet.

## GPU display map diagnostics (boot 13 follow-up)

Boot 13 evidence: nouveau initialized GB203 fully (GSP RM 570.144,
VRAM 16303 MiB, `Initialized nouveau 1.4.2 ... minor 0`), then
`GPU 0000:01:00.0: no display: Map` and the runtime refused board placement:
`visible external DCP requires one actual scanout`, stop code 0x11.

`Display::take`/`run` in `stela-driver-gpu/src/metal/kms.rs` had already
succeeded through CREATE_DUMB, ADDFB2 and MAP_DUMB; only the `drm.map`
call failed. The errno was discarded twice: `Operation::Map` returns the
negative errno to `submit`, and `client::map`/`Drm::map` flatten that to
`Option::None` -> `Error::Map`.

Patch (diagnostic only): `perform`'s `Operation::Map` arm now prints

- `GPU map fd=… size=…: window reserve of N pages failed` when the shared
  page window cannot reserve `size / PAGE` pages, and
- `GPU map fd=… offset=… size=… failed errno=N` when `stela_linux_map`
  rejects the mapping — EINVAL (alignment/parameter), EBADF, ENODEV
  (`can_mmap_file`), ENOMEM, or EFAULT when nouveau's fault handler cannot
  fill a GEM page (e.g. a VRAM-resident BO needing io_mapping of the BAR).

`stela_linux_map` prefaults every page with `stela_linux_refault(…, true)`;
a VRAM-only dumb BO whose fault path needs device mapping is a plausible
EFAULT source. Which stage/errno actually fires is UNVERIFIED until the
next physical boot.

| # | Experiment | Result |
|---|------------|--------|
| 21 | `cargo check`/`clippy -D warnings` (uefi) + `cargo fmt --check` | Passed |
| 22 | `cargo xtask dist` | Passed; EFI version 6bb09a5026f5a8e9 |
| 23 | USB update `--usb work/usb-data`, readback, status, GPT | Passed; byte-identical BOOTX64.EFI, No problems found, GPT unchanged, both volumes unmounted |

Physical boot for the errno line: PENDING.
