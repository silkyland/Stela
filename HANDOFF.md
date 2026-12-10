# USB รอทดสอบบนฮาร์ดแวร์: GPU high-canonical map decode

Repository: `/home/dit/Sites/Labs/Stela`  
Branch: `fix/storage-bridge-preparation`  
HEAD: `35a9f12b7 fix(storage): reject misaligned extended capability links`  
EFI ใหม่: **e701bbe19a40b51f** (SHA-256 prefix ของ `target/boot/x86_64-unknown-uefi/release/stela-dist.efi`)

## สถานะล่าสุด

บูตจริงรอบก่อนผ่าน PCI/storage/xHCI และ Nouveau init RTX 5070 Ti สำเร็จ แต่หยุดที่:

- `GPU 0000:01:00.0: no display: Map`
- `device refusal: visible external DCP requires one actual scanout`
- `STELA STOPPED code=0x11`

หลักฐานสำคัญ: log ไม่มี `map_errno=N` เพราะ client เดิมตีความ high-canonical address
(เช่น `0xffff_8010_0000_0000` ซึ่งมี sign bit) เป็น negative errno ผิด ทั้งที่การ map สำเร็จ

## Patch ที่ commit แล้ว

1. `a1f7b8b4e fix(boot): decode high-canonical GPU map addresses`
   - เพิ่ม `decode_map_result()` ใน `crates/stela-linux/src/client.rs`
   - errno คือ `-4095..=-1` เท่านั้น; bit pattern อื่นคือ address รวมถึง high-canonical address
   - `crates/stela-boot/src/engine/gpu/client.rs` เก็บ `LAST_MAP_ERROR` เฉพาะ failure จริง
2. `bfe8a490b fix(linux): compile hosted tests with clang 23` และ
   `76b159d2c fix(linux): keep firmware release-byte accounting`
   - แก้ hosted-test build กับ clang 23 โดยไม่เปลี่ยน production behavior
3. `35a9f12b7 fix(storage): reject misaligned extended capability links`
   - แก้ strict storage PCI admission ที่ canonical test จับได้ระหว่าง validation
   - ไม่เกี่ยวกับ GPU โดยตรง แต่จำเป็นให้ gate ผ่านตาม test ที่มีอยู่

งาน bitset/refault ยัง **ไม่ commit** เพราะ Krit/Nop พบ initial-population hole ที่ปิดไม่ครบ
WIP patch เก็บที่ `/home/dit/OpenBot/Shared/stela-mapping-bitset-wip.patch`
SHA-256 `f7051a170a0226fcecb9738967408d0ef721349bea4309334dd43d16420f6b1f`

## Validation ที่ผ่านแล้ว

- `cargo xtask check` ผ่านครบ (exit 0)
- `cargo xtask dist` ผ่าน (exit 0)
- decode unit tests ผ่าน: high-canonical address ไม่ถูกตีความเป็น errno และ errno range ถูกต้อง
- `cargo test -p stela-driver-storage --all-features --locked` ผ่าน 269/0 failed/14 ignored
- EFI ใหม่: `target/boot/x86_64-unknown-uefi/release/stela-dist.efi`
  - SHA-256 เต็ม: `e701bbe19a40b51f5d17827761d34de9344a99be60d996e9b3a398cb9ad7cfbf`
- CLI ใหม่ที่ embed EFI นี้: `target/release/stela`

ข้อจำกัด: QEMU/userspace ไม่มี RTX/nouveau scanout จริง จึงยังไม่พิสูจน์ผลสุดท้ายได้
ต้องบูต USB บนฮาร์ดแวร์ที่ต่อจอเข้ากับ RTX 5070 Ti เท่านั้น

## สถานะ USB ล่าสุด

สร้าง bootable USB ใหม่บน `/dev/sda` (Transcend ESD310C 238.5 GB) แล้วเมื่อ 2026-12-10:

- offline installer สำหรับ macOS 27.2 build `26B123` บน Mac14,3
- target เป็น `nvme0n1p3` เดิม และใช้ ECID เดิม `0x555f2f93d1d1c891`
- machine state/NOR/SEP state บน `nvme0n1p3` ถูกคงไว้
- `stela setup status --usb /run/media/root/STELA` รายงาน `No problems found`
- readback `/run/media/root/EFI/EFI/BOOT/BOOTX64.EFI` ตรงกับ EFI ใหม่:
  SHA-256 `e701bbe19a40b51f5d17827761d34de9344a99be60d996e9b3a398cb9ad7cfbf`
- unmount แล้ว ปลอดภัยสำหรับถอดไปบูต

USB มี choices `macOS` (default) และ `Install macOS` timeout 5 วินาที
สำหรับการทดสอบ GPU fix ให้เลือก/ปล่อย default **macOS** ไม่ต้องเลือก Install

## ผลทดสอบฮาร์ดแวร์ล่าสุด (2026-12-10)

ผู้ใช้บูต USB แล้วเห็นเครื่อง restart/power-off แต่ boot log พิสูจน์ว่า GPU fix ผ่านจุดเดิมแล้ว:

- ไม่มี `GPU 0000:01:00.0: no display: Map`
- ไม่มี `device refusal: visible external DCP requires one actual scanout`
- Nouveau init สำเร็จ: `Initialized nouveau 1.4.2 for 0000:01:00.0`
- macOS เริ่ม boot และ display path ทำงานถึง `IOMFB`, `DCP first_client_open`, `set_digital_out_mode`
- เครื่องปิดเพราะ blocker ใหม่: `StelaGPU.bundle is still not installed in /Library/GPUBundles`
- log แนะ remediation: boot macOS once with `--single-user` and install it there by hand
- power-off ท้าย log คือ `STELA POWER-OFF code=0x17` ไม่ใช่ GPU map failure

Boot log เก็บที่ `/home/dit/OpenBot/Shared/bootlog-high-canonical-map.txt`

## การทดสอบบนฮาร์ดแวร์

1. ต่อจอที่ RTX 5070 Ti
2. บูต USB แล้วเลือก **macOS**
3. สังเกตว่ายังตายที่ `no display: Map` หรือผ่าน scanout ไปได้
4. กลับมาที่ Linux แล้วเก็บ boot log:

```sh
sudo -v
sudo -n /home/dit/Sites/Labs/Stela/target/release/stela setup boot-log \
  --usb /dev/sda \
  --output /home/dit/OpenBot/Shared/bootlog-high-canonical-map.txt
```

ถ้าชื่อ USB เปลี่ยน ให้ละ `--usb /dev/sda` เพื่อให้ CLI ค้นหา setup ที่เสียบอยู่
ผลที่ต้องดูคือบรรทัด `GPU ... no display: Map map_errno=N` หรือการผ่านจุดเดิม
