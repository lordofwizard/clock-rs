# STM32F103C6T6 Digital Watch in Rust

A battery-powered digital watch with RTC and 7-segment display for the STM32F103C6T6 microcontroller written in Rust.

---

## 🎯 Quick Answers to Your Questions

### Q1: Can I skip the crystal and use internal clock?
**A: Don't use internal clock, but you don't need a crystal either!** ✅
- Internal clock drifts ±15 minutes per day ❌
- **Use a DS1302 RTC module instead** (₹30-50) ✅
- Pre-assembled, no soldering, includes battery backup
- Much easier than handling crystals and capacitors!

### Q2: How long will the watch work?
**A: 5-9 days per charge** with proper power optimization (recommended)
- Basic setup (no optimization): ~2.5 days
- With 8MHz CPU + dimming: **5-9 days** ✅
- With display pulsing: up to 13 days

### Q3: How often do I need to recharge?
**A: Once per week** (like a smartwatch!)
- Charging time: ~3 hours with your TP4056 @ 1A
- Same convenience as modern smartwatches

### Q4: Do I need any extra components?
**A: YES! ⚠️ CRITICAL - You're missing the voltage regulator!**
- Your TP4056 outputs 4.2V (battery voltage)
- STM32 maximum is 3.6V
- **You MUST add an AMS1117-3.3 regulator** (~₹20-30)
- Plus: resistors, transistors, capacitors (~₹150 total)

**See detailed shopping list below** ↓

---

## Board Specifications

- **Target**: STM32F103C6T6
- **Core**: ARM Cortex-M3 @ 72MHz (can run at lower speeds for power saving)
- **Memory**: 32KB Flash, 10KB SRAM
- **Operating Voltage**: 2.0V - 3.6V (VDD)
- **RTC Backup Voltage**: 1.8V - 3.6V (VBAT)

## Hardware Components

### Display
- **Type**: 0.56 inch Red 4-digit 7-segment display (Common Cathode, 12-pin)
- **Pins**: 8 segment pins (a-g + dp) + 4 digit select pins (D1-D4)
- **Required GPIO**: 12 pins total
- **Forward Voltage**: ~2.0V (red LED)
- **Current per segment**: ~10-20mA (with current limiting resistors)
- **Multiplexing**: Required for low power operation
- **Average current** (multiplexed, 4 digits): ~20-30mA

### Power System

#### Option 1: 2x AA Batteries (Recommended for beginners)
- **Voltage**: 3.0V nominal (2.4V-3.2V range)
- **Capacity**: 2000-3000mAh
- **Expected Runtime**: 2-4 weeks continuous operation
- **Circuit**: Simple - just add reverse protection diode

#### 18650 Li-ion Battery (Selected Configuration)
- **Battery**: DMEGC INR18650-26E
- **Voltage**: 3.7V nominal (4.2V max charged, 2.75V cutoff)
- **Capacity**: 2600mAh
- **Charging Module**: TP4056 with overcurrent protection (Type-C input)
- **Charging Current**: 1A (adjustable)
- **Charging Time**: ~3 hours (0% to 100%)
- **Circuit**: ⚠️ **REQUIRES 3.3V LDO regulator** (AMS1117-3.3 or similar)
  - TP4056 OUT+ (4.2V max) → LDO IN → LDO OUT (3.3V) → STM32

#### Option 3: 3x AA Batteries (Best runtime)
- **Voltage**: 4.5V nominal
- **Capacity**: 2000-3000mAh
- **Expected Runtime**: 1-2 months continuous operation
- **Circuit**: Requires 3.3V LDO regulator

### RTC (Real-Time Clock)

**RECOMMENDED: DS1302 RTC Module** ✅ Best choice for your project!
- **Type**: External RTC chip with battery backup
- **Accuracy**: ±50ppm (~4 seconds/day drift) - excellent for a watch
- **Interface**: 3-wire serial (CLK, DAT, CE/RST)
- **GPIO pins needed**: 3 pins (any digital pins work)
- **Battery**: CR2032 included in module (lasts 5-10 years)
- **Extra features**: 
  - Full calendar (seconds, minutes, hours, day, date, month, year)
  - 31 bytes of RAM for storing alarm/settings
  - Trickle charge capability
  - Pre-assembled module with crystal and battery holder
- **Cost**: ~₹30-50 (complete solution)
- **Advantages**: 
  - ✅ No crystal soldering needed!
  - ✅ Battery backup built-in
  - ✅ Very beginner-friendly
  - ✅ Time survives main battery changes

**Alternative: STM32 Internal RTC** (if you don't use DS1302)
- **Built-in**: STM32F103C6T6 has internal RTC peripheral
- **Clock Source Options**:
  - **External 32.768 kHz Crystal**: ±50ppm accuracy ✅
  - **Internal RC Oscillator (HSI/40)**: ±1% accuracy (~15 minutes/day drift) ❌ Not recommended
- **Requires**: Manual crystal + capacitor soldering
- **Cost**: ~₹12-15 (crystal + caps only, no backup battery)

## ⚠️ CRITICAL: You Still Need These Components!

Based on your shopping cart, you're **missing some essential components**:

### Power Circuit (REQUIRED - Don't skip!)

```
✅ Already Bought:
- STM32F103C6T6 board (×2)
- DMEGC INR18650-26E 2600mAh battery
- TP4056 charging module with Type-C

❌ STILL NEED TO BUY:
- 1x 18650 battery holder (single cell)
- 1x AMS1117-3.3 voltage regulator module OR bare IC
  ⚠️ CRITICAL: Without this, 4.2V will destroy your STM32!
- 2x 10μF electrolytic capacitors (for LDO input/output)
- 2x 100nF ceramic capacitors (for decoupling near STM32)
```

**Why you need the regulator:**
- TP4056 outputs **4.2V** (battery voltage) directly
- STM32 maximum voltage is **3.6V**
- **4.2V WILL DAMAGE YOUR STM32!** 💥
- The AMS1117-3.3 regulator converts 4.2V → 3.3V safely

### For 7-Segment Display

```
Components needed:
- 1x 4-digit 7-segment display (12-pin common cathode or common anode)
- 8x 220Ω - 470Ω resistors (current limiting for segments)
- 4x 2N2222 or BC547 NPN transistors (for digit switching if common cathode)
  OR 4x 2N2907 or BC557 PNP transistors (for digit switching if common anode)
- 4x 1kΩ resistors (base resistors for transistors)
```

### For RTC Backup

```
Components needed:
- 1x 32.768 kHz crystal oscillator
- 2x 15-22pF ceramic capacitors (for crystal load caps)
- 1x CR2032 coin cell battery
- 1x CR2032 battery holder
- Optional: 1x Schottky diode (BAT43) between VDD and VBAT for automatic switchover
```

## Detailed Circuit Connections (Your Exact Setup)

### Power Supply Circuit

```
                 USB-C Cable (5V for charging)
                      ↓
            ┌─────────────────────┐
            │   TP4056 Module     │
            │  (Charging Circuit) │
            └─────────────────────┘
                 ↓         ↓
                B+        B-
                 ↓         ↓
        ┌────────┴─────────┴────────┐
        │  18650 Battery (2600mAh)  │  ← Insert battery here
        │   DMEGC INR18650-26E      │
        └────────┬─────────┬────────┘
                 │         │
                (+)       (-)
                 │         │
            ┌────┴─────────┴────┐
            │  AMS1117-3.3 LDO  │  ⚠️ CRITICAL COMPONENT!
            │   VIN   GND  VOUT │
            └─────┬───┬────┬────┘
                  │   │    │
             4.2V │   │    │ 3.3V ← Regulated safe voltage
                  │   │    │
            10μF  C   │    C  10μF  ← Input/output caps
                  │   │    │
                  │   │    └─────→ STM32 VDD pins (3.3V)
                  │   │
                  │   └──────────→ STM32 GND + All GND
                  │
                  └──────────────→ (Don't connect to STM32!)

Note: TP4056 B+ and B- also connect to STM32 through the LDO
```

### 7-Segment Display Connection (0.56" Red Common Cathode)

**Your display is Common Cathode, so use NPN transistors:**

```
Segment Control (8 pins):
STM32 PA0 → 220Ω → Display pin "a"
STM32 PA1 → 220Ω → Display pin "b"
STM32 PA2 → 220Ω → Display pin "c"
STM32 PA3 → 220Ω → Display pin "d"
STM32 PA4 → 220Ω → Display pin "e"
STM32 PA5 → 220Ω → Display pin "f"
STM32 PA6 → 220Ω → Display pin "g"
STM32 PA7 → 220Ω → Display pin "dp" (decimal point)

Digit Selection (4 digits - Common Cathode needs NPN):
                                    3.3V (STM32 VDD)
                                      ↓
                            220Ω → Segments (when lit)
                                      ↓
                                   Display
                                      ↓
                            Digit pins: D1, D2, D3, D4
                                      ↓
              ┌───────────────────────┼────────┬────────┬────────┐
              │                       │        │        │        │
          Collector         Emitter
              ↓                       ↓
             GND                     GN      Collector  ...     ...      ...
              ↓                       ↓
       ┌──────┴──────┐         ┌─────┴──────┐
       │  2N2222 NPN │         │  2N2222 NPN│  ... (×4 total)
       └──────┬──────┘         └─────┬──────┘
           Base                    Base
              ↓                       ↓
          1kΩ Resistor            1kΩ Resistor
              ↓                       ↓
        STM32 PB0              STM32 PB1  (PB2, PB3 for D3, D4)
              
           Emitter                D

Multiplexing Logic (in code):
1. Set segments for digit 1 on PA0-PA7
2. Turn on PB0 (HIGH) → NPN conducts → D1 lights up
3. Wait 5ms
4. Turn off PB0
5. Set segments for digit 2
6. Turn on PB1 → D2 lights up
7. Repeat for all 4 digits at ~200Hz refresh rate
```

### RTC Circuit - DS1302 Module (Recommended!)

```
DS1302 RTC Module (Pre-assembled board with battery holder)
┌─────────────────────────┐
│  DS1302 RTC Module      │
│  [Has CR2032 Battery]   │
└─────────────────────────┘
    │   │   │   │   │
    │   │   │   │   └─── CE/RST → STM32 PC13 (Chip Enable)
    │   │   │   └─────── DAT ───→ STM32 PC15 (Data I/O)
    │   │   └───────────── CLK ───→ STM32 PC14 (Clock)
    │   └───────────────── GND ───→ Common GND
    └───────────────────── VCC ───→ 3.3V (from AMS1117)

[CR2032 in module holder] ← Keeps time during power loss
                            (lasts 5-10 years)

That's it! Just 5 wires! ✅
```

**Alternative: Manual Crystal Setup** (only if NOT using DS1302):
<details>
<summary>Click to see manual crystal wiring (skip if using DS1302)</summary>

```
PC14 (OSC32_IN)  → 22pF → GND
                 ↓
            32.768kHz Crystal
                 ↓
PC15 (OSC32_OUT) → 22pF → GND

VBAT pin → Schottky Diode ← VDD (3.3V)
         ↓
       CR2032 (+)
       CR2032 (-) → GND
```
</details>

## Power Consumption & Battery Life (Your Configuration)

### Current Consumption Breakdown

| Component | Current Draw | Operating Mode |
|-----------|-------------|----------------|
| STM32F103 @ 72MHz | ~36mA | Full speed, always on |
| STM32F103 @ 8MHz | ~12mA | Power-saving mode |
| 7-Segment Display | ~25mA | Multiplexed (average) |
| AMS1117-3.3 LDO | ~5mA | Quiescent current |
| 5V Buzzer (when active) | ~30mA | Only when alarm sounds |
| **Total (no optimization)** | **~66mA** | Display always on @ 72MHz |
| **Total (optimized)** | **~20mA** | Display on @ 8MHz + sleep |

### Battery Life with DMEGC 2600mAh Battery

**Scenario 1: No Optimization (Always-On @ 72MHz)**
```
2600mAh ÷ 66mA = 39 hours = ~1.6 days
❌ Need to recharge every 1-2 days
```

**Scenario 2: Basic Optimization (8MHz Clock)**
```
2600mAh ÷ 42mA (12mA CPU + 25mA display + 5mA LDO) = 62 hours = ~2.6 days
⚠️ Need to recharge every 2-3 days
```

**Scenario 3: Smart Power Management (Recommended)**
Optimizations applied:
- Run CPU @ 8MHz
- Dim display to 50% brightness (12-15mA average)
- Sleep mode between updates
- Turn off display at night (optional)

```
Average current: ~20mA (daytime) to ~5mA (night mode)
2600mAh ÷ 20mA = 130 hours = ~5.4 days (24/7 display)
2600mAh ÷ 12mA = 217 hours = ~9 days (with night mode 10pm-7am)
✅ Recharge every 5-9 days
```

**Scenario 4: Maximum Battery Life (Display Pulsing)**
- Pulse display on for 0.5s every 2 seconds when idle
- Full brightness when button pressed

```
Average current: ~8mA
2600mAh ÷ 8mA = 325 hours = ~13.5 days
✅ Recharge every 2 weeks
```

### Recommended Configuration for Daily Use

**For a wearable watch, I recommend Scenario 3:**
- ✅ Always-on display during day (7am-10pm)
- ✅ Display off during night (10pm-7am) - saves battery
- ✅ Button press to check time at night
- ✅ **Recharge once per week** (every 5-7 days)
- ✅ ~3 hour charging time with TP4056 @ 1A

### How Often to Recharge?

| Usage Pattern | Battery Life | Recharge Frequency |
|---------------|--------------|-------------------|
| No optimization | 1.6 days | Every 1-2 days ❌ |
| Basic (8MHz) | 2.6 days | Every 2-3 days ⚠️ |
| **Smart (recommended)** | **5-9 days** | **Once per week** ✅ |
| Maximum (pulsing) | 13 days | Every 2 weeks ✅ |

**Practical Answer:** With proper firmware optimization, **charge it once per week** (same as a smartwatch!)

## Features

- Real-time clock with accurate timekeeping
- 4-digit 7-segment display showing hours and minutes
- Battery-powered operation (24/7 operation)
- RTC backup with coin cell battery
- Low-power optimization options
- Uses the STM32F1xx HAL crate

## Prerequisites

1. **Rust toolchain** with target support:
   ```bash
   rustup target add thumbv7m-none-eabi
   ```

2. **Cargo-binutils** (optional, for inspecting binaries):
   ```bash
   cargo install cargo-binutils
   rustup component add llvm-tools-preview
   ```

3. **Flashing tools** (choose one):
   - **probe-rs / cargo-flash** (recommended - Rust-native):
     ```bash
     # Install probe-rs tools
     curl --proto '=https' --tlsv1.2 -LsSf \
       https://github.com/probe-rs/probe-rs/releases/latest/download/probe-rs-tools-installer.sh | sh
     ```
     This installs `cargo-flash`, `cargo-embed`, and `probe-rs` tools.
   - **OpenOCD**:
     ```bash
     # Arch Linux
     sudo pacman -S openocd
     # Ubuntu/Debian
     sudo apt install openocd
     ```
   - **st-flash** from stlink:
     ```bash
     # Arch Linux
     sudo pacman -S stlink
     # Ubuntu/Debian
     sudo apt install stlink-tools
     ```

## Building

Build the project in release mode (optimized for embedded):

```bash
cargo build --release
```

The binary will be located at `target/thumbv7m-none-eabi/release/stm-rs`

## Converting to Binary Format

If you need a raw binary file (for some flashing tools):

```bash
cargo objcopy --release -- -O binary stm-rs.bin
```

## Flashing

### Using cargo-flash (Recommended - Easiest!)

Simply connect your ST-Link debugger and run:

```bash
# Flash using the chip specified in Embed.toml
cargo flash --release

# Or explicitly specify the chip
cargo flash --release --chip STM32F103T6
```

That's it! The configuration is already set up in `Embed.toml`.

**Output example:**
```
Finished `release` profile [optimized + debuginfo] target(s) in 0.05s
Flashing /home/lordofwizard/code/rust/stm-rs/target/thumbv7m-none-eabi/release/stm-rs
  Erasing ✔ 100% [####################]   1.00 KiB @  13.11 KiB/s (took 0s)
Programming ✔ 100% [####################]   1.00 KiB @  12.15 KiB/s (took 0s)
Finished in 0.16s
```

### Using OpenOCD

1. Connect your ST-Link debugger to the STM32 board
2. Flash with OpenOCD:
   ```bash
   openocd -f interface/stlink.cfg -f target/stm32f1x.cfg -c "program target/thumbv7m-none-eabi/release/stm-rs verify reset exit"
   ```

### Using st-flash

```bash
# First convert to binary
cargo objcopy --release -- -O binary stm-rs.bin

# Flash the binary
st-flash write stm-rs.bin 0x8000000
```

## Pin Assignments (Using DS1302 RTC Module)

### 7-Segment Display (12 pins)
- **Segment pins** (PA0-PA7): a, b, c, d, e, f, g, dp
- **Digit select** (PB0-PB3): D1, D2, D3, D4

### DS1302 RTC Module (3 pins)
- **PC13**: DS1302 CE/RST (Chip Enable)
- **PC14**: DS1302 CLK (Serial Clock)
- **PC15**: DS1302 DAT (Data I/O)
- **VCC**: Connect to STM32 3.3V (or 5V if module supports it - check your module!)
- **GND**: Connect to common ground
- **Note**: DS1302 module has its own CR2032 battery backup built-in

### Buzzer (1 pin)
- **PB4**: 5V Active Buzzer (through NPN transistor + resistor)

### Power
- **VDD/VSS**: Multiple pins - connect to 3.3V regulated power from AMS1117
- **VBAT**: Can leave unconnected (DS1302 has its own backup battery)

### Optional (for debugging/status LED)
- **PA8**: Optional status LED (battery indicator, alarm indicator, etc.)

### Optional (for time setting buttons)
- **PB5**: Hour+ button (with pull-down resistor)
- **PB6**: Minute+ button (with pull-down resistor)
- **PB7**: Mode button (with pull-down resistor)

## Recommendations for Your Watch Project

### Battery Choice: 18650 vs AA

**Use 18650 if:**
- ✅ You want the longest battery life (1-2 months)
- ✅ You can add a charging circuit (TP4056 module ~$1)
- ✅ You're comfortable with a slightly larger case
- ✅ You want rechargeable convenience

**Use 2x AA if:**
- ✅ You want the simplest circuit (no voltage regulator needed)
- ✅ You want easy battery replacement (any store sells AAs)
- ✅ You want a slimmer watch profile
- ✅ You're building your first embedded project

**Use 3x AA if:**
- ✅ You want longest runtime with disposable batteries
- ✅ You don't mind adding a simple LDO regulator
- ✅ You want stable voltage throughout battery life

### RTC Clock Source Decision - SOLVED with DS1302! ✅

You mentioned not wanting to use a crystal. **The DS1302 module is perfect for you!**

**Option 1: DS1302 RTC Module** ✅ **RECOMMENDED - Best for your needs!**
```
Pros:
✅ No crystal soldering required!
✅ Pre-assembled module - just plug and play
✅ Includes battery holder + CR2032
✅ Very accurate: ±50ppm = ±4 seconds/day
✅ Battery backup - time survives main battery changes
✅ Calendar functions built-in (date, month, year)
✅ 31 bytes RAM for alarm/settings storage
✅ Beginner-friendly
✅ Only 3 GPIO pins needed
✅ Cost: ₹30-50 (complete solution)

Cons:
❌ Costs ₹20-35 more than bare crystal
❌ Uses 3 GPIO pins (but you have plenty!)
❌ Slightly larger physical size

Real-world result:
Day 1: Set to 10:00:00 AM
Day 2: Shows 10:00:04 AM (4 seconds off)
Week: Off by ~30 seconds
Month: Off by ~2 minutes (acceptable!)
Battery life: 5-10 years on backup CR2032
```

**Option 2: Internal RC Oscillator (HSI)** ❌ **DO NOT USE!**
```
Pros:
✅ No external components
✅ Free

Cons:
❌ Accuracy: ±1% = ±14.4 minutes/day
❌ Drifts 7+ hours per month!
❌ Completely useless as a watch

Real-world result:
Week 1: Already off by 1.5 hours
Month: Completely wrong
Your girlfriend: "This is broken!" 😤
```

**Option 3: STM32 Internal RTC + Crystal** (alternative)
```
Pros:
✅ Accurate: ±50ppm (same as DS1302)
✅ Saves GPIO pins
✅ Cheaper: ~₹12-15

Cons:
❌ Requires soldering crystal + 2 capacitors
❌ More complex setup
❌ Need separate backup battery solution
❌ More difficult for beginners

Good if: You're experienced with electronics
```

**My Strong Recommendation:** 
**Get the DS1302 module for ₹30-50!** It solves all your problems:
- ✅ No crystal soldering (you wanted this!)
- ✅ Battery backup included
- ✅ Pre-tested and ready to use
- ✅ Perfect accuracy for a watch
- ✅ Extra features (calendar, RAM storage)

**For ₹30-50 (~$0.40-0.60 USD), you get a complete, hassle-free RTC solution!**

### Circuit Configuration (Your Final Setup)

```
USB-C → TP4056 → 18650 Battery (2600mAh)
                      ↓
                 B+ (4.2V max)
                      ↓
              AMS1117-3.3 LDO
                      ↓
                 3.3V → STM32
                      ↓
               7-Seg Display
                      
PC14/PC15 ← 32.768kHz Crystal (for RTC)
Multiple GPIO → Display segments & digits
```

**Power Optimization with 8MHz:**
1. Run CPU @ 8MHz instead of 72MHz (saves 60% power)
2. Dim display to 50% brightness
3. Enter sleep mode between seconds
4. Turn off display at night (optional)
5. Expected runtime: **5-9 days** per charge ✅

### Display Selection

For a 4-digit 7-segment display, look for:
- **Common Cathode** (easier to drive with NPN transistors)
- **0.56 inch** or **0.36 inch** digit height (readable, not too large)
- **Red or Blue** LEDs (lower power than white)
- Search: "4 digit 7 segment display 12 pin clock" on AliExpress/Amazon

## Troubleshooting

### Build Errors

If you encounter linker errors, ensure you have the correct target installed:
```bash
rustup target add thumbv7m-none-eabi
```

### Flashing Issues

- Ensure your ST-Link is properly connected
- Check that the board is powered
- Verify the SWDIO, SWCLK, GND, and 3.3V connections

### Display Not Working

- Verify the display type (common cathode vs common anode)
- Check current limiting resistors are installed
- Test each segment individually with multimeter
- Verify transistor connections (NPN for common cathode, PNP for common anode)
- Check that multiplexing code is running fast enough

### RTC Not Keeping Time

- Verify 32.768 kHz crystal is properly connected to PC14/PC15
- Check load capacitors (15-22pF) are installed
- Ensure VBAT has power (measure with multimeter)
- Verify RTC is initialized in code before first use

### Battery Drains Too Fast

- Reduce system clock from 72MHz to 8MHz
- Implement sleep mode between display updates
- Dim the display using PWM
- Check for shorts in the circuit
- Verify LDO regulator is not overheating (indicates short circuit)

## Shopping List Status

### ✅ Already Purchased (from your cart)
- [x] STM32F103C6T6 Minimum System Board (×2) - ₹336
- [x] 0.56" Red 4-digit 7-segment display CC 12pin (×2) - ₹58
- [x] DMEGC INR18650-26E 2600mAh battery - ₹107
- [x] TP4056 charging module (Type-C) - ₹14
- [x] 5V Active Buzzer (for alarm) - ₹11

**Subtotal: ₹526 (~$6.30 USD)**

### ⚠️ CRITICAL - Must Buy Before Building

**Power Regulation (ABSOLUTELY REQUIRED!):**
- [ ] **AMS1117-3.3 voltage regulator module** (~₹20-30) ⚠️ **DON'T SKIP THIS!**
  - Alternative: Buy bare AMS1117-3.3 IC (~₹8-10) + add capacitors yourself
- [ ] **18650 single battery holder** (~₹15-25)
- [ ] **2x 10μF electrolytic capacitors** (~₹5)
- [ ] **3x 100nF (0.1μF) ceramic capacitors** (~₹6)

**For RTC - DS1302 Module (RECOMMENDED!):**
- [ ] **DS1302 RTC Module with battery** (~₹30-50) ✅ **GET THIS!**
  - Includes: DS1302 chip, 32.768kHz crystal, CR2032 battery holder, all on PCB
  - Search: "DS1302 RTC module" on Amazon/Robu
  - Make sure it includes the battery holder (most do)
- [ ] **CR2032 battery** for RTC backup (~₹20) - if not included with module

**Alternative: Manual Crystal Setup** (only if NOT using DS1302):
- [ ] 1x 32.768 kHz crystal oscillator (~₹8-12)
- [ ] 2x 22pF ceramic capacitors (~₹4)
- [ ] CR2032 coin cell + holder for VBAT backup (~₹20)
- ⚠️ More complex, requires soldering skills

**For Display Driver:**
- [ ] **8x 220Ω resistors** (for LED segments) (~₹8)
- [ ] **4x 2N2222 NPN transistors** (digit switching) (~₹12)
- [ ] **4x 1kΩ resistors** (transistor base resistors) (~₹4)

**For Buzzer Control:**
- [ ] **1x 2N2222 NPN transistor** (buzzer driver) (~₹3)
- [ ] **1x 1kΩ resistor** (transistor base) (~₹1)

**For Buttons (Optional but recommended):**
- [ ] **3x tactile push buttons** (Hour+, Min+, Mode) (~₹9)
- [ ] **3x 10kΩ resistors** (pull-down resistors) (~₹3)

**Assembly:**
- [ ] **Breadboard or perfboard** (~₹30-50)
- [ ] **Jumper wires** (~₹30)
- [ ] **Header pins** (if using modules) (~₹10)

**Total Additional Must-Buy: ₹180-250 (~$2.20-3 USD)**

### Tools Needed
- [ ] Soldering iron + solder
- [ ] ST-Link V2 programmer/debugger (~₹150-200)
- [ ] Multimeter (for testing)
- [ ] Wire strippers
- [ ] Optional: 3D printer access for watch case

**Total Additional Must-Buy: ₹180-250 (~$2.20-3 USD)**

**Grand Total Project Cost: ₹706-776 (~$8.50-9.50 USD)** ✅ Very affordable!

**Breakdown:**
- Already purchased: ₹526
- Additional components with DS1302: ₹180-250
- **Total: ₹706-776**

**Cost comparison:**
- With DS1302 module: ₹706-776 (easier, recommended) ✅
- With manual crystal: ₹680-720 (harder, requires soldering skills)

## Step-by-Step Wiring Guide

### Step 1: Power System First (TEST THIS ALONE!)

1. **Connect TP4056 to Battery:**
   - TP4056 B+ → 18650 positive terminal
   - TP4056 B- → 18650 negative terminal
   - **Test:** Plug USB-C, red LED = charging, blue LED = charged

2. **Add AMS1117-3.3 Regulator:**
   - TP4056 OUT+ → 10μF capacitor (+) → AMS1117 VIN
   - AMS1117 VOUT → 10μF capacitor (+) → Will go to STM32 VDD
   - AMS1117 GND → All capacitor (-)  → Common GND
   - **Test with multimeter:** Should read 3.3V at VOUT ✅

3. **Connect to STM32:**
   - AMS1117 VOUT (3.3V) → STM32 VDD pins (there are multiple)
   - AMS1117 GND → STM32 GND pins (there are multiple)
   - Add 100nF cap between VDD and GND near each power pin pair
   - **Test:** STM32 power LED should light up ✅

### Step 2: DS1302 RTC Module (Recommended!)

**Much easier than soldering a crystal!**

1. **DS1302 VCC** → STM32 3.3V (from AMS1117 output)
   - Check your module: Some are 5V only, most work with 3.3V-5V
2. **DS1302 GND** → Common ground
3. **DS1302 CLK** → STM32 **PC14** (serial clock)
4. **DS1302 DAT** → STM32 **PC15** (data I/O)
5. **DS1302 CE/RST** → STM32 **PC13** (chip enable)
6. **Insert CR2032 battery** into DS1302 module battery holder (+ side up usually)
7. **Test:** Module should keep time even when main power is disconnected

**That's it! No soldering needed, just 5 wires!** ✅

**Alternative: Manual Crystal Setup** (only if NOT using DS1302):
<details>
<summary>Click to expand manual crystal wiring (skip if using DS1302)</summary>

1. PC14 (OSC32_IN) → Crystal pin 1
2. PC15 (OSC32_OUT) → Crystal pin 2
3. Crystal pin 1 → 22pF cap → GND
4. Crystal pin 2 → 22pF cap → GND
5. VBAT pin → CR2032 (+)
6. CR2032 (-) → GND
</details>

### Step 3: 7-Segment Display

**Segment Wiring (×8):**
- PA0 → 220Ω → Display "a"
- PA1 → 220Ω → Display "b"
- PA2 → 220Ω → Display "c"
- PA3 → 220Ω → Display "d"
- PA4 → 220Ω → Display "e"
- PA5 → 220Ω → Display "f"
- PA6 → 220Ω → Display "g"
- PA7 → 220Ω → Display "dp"

**Digit Control (×4 with NPN transistors):**
For each digit (D1, D2, D3, D4):
- PB0 → 1kΩ → 2N2222 Base (for D1)
- PB1 → 1kΩ → 2N2222 Base (for D2)
- PB2 → 1kΩ → 2N2222 Base (for D3)
- PB3 → 1kΩ → 2N2222 Base (for D4)
- Each transistor Emitter → GND
- Each transistor Collector → Display common cathode pin (D1/D2/D3/D4)

### Step 4: Test Display

Flash test code that:
1. Lights all segments in sequence
2. Counts 0-9 on each digit
3. Tests multiplexing

### Step 5: Final Assembly

1. Test everything on breadboard
2. Write firmware with all features
3. Optimize power consumption
4. Transfer to perfboard/PCB
5. Add enclosure

## Next Steps Summary

1. ⚠️ **BUY MISSING COMPONENTS** (especially AMS1117-3.3!)
2. **Breadboard Prototype**: Wire up power circuit and TEST with multimeter
3. **Verify 3.3V output** before connecting STM32
4. **Test Display**: Write simple code to light up all segments
5. **Implement RTC**: Get the real-time clock working
6. **Write Watch Firmware**: Implement time display and time-setting
7. **Add Buzzer Alarm**: Use the 5V buzzer for alarm feature
8. **Power Optimization**: Tune firmware for maximum battery life
9. **Design Enclosure**: 3D print or craft a case
10. **Gift to Girlfriend**: Enjoy the appreciation! 🎁

## Code Implementation (TODO)

The current code is just an LED blink example. For the watch project, you'll need to implement:

### Core Features
- [ ] DS1302 RTC driver (3-wire serial protocol)
  - Read/write time (hours, minutes, seconds)
  - Read/write date (day, month, year)
  - Initialize on first boot
- [ ] 7-segment display multiplexing driver
  - Display 4 digits at ~200Hz refresh rate
  - Brightness control via PWM
  - Number-to-segment mapping
- [ ] Time display formatting (HH:MM with blinking colon)
- [ ] Button input handling
  - Hour+ button
  - Minute+ button  
  - Mode button (time/date/alarm)
- [ ] Power management and sleep modes
  - CPU sleep between display updates
  - Run at 8MHz instead of 72MHz
  - Optional night mode (display off)

### Optional Features
- [ ] Alarm functionality with buzzer
- [ ] Date display mode (DD.MM)
- [ ] Stopwatch/timer mode
- [ ] Temperature display (if DS1302 module has sensor)
- [ ] Battery level indicator

### Rust Crates Needed

Add to `Cargo.toml`:
```toml
[dependencies]
cortex-m = "0.7"
cortex-m-rt = "0.7"
embedded-hal = "0.2"
stm32f1xx-hal = { version = "0.10", features = ["stm32f103", "rt"] }
panic-halt = "0.2"
```

For DS1302, you may need to implement the protocol yourself (it's simple) or look for:
- `ds1302` crate (if available)
- Or bit-bang the 3-wire protocol manually (only ~100 lines of code)

### DS1302 Communication Protocol (Simple!)

The DS1302 uses a simple 3-wire serial interface:

**Basic Operation:**
1. **CE/RST** = HIGH (enable chip)
2. Send command byte on **DAT** (clocked by **CLK**)
3. Send/receive data byte(s) on **DAT**
4. **CE/RST** = LOW (disable chip)

**Example Commands:**
- Read seconds: 0x81
- Write seconds: 0x80
- Read hours: 0x85
- Write hours: 0x84
- Read/write burst (all registers): 0xBF/0xBE

**Timing:**
- Clock frequency: Up to 2 MHz (but 500 kHz is safe)
- Easy to bit-bang - no need for hardware SPI!

**Example Rust pseudocode:**
```rust
// Set CE high, clock out command byte, clock in/out data, set CE low
fn ds1302_read(command: u8) -> u8 { /* ... */ }
fn ds1302_write(command: u8, data: u8) { /* ... */ }

// Read current time
let hours = ds1302_read(0x85);   // Read hours register
let minutes = ds1302_read(0x83); // Read minutes register
let seconds = ds1302_read(0x81); // Read seconds register
```

Check `src/main.rs` for the current implementation. We'll need to build on this to add DS1302 support!

## License

This project is open source and available under the MIT License.

