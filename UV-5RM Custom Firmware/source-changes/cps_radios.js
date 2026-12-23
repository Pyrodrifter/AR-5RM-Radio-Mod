/* ---------- the radios and firmwares this CPS knows ---------- */
/* build_cps.py puts this file into the CPS page. Every firmware here speaks the same programming protocol, but
   they differ in what they store and where, so each has a profile. Nothing is written to a radio before
   identifyRadio has read enough to know its profile fits. cps_radios_tests.js simulates each one. */

const APP_ABI = 0xDEC616E9, YETI_ABI = 0x4A179717;      // the build hash in an app package's bytes 4-7
const EVERY_PAGE = ["channels", "settings", "keys", "appearance", "tone", "drafts", "watch", "satellite", "picture", "apps", "updates"];
const pagesWithout = (...gone) => EVERY_PAGE.filter(name => !gone.includes(name));

/* Side key functions: from_u8 in each firmware's keyfn.rs. */
const TEXT_KEY = { code: 5, menu: "TEXT", name: "Text messages", about: "Opens the TEXT app.", app: "TEXT" };
const sharedKeys = KEY_FUNCTIONS.filter(f => ![5, 11, 12].includes(f.code));
const UV5RM_KEYS = [...sharedKeys, TEXT_KEY];
const YETI_KEYS = [...UV5RM_KEYS, { code: 9, menu: "BANDS", name: "Band menu", about: "Picks which band of channels to use." }];
const KESTREL_KEYS = [...sharedKeys, { code: 5, menu: "SCANNER", name: "Scanner", about: "Opens the Scanner app.", app: "Scanner" }];

/* The AR-5RM's settings with some left out, changed or added, and its keys limited to the codes there are.
   The band lock is left out unless asked for: other firmwares may have other plans. */
function settingsLike({ without = [], change = {}, add = [], keys, bandlock = false }) {
  const most = Math.max(...keys.map(f => f.code));
  return [...SETTING_FIELDS.filter(f => !without.includes(f.key) && (bandlock || f.key !== "bandlock"))
    .map(f => ({ ...f, ...(f.kind === "key" ? { max: most } : {}), ...change[f.key] })), ...add];
}
const UV5RM_SETTINGS = settingsLike({ keys: UV5RM_KEYS, change: { bootscreen: { about: "None also turns the startup sound off." } } });
/* Yetifeng5RM: firmware-source/settings_map.rs and its SETTINGS app. */
const YETI_SETTINGS = settingsLike({
  keys: YETI_KEYS, without: ["bootscreen", "lat", "lon"],
  change: {
    sql: { max: 10, show: v => v === 10 ? "Auto" : String(v), about: "How strong a signal must be before you hear it. 0 is always open, and Auto follows the noise." },
    save: { max: 6, options: ["Off", "100 ms", "200 ms", "300 ms", "400 ms", "800 ms", "1.6 s"], about: "How long the receiver sleeps between checks. Longer means a slower first reply." },
    backlight: { max: 8, options: ["Always", "5 seconds", "10 seconds", "15 seconds", "20 seconds", "30 seconds", "60 seconds", "90 seconds", "2 minutes"] },
  },
  add: [
    { key: "deemph", at: 67, group: 0, ...ON_OFF, inverted: true, label: "Receive de-emphasis", about: "Softens hiss on FM. Off gives flat audio for decoders." },
    { key: "bright", at: 69, group: 4, min: 1, max: 8, fallback: 8, label: "Screen brightness", about: "8 is full brightness." },
    { key: "contrast", at: 70, group: 4, min: 1, max: 4, fallback: 4, label: "Screen contrast", about: "" },
  ],
});
/* Kestrel: apps/settings/common.rs. */
const KESTREL_SETTINGS = settingsLike({
  keys: KESTREL_KEYS, without: ["bootscreen"],
  add: [
    { key: "narrow", at: 69, group: 0, min: 0, max: 1, fallback: 0, options: ["12.5 kHz", "6.25 kHz"], label: "Narrow channel width", about: "Used by channels set to narrow FM." },
    { key: "bright", at: 55, group: 4, min: 0, max: 3, fallback: 0, options: ["100%", "50%", "25%", "10%"], label: "Screen brightness", about: "" },
    { key: "colors", at: 70, group: 4, min: 0, max: 5, fallback: 0, options: ["Normal", "Red", "Blue", "Green", "Amber", "Mono"], label: "Screen colors", about: "Red keeps your night vision." },
    { key: "tz", at: 71, group: 5, min: -24, max: 28, signed: true, show: v => `UTC${v < 0 ? "−" : "+"}${Math.floor(Math.abs(v) / 2)}:${v % 2 ? "30" : "00"}`, label: "Time zone", about: "For the clock and satellite passes." },
  ],
});

const TWO_KEYS = "Hold both small side buttons next to PTT, not PTT itself, and turn the radio on. Keep holding until the screen is black.";
/* has: what the page shows for it (see data-has in the page). flash: the hardware ID its firmware is made for. */
const RADIOS = {
  ar5rm: { name: "AR-5RM", layout: "ar5rm", pages: EVERY_PAGE, keys: KEY_FUNCTIONS, settings: SETTING_FIELDS, slots: 9, abi: APP_ABI,
    flash: "5RHNRF", boot: TWO_KEYS,
    has: ["bundled", "textApp", "background", "fourThemes", "animation", "readyArt", "sideKey2", "drawing", "uiChoices"] },
  uv21r: { name: "UV-21R NRF", layout: "uv21r", pages: pagesWithout("drafts", "watch", "satellite"), slots: 9, abi: APP_ABI,
    keys: KEY_FUNCTIONS.filter(f => f.code !== 12), settings: settingsLike({ keys: KEY_FUNCTIONS.filter(f => f.code !== 12), bandlock: true }),
    art: { width: 128, height: 160 }, flash: "UV-21R with the NRF board",
    boot: "Take the battery out for 10 seconds, put it back, then hold both side keys while you turn the radio on. The screen stays dark and the flashlight comes on.",
    has: ["background", "fourThemes", "sideKey2"] },
  uv5rm: { name: "UV-5RM", layout: "uv5rm", pages: pagesWithout("watch", "satellite", "picture"), keys: UV5RM_KEYS, settings: UV5RM_SETTINGS, slots: 9, abi: APP_ABI,
    flash: "5RHNRFB-YP07", board: "UV-5RM", boot: TWO_KEYS, has: ["bands", "quick", "sideKey2", "drawing"] },
  plus: { name: "UV-5RM PLUS", layout: "uv5rm", pages: pagesWithout("watch", "satellite", "picture"), keys: UV5RM_KEYS, settings: UV5RM_SETTINGS, slots: 9, abi: APP_ABI,
    flash: "5RHNRF", boot: TWO_KEYS, has: ["bands", "quick", "sideKey2", "drawing"] },
  uv25: { name: "UV-25", layout: "uv5rm", pages: pagesWithout("watch", "satellite", "picture"), keys: UV5RM_KEYS, settings: UV5RM_SETTINGS, slots: 9, abi: APP_ABI,
    flash: "UV25NRF", boot: "Hold both side buttons below PTT and turn the radio on. Keep holding until the screen is black.",
    bandKey: "The lower side button", bandNothing: "On this radio, holding it turns the flashlight on or off.", has: ["bands", "quick"] },
  yeti: { name: "Yetifeng5RM", layout: "yeti", pages: pagesWithout("tone", "watch", "satellite", "picture"), keys: YETI_KEYS, settings: YETI_SETTINGS, slots: 9, abi: YETI_ABI,
    flash: "5RHNRFB-YP07", board: "UV-5RM", boot: TWO_KEYS, has: ["bands", "quick", "yetiThemes", "sideKey2", "bandShort", "drawing"] },
  kestrel: { name: "Kestrel", layout: "kestrel", pages: pagesWithout("appearance", "tone", "drafts", "watch", "satellite", "picture"), keys: KESTREL_KEYS,
    settings: KESTREL_SETTINGS, slots: 16, abi: APP_ABI, flash: "5RHNRF B or 5RHNRFB-YP07", board: "UV-5RM", boot: TWO_KEYS, has: ["bands", "sideKey2", "drawing"] },
  rhpro: { name: "UV-5RH PRO", layout: "rhpro", pages: ["channels", "drafts", "updates"], keys: [], settings: [], slots: 9, abi: APP_ABI, has: ["bands", "quick"] },
  mini: { name: "UV-5R Mini", layout: "mini", pages: ["channels", "drafts", "updates"], keys: [], settings: [], slots: 9, abi: APP_ABI, has: ["bands", "quick"] },
};
/* What a radio's answers can mean. Some firmwares can't be told apart, so their owner has to say which it is. */
const RADIO_ANSWERS = { themes: ["ar5rm", "uv21r"], background: ["ar5rm"], plain: ["uv5rm", "plus", "uv25"],
  yeti: ["yeti"], kestrel: ["kestrel"], pro: ["rhpro"], mini: ["mini"], unknown: [] };

let radioChoice = "auto";         // "auto", or the profile the user chose
let radioAnswer = null;           // what the last radio's answers were, a key of RADIO_ANSWERS

const radioId = () => radioChoice !== "auto" ? radioChoice : RADIO_ANSWERS[radioAnswer]?.[0] ?? "ar5rm";
const profile = () => RADIOS[radioId()];
const has = feature => profile().has.includes(feature);
/* Apps and firmware for one radio can drive another's pins, so they need more than a likely guess. */
const radioCertain = () => radioChoice !== "auto" || RADIO_ANSWERS[radioAnswer]?.length === 1;

const settingFields = () => profile().settings;
const artSize = () => profile().art ?? { width: ART_WIDTH, height: ART_HEIGHT };
const quickMessages = () => has("quick");
const hasBands = () => has("bands");
const tableSlots = () => hasBands() ? BAND_SLOT + MAX_BANDS : MAX_CHANNELS;
const slotCount = () => profile().slots;
/* Kestrel keeps slots 10 to 16 in a second area. */
const slotAddress = slot => slot < SLOT_COUNT ? SLOT_BASE + slot * SLOT_BYTES : 0x1B0000 + (slot - SLOT_COUNT) * SLOT_BYTES;

/* Reads only. A refusal says something about the firmware; a lost or damaged reply never does. */
async function identifyRadio(link) {
  const probe = async (cmd, addr) => {
    try { return (await link.send(cmd, addr)).data; } catch (e) {
      if (e.radioCode === 2 || e.radioCode === 3) return e.radioCode;
      throw e;
    }
  };
  if ((await probe(CMD_READ, THEME_SET_ADDR)).length === THEME_SET_BYTES) return "themes";
  const settings = await probe(CMD_READ, SETTINGS_ADDR);
  if (settings.length !== SETTINGS_BYTES) return (await probe(CMD_READ, BAND_SLOT * REC)).length === REC ? "mini" : "unknown";
  if (await probe(ART_COMMANDS.background[0], 0xFFFF) !== 3) return "background";
  if (settings[30] === 0x4C) return "yeti";                                       // Yetifeng5RM's own layout mark
  if (await probe(ART_COMMANDS.startup[0], 0) === 3) return "kestrel";
  if ((await probe(0x4B, 0)).length !== undefined) return "pro";                  // its key diagnostic
  return "plain";
}
const answerName = answer => RADIO_ANSWERS[answer].map(id => RADIOS[id].name).join(" or ") || "firmware this CPS doesn't know";

/* Called on every connection, right after the handshake. */
async function meetRadio(link) {
  const answer = await identifyRadio(link);
  if (radioChoice !== "auto") {
    if (!RADIO_ANSWERS[answer].includes(radioChoice)) {
      throw new Error(`The CPS is set to ${profile().name}, but this radio answers like ${answerName(answer)}. `
        + (radioChoice === "ar5rm" && answer === "plain" ? "If it is an AR-5RM, its firmware is too old. Install the current one from Apps & firmware. " : "Choose the right radio at the top. ")
        + "Nothing was written.");
    }
    radioAnswer = answer;
    return;
  }
  const before = radioId(), known = radioAnswer !== null;
  const staged = pendingSettings().length + pendingAppearance().length + pendingSlots().length > 0;
  radioAnswer = answer;
  if (radioId() === before) return;
  forgetRadio();
  if (known || staged) throw new Error(`This is a different radio: ${answerName(answer)}. What was read from the other one is cleared. Nothing was written. Try again.`);
}

/* Drops everything that was read from, or staged for, another radio. The channel list stays. */
function forgetRadio() {
  settingsRecord = null; settingEdits = {}; settingsBuilt = false;
  appearance = null; pendingArt = {}; pendingThemes = null; themePicks = Array(THEME_SLOTS).fill(null); pendingBackgroundClear = false; pendingDarkTheme = null;
  yetiOnRadio = yetiPlan = null;
  $("radioTheme").value = "";
  if (!profile().pages.includes("tone")) { tuneDirty = false; $("bootSound").value = ""; }
  radioTable = null; pendingTarget = pendingCurrent = null;
  if (hasApps()) {
    slotState = null; slotPlan = Array(slotCount()).fill("keep"); slotBackups = {}; stagedApps = [];
    firmwareChoice = null; $("fwReady").checked = false;
    showBundledFirmware();
  }
  if (!profile().pages.includes(page)) showPage("channels");
}

function chooseRadio(id) {
  const before = radioId();
  radioChoice = RADIOS[id] ? id : "auto";
  if (radioId() !== before) forgetRadio();
  refreshControls();
}

/* Radio actions belong to a page. One the firmware can't do stops before it starts. */
const STATUS_PAGE = { settingsStatus: "settings", appearanceStatus: "appearance", draftsStatus: "drafts", watchStatus: "watch", satStatus: "satellite", pictureStatus: "picture", appsStatus: "apps" };
const PAGE_THING = { settings: "radio settings", appearance: "pictures or themes", drafts: "messages", watch: "scan lists", satellite: "satellite passes", picture: "the SSTV picture", apps: "apps" };
function needPage(name) {
  if (name && !profile().pages.includes(name)) throw new Error(`On a ${profile().name}, this CPS can't change ${PAGE_THING[name]}. Nothing was written.`);
}
function needCertain() {
  if (radioCertain()) return;
  const which = RADIO_ANSWERS[radioAnswer] ?? [];
  throw new Error("Choose your radio at the top first. " + (which.length > 1
    ? `${which.map(id => RADIOS[id].name).join(", ")} answer the same way, and software made for one doesn't fit the others. ` : "") + "Nothing was written.");
}

/* ---------- bands of channels ---------- */
/* Up to 16 named bands sit in the spare channel records 1000-1015. A channel's record says which it is in, as bits in
   bytes 17 and 18. Those records share a flash sector with channels 897-1000, so a rewrite has to put them back. */
const BAND_SLOT = 1000, MAX_BANDS = 16, BAND_MARK = 0x42, BAND_NAME = 16, BAND_SHORT = 5;
let bands = null;                 // [{ name, short }], or null when this list doesn't say: the radio's stay

function encodeBand({ name, short }) {
  const record = new Uint8Array(REC).fill(0xFF);
  record.set(new TextEncoder().encode(name.slice(0, BAND_NAME)));
  record.set(new TextEncoder().encode(short.slice(0, BAND_SHORT)), BAND_NAME);
  record[REC - 1] = BAND_MARK;
  return record;
}
function decodeBands(table) {
  const out = [];
  const text = bytes => { const end = bytes.findIndex(b => b === 0xFF || b === 0); return String.fromCharCode(...bytes.subarray(0, end < 0 ? bytes.length : end)); };
  for (let at = BAND_SLOT * REC; at < Math.min(table.length, (BAND_SLOT + MAX_BANDS) * REC) && table[at + REC - 1] === BAND_MARK; at += REC) {
    out.push({ name: text(table.subarray(at, at + BAND_NAME)), short: text(table.subarray(at + BAND_NAME, at + BAND_NAME + BAND_SHORT)) });
  }
  return out;
}
/* A channel from a file that says nothing about bands keeps the ones the same channel has on the radio. */
function bandMask(c, table) {
  if (c.bands !== undefined) return c.bands;
  const n = c.num - 1, at = n * REC;
  if (bands !== null || !(table?.length > TABLE_BYTES) || isBlank(table, n) || fromBcd(table, at) !== to10Hz(c.freq)) return 0;
  return table[at + 17] | table[at + 18] << 8;
}
const bandsOf = c => (bands ?? []).filter((_, i) => (c.bands ?? 0) >> i & 1);

function checkBands(list) {
  if (list.length > MAX_BANDS) throw new Error("A radio holds up to 16 bands.");
  const seen = new Set();
  return list.map(({ name, short }) => {
    name = String(name).trim(); short = String(short).trim() || name.slice(0, BAND_SHORT);
    if (!/^[\x20-\x7E]{1,16}$/.test(name) || /[|=]/.test(name)) throw new Error("Give each band a name of 1 to 16 keyboard characters, without | or =.");
    if (!/^[\x20-\x7E]{1,5}$/.test(short) || /[|=]/.test(short)) throw new Error(`${name} needs a short name of up to 5 keyboard characters, without | or =.`);
    if (seen.has(name.toUpperCase())) throw new Error(`${name} is there twice.`);
    seen.add(name.toUpperCase());
    return { name, short };
  });
}
/* Replaces the bands. An entry's `was` is its old place, so channels move along with it. */
function setBands(list) {
  const checked = checkBands(list);
  for (const c of chans) {
    if (c.bands === undefined) continue;
    const mask = list.reduce((m, b, i) => m | (b.was !== undefined && c.bands >> b.was & 1) << i, 0);
    if (mask !== c.bands) setField(c, { bands: mask });
  }
  bands = checked;
}

/* In a CSV, Bands names each channel's bands and the first row's BandList holds them all as NAME=SHORT. The channel
   pages of the other projects read and write the same two columns. */
const bandListText = () => bands.map(b => `${b.name}=${b.short}`).join("|");
function bandsFromCsv(list, names) {
  const found = checkBands(list ? list.split("|").filter(Boolean).map(entry => { const [name, short = ""] = entry.split("="); return { name, short }; }) : []);
  for (const name of names.flat()) if (!found.some(b => b.name === name)) found.push({ name, short: name.slice(0, BAND_SHORT) });
  return { bands: checkBands(found), masks: names.map(own => own.reduce((m, name) => m | 1 << found.findIndex(b => b.name === name), 0)) };
}

/* The ticks in the channel editor. */
function renderBandTicks(mask) {
  const shown = hasBands() && Boolean(bands?.length);
  $("fBands").hidden = !shown;
  if (!shown) return;
  $("fBandBoxes").replaceChildren(...bands.map(({ name }, i) => {
    const label = document.createElement("label"), box = document.createElement("input");
    label.className = "check";
    box.type = "checkbox";
    box.checked = Boolean(mask >> i & 1);
    label.append(box, name);
    return label;
  }));
}
const tickedBands = () => [...$("fBandBoxes").querySelectorAll("input")].reduce((mask, box, i) => mask | Number(box.checked) << i, 0);

let bandDraft = [];
function openBands() {
  bandDraft = (bands ?? []).map((b, i) => ({ ...b, was: i }));
  $("bandsNote").textContent = bands === null && chans.length
    ? "This list doesn't say anything about bands, so an upload keeps the ones on the radio. Read the radio first to change those."
    : "On the radio, the BAND key picks one. It then shows and scans only the channels in it.";
  $("bandsErr").textContent = "";
  renderBandDraft();
  $("bandsDlg").showModal();
}
function renderBandDraft() {
  const make = (tag, props = {}, ...children) => { const e = Object.assign(document.createElement(tag), props); e.append(...children); return e; };
  $("bandRows").replaceChildren(...bandDraft.map((band, i) => {
    const members = band.was === undefined ? 0 : chans.filter(c => (c.bands ?? 0) >> band.was & 1).length;
    const name = make("input", { type: "text", maxLength: BAND_NAME, value: band.name, placeholder: "Name" });
    const short = make("input", { type: "text", maxLength: BAND_SHORT, value: band.short, placeholder: "Short", className: "short" });
    name.setAttribute("aria-label", `Band ${i + 1} name`);
    short.setAttribute("aria-label", `Band ${i + 1} short name, shown in the status bar`);
    name.addEventListener("input", () => { band.name = name.value; });
    short.addEventListener("input", () => { band.short = short.value; });
    const up = make("button", { type: "button", className: "quiet", textContent: "Move up", disabled: i === 0 });
    up.addEventListener("click", () => { [bandDraft[i - 1], bandDraft[i]] = [bandDraft[i], bandDraft[i - 1]]; renderBandDraft(); });
    const gone = make("button", { type: "button", className: "danger", textContent: "Remove" });
    gone.addEventListener("click", () => { bandDraft.splice(i, 1); renderBandDraft(); });
    return make("li", {}, name, short, make("span", { className: "muted", textContent: `${members} channel${members === 1 ? "" : "s"}` }), up, gone);
  }));
  $("bandAdd").disabled = bandDraft.length >= MAX_BANDS;
}
function applyBands() {
  if (bands === null && !bandDraft.length) { $("bandsDlg").close(); return; }     // still "the radio's stay"
  try { setBands(bandDraft); } catch (e) { $("bandsErr").textContent = e.message; return; }
  $("bandsDlg").close();
  setDirty(true);
  render();
}

/* ---------- quick messages ---------- */
/* Ten 64-byte records the TEXT app offers. A record that isn't set shows the app's own message in that place. */
const QUICK_ADDR = 0x194000, QUICK_WRITE = 0x53, QUICK_RECORD = 64, QUICK_COUNT = 10, QUICK_LENGTH = 50, QUICK_MARK = 0x51;

function quickLines(text) {
  const lines = text.split(/\r?\n/).map(line => line.trim().toUpperCase()).filter(Boolean);
  if (lines.length > QUICK_COUNT) throw new Error("Enter up to ten messages.");
  lines.forEach((line, i) => { if (!/^[\x20-\x7E]{1,50}$/.test(line)) throw new Error(`Message ${i + 1} must use 1–50 plain keyboard characters.`); });
  return lines;
}
function encodeQuick(text) {
  const bytes = new Uint8Array(2 * APP_BLOCK).fill(255);
  quickLines(text).forEach((line, i) => {
    bytes.set([QUICK_MARK, line.length], i * QUICK_RECORD);
    bytes.set(new TextEncoder().encode(line), i * QUICK_RECORD + 2);
  });
  return bytes;
}
function decodeQuick(bytes) {
  const lines = [];
  for (let at = 0; at < QUICK_COUNT * QUICK_RECORD; at += QUICK_RECORD) {
    const length = bytes[at + 1];
    if (bytes[at] === QUICK_MARK && length && length <= QUICK_LENGTH) lines.push(String.fromCharCode(...bytes.subarray(at + 2, at + 2 + length)));
  }
  return lines;
}
async function runQuickAction(link, next, status) {
  const size = QUICK_COUNT * QUICK_RECORD, current = await readFlash(link, QUICK_ADDR, size);
  const lines = decodeQuick(current);
  if (!next) {
    $("textDrafts").value = lines.join("\n");
    countDrafts();
    status(lines.length ? `Read ${lines.length} message${lines.length === 1 ? "" : "s"}.` : "The radio has only its built-in messages.", "ok");
    return;
  }
  if (sameBytes(current, next.subarray(0, size))) { status("These messages already match the radio.", "ok"); return; }
  const name = `radio-messages-${stamp()}.txt`;
  if (await saveFile(name, (lines.length ? lines.join("\n") : "The radio had only its built-in messages.") + "\n", "text/plain") === false) throw new Error("The backup wasn't saved, so nothing was written.");
  status("Writing the messages. Leave the cable connected.");
  try {
    await link.send(QUICK_WRITE, 0, next.subarray(0, APP_BLOCK), 5000);
    await link.send(QUICK_WRITE, APP_BLOCK, next.subarray(APP_BLOCK));
    if (!sameBytes(await readFlash(link, QUICK_ADDR, size), next.subarray(0, size))) throw new Error("The messages didn't read back as written.");
  } catch (e) { throw new Error(`${describeError(e)} The messages as they were are in ${name}.`); }
  status("Messages written and verified. The radio is restarting.", "ok");
}

/* ---------- Yetifeng5RM's themes ---------- */
/* The 13 themes in https://github.com/bryceroyal/Yetifeng5RM (GPL-3.0), as its install_themes.py loads them: 16 roles,
   then the signal meter's low, high and top colors. */
const YETI_ROLES = ["background", "text", "bright", "dim", "line", "list_text", "second", "alert", "red", "green", "gray",
  "select_bg", "select_text", "title_bg", "title_text", "backdrop", "meter_low", "meter_high", "meter_top"];
const YETI_THEMES = [
  ["COLORBLIND", "000000 E0E0E0 F0E442 8A8A8A 303A48 C8C8C8 A0A0A0 FF9A1A E07A00 56B4E9 8A8A8A 0072B2 FFFFFF 1A1A1A F0E442 1A3550 0A3A5A 56B4E9 F0E442"],
  ["CYBERPUNK", "0A0014 00E5FF FF2A9D 7A4DFF 2A1450 00B8CC 3AA0C0 FFE600 FF2A2A 39FF14 8080A0 FF2A9D 0A0014 00E5FF 0A0014 5A1A80 2A1450 00E5FF FF2A9D"],
  ["DARK TACTICOOL", "050404 766D5A 8D764A 4D4A43 1C1914 6C6350 575147 8C3B20 81291D 4B5529 585650 372A1D 9E947B 1C1C19 8D764A 1D1812 231E17 8D764A 4B5529"],
  ["DECEMBERWEEN", "06120A E8E8E0 FFD24A 4E9A5E 1A3A22 C8D0C8 9AB0A0 FF3A30 E02020 40D060 8A9A90 B01818 FFF4E0 0E4A22 FFD24A 123A1E 1E5A2E 40D060 FFD24A"],
  ["GRAYSCALE", "000000 C8C8C8 FFFFFF 7A7A7A 3A3A3A A8A8A8 909090 FFFFFF E8E8E8 D0D0D0 808080 D8D8D8 000000 404040 FFFFFF 3A3A3A 303030 B0B0B0 FFFFFF"],
  ["HALLOWEEN", "0A0610 FF8A1A 9AFF3A 9A6AD0 3A2450 D87010 8A8A8A FF2A2A FF2A2A 9AFF3A 8A8A8A 6A2AA0 FFB060 FF7A00 0A0610 3A1A5A 4A2A6A FF8A1A 9AFF3A"],
  ["LCARS", "000000 FF9966 FFCC66 9999CC 4A3A5A FF9966 CC99CC FF3333 CC4444 99CCFF 9999AA FFCC66 000000 FF9900 000000 3A2A4A 6666AA FF9900 CC6666"],
  ["LIGHT", "F4F1EA 202020 0050B0 6A6A6A C8C4BA 303030 505050 C01818 D00000 108A30 707070 0050B0 FFFFFF 202020 F4F1EA D2CCBE A8C8E8 0050B0 108A30"],
  ["MLP", "24142E FFC8E8 FFF09B 8FD3FF 5A3A7A E8B8DA B8A0E0 FF5A8A FF4A6A 9BF0C8 A898C0 FF9BD2 24142E C8A2FF 24142E 6A3A8A 8FD3FF FF9BD2 FFF09B"],
  ["PHOSPHOR", "000000 CC6C00 FFA000 2E9A3A 0E3A12 A85800 B06000 FF3020 FF1A10 40F050 5E9A66 FFA000 000000 000000 50E060 1E5A22 0F4A16 40F050 FFA000"],
  ["PHOSPHOR AMBER", "000000 CC6C00 FFA000 8A4800 381C00 A85800 B06000 FFD080 FFD080 FFA000 8A4800 FFA000 000000 000000 FFA000 5A3000 502800 FFA000 FFD080"],
  ["PHOSPHOR GREEN", "000000 2EC02E 66FF66 1E7A1E 0C330C 26A626 229622 FFB020 FF3B2B 66FF66 5E8A5E 66FF66 000000 000000 66FF66 124A12 0F420F 66FF66 D8FFD8"],
  ["PHOSPHOR RED", "000000 B81C00 FF3010 701000 300600 981600 8A1400 FF8060 FF8060 D82808 7A2A1A FF3010 000000 000000 FF3010 3A0A00 400A00 FF3010 FF9070"],
].map(([name, hex]) => ({ name, colors: Object.fromEntries(hex.split(" ").map((h, i) => [YETI_ROLES[i], [0, 2, 4].map(at => parseInt(h.slice(at, at + 2), 16))])) }));

const mixColor = (a, b, t) => a.map((v, i) => Math.round(v + (b[i] - v) * t));
/* The same look in the AR-5RM's ten colors. The panels come from the lines, which Yetifeng5RM draws on a flat background. */
const yetiLook = c => ({ bg: c.background, card: mixColor(c.background, c.line, .35), card_hi: mixColor(c.background, c.line, .75), line: c.line,
  text: c.text, dim: c.dim, accent: c.bright, ok: c.green, warn: c.meter_top, alert: c.alert });
/* Moves a color away from the background in small steps until it is readable. */
function readableColors(colors) {
  const next = { ...colors }, away = contrast(colors.bg, [255, 255, 255]) > contrast(colors.bg, [0, 0, 0]) ? [255, 255, 255] : [0, 0, 0];
  for (let step = 0; step < 40; step++) {
    const problems = themeProblems(next);
    if (!problems.length) break;
    for (const { key } of problems) next[key] = mixColor(next[key], away, .06);
  }
  return next;
}
const YETI_SHORT = { LIGHT: "PAPER", "DARK TACTICOOL": "TACTICOOL", PHOSPHOR: "PHOS CLASSIC", "PHOSPHOR AMBER": "PHOS AMBER", "PHOSPHOR GREEN": "PHOS GREEN", "PHOSPHOR RED": "PHOS RED" };
const YETI_AS_AR5RM = YETI_THEMES.map(({ name, colors }) => ({ name: YETI_SHORT[name] ?? name, colors: readableColors(yetiLook(colors)) }));

/* On a Yetifeng radio: "THM1", the count, then an 80-byte record each (firmware-source/theme.rs). */
const YETI_ADDR = 0x1E0000, YETI_WRITE = 0x54, YETI_BYTES = 4096, YETI_HEADER = 16, YETI_RECORD = 80, YETI_MAX = 50, YETI_METER = 13;
const YETI_FORMAT = "yetifeng-themes-v1";
let yetiOnRadio = null;           // the radio's theme records at the last read, or null
let yetiPlan = null;              // the records to write instead, or null

const to565 = ([r, g, b]) => Math.round(r * 31 / 255) << 11 | Math.round(g * 63 / 255) << 5 | Math.round(b * 31 / 255);
const from565 = word => { const r = word >> 11, g = word >> 5 & 63, b = word & 31; return [r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2]; };

function yetiRecord({ name, colors }) {
  const [low, high, top] = ["meter_low", "meter_high", "meter_top"].map(key => from565(to565(colors[key])));
  const words = YETI_ROLES.slice(0, 16).map(key => to565(colors[key]));
  for (let i = 0; i < YETI_METER; i++) words.push(to565(i < 10 ? mixColor(low, high, i / 9) : mixColor(high, top, (i - 9) / 3)));
  const record = new Uint8Array(YETI_RECORD).fill(255);
  record.set(new TextEncoder().encode(name.padEnd(16)));
  words.forEach((word, i) => record.set([word & 255, word >> 8], 16 + i * 2));
  return record;
}
const yetiName = record => String.fromCharCode(...record.subarray(0, 16)).trim();
/* For drawThemePreview. */
function yetiPreview(record) {
  const colors = Object.fromEntries(YETI_ROLES.slice(0, 16).map((key, i) => [key, from565(record[16 + i * 2] | record[17 + i * 2] << 8)]));
  colors.meter_top = from565(record[16 + 28 * 2] | record[17 + 28 * 2] << 8);
  return themeRecord({ name: "", colors: yetiLook(colors) });
}
function packYetiThemes(records) {
  if (!records.length) throw new Error("Choose at least one theme.");
  if (records.length > YETI_MAX) throw new Error("The radio holds up to 50 themes.");
  const bytes = new Uint8Array(YETI_BYTES).fill(255);
  bytes.set(THEME_MARK);
  bytes[4] = records.length;
  records.forEach((record, i) => bytes.set(record, YETI_HEADER + i * YETI_RECORD));
  return bytes;
}
function unpackYetiThemes(bytes) {
  if (bytes.length !== YETI_BYTES || !sameBytes(bytes.subarray(0, 4), THEME_MARK) || !bytes[4] || bytes[4] > YETI_MAX) return null;
  return Array.from({ length: bytes[4] }, (_, i) => bytes.slice(YETI_HEADER + i * YETI_RECORD, YETI_HEADER + (i + 1) * YETI_RECORD));
}
const readYetiThemes = async link => unpackYetiThemes(await readFlash(link, YETI_ADDR, YETI_BYTES)) ?? [];
/* The radio's own first, then the ones it doesn't have. */
const yetiChoices = () => {
  const own = yetiOnRadio ?? [], names = own.map(yetiName);
  return [...own, ...YETI_THEMES.filter(theme => !names.includes(theme.name)).map(yetiRecord)];
};
function toggleYetiTheme(name) {
  if (!yetiOnRadio) return;
  const now = [...(yetiPlan ?? yetiOnRadio)], at = now.findIndex(record => yetiName(record) === name);
  if (at >= 0) now.splice(at, 1); else now.push(yetiChoices().find(record => yetiName(record) === name));
  yetiPlan = sameThemeRecords(now, yetiOnRadio) ? null : now;
}
const sameThemeRecords = (a, b) => a.length === b.length && a.every((record, i) => sameBytes(record, b[i]));
/* Saves what the radio has before anything on the page is written. */
async function backupYetiThemes(link) {
  const bytes = await readFlash(link, YETI_ADDR, YETI_BYTES), name = `radio-themes-${stamp()}.json`;
  if (!unpackYetiThemes(bytes)) return;            // none installed: only the built-in one
  if (await saveFile(name, JSON.stringify({ format: YETI_FORMAT, themes: btoa(String.fromCharCode(...bytes)) }), "application/json") === false) {
    throw new Error("The backup wasn't saved, so nothing was written.");
  }
}
async function writeYetiThemes(link, bytes) {
  for (let at = 0; at < YETI_BYTES; at += APP_BLOCK) await link.send(YETI_WRITE, at, bytes.subarray(at, at + APP_BLOCK), at ? 2000 : 5000);
  if (!sameBytes(await readFlash(link, YETI_ADDR, YETI_BYTES), bytes)) throw new Error("Themes failed read-back.");
}
function stageYetiBackup(doc) {
  if (!yetiOnRadio) throw new Error("Read appearance from a Yetifeng5RM radio before restoring this backup.");
  const records = unpackYetiThemes(Uint8Array.from(atob(doc.themes ?? ""), c => c.charCodeAt(0)));
  if (!records) throw new Error("The backup's themes are damaged.");
  yetiPlan = records;
}
function renderYetiThemes() {
  const host = $("yetiThemes");
  if (!host.replaceChildren || !document.createElement || !globalThis.Option || !has("yetiThemes")) return;   // test harness stand-in
  const focused = document.activeElement?.dataset?.yeti, chosen = new Set((yetiPlan ?? yetiOnRadio ?? []).map(yetiName));
  $("yetiAll").disabled = busy || !yetiOnRadio;
  $("yetiNote").textContent = !yetiOnRadio ? "Read appearance to see which themes are on the radio and change them."
    : `${chosen.size} chosen. Pick the one to use on the radio, under SETTINGS, DISP, THEME.`;
  host.replaceChildren(...yetiChoices().map(record => {
    const name = yetiName(record), label = document.createElement("label"), canvas = document.createElement("canvas"), box = document.createElement("input");
    canvas.width = ART_WIDTH; canvas.height = ART_HEIGHT; canvas.setAttribute("aria-hidden", "true");
    box.type = "checkbox"; box.checked = chosen.has(name); box.disabled = busy || !yetiOnRadio; box.dataset.yeti = name;
    box.addEventListener("change", () => { toggleYetiTheme(name); renderAppearance(); });
    const row = document.createElement("span");
    row.className = "check";
    row.append(box, ["LCARS", "MLP"].includes(name) ? name : name.toLowerCase().replace(/\b[a-z]/g, c => c.toUpperCase()));
    label.append(canvas, row);
    drawThemePreview(canvas, yetiPreview(record));
    return label;
  }));
  if (focused) [...host.querySelectorAll("input")].find(box => box.dataset.yeti === focused)?.focus();
}

/* ---------- firmware this CPS recognizes ---------- */
/* SHA-256 of the .BF files the projects publish, so one for another radio is caught before it is flashed. */
const KNOWN_FIRMWARE = {
  "2b06c88361992a009f52ab4298a642ea01e09e3625df5350fd5e6fdc8796daf5": ["ar5rm", "the AR-5RM NRF baseline"],
  "671946ad2a65dd564bd1ee35c6bdf31ed52f79033e19503353bee36b77268c9f": ["ar5rm", "the AR-5RM NRF baseline with the Current UI"],
  "1593aa2017c7477b8439f0420eaa84cfa62900e3b3cf32200573c0e5ff11db1d": ["ar5rm", "the AR-5RM NRF baseline with the Clean UI"],
  "380a7a5f68b691fd1f5a94335e005b36498c2ceda4344eeceb5bab6ac840b47e": ["ar5rm", "the AR-5RM NRF baseline with the Rounded UI"],
  "8fb421ab404c2a5d24334ead664175235def5d5cc7a6b9b6d229ce3cf91d6d74": ["ar5rm", "the AR-5RM NRF baseline with the Original UI"],
  "558492e4251d806c72c66a5e067e1ffe71f8644d51846d4c667b54cda7bc1dbe": ["ar5rm", "the AR-5RM NRF baseline with the Yetifeng UI"],
  "56f75920c318087d5788fc256e222006c9b7486a6cc4b1249c9f3d3feba39f48": ["ar5rm", "the AR-5RM NRF baseline with the Kestrel UI"],
  "a6a002468e61ef3df7976ac63ab94b69570a118309aba6ffafa07902bc0693d2": ["ar5rm", "the AR-5RM NRF baseline v0.2.1, which can transmit on part of the airband"],
  "edb886a0c2bcce13923c6ab091fd3db919bd20adc51041d389ef10bb66dd0acf": ["ar5rm", "the AR-5RM NRF baseline v0.2.0, Low power only"],
  "b948bc4a58f54c1c383bb84fe2bc28ccde220f4dea5e4a80b27f4facf1058b12": ["ar5rm", "the AR-5RM NRF CLEAN build"],
  "cb85e213682bb96dfa8718642719b8c5714ef204b18c029ff353bd0c1328bf94": ["ar5rm", "the AR-5RM NRF ROUNDED build"],
  "a36e06a8037e4920460a150b46a915b5360f6be5c7a28a397e3ed2c527520042": ["uv5rm", "UV-5RM Radio Mod"],
  "4340f205430f0741e15a8e0dd28057985efff81e8dec68392affae7611fb2985": ["uv5rm", "an earlier UV-5RM Radio Mod"],
  "8d37f7ec26a71468e432e22db4557b2dfd8e4e88c42abf61b26a558b13d9809b": ["plus", "UV-5RM PLUS Radio Mod"],
  "cb9469ddc14a0e870d3b36427c3c39ff0a5deb2abacf3746d5a2d3af2d0a6bc5": ["plus", "an earlier UV-5RM PLUS Radio Mod"],
  "f79b8b11313eaf4532dc3154c3d847443dd19b6b30d4749b2f18631723e29bba": ["uv25", "UV-25 Radio Mod v0.14"],
  "80cf3b3fd6511931cecc2bad88c7f1075c64b5c557e1984f5ac05f3a5bc629ba": ["uv25", "UV-25 Radio Mod v0.13"],
  "02b0ffdc0e086cf15840f92225b707fa5a38944c1493fdefcd02398a292d34f0": ["uv25", "UV-25 Radio Mod v0.12"],
  "7eff4e937736d4f0f34de9910ec39cd106101de5394d0516f5fd9b2c84b335ea": ["uv25", "UV-25 Radio Mod v0.11"],
  "a93d1648a4d577f7b903ae4a7f5113e963056c07aa0b0c45b48daf412fcaa1b8": ["uv25", "UV-25 Radio Mod v0.10"],
  "c394974b099bdd9e02d6ff4a3226243778720e1b4314ecf53b0e2ef79556ae25": ["yeti", "Yetifeng5RM"],
  "fca8dae24b6978426ba507f0572046f00d693115588345446037317fa0ee70da": ["kestrel", "Kestrel"],
};
/* Firmware the CPS can download. Each is one exact file: the commit fixes which, and size and SHA-256 are checked, so
   a project's later change can't slip in unseen. To offer a newer one, update its line here and in KNOWN_FIRMWARE. */
const FIRMWARE_FILES = [
  { id: "ar5rm", name: "AR-5RM Clean, November", by: "this project", date: "2026-11-08", about: "Older firmware without the airband block. For its look, use the Clean UI above. Current apps open in the Night Ops colors.",
    file: "AR-5RM_NRF_CLEAN.BF", size: 60692, sha: "b948bc4a58f54c1c383bb84fe2bc28ccde220f4dea5e4a80b27f4facf1058b12",
    repo: "Pyrodrifter/AR-5RM-Radio-Mod", commit: "f9448124ff826b0f601a2dae7a6c48dc88e42d8b", path: "AR-5RM Firmware/AR-5RM_NRF_CLEAN.BF" },
  { id: "ar5rm", name: "AR-5RM Rounded", by: "this project", date: "2026-11-07", about: "The first release. Current apps open in the Night Ops colors.",
    file: "AR-5RM_NRF_ROUNDED.BF", size: 61296, sha: "cb85e213682bb96dfa8718642719b8c5714ef204b18c029ff353bd0c1328bf94",
    repo: "Pyrodrifter/AR-5RM-Radio-Mod", commit: "f9448124ff826b0f601a2dae7a6c48dc88e42d8b", path: "AR-5RM Firmware/AR-5RM_NRF_ROUNDED.BF" },
  { id: "uv5rm", name: "UV-5RM Radio Mod", by: "jakegarrett13-afk", date: "2026-12-20", about: "The project the others here grew from.",
    file: "UV-5RM_Radio_Mod.BF", size: 60092, sha: "a36e06a8037e4920460a150b46a915b5360f6be5c7a28a397e3ed2c527520042",
    repo: "jakegarrett13-afk/UV-5RM-Radio-Mod", commit: "dff3703cc6b27501dc41e161f0eb140bf0a873e5", path: "UV-5RM Custom Firmware/UV-5RM_Custom_Firmware.BF" },
  { id: "yeti", name: "Yetifeng5RM", by: "bryceroyal", date: "2026-12-21", about: "Themes the radio loads from flash, and more settings.",
    file: "Yetifeng5RM.BF", size: 61280, sha: "c394974b099bdd9e02d6ff4a3226243778720e1b4314ecf53b0e2ef79556ae25",
    repo: "bryceroyal/Yetifeng5RM", commit: "ae509538cc0306b44be69d900dbb8e4e77cad7c9", path: "UV-5RM Custom Firmware/UV-5RM_Custom_Firmware.BF" },
  { id: "kestrel", name: "Kestrel", by: "polystirenman", date: "2026-12-21", about: "A redesigned main screen and menus, a clock, and 16 app slots.",
    file: "Kestrel.BF", size: 61412, sha: "fca8dae24b6978426ba507f0572046f00d693115588345446037317fa0ee70da",
    repo: "polystirenman/UV-5RM-Kestrel", commit: "d51fee0cd0e4ca1eefc75cb8253060552a332f51", path: "release/firmware.BF" },
  { id: "plus", name: "UV-5RM PLUS Radio Mod", by: "jakegarrett13-afk", date: "2026-12-20", about: "The UV-5RM firmware, built for the PLUS.",
    file: "UV-5RM_PLUS_Radio_Mod.BF", size: 60116, sha: "8d37f7ec26a71468e432e22db4557b2dfd8e4e88c42abf61b26a558b13d9809b",
    repo: "jakegarrett13-afk/UV-5RM-PLUS-Radio-Mod", commit: "a4dd5829ed2c2d334307484ae941dd19aa82095c", path: "UV-5RM Custom Firmware/UV-5RM_PLUS_Custom_Firmware.BF" },
  { id: "uv25", name: "UV-25 Radio Mod v0.14", by: "jakegarrett13-afk", date: "2026-12-20", about: "The UV-5RM firmware, built for the UV-25.",
    file: "UV-25_firmware_v0.14.BF", size: 60152, sha: "f79b8b11313eaf4532dc3154c3d847443dd19b6b30d4749b2f18631723e29bba",
    repo: "jakegarrett13-afk/UV-25-Radio-Mod", commit: "52e66a4fa4a3b4f3d4599f020243260f0b258727", path: "builds/UV-25_firmware_v0.14.BF" },
];
const firmwareUrl = f => `https://raw.githubusercontent.com/${f.repo}/${f.commit}/${f.path.split("/").map(encodeURIComponent).join("/")}`;
/* Different firmware for the same radio may be exchanged. Firmware for another radio never fits. */
const fitsRadio = id => (RADIOS[id].board ?? id) === (profile().board ?? radioId());
function firmwareChoices() {
  const mine = [], others = [];
  for (const f of FIRMWARE_FILES) (fitsRadio(f.id) ? mine : others).push(f);
  return { mine, others };
}

/* For the list on the Updates page. id: the profile this CPS uses for it. */
const OTHER_FIRMWARE = [
  { id: "uv5rm", name: "UV-5RM Radio Mod", by: "jakegarrett13-afk", fits: "UV-5RM and UV-5RH with ID 5RHNRFB-YP07", url: "https://github.com/jakegarrett13-afk/UV-5RM-Radio-Mod",
    about: "The project the others here grew from." },
  { id: "plus", name: "UV-5RM PLUS Radio Mod", by: "jakegarrett13-afk", fits: "UV-5RM PLUS with ID 5RHNRF", url: "https://github.com/jakegarrett13-afk/UV-5RM-PLUS-Radio-Mod",
    about: "The same firmware for the PLUS." },
  { id: "uv25", name: "UV-25 Radio Mod", by: "jakegarrett13-afk", fits: "UV-25 with ID UV25NRF", url: "https://github.com/jakegarrett13-afk/UV-25-Radio-Mod",
    about: "The same firmware for the UV-25 and its two side keys." },
  { id: "yeti", name: "Yetifeng5RM", by: "bryceroyal", fits: "UV-5RM with ID 5RHNRFB-YP07", url: "https://github.com/bryceroyal/Yetifeng5RM",
    about: "Themes the radio loads from flash, 13 of them included here, and more settings." },
  { id: "kestrel", name: "Kestrel", by: "polystirenman", fits: "UV-5RM with ID 5RHNRF B or 5RHNRFB-YP07", url: "https://github.com/polystirenman/UV-5RM-Kestrel",
    about: "A redesigned main screen and menus, a clock, and 16 app slots." },
  { id: "rhpro", name: "UV-5RH PRO Radio Mod", by: "jakegarrett13-afk", fits: "UV-5RH PRO", url: "https://github.com/jakegarrett13-afk/UV-5RH-PRO-RADIO-MOD",
    about: "For the PRO with GPS. Flash it with that project's own tool." },
  { id: "mini", name: "UV-5R Mini Radio Mod", by: "jakegarrett13-afk", fits: "UV-5R Mini with ID 5RMINI NRFB or 5MINI NRFB", url: "https://github.com/jakegarrett13-afk/UV-5R_MINI_RADIO_MOD",
    about: "A rewrite for the Mini's own chip. Flash it with that project's own tool." },
  { id: "ar5rm", name: "AR-5RM MDC1200", by: "tpsmonitoruoche2024-web", fits: "AR-5RM with ID 5RHNRF", url: "https://github.com/tpsmonitoruoche2024-web/AR-5RM-MDC1200",
    about: "An AR-5RM version with MDC1200 signaling." },
];
/* What the CPS does on each, in the words of its own menu. */
function supportText(id) {
  const { pages, name } = RADIOS[id];
  const labels = { channels: "channels", settings: "settings", keys: "side keys", appearance: id === "yeti" ? "startup picture and themes" : "startup picture", tone: "startup tone", drafts: "text messages", apps: "apps and firmware" };
  const list = pages.filter(p => labels[p]).map(p => labels[p]);
  return `Set the CPS to ${name} for ${list.slice(0, -1).join(", ")} and ${list.at(-1)}.`;
}

/* ---------- the radio choice on the page ---------- */
const RADIO_SAVED = "cps-radio";
function savedRadio(id) {
  try { if (id === undefined) return localStorage.getItem(RADIO_SAVED) ?? "auto"; localStorage.setItem(RADIO_SAVED, id); } catch { /* private windows and file pages may not keep it */ }
  return "auto";
}

function renderRadio() {
  const pick = $("radioPick");
  if (!pick.replaceChildren || !document.createElement || !globalThis.Option) return;   // test harness stand-in
  const now = profile(), which = RADIO_ANSWERS[radioAnswer] ?? [];
  if (!pick.options.length) {
    const group = (label, wanted) => {
      const e = Object.assign(document.createElement("optgroup"), { label });
      e.append(...Object.entries(RADIOS).filter(([id, r]) => (r.board !== undefined && r.board !== r.name) === wanted).map(([id, r]) => new Option(r.name, id)));
      return e;
    };
    pick.append(new Option("", "auto"), group("My radio", false), group("UV-5RM with other firmware", true));
    $("otherFirmware").replaceChildren(...OTHER_FIRMWARE.map(f => {
      const make = (tag, props = {}, ...children) => { const e = Object.assign(document.createElement(tag), props); e.append(...children); return e; };
      return make("li", {}, make("h3", {}, make("a", { href: f.url, target: "_blank", rel: "noopener", textContent: f.name }), make("small", { textContent: `by ${f.by}` })),
        make("p", { textContent: f.about }), make("p", { className: "muted", textContent: `Fits ${f.fits}. ${supportText(f.id)}` }));
    }));
  }
  pick.options[0].textContent = which.length ? `Automatic: ${RADIOS[which[0]].name}${which.length > 1 ? "?" : ""}` : "Automatic";
  pick.value = radioChoice;
  pick.disabled = busy;
  pick.title = which.length > 1 && radioChoice === "auto" ? `${which.map(id => RADIOS[id].name).join(", ")} answer the same way. Choose yours to install apps or firmware.` : "The radio this CPS is set to";
  for (const [name, button] of Object.entries(PAGES)) $(button).hidden = !now.pages.includes(name);
  for (const group of document.querySelectorAll("#nav .nav-group")) if (group.querySelector("[data-page]")) group.hidden = !group.querySelector("[data-page]:not([hidden])");
  for (const part of document.querySelectorAll("[data-has]")) part.hidden = !part.dataset.has.split(" ").some(has);
  for (const part of document.querySelectorAll("[data-lacks]")) part.hidden = has(part.dataset.lacks);
  if (document.querySelector("#page-appearance [aria-pressed=true]")?.hidden) showAppearance("viewPictures");
  $("bandKeyAbout").textContent = now.bandKey ?? "On the front keypad";
  $("flashMap").classList.toggle("sixteen", now.slots === 16);
  $("slotsAbout").textContent = `The radio holds one firmware and up to ${now.slots === 16 ? "16" : "nine"} apps, each in its own 32 KB slot. SETTINGS is permanent. The rest are up to you.`;
  $("bootStep").textContent = now.boot ?? "";
  $("fwCheck").textContent = now.flash ? `Check the radio: hold 8 while turning it on. For ${now.board ?? now.name} firmware the ID must read ${now.flash}.` : "";
  if (radioId() === "uv21r") $("fwCheck").textContent = "Check that this is the UV-21R with the NRF board. Other UV-21R boards need different firmware.";
  const { width, height } = artSize();
  for (const id of ["startupPreview", "backgroundPreview"]) if ($(id).width !== width) { $(id).width = width; $(id).height = height; }
  $("imageFitAbout").textContent = `The screen is ${width} by ${height} pixels. Any image your browser opens works, and so do .rgb565 files made for this radio.`;
}
