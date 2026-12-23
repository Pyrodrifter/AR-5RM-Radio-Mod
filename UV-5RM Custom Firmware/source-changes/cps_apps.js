/* ---------- Apps & firmware: bootloader flashing, slot map and app picker ---------- */
/* build_cps.py puts this file into the CPS page, and the bundled packages and baseline firmware into it. */
const BUNDLED_APPS = "__APP_CATALOG__";
const BUNDLED_FIRMWARE = "__BASELINE_FIRMWARE__";
/* The same firmware with other UIs, and every UI's screenshots (build_uis.py). */
const BUNDLED_UIS = "__UI_CHOICES__";
const UV21R_SETTINGS = "__UV21R_SETTINGS__";
const APP_HEADER_BYTES = 108, APP_SEGMENT_BYTES = 20, APP_MAX_SEGMENTS = 4;
/* Data an app keeps at the end of its own slot. A same-app update keeps it. */
const APP_DATA_TAIL = { "TEXT": 512, "RADIO WATCH": 512, "SATELLITE RX": 4096, "ARCADE": 4096, "PUZZLES": 4096, "ARCADE 2": 4096,
  "BOARD GAMES": 4096, "BRAIN GAMES": 4096, "MORSE": 4096, "GAMES": 4096, "SSTV": 24576 };
/* An app too big for one slot. Its other half can be in any slot, but both have to be there and from the same build. */
const APP_PARTNER = { "GAMES": "GAMES DATA", "GAMES DATA": "GAMES" };
const withPartners = names => [...new Set(names.flatMap(name => APP_PARTNER[name] ? [name, APP_PARTNER[name]].sort() : [name]))];
/* App folders: one app that holds several, in the order of source-changes/pack_folders.py. */
const APP_HOLDS = { "RX TOOLS": ["SPECTRUM", "BAND SWEEP", "FOX HUNT", "RPT FINDER", "WEATHER", "SIGNAL GRAPH", "ACTIVITY LOG"] };
const APP_ABOUT = {
  "SETTINGS": "Radio, audio, display, keys and system menus",
  "TEXT": "Texts between radios, with delivery check and CPS drafts",
  "CHAN MGR": "Edit, move and sort channels on the radio",
  "SEARCH/QT SCAN": "Find a signal's frequency or a channel's tone",
  "SPECTRUM": "Live band spectrum",
  "BAND SWEEP": "Sweep a whole band for activity",
  "FOX HUNT": "Signal meter for finding a transmitter",
  "RPT FINDER": "Work out a repeater's input and tone",
  "FM": "Broadcast FM with presets and auto-scan",
  "RADIO WATCH": "Scan named channel lists made in the CPS",
  "SATELLITE RX": "Doppler-tracked FM satellite downlinks",
  "ARCADE": "Snake II, Space Impact and Rapid Roll",
  "PUZZLES": "Blocks, Minesweeper and 2048",
  "ARCADE 2": "Breakout, Invaders and Road Hopper",
  "BOARD GAMES": "Four in a Row, Reversi and Checkers against the radio",
  "BRAIN GAMES": "Solitaire, Sudoku and Code Breaker",
  "GAMES": "All 15 games in one app. Takes two slots, this one and GAMES DATA",
  "GAMES DATA": "The other half of GAMES. Open GAMES to play",
  "RX TOOLS": "Nine apps in one slot: Spectrum, Band Sweep, Fox Hunt, Rpt Finder, Weather, Signal Graph, Activity Log, Scanner and Noise Check",
  "FIELD KIT": "Ten apps in one slot: Grid, Sun and Moon, Light, Radio Talk, Ham Quiz, Resistor, Counter, Dice, Units and Coax",
  "FUN BOX": "Ten games and toys in one slot: Echo, Reaction, Tic Tac Toe, Chess, Maze, Life, Secret Word, Lander, Blackjack and Show",
  "RADIO LAB": "Ten apps in one slot: Touch Tones, Sound Scope, Signal Shape, Clear Channel, Key Fob, Tone Codes, Call Signs, Horizon, QR Code and Calculator",
  "GAME ROOM": "Ten games in one slot: Pong, Cactus Run, Flap, Rocks, Battleship, Fifteen, Box Push, Light Trails, Dungeon and Caverns",
  "TRAIL KIT": "Ten apps in one slot: Check In, Pace Count, Cross Fix, Storm, Search Plan, Feels Like, Air Signals, Sea Flags, CPR Pace and Big Sign",
  "GAME VAULT": "Ten games in one slot: Muncher, Sky Shield, Mini Golf, Cannons, Night Drive, Five Dice, Gems, Video Poker, Switches and Stacker",
  "TOOLBOX": "Timers, antenna and power calculator, band guide",
  "ACTIVITY LOG": "When a channel was busy, for how long and how strong",
  "MORSE": "Silent keying practice, and a fox-hunt beacon (transmits)",
  "WEATHER": "Finds and plays the strongest NOAA weather channel",
  "SIGNAL GRAPH": "Signal strength over time, with A/B antenna comparison",
  "SSTV": "Sends a picture from the CPS over the air (transmits)",
  "APRS RX": "Show APRS packets on 144.390 MHz (experimental)",
  "SCRAMBLE LAB": "Bench test for the voice scrambler",
  "TX LAB": "Bench test for transmit audio (transmits)",
  "SEARCH": "Signal search on its own",
  "SCANQT": "Tone scan on its own",
};
const STANDARD_APPS = ["SETTINGS", "TEXT", "CHAN MGR", "SEARCH/QT SCAN", "SPECTRUM", "BAND SWEEP", "FOX HUNT", "RPT FINDER", "FM"];
/* The app that is always installed. Its slot can be kept or updated, never emptied or given to another app. */
const PERMANENT_APP = "SETTINGS";
const SLOT_BACKUP_MAGIC = "SLOTBAK1";

const BOOT_HEADER = 0xAA, BOOT_FOOTER = 0xEF, BOOT_ACK = 0x06, BOOT_CHUNK = 1024;
const BOOT_HANDSHAKE = 0x01, BOOT_UPDATE = 0x03, BOOT_PACKAGES = 0x04, BOOT_END = 0x45;
const BOOT_APP_START = 0x08001000, BOOT_FLASH_END = 0x08010000;
const BOOT_ERRORS = {
  0xE1: "The bootloader reported a handshake, command or frame error.",
  0xE2: "The bootloader reported a sequence or length mismatch.",
  0xE3: "The bootloader couldn't write its flash.",
  0xE5: "The bootloader didn't recognise a command.",
};

let slotState = null;          // what the radio held at the last read: [{ name, size, hash, empty, unknown }]
let slotPlan = Array(SLOT_COUNT).fill("keep");   // "keep" | "empty" | "app:NAME" | "backup"
let slotBackups = {};          // slot -> 32 KB image loaded from a backup file
let firmwareChoice = null;     // { label, bytes, sha, region }
let stagedApps = [];           // downloaded apps waiting for a slot read to know where they go

const fromBase64 = text => Uint8Array.from(atob(text), ch => ch.charCodeAt(0));
const kb = bytes => (bytes / 1024).toFixed(bytes && bytes < 10240 ? 1 : 0) + " KB";

/* An overlay package: its name, build hash and how far its segments reach. */
function parsePackage(bytes) {
  if (bytes.length < APP_HEADER_BYTES || String.fromCharCode(...bytes.subarray(0, 4)) !== "OVL1") return null;
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const segments = bytes[8];
  const name = String.fromCharCode(...bytes.subarray(12, 28)).split("\0", 1)[0];
  if (!name || segments < 1 || segments > APP_MAX_SEGMENTS) return null;
  let end = APP_HEADER_BYTES;
  for (let i = 0; i < segments; i++) {
    const at = 28 + i * APP_SEGMENT_BYTES;
    const offset = view.getUint32(at, true), length = view.getUint32(at + 4, true);
    if (offset < APP_HEADER_BYTES || !length || offset + length > SLOT_BYTES) return null;
    end = Math.max(end, offset + length);
  }
  return { name, hash: view.getUint32(4, true), segments, size: end };
}

/* The packages in this build. They are all made for the AR-5RM. */
let bundledCache = null;
function bundledApps() {
  if (bundledCache) return bundledCache;
  const list = [];
  for (const b64 of BUNDLED_APPS.startsWith("__") ? [] : JSON.parse(BUNDLED_APPS)) {
    const bytes = fromBase64(b64);
    const info = parsePackage(bytes);
    if (!info || info.size !== bytes.length || list.some(a => a.name === info.name)) continue;
    const tail = APP_DATA_TAIL[info.name] || 0;
    if (bytes.length > SLOT_BYTES - tail) continue;
    list.push({ ...info, bytes, tail, about: APP_ABOUT[info.name] || "" });
  }
  return (bundledCache = list);
}
/* What the slot menus offer on this radio: the bundled packages on an AR-5RM, and files opened for it. */
const catalogs = {};
const appCatalog = () => catalogs[radioId()] ??= has("bundled") ? [...bundledApps()] : radioId() === "uv21r" ? uv21rApps() : [];
/* Only SETTINGS, which has to be there. The UV-21R's other apps come from its own project. */
function uv21rApps() {
  if (UV21R_SETTINGS.startsWith("__")) return [];
  const bytes = fromBase64(UV21R_SETTINGS), info = parsePackage(bytes);
  return info?.name === PERMANENT_APP && info.size === bytes.length ? [{ ...info, bytes, tail: 0, about: APP_ABOUT[info.name] }] : [];
}
const catalogApp = name => appCatalog().find(a => a.name === name);

/* Adds a downloaded package to the ones the slot menus offer, in place of the bundled one of that name. */
function addToCatalog(bytes, source) {
  const info = parsePackage(bytes), tail = info ? APP_DATA_TAIL[info.name] || 0 : 0;
  if (!info || info.size !== bytes.length) return null;
  if (bytes.length > SLOT_BYTES - tail) throw new Error(`${info.name} doesn't fit in an app slot.`);
  const app = { ...info, bytes, tail, source, about: APP_ABOUT[info.name] || "" };
  const list = appCatalog(), at = list.findIndex(a => a.name === app.name);
  if (at < 0) list.push(app); else list[at] = app;
  return app;
}

/* An app from a file. The package says which firmware it was built against, but not for which radio. */
function addAppFile(bytes, filename) {
  const info = parsePackage(bytes);
  if (!info || info.size !== bytes.length) throw new Error(`${filename} isn't an app package.`);
  if (!has("bundled") && bundledApps().some(app => sameBytes(app.bytes, bytes))) {
    throw new Error(`${filename} is made for the AR-5RM. Use the ${info.name} from the ${profile().name}'s own project.`);
  }
  if (radioId() !== "uv21r" && uv21rApps().some(app => sameBytes(app.bytes, bytes))) {
    throw new Error(`${filename} is made for the UV-21R. Use the ${info.name} made for the ${profile().name}.`);
  }
  const app = addToCatalog(bytes, filename);
  return { app, warning: app.hash === profile().abi ? "" : `${app.name} was built for different firmware, so this radio may not open it.` };
}

/* What a slot will hold after the plan: name, code bytes, data bytes. */
function plannedSlot(slot, plan = slotPlan, state = slotState) {
  const choice = plan[slot];
  if (choice === "empty") return { name: "", code: 0, data: 0 };
  if (choice === "backup") {
    const info = parsePackage(slotBackups[slot]);
    return info ? { name: info.name, code: info.size, data: APP_DATA_TAIL[info.name] || 0 } : { name: "", code: 0, data: 0, unknown: true };
  }
  if (choice.startsWith("app:")) {
    const app = catalogApp(choice.slice(4));
    return { name: app.name, code: app.size, data: app.tail };
  }
  const now = state && state[slot];
  if (!now) return { name: "", code: 0, data: 0, unread: true };
  if (now.unknown) return { name: "", code: 0, data: 0, unknown: true };
  return { name: now.name, code: now.size, data: now.name ? APP_DATA_TAIL[now.name] || 0 : 0 };
}

const permanentSlot = (state = slotState) => state ? state.findIndex(now => now.name === PERMANENT_APP) : -1;

/* The plan with the permanent app put right: left in the slot it has, or added to the first free one. */
function lockSettings(plan, state = slotState) {
  if (!state) return plan;
  const next = [...plan], home = permanentSlot(state);
  const planned = slot => plannedSlot(slot, next, state).name;
  if (home >= 0) {
    return next.map((choice, slot) => (planned(slot) === PERMANENT_APP) === (slot === home) ? choice : "keep");
  }
  if (!catalogApp(PERMANENT_APP) || next.some((_, slot) => planned(slot) === PERMANENT_APP)) return next;
  const free = next.findIndex((choice, slot) => choice === "empty" || (choice === "keep" && state[slot].empty));
  if (free >= 0) next[free] = `app:${PERMANENT_APP}`;
  return next;
}

/* The plan after a choice in one slot's menu. An app with a second half brings it along to its own slot or a free
   one, and takes it away again when it leaves. */
function chooseApp(plan, slot, choice, state = slotState) {
  const next = [...plan];
  const planned = i => plannedSlot(i, next, state).name;
  const slotOf = name => next.findIndex((_, i) => planned(i) === name);
  const before = planned(slot);
  next[slot] = choice;
  const lost = APP_PARTNER[before], other = APP_PARTNER[planned(slot)];
  if (lost && planned(slot) !== before && planned(slot) !== lost && slotOf(before) < 0) {
    const at = slotOf(lost);
    if (at >= 0) next[at] = state && state[at].name === lost ? "empty" : "keep";
  }
  if (other && choice === "keep") {
    const home = state ? state.findIndex(now => now.name === other) : -1;
    if (home >= 0) next[home] = "keep";
  } else if (other && choice.startsWith("app:") && catalogApp(other)) {
    let at = slotOf(other);
    if (at < 0 && state) at = next.findIndex((c, i) => i !== slot && (c === "empty" || (c === "keep" && state[i].empty)));
    if (at >= 0) next[at] = `app:${other}`;
  }
  return next;
}

/* What the menu for one slot offers. */
function slotOffers(slot) {
  const home = permanentSlot(), locked = slot === home;
  return { locked, empty: !locked, apps: appCatalog().filter(app => home < 0 || (app.name === PERMANENT_APP) === locked) };
}

/* Problems that stop a write, and notes that don't. */
function checkSlotPlan(plan = slotPlan, state = slotState) {
  const errors = [], notes = [];
  const seen = new Map();
  for (let slot = 0; slot < slotCount(); slot++) {
    const p = plannedSlot(slot, plan, state);
    if (!p.name) continue;
    if (seen.has(p.name)) errors.push(`${p.name} would be in slots ${seen.get(p.name) + 1} and ${slot + 1}. Keep one.`);
    else seen.set(p.name, slot);
  }
  for (const [name, other] of Object.entries(APP_PARTNER)) {
    const slot = seen.get(name), at = seen.get(other);
    if (slot === undefined) continue;
    if (at === undefined) {
      // A radio that already has only half can still have its other slots changed.
      const already = state && plan[slot] === "keep" && !state.some(now => now.name === other);
      (already ? notes : errors).push(`${name} also needs a slot for ${other}. Choose one for it, or take ${name} out.`);
    } else if (plan[slot].startsWith("app:") && !plan[at].startsWith("app:")) {
      errors.push(`${name} and ${other} have to be updated together. Choose ${other} in slot ${at + 1} too.`);
    }
  }
  const list = words => new Intl.ListFormat("en-GB", { type: "conjunction" }).format(words);
  for (const [folder, holds] of Object.entries(APP_HOLDS)) {
    const twice = holds.filter(name => seen.has(name)).sort((a, b) => seen.get(a) - seen.get(b));
    if (!seen.has(folder) || !twice.length) continue;
    const slots = list(twice.map(name => String(seen.get(name) + 1)));
    notes.push(`${folder} already has ${list(twice)}, so ${twice.length > 1 ? `slots ${slots} could hold other apps` : `slot ${slots} could hold another app`}.`);
  }
  const { abi } = profile();
  if (state) {
    for (let slot = 0; slot < slotCount(); slot++) {
      const now = state[slot];
      if (plan[slot] === "keep" && now && now.name && now.hash !== abi) {
        notes.push(`${now.name} in slot ${slot + 1} was built for different firmware, so ${has("bundled") ? "the baseline firmware won't open it. Reinstall it from the list" : "this radio may not open it. Install the one from its firmware's project"}.`);
      }
    }
  }
  const home = permanentSlot(state);
  if (home >= 0 && plannedSlot(home, plan, state).name !== PERMANENT_APP) {
    errors.unshift(`${PERMANENT_APP} is permanent, so slot ${home + 1} can't hold anything else. Set it back to Keep.`);
  } else if (state && !seen.has(PERMANENT_APP)) {
    if (catalogApp(PERMANENT_APP)) errors.push(`${PERMANENT_APP} is permanent and this radio doesn't have it. Choose a slot for it.`);
    else notes.push(`Without ${PERMANENT_APP}, radio settings can only be changed from the CPS.`);
  }
  return { errors, notes };
}

/* The bytes a changed slot should hold, from the full current slot image. */
function nextSlotImage(slot, current, plan = slotPlan) {
  const choice = plan[slot];
  if (choice === "keep") return null;
  if (choice === "empty") return new Uint8Array(SLOT_BYTES).fill(255);
  if (choice === "backup") return slotBackups[slot].slice();
  const app = catalogApp(choice.slice(4));
  const next = new Uint8Array(SLOT_BYTES).fill(255);
  next.set(app.bytes);
  const before = parsePackage(current);
  if (app.tail && before && before.name === app.name && before.size <= SLOT_BYTES - app.tail) {
    next.set(current.subarray(SLOT_BYTES - app.tail), SLOT_BYTES - app.tail);
  }
  return next;
}

async function readSlotState(link, onProgress) {
  const state = [];
  for (let slot = 0; slot < slotCount(); slot++) {
    const head = await readFlash(link, slotAddress(slot), 2 * FLASH_BLOCK);
    const info = parsePackage(head);
    const empty = head.every(b => b === 255);
    state.push(info ? { ...info, empty: false, unknown: false } : { name: "", size: 0, hash: 0, empty, unknown: !empty });
    if (onProgress) onProgress((slot + 1) / slotCount());
  }
  return state;
}

function packSlotBackup(images) {
  const slots = Object.keys(images).map(Number).sort((a, b) => a - b);
  const out = new Uint8Array(9 + slots.length * (1 + SLOT_BYTES));
  out.set(new TextEncoder().encode(SLOT_BACKUP_MAGIC));
  out[8] = slots.length;
  slots.forEach((slot, i) => {
    const at = 9 + i * (1 + SLOT_BYTES);
    out[at] = slot;
    out.set(images[slot], at + 1);
  });
  return out;
}

function unpackSlotBackup(bytes) {
  if (String.fromCharCode(...bytes.subarray(0, 8)) !== SLOT_BACKUP_MAGIC || bytes.length !== 9 + bytes[8] * (1 + SLOT_BYTES)) {
    throw new Error("That file isn't an app slot backup from this CPS.");
  }
  const images = {};
  for (let i = 0; i < bytes[8]; i++) {
    const at = 9 + i * (1 + SLOT_BYTES), slot = bytes[at];
    if (slot >= slotCount()) throw new Error("The backup names a slot this radio doesn't have.");
    images[slot] = bytes.slice(at + 1, at + 1 + SLOT_BYTES);
  }
  return images;
}

/* Erase, write the body, then the header last so a cut-off write never launches; read back. */
async function writeSlotImage(link, slot, next, status) {
  await link.send(APP_ERASE, slot, undefined, 20000);
  for (let at = APP_BLOCK; at < SLOT_BYTES; at += APP_BLOCK) {
    const block = next.subarray(at, at + APP_BLOCK);
    if (block.some(byte => byte !== 255)) await link.send(APP_WRITE, at, block);
  }
  const head = next.subarray(0, APP_BLOCK);
  if (head.some(byte => byte !== 255)) await link.send(APP_WRITE, 0, head);
  status(`Checking slot ${slot + 1}…`);
  if (!sameBytes(next, await readFlash(link, slotAddress(slot), SLOT_BYTES))) {
    throw new Error(`Slot ${slot + 1} didn't read back as written.`);
  }
}

/* Reads the slots again, backs up every slot it will change into one file, then writes them. */
async function applySlotPlan(link, status, onProgress = () => {}) {
  status("Reading the app slots…");
  const state = await readSlotState(link);
  const { errors } = checkSlotPlan(slotPlan, state);
  if (errors.length) throw new Error(errors[0]);
  const current = {}, next = {};
  const touched = [];
  for (let slot = 0; slot < slotCount(); slot++) {
    if (slotPlan[slot] === "keep") continue;
    if (slotPlan[slot] === "empty" && state[slot].empty) continue;
    status(`Reading slot ${slot + 1} for the backup…`);
    current[slot] = await readFlash(link, slotAddress(slot), SLOT_BYTES);
    next[slot] = nextSlotImage(slot, current[slot]);
    if (!sameBytes(current[slot], next[slot])) touched.push(slot);
  }
  if (!touched.length) return { state, written: [] };
  const backup = {};
  for (const slot of touched) backup[slot] = current[slot];
  const name = `app-slots-backup-${stamp()}.bin`;
  if (await saveFile(name, packSlotBackup(backup), "application/octet-stream") === false) {
    throw new Error("The backup wasn't saved, so nothing was written.");
  }
  for (const [i, slot] of touched.entries()) {
    const label = plannedSlot(slot, slotPlan, state).name || "empty";
    status(`Writing slot ${slot + 1} (${label}). Leave the cable connected.`);
    try {
      await writeSlotImage(link, slot, next[slot], status);
    } catch (error) {
      throw new Error(`${describeError(error)} The slots as they were are in ${name}; use Restore backup to put them back.`);
    }
    onProgress((i + 1) / touched.length);
  }
  return { state: await readSlotState(link), written: touched, backup: name };
}

/* ---------- firmware over the KDH bootloader (same protocol as flash_bf.py) ---------- */
function parseBf(bytes) {
  if (bytes.length < 24) throw new Error("That file is too short to be firmware.");
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const count = bytes[0], length = view.getUint32(1), auxiliary = view.getUint32(5);
  if (count !== 1 || auxiliary !== 0 || bytes.length !== 16 + length || length > BOOT_FLASH_END - BOOT_APP_START) {
    throw new Error("That .BF isn't a single application image for this bootloader.");
  }
  const stack = view.getUint32(16, true), reset = view.getUint32(20, true);
  if (!(stack > 0x20000000 && stack <= 0x20004000 && stack % 4 === 0)) throw new Error("That firmware's stack pointer is outside the radio's RAM.");
  if (!(reset & 1) || (reset & ~1) >>> 0 < BOOT_APP_START || (reset & ~1) >>> 0 >= BOOT_APP_START + length) {
    throw new Error("That firmware's start address is outside the image.");
  }
  return bytes.subarray(16);
}

async function sha256Hex(bytes) {
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return [...new Uint8Array(digest)].map(b => b.toString(16).padStart(2, "0")).join("");
}

function bootFrame(cmd, args, data = new Uint8Array(0)) {
  const body = new Uint8Array(4 + data.length);
  body[0] = cmd; body[1] = args; body[2] = data.length >> 8; body[3] = data.length & 255;
  body.set(data, 4);
  const crc = crc16(body);
  const frame = new Uint8Array(body.length + 4);
  frame[0] = BOOT_HEADER; frame.set(body, 1);
  frame[frame.length - 3] = crc >> 8; frame[frame.length - 2] = crc & 255; frame[frame.length - 1] = BOOT_FOOTER;
  return frame;
}

class BootLink extends Link {
  /* Replies carry no data; the bootloader also echoes what it was sent, which is skipped. */
  async bootReply(cmd, request, deadline) {
    while (true) {
      const h = await this.take(1, deadline);
      if (!h) return false;
      if (h[0] !== BOOT_HEADER) continue;
      const head = await this.take(4, deadline);
      if (!head) return false;
      const length = head[2] << 8 | head[3];
      if (length > BOOT_CHUNK) continue;
      const rest = await this.take(length + 3, deadline);
      if (!rest) return false;
      if (length || rest[2] !== BOOT_FOOTER) continue;
      const packet = [BOOT_HEADER, ...head, ...rest];
      if (packet.length === request.length && packet.every((b, i) => b === request[i])) continue;
      if ((rest[0] << 8 | rest[1]) !== crc16(head)) continue;
      const [replyCmd, status] = head;
      if (replyCmd === cmd) {
        if (status === BOOT_ACK) return true;
        throw new Error(BOOT_ERRORS[status] || `The bootloader answered with status ${status}.`);
      }
      if (BOOT_ERRORS[replyCmd]) throw new Error(BOOT_ERRORS[replyCmd]);
    }
  }

  async bootSend(cmd, args = 0, data = undefined, retries = 1) {
    const frame = bootFrame(cmd, args, data);
    for (let i = 0; i < retries; i++) {
      this.buf.length = 0;
      await this.writer.write(frame);
      if (await this.bootReply(cmd, frame, performance.now() + 2000)) return;
    }
    throw new Error(cmd === BOOT_HANDSHAKE
      ? "The bootloader didn't answer. Turn the radio off, hold both small side buttons, turn it on, and keep the screen black."
      : `The bootloader stopped answering (command ${cmd}).`);
  }
}

async function flashFirmware(serialPort, region, onProgress = () => {}) {
  const link = new BootLink(serialPort);
  await link.open();
  try {
    await link.bootSend(BOOT_HANDSHAKE, 0, new TextEncoder().encode("BOOTLOADER"), 5);
    const packages = Math.ceil(region.length / BOOT_CHUNK);
    await link.bootSend(BOOT_PACKAGES, 0, Uint8Array.of(packages));
    for (let seq = 0; seq < packages; seq++) {
      const chunk = new Uint8Array(BOOT_CHUNK);
      chunk.set(region.subarray(seq * BOOT_CHUNK, (seq + 1) * BOOT_CHUNK));
      // A lost reply may mean this page was written already: stop, and start over from page 0.
      await link.bootSend(BOOT_UPDATE, seq, chunk);
      onProgress((seq + 1) / packages);
    }
    await link.bootSend(BOOT_END);
    return packages;
  } finally {
    await link.close();
  }
}

/* ---------- Apps & firmware page ---------- */
function appsStatus(message, kind) { say("appsStatus", message, kind); }

function renderSlots() {
  const map = $("slotMap");
  if (!map.replaceChildren || !document.createElement || !globalThis.Option) return;   // test harness stand-in
  const focused = map.contains(document.activeElement) ? document.activeElement.id : "";
  const make = (tag, props = {}, ...children) => { const e = Object.assign(document.createElement(tag), props); e.append(...children); return e; };
  const { errors, notes } = checkSlotPlan();
  const names = Array.from({ length: slotCount() }, (_, slot) => plannedSlot(slot).name);
  const rows = [], tiles = [];
  let code = 0, data = 0, used = 0;
  for (let slot = 0; slot < slotCount(); slot++) {
    const now = slotState && slotState[slot];
    const p = plannedSlot(slot);
    code += p.code; data += p.data; if (p.name) used++;
    const changed = slotPlan[slot] !== "keep";
    const title = p.unread ? "Not read yet" : p.unknown ? "Unknown data" : p.name || "Empty";
    const free = SLOT_BYTES - p.code - p.data;
    let detail = p.unread ? "" : p.unknown ? "Not an app. Choose Empty to clear it."
      : p.name ? `${kb(p.code)} code${p.data ? `, ${kb(p.data)} saved data` : ""}, ${kb(free)} free` : "32 KB free";
    if (changed && now) detail += p.name && p.name === now.name ? ". Updates the one there now." : `. Holds ${now.unknown ? "unknown data" : now.name || "nothing"} now.`;

    const update = slotPlan[slot].startsWith("app:") ? catalogApp(slotPlan[slot].slice(4)) : null;
    const offers = slotOffers(slot);
    if (offers.locked) detail += ". Permanent, so it can be updated but not removed.";
    if (update?.source) detail += ` From ${update.source}.`;

    const select = make("select", { id: "slotPick" + slot });
    select.setAttribute("aria-label", `Slot ${slot + 1}`);
    select.append(new Option(now ? `Keep ${now.unknown ? "unknown data" : now.name || "it empty"}` : "Keep what's there", "keep"));
    if (offers.empty) select.append(new Option("Empty", "empty"));
    if (slotBackups[slot]) {
      const info = parsePackage(slotBackups[slot]);
      select.append(new Option(`From backup: ${info ? info.name : "raw data"}`, "backup"));
    }
    const group = make("optgroup", { label: offers.apps.length ? (offers.locked ? "Update" : "Install") : "Open app files to install them" });
    for (const app of offers.apps) group.append(Object.assign(new Option(`${app.name}, ${kb(app.size)}`, `app:${app.name}`), { title: app.about }));
    select.append(group);
    select.value = slotPlan[slot];
    select.disabled = busy;
    select.addEventListener("change", () => { slotPlan = chooseApp(slotPlan, slot, select.value); renderSlots(); renderPending(); });
    const about = p.name && APP_ABOUT[p.name] ? `${APP_ABOUT[p.name]}. ` : "";
    rows.push(make("div", { className: "slot-row" + (changed ? " changed" : "") },
      make("span", { className: "slot-num", textContent: slot + 1 }),
      make("div", { className: "slot-label" }, make("strong", { textContent: title }), make("small", { textContent: about + detail })), select));

    const codeBar = make("i", { className: "code" }), dataBar = make("i", { className: "data" });
    codeBar.style.width = `${(p.code / SLOT_BYTES) * 100}%`;
    dataBar.style.width = `${(p.data / SLOT_BYTES) * 100}%`;
    const twice = p.name && names.indexOf(p.name) !== names.lastIndexOf(p.name);
    const tile = make("button", { type: "button", className: (changed ? "changed" : "") + (twice ? " bad" : ""), title: `Slot ${slot + 1}: ${title}` },
      codeBar, dataBar, make("b", { textContent: p.unread ? slot + 1 : p.name || (p.unknown ? "Unknown" : "Empty") }),
      make("span", { textContent: p.unread ? "" : p.unknown ? "" : `${kb(free)} free` }));
    tile.setAttribute("aria-label", `Slot ${slot + 1}: ${title}. ${detail}`);
    tile.addEventListener("click", () => $("slotPick" + slot).focus());
    tiles.push(tile);
  }
  map.replaceChildren(...rows);
  $("flashMap").replaceChildren(...tiles);
  if (focused) $(focused)?.focus();
  const total = slotCount() * SLOT_BYTES, planned = slotPlan.some(choice => choice !== "keep");
  $("slotSummary").textContent = !slotState && !planned ? "Read the slots to see what's on the radio, then choose what each one should hold."
    : `${planned ? "After writing: " : ""}${used} of ${slotCount()} slots used, ${kb(total - code - data)} of ${kb(total)} free.${slotState ? "" : " Slots that haven't been read aren't counted."}`;
  $("slotNotes").textContent = [...errors, ...(slotState || planned ? notes : [])].join(" ");
  $("slotNotes").classList.toggle("error", errors.length > 0);
  refreshAppsControls();
}

function refreshAppsControls() {
  const serial = "serial" in navigator;
  const changes = slotPlan.some(choice => choice !== "keep");
  const { errors } = checkSlotPlan();
  $("slotsRead").disabled = busy || !serial;
  $("slotsWrite").disabled = busy || !serial || !changes || errors.length > 0;
  $("fwFlash").disabled = busy || !serial || !firmwareChoice || !$("fwReady").checked;
  renderFirmwareList();
  renderUiChoices();
  for (const id of ["slotsAdd", "slotsNone", "slotsStandard", "slotsReset", "slotsRestore", "fwPick", "fwReady"]) $(id).disabled = busy;
}

function firmwareFacts(facts) {
  const list = $("fwInfo");
  if (!list.replaceChildren || !document.createElement || !globalThis.Option) return;   // test harness stand-in
  list.replaceChildren(...Object.entries(facts).flatMap(([name, value]) => [
    Object.assign(document.createElement("dt"), { textContent: name }),
    Object.assign(document.createElement("dd"), { textContent: value, className: name === "SHA-256" ? "mono" : "" })]));
}

async function chooseFirmware(bytes, label) {
  const region = parseBf(bytes);
  const sha = await sha256Hex(bytes);
  const [madeFor, name] = KNOWN_FIRMWARE[sha] ?? [];
  if (madeFor && !fitsRadio(madeFor)) {
    throw new Error(`${label} is ${name}, made for the ${RADIOS[madeFor].name}. The CPS is set to ${profile().name}. The wrong firmware can stop a radio from working, so it wasn't kept.`);
  }
  firmwareChoice = { label, bytes, sha, region, madeFor };
  $("fwReady").checked = false;          // the check is for this file, not the one before it
  renderFirmwareList();
  firmwareFacts({ "Ready to flash": label, ...(name ? { Recognized: `${name[0].toUpperCase()}${name.slice(1)}` } : {}), Size: `${bytes.length.toLocaleString()} bytes in ${Math.ceil(region.length / BOOT_CHUNK)} packets`, "SHA-256": sha });
  refreshAppsControls();
}

function bundledBaseline() {
  if (BUNDLED_FIRMWARE.startsWith("__")) return null;
  const { name, sha256 } = JSON.parse(BUNDLED_FIRMWARE);
  return { name, sha256 };
}

async function loadBundledFirmware() {
  if (BUNDLED_FIRMWARE.startsWith("__")) {
    firmwareFacts({ Firmware: "None in this build. Choose a .BF file." });
    return;
  }
  const bundled = JSON.parse(BUNDLED_FIRMWARE);
  const bytes = fromBase64(bundled.b64);
  if (await sha256Hex(bytes) !== bundled.sha256) throw new Error("The bundled firmware is damaged. Choose a .BF file.");
  if (!has("bundled")) return;           // another radio was chosen meanwhile
  await chooseFirmware(bytes, bundled.name);
}

/* ---------- choosing a UI ---------- */
const UI_PAGES = { home: "Home screen", dual: "Home screen with dual watch", menu: "Menu" };
const uiChoices = () => BUNDLED_UIS.startsWith("__") ? [] : JSON.parse(BUNDLED_UIS);
let uiColors = "";                // the key of the theme the UIs are shown in, or "" for each one's own

/* A screenshot in a theme's colors. Its pixels are runs of [length, index]: a theme color, a mix of two
   (the same ones as MIXES in build_uis.py), or a fixed color of the startup picture, which light themes hide. */
function uiPixels(shots, page, record) {
  const theme = THEME_KEYS.map((_, i) => record[i * 2] | record[i * 2 + 1] << 8);
  const mix = (a, b) => {
    const [x, y] = [a, b].map(key => theme[THEME_KEYS.indexOf(key)]);
    return (x >> 11) + (y >> 11) >> 1 << 11 | (x >> 5 & 63) + (y >> 5 & 63) >> 1 << 5 | (x & 31) + (y & 31) >> 1;
  };
  const look = [...theme, mix("text", "dim"), mix("card", "card_hi"), mix("dim", "accent")];
  look.push(...shots.fixed.map(color => theme[0] >> 15 ? theme[0] : color));
  const runs = fromBase64(shots.pages[page]), pixels = new Uint16Array(ART_WIDTH * ART_HEIGHT);
  for (let i = 0, at = 0; i < runs.length; at += runs[i], i += 2) pixels.fill(look[runs[i + 1]], at, at + runs[i]);
  return pixels;
}
function drawUi(canvas, shots, page, record) {
  const ctx = canvas.getContext("2d"), image = ctx.createImageData(ART_WIDTH, ART_HEIGHT);
  uiPixels(shots, page, record).forEach((word, i) => {
    image.data.set([Math.round((word >> 11) * 255 / 31), Math.round((word >> 5 & 63) * 255 / 63), Math.round((word & 31) * 255 / 31), 255], i * 4);
  });
  ctx.putImageData(image, 0, 0);
}
const uiTheme = ui => themeRecords().find(record => themeKey(record) === uiColors)
  ?? themeRecord(THEME_LIBRARY.find(theme => theme.name === ui.theme));

/* Only chooses the file. It is flashed with the button below, like any other firmware. */
async function chooseUi(id) {
  if (!has("uiChoices")) throw new Error(`These UIs are for the AR-5RM, and the CPS is set to ${profile().name}.`);
  const ui = uiChoices().find(choice => choice.id === id);
  const bytes = fromBase64(ui.b64);
  if (await sha256Hex(bytes) !== ui.sha256) throw new Error(`The ${ui.name} UI in this CPS is damaged, so it wasn't chosen.`);
  await chooseFirmware(bytes, `${ui.name} UI`);
  appsStatus(`${ui.name} UI chosen. Follow the flashing steps below. Your channels, settings and apps stay as they are.`, "ok");
}
/* Puts a UI's colors in the first of the radio's four theme places and makes it the one in use. */
function useUiColors(ui) {
  if (appearance && !appearance.themes) throw new Error("The firmware on this radio can't load colors. Flash the UI first, then read Appearance and pick the colors.");
  const record = uiTheme(ui);
  chooseTheme(0, themeKey(record));
  $("radioTheme").value = "0";
  renderAppearance();
  appsStatus(`${themeLabel(record)} is ready for theme place 1. Flash the UI first, then open Appearance and choose Write appearance.`, "ok");
}
function renderUiChoices() {
  const list = $("uiList"), choices = has("uiChoices") ? uiChoices() : [];
  $("uiPanel").hidden = !choices.length;
  if (!choices.length || !list.replaceChildren || !document.createElement || !globalThis.Option) return;   // test harness stand-in
  const colors = $("uiColors"), focused = document.activeElement?.dataset?.ui;
  colors.replaceChildren(new Option("Each UI's own colors", ""), ...[...themeChoices()].map(([key, label]) => new Option(label, key)));
  colors.value = uiColors;
  if (colors.selectedIndex < 0) colors.value = uiColors = "";
  colors.disabled = busy;
  const make = (tag, props = {}, ...children) => { const e = Object.assign(document.createElement(tag), props); e.append(...children); return e; };
  const button = (ui, kind, text, run, off) => {
    const b = make("button", { type: "button", textContent: text, disabled: busy || off });
    b.dataset.ui = `${kind} ${ui.id}`;
    b.setAttribute("aria-label", `${text}: ${ui.name}`);
    b.addEventListener("click", async () => { try { await run(); } catch (error) { appsStatus(describeError(error), "err"); } });
    return b;
  };
  list.replaceChildren(...choices.map(ui => {
    const chosen = firmwareChoice?.sha === ui.sha256, record = uiTheme(ui);
    const shots = Object.entries(UI_PAGES).map(([page, label]) => {
      const canvas = make("canvas", { width: ART_WIDTH, height: ART_HEIGHT });
      canvas.setAttribute("role", "img");
      canvas.setAttribute("aria-label", `${label} of the ${ui.name} UI in ${themeLabel(record)}`);
      drawUi(canvas, ui.shots, page, record);
      return canvas;
    });
    return make("li", { className: chosen ? "chosen" : "" },
      make("div", { className: "ui-shots" }, ...shots),
      make("div", {}, make("h3", {}, ui.name, make("small", { textContent: ui.by })), make("p", { className: "muted", textContent: ui.about })),
      make("div", { className: "actions" }, button(ui, "use", chosen ? "Chosen" : "Use this UI", () => chooseUi(ui.id), chosen),
        button(ui, "colors", `Use ${themeLabel(record)} colors`, () => useUiColors(ui), false)));
  }));
  if (focused) [...list.querySelectorAll("button")].find(b => b.dataset.ui === focused)?.focus();
}

function showBundledFirmware() {
  if (has("bundled")) loadBundledFirmware().catch(error => { if (has("bundled")) firmwareFacts({ Firmware: describeError(error) }); });
  else firmwareFacts({ Firmware: `None included for the ${profile().name}. Choose the .BF file from its project.` });
}

/* ---------- firmware to download ---------- */
async function getFirmwareFile(item, status) {
  status(`Downloading ${item.name} from GitHub…`);
  const bytes = await upFetch(firmwareUrl(item), { limit: UP_MAX.firmware, onProgress: size => progress(size / item.size) });
  if (bytes.length !== item.size || await sha256Hex(bytes) !== item.sha) throw new Error(`${item.name} doesn't match the file this CPS knows, so it wasn't kept.`);
  return bytes;
}
/* Neither of these touches the radio. */
async function firmwareDownload(item, then) {
  if (busy) return;
  setBusy(true);
  try { await then(await getFirmwareFile(item, appsStatus)); } catch (error) {
    appsStatus(error.upMissing ? `${item.name} is no longer at that address. Open its project to find it.` : describeError(error), "err");
  } finally { setBusy(false); }
}
const useFirmware = item => firmwareDownload(item, async bytes => {
  await chooseFirmware(bytes, item.file);
  appsStatus(`${item.name} is downloaded, checked and ready to flash. Follow the steps under Firmware.${item.id === radioId() ? "" : ` Afterwards, install the apps from the ${item.name} project.`}`, "ok");
});
const saveFirmware = item => firmwareDownload(item, async bytes => {
  const saved = await saveFile(item.file, bytes, "application/octet-stream");
  appsStatus(saved === false ? "The file wasn't saved." : `Saved ${item.file}. It's for the ${item.id === "yeti" || item.id === "kestrel" ? "UV-5RM" : RADIOS[item.id].name} only.`, saved === false ? "" : "ok");
});

function renderFirmwareList() {
  const list = $("fwList");
  if (!list.replaceChildren || !document.createElement || !globalThis.Option) return;   // test harness stand-in
  const make = (tag, props = {}, ...children) => { const e = Object.assign(document.createElement(tag), props); e.append(...children); return e; };
  const button = (text, name, run, off = false) => {
    const b = make("button", { type: "button", textContent: text, disabled: busy || off });
    b.setAttribute("aria-label", `${text}: ${name}`);
    b.addEventListener("click", run);
    return b;
  };
  const row = (item, fits) => {
    const chosen = firmwareChoice?.sha === item.sha;
    return make("li", { className: chosen ? "chosen" : "" },
      make("div", {}, make("h3", {}, item.repo ? make("a", { href: `https://github.com/${item.repo}`, target: "_blank", rel: "noopener", textContent: item.name }) : item.name,
        make("small", { textContent: `by ${item.by}${item.date ? `, ${item.date}` : ""}` })),
      make("p", { className: "muted", textContent: item.about + (fits ? "" : ` Hardware ID ${RADIOS[item.id].flash}.`) })),
      make("div", { className: "actions" }, ...(fits ? [button(chosen ? "Chosen" : "Use", item.name, item.use ?? (() => useFirmware(item)), chosen)] : []),
        ...(item.repo ? [button("Save file", item.name, () => saveFirmware(item))] : [])));
  };
  const { mine, others } = firmwareChoices(), included = has("bundled") && !BUNDLED_FIRMWARE.startsWith("__")
    ? [{ id: "ar5rm", name: "AR-5RM baseline", by: "this project", about: "The newest, included in this CPS. Comes without apps.", sha: JSON.parse(BUNDLED_FIRMWARE).sha256, use: showBundledFirmware }] : [];
  const rows = [...included, ...mine].map(item => row(item, true));
  list.replaceChildren(...rows);
  $("fwListNote").textContent = !rows.length ? `There is no published firmware for the ${profile().name} yet. You can open a .BF file.`
    : `Firmware for the ${profile().board ?? profile().name}.${radioCertain() ? "" : " If that isn't your radio, choose yours at the top first."} Downloads come from each project on GitHub and are checked before use.`;
  $("fwOthers").replaceChildren(...others.map(item => row(item, false)));
}

async function runAppsAction(kind) {
  if (kind === "flash") {
    // The bootloader speaks its own protocol, so this doesn't go through withLink.
    if (busy) return;
    let started = false;
    setBusy(true);
    try {
      needCertain();
      appsStatus(`Flashing ${firmwareChoice.label}. Don't touch the radio or the cable.`);
      const packets = await flashFirmware(await getPort(), firmwareChoice.region, f => { started = true; progress(f); });
      $("fwReady").checked = false;
      firmwareChoice.note = "";
      const { madeFor } = firmwareChoice, other = madeFor && madeFor !== radioId();
      if (other) { chooseRadio(madeFor); savedRadio(madeFor); }
      appsStatus(`Firmware written (${packets} packets) and the radio is restarting. ${other ? `The CPS is now set to ${profile().name}. ` : ""}When it shows its normal screen, read the slots.`, "ok");
    } catch (error) {
      appsStatus(describeError(error) + (started ? " The firmware is incomplete. The radio is still in its bootloader, so flash it again." : ""), "err");
    } finally { setBusy(false); }
    return;
  }
  return radioAction("appsStatus", "Reading the app slots…", async link => {
    if (kind === "read") {
      slotState = await readSlotState(link, progress);
      const missing = permanentSlot() < 0;
      slotPlan = lockSettings(slotPlan);
      const added = missing && slotPlan.includes(`app:${PERMANENT_APP}`);
      if (stagedApps.length) placeStaged();
      else appsStatus(`Slots read. The radio is restarting. ${added ? `${PERMANENT_APP} is always installed and wasn't on this radio, so it's in the plan. ` : ""}Choose what each slot should hold, then write.`, "ok");
      return;
    }
    needCertain();
    const result = await applySlotPlan(link, appsStatus, progress);
    slotState = result.state;
    slotPlan = Array(slotCount()).fill("keep");
    slotBackups = {};
    stagedApps = [];
    appsStatus(result.written.length
      ? `Wrote and checked slot${result.written.length > 1 ? "s" : ""} ${result.written.map(s => s + 1).join(", ")}. Backup: ${result.backup}. The radio is restarting.`
      : "The radio already matches this plan. Nothing was written.", "ok");
  });
}

/* Install the named apps, and always SETTINGS, and empty every other slot. An app the radio already has stays in
   its slot (an update there keeps its saved data); the rest fill the remaining slots in order. */
function presetPlan(names, state = slotState) {
  const wanted = [...new Set([PERMANENT_APP, ...withPartners(names)])].filter(name => catalogApp(name));
  const plan = Array(slotCount()).fill(null), home = permanentSlot(state);
  if (home >= 0 && !wanted.includes(PERMANENT_APP)) plan[home] = "keep";
  if (state) {
    for (let slot = 0; slot < slotCount(); slot++) {
      const name = state[slot] && state[slot].name;
      if (wanted.includes(name) && !plan.includes(`app:${name}`)) plan[slot] = `app:${name}`;
    }
  }
  const placed = new Set(plan.filter(Boolean));
  const rest = wanted.filter(name => !placed.has(`app:${name}`));
  for (let slot = 0; slot < slotCount(); slot++) {
    if (!plan[slot]) plan[slot] = rest.length ? `app:${rest.shift()}` : "empty";
  }
  return plan;
}

function presetSlots(names) {
  slotPlan = presetPlan(names);
  renderSlots();
  renderPending();
}

/* Downloaded apps: an app the radio has is updated in its slot, a new one goes in an empty slot,
   and nothing already there is replaced. What finds no room is returned in left, both halves of an app that has two. */
function placeApps(names, plan, state) {
  let next = [...plan];
  const left = [];
  const place = (name, into) => {
    let slot = into.indexOf(`app:${name}`);
    if (slot < 0) slot = state.findIndex((now, i) => now.name === name && into[i] === "keep");
    if (slot < 0) slot = state.findIndex((now, i) => (now.empty && into[i] === "keep") || into[i] === "empty");
    if (slot >= 0) into[slot] = `app:${name}`;
    return slot >= 0;
  };
  for (const name of new Set(names)) {
    const halves = withPartners([name]).filter(half => half === name || catalogApp(half));
    if (left.includes(name)) continue;
    const tried = [...next];
    if (halves.every(half => place(half, tried))) next = tried; else left.push(...halves);
  }
  return { plan: next, left };
}
/* Firmware chosen along with apps still needs its own instruction. It comes first: flash, then the apps. */
const firmwareNote = () => firmwareChoice?.note ? firmwareChoice.note + " " : "";

function placeStaged() {
  const { plan, left } = placeApps(stagedApps, slotPlan, slotState);
  const placed = stagedApps.filter(name => !left.includes(name)).length;
  slotPlan = plan;
  stagedApps = [];
  appsStatus(firmwareNote() + (placed ? `${placed} downloaded app${placed > 1 ? "s are" : " is"} in the plan. Check the slots, then write.` : "")
    + (left.length ? ` No free slot for ${left.join(", ")}. Choose a slot for ${left.length > 1 ? "them" : "it"} below.` : ""), left.length ? "warn" : "ok");
}

function needBundled() {
  if (!has("bundled")) throw new Error(`These downloads are for the AR-5RM, and the CPS is set to ${profile().name}. Nothing was kept.`);
}
/* Both only choose. Nothing reaches the radio until its button on this page is pressed. */
function stageApps(apps, source) {
  needBundled();
  const checked = apps.map(({ name, bytes }) => {
    const info = parsePackage(bytes);
    if (!info || info.size !== bytes.length) throw new Error(`${name} isn't an app package for this radio.`);
    return bytes;
  });
  const names = checked.map(bytes => addToCatalog(bytes, source).name);
  stagedApps = [...new Set([...stagedApps, ...names])];
  showPage("apps");
  if (slotState) placeStaged();
  else appsStatus(`${firmwareNote()}${names.join(", ")} from ${source} ${names.length > 1 ? "are" : "is"} ready. Read the slots to see where ${names.length > 1 ? "they go" : "it goes"}.`);
  renderSlots();
  renderPending();
}
async function stageFirmware({ name, bytes, sha256, source }) {
  needBundled();
  if (await sha256Hex(bytes) !== String(sha256).toLowerCase()) throw new Error(`${name} doesn't match its published SHA-256, so it wasn't kept.`);
  await chooseFirmware(bytes, `${name} (${source})`);
  $("fwReady").checked = false;
  showPage("apps");
  firmwareChoice.note = `${name} from ${source} is ready. Put the radio in its bootloader, then flash it below.`;
  appsStatus(firmwareChoice.note);
  refreshAppsControls();
}

/* Called once by the page's wiring. */
function wireApps() {
  slotPlan = Array(slotCount()).fill("keep");
  $("slotsRead").addEventListener("click", () => runAppsAction("read"));
  $("slotsWrite").addEventListener("click", () => runAppsAction("write"));
  $("fwFlash").addEventListener("click", () => runAppsAction("flash"));
  $("fwReady").addEventListener("change", refreshAppsControls);
  $("uiColors").addEventListener("change", e => { uiColors = e.target.value; renderUiChoices(); });
  $("fwPick").addEventListener("click", () => $("fwFile").click());
  onFile("fwFile", appsStatus, async file => {
    await chooseFirmware(new Uint8Array(await file.arrayBuffer()), file.name);
    appsStatus(`Using ${file.name}. Compare its SHA-256 with the one published for it before flashing.`, "warn");
  });
  $("slotsNone").addEventListener("click", () => presetSlots([]));
  $("slotsStandard").addEventListener("click", () => presetSlots(STANDARD_APPS));
  $("slotsReset").addEventListener("click", () => { slotPlan = Array(slotCount()).fill("keep"); renderSlots(); renderPending(); });
  $("slotsAdd").addEventListener("click", () => $("slotsAddFile").click());
  $("slotsAddFile").addEventListener("change", async e => {
    const files = [...e.target.files], names = [], problems = [];
    e.target.value = "";
    for (const file of files) {
      try {
        const { app, warning } = addAppFile(new Uint8Array(await file.arrayBuffer()), file.name);
        names.push(app.name);
        if (warning) problems.push(warning);
      } catch (error) { problems.push(describeError(error)); }
    }
    if (!files.length) return;
    appsStatus([names.length ? `Opened ${names.join(", ")}. Choose a slot for ${names.length > 1 ? "each" : "it"}, and only use apps made for the ${profile().name}.` : "", ...problems].filter(Boolean).join(" "), problems.length ? "warn" : "ok");
    renderSlots();
  });
  $("slotsRestore").addEventListener("click", () => $("slotsRestoreFile").click());
  onFile("slotsRestoreFile", appsStatus, async file => {
    slotBackups = unpackSlotBackup(new Uint8Array(await file.arrayBuffer()));
    const slots = Object.keys(slotBackups);
    for (const slot of slots) slotPlan[slot] = "backup";
    slotPlan = lockSettings(slotPlan);
    const held = slots.filter(slot => slotPlan[slot] !== "backup").length;
    appsStatus(`Loaded ${slots.length} slot${slots.length === 1 ? "" : "s"} from ${file.name}. ${held ? `${PERMANENT_APP} is permanent and stays in slot ${permanentSlot() + 1}, so ${held} of them won't be restored. ` : ""}Write apps to put ${slots.length === 1 ? "it" : "them"} back.`);
  });
  if (!firmwareChoice) showBundledFirmware();
}
