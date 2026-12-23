// Run with node --test cps_tests.js after generating AR-5RM_CPS.html.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const test = require("node:test");

const page = fs.readFileSync(path.resolve(__dirname, "../../AR-5RM_CPS.html"), "utf8");
const script = page.match(/<script>([\s\S]*?)<\/script>/)[1].split("/* ---------- wiring")[0];
const fakeRadio = fs.readFileSync(path.join(__dirname, "uploader_tests.js"), "utf8").split("(async function")[0];

function run(body) {
  const controls = new Map();
  const document = { getElementById(id) {
    if (!controls.has(id)) controls.set(id, {
      value: "", classList: { toggle() {} },
      getContext: () => ({
        clearRect() {}, putImageData() {}, fillRect() {}, fillText() {},
        createImageData: (w, h) => ({ data: new Uint8ClampedArray(w * h * 4) }),
      }),
    });
    return controls.get(id);
  } };
  const ctx = vm.createContext({
    assert, document, navigator: { serial: {} }, performance, setTimeout, clearTimeout,
    TextEncoder, ReadableStream, WritableStream, atob, btoa, crypto: globalThis.crypto,
  });
  return vm.runInContext(`
    ${script}
    ${fakeRadio}
    class AppearanceRadio extends FakeRadio {
      constructor(independent) {
        super(new Uint8Array());
        this.independent = independent;
        this.startup = new Uint8Array(ART_BYTES).fill(0x27);
        this.background = new Uint8Array(ART_BYTES).fill(0x19);
        this.settings = new Uint8Array(SETTINGS_BYTES).fill(0xF1);
        this.settings[BOOT_THEME_BYTE] = 6;
        this.artWrites = [];
        this.settingsWrites = 0;
        this.corruptArtwork = false;
        this.backgroundPresent = true;
        this.themes = new Uint8Array(THEME_SET_BYTES).fill(0xFF); // null: firmware without loadable themes
        this.themeWrites = 0;
        this.corruptThemes = false;
      }
      handle(cmd, addr, data, crc, body) {
        assert.equal(crc, crc16(body));
        if (addr === SETTINGS_ADDR) {
          if (cmd === CMD_READ) return this.reply(this.frame(cmd, addr, this.settings));
          if (cmd === CMD_WRITE) {
            assert.equal(data.length, SETTINGS_BYTES);
            assert.ok(downloads.length, "backup must precede settings writes");
            this.settings.set(data);
            if (this.corruptSettings) this.settings[9] ^= 1;
            this.settingsWrites++;
            return this.reply(this.frame(cmd, addr));
          }
        }
        if (addr === THEME_SET_ADDR && (cmd === CMD_READ || cmd === CMD_WRITE)) {
          if (!this.themes) return this.reply(this.frame(0xEE, addr, [2]));
          if (cmd === CMD_READ) return this.reply(this.frame(cmd, addr, this.themes));
          assert.equal(data.length, THEME_SET_BYTES);
          assert.ok(downloads.length, "backup must precede theme writes");
          this.themes.set(data);
          if (this.corruptThemes) this.themes[0] ^= 1;
          this.themeWrites++;
          return this.reply(this.frame(cmd, addr));
        }
        for (const [kind, [read, write]] of Object.entries(ART_COMMANDS)) {
          if (cmd !== read && cmd !== write) continue;
          if (kind === "background" && !this.independent) break;
          if (kind === "background" && addr === 0xFFFF) {
            if (cmd === read) return this.reply(this.frame(cmd, addr, [Number(this.backgroundPresent)]));
            assert.equal(data.length, 0);
            this.backgroundPresent = false;
            return this.reply(this.frame(cmd, addr));
          }
          if (kind === "background" && cmd === write && addr === 0xFFFE) {
            assert.equal(data.length, 0);
            this.backgroundPresent = true;
            return this.reply(this.frame(cmd, addr));
          }
          assert.ok(addr < ART_BYTES && addr % ART_CHUNK === 0);
          if (cmd === read) return this.reply(this.frame(cmd, addr, this[kind].subarray(addr, addr + ART_CHUNK)));
          assert.equal(data.length, ART_CHUNK);
          assert.ok(downloads.length, "backup must precede artwork writes");
          if (addr === 0) {
            this[kind].fill(0xFF);
            if (kind === "background") this.backgroundPresent = false;
          }
          this[kind].set(data, addr);
          if (this.corruptArtwork && addr === 0) this[kind][0] ^= 1;
          this.artWrites.push(kind);
          return this.reply(this.frame(cmd, addr));
        }
        return super.handle(cmd, addr, data, crc, body);
      }
    }
    const downloads = [];
    saveFile = (name, data) => downloads.push({ name, data });
    (async () => { ${body} })();
  `, ctx);
}

test("bulk edit changes only the chosen fields and is all-or-nothing", () => run(`
  const mk = (num, freq, extra = {}) => ({ num, name: "CH" + num, freq, duplex: "", offset: "0", tone: "", rtone: "88.5", ctone: "88.5",
    dcs: "023", rxdcs: "023", pol: "NN", mode: "FM", skip: "", powerRaw: 2, powerText: "", note: "keep me", extra: null, csvRow: null, ...extra });
  const list = [mk(1, "462.562500"), mk(2, "146.520000", { tone: "Mixed", rawCodes: [1, 2] }), mk(3, "156.800000", { duplex: "off" })];
  assert.deepEqual(applyBulk(list, { tone: "TSQL", toneVal: "100.0", mode: "NFM", powerRaw: 1, scan: false }), []);
  for (const c of list) {
    assert.equal(c.tone, "TSQL"); assert.equal(c.ctone, "100.0"); assert.equal(c.mode, "NFM");
    assert.equal(c.powerRaw, 1); assert.equal(c.skip, "S"); assert.equal(c.note, "keep me"); assert.ok(c.edited);
  }
  assert.equal(list[1].rawCodes, undefined);
  assert.equal(list[2].duplex, "off");
  assert.equal(encode(list[0])[8] | encode(list[0])[9] << 8, 1000);
  const before = JSON.stringify(list);
  const errors = applyBulk(list, { duplex: "+", mode: "AM" });
  assert.equal(errors.length, 3);
  assert.match(errors[0], /offset/);
  assert.equal(JSON.stringify(list), before);
  assert.deepEqual(applyBulk(list, { tone: "DTCS", toneVal: "23" }), []);
  assert.equal(list[2].dcs, "023");
  assert.deepEqual(applyBulk(list, {}), []);
`));

test("RTTTL import keeps notes, rests and dotted timing", () => run(`
  const tune = importRtttl("sample:d=4,o=4,b=120:a,p,8a.");
  assert.equal(tune, "25, 17\\n0, 17\\n25, 13");
  assert.throws(() => importRtttl("sample:d=4,o=8,b=120:c"), /outside/);
  assert.throws(() => importRtttl("sample:d=4,o=4,b=120:" + Array(49).fill("a").join(",")), /48/);
`));

test("TEXT draft blocks round-trip eight 50-character messages and reject corruption", () => run(`
  const lines = Array.from({ length: 8 }, (_, i) => i + "A".repeat(49));
  const bytes = encodeDrafts(lines.join("\\r\\n"));
  assert.equal(decodeDrafts(bytes).join("|"), lines.join("|"));
  assert.equal(decodeDrafts(encodeDrafts("")).length, 0);
  assert.throws(() => encodeDrafts("A".repeat(51)), /1–50/);
  assert.throws(() => encodeDrafts("emoji ☺"), /keyboard/);
  assert.throws(() => encodeDrafts([...lines, "too many"].join("\\n")), /eight/);
  bytes[DRAFT_HEADER + 1] ^= 1;
  assert.throws(() => decodeDrafts(bytes), /damaged/);
`));

test("CPS backs up and verifies only the TEXT slot when uploading drafts", () => run(`
  const slot = 7, address = SLOT_BASE + slot * SLOT_BYTES;
  const installed = new Uint8Array(SLOT_BYTES).fill(255);
  const bundled = Uint8Array.from(atob(BUNDLED_TEXT), ch => ch.charCodeAt(0));
  installed.set(bundled);
  const untouched = DRAFTS_OFFSET - APP_BLOCK;
  installed[untouched] = 0x5a;
  const writes = [];
  const link = {
    async send(cmd, at, data) {
      if (cmd === FLASH_READ) {
        const offset = at * FLASH_BLOCK - address;
        const result = offset >= 0 && offset < SLOT_BYTES
          ? installed.slice(offset, offset + FLASH_BLOCK) : new Uint8Array(FLASH_BLOCK).fill(255);
        return { data: result };
      }
      if (cmd === APP_ERASE) {
        assert.equal(at, slot);
        assert.ok(downloads.length > 0);
        writes.push("erase");
        installed.fill(255);
      } else {
        assert.equal(cmd, APP_WRITE);
        assert.equal(data.length, APP_BLOCK);
        writes.push(at);
        installed.set(data, at);
      }
      return { data: new Uint8Array() };
    },
  };
  const original = installed.slice();
  const first = encodeDrafts("OK\\nON MY WAY");
  assert.equal(await writeDrafts(link, first, () => {}), true);
  assert.ok(sameBytes(downloads[0].data, original));
  assert.equal(writes.at(-1), 0);
  assert.equal(installed[untouched], 0x5a);
  assert.equal(decodeDrafts(installed.subarray(DRAFTS_OFFSET)).join("|"), "OK|ON MY WAY");
  assert.equal(await writeDrafts(link, first, () => {}), false);
  assert.equal(downloads.length, 1);
  assert.equal(await writeDrafts(link, encodeDrafts("CALL ME"), () => {}), true);
  assert.equal(decodeDrafts(installed.subarray(DRAFTS_OFFSET))[0], "CALL ME");
  assert.ok(sameBytes(installed.subarray(0, DRAFTS_OFFSET), original.subarray(0, DRAFTS_OFFSET)));
`));

test("Radio Watch replaces Spectrum only after checking saved channels", () => run(`
  const config = encodeWatch("Marine: 1, 3-5, 1000\\nAirband: 20");
  assert.equal(decodeWatch(config)[0].channels.join(","), "1,3,4,5,1000");
  assert.throws(() => encodeWatch("Too many: 1-33"), /32/);
  assert.throws(() => encodeWatch("Out of range: 1001"), /1–1000/);
  const slots = Array.from({ length: SLOT_COUNT }, () => new Uint8Array(SLOT_BYTES).fill(255));
  const spectrum = slots[4];
  spectrum.set(Uint8Array.from(atob(BUNDLED_WATCH), ch => ch.charCodeAt(0)));
  spectrum.fill(0, 12, 28);
  spectrum.set(new TextEncoder().encode("SPECTRUM"), 12);
  const previous = spectrum.slice();
  slots[0][100] = 7;
  let missing = true, erased = 0;
  const link = {
    async send(cmd, at, data) {
      if (cmd === CMD_READ) return { data: new Uint8Array(REC).fill(missing ? 255 : 1) };
      if (cmd === FLASH_READ) {
        const offset = at * FLASH_BLOCK - SLOT_BASE;
        const start = offset % SLOT_BYTES;
        return { data: slots[Math.floor(offset / SLOT_BYTES)].slice(start, start + FLASH_BLOCK) };
      }
      if (cmd === APP_ERASE) {
        assert.equal(at, 4);
        assert.ok(downloads.length);
        spectrum.fill(255);
        erased++;
      } else {
        assert.equal(cmd, APP_WRITE);
        spectrum.set(data, at);
      }
      return { data: new Uint8Array() };
    }
  };
  await assert.rejects(() => writeWatch(link, config, () => {}), /Channel 1 is empty/);
  assert.equal(erased, 0);
  missing = false;
  assert.equal(await writeWatch(link, config, () => {}), true);
  assert.ok(sameBytes(downloads[0].data, previous));
  assert.equal(appSlotName(spectrum), "RADIO WATCH");
  assert.ok(sameBytes(spectrum.subarray(DRAFTS_OFFSET), config));
  assert.equal(slots[0][100], 7);
  assert.equal(await writeWatch(link, config, () => {}), false);
  assert.equal(erased, 1);
`));

test("an SSTV picture goes into the app's own slot and nowhere else", () => run(`
  assert.equal(crc16(new TextEncoder().encode("123456789")), 0x31C3);   // the check the radio's app makes
  const rgba = new Uint8ClampedArray(160 * 120 * 4).fill(255);
  for (let i = 0; i < 160 * 120; i++) rgba.set(i % 160 < 80 ? [255, 0, 0] : [20, 90, 200], i * 4);
  const picture = encodePicture(rgba, "My dög.final.jpeg", -12);
  assert.equal(picture.length, 24032);
  assert.deepEqual([...picture.subarray(0, 6)], [83, 83, 84, 49, 244, 255]);
  assert.deepEqual([picture[32], picture[32 + 19200], picture[32 + 21600]], [81, 240, 90]);   // red in BT.601
  const back = decodePicture(picture);
  assert.equal(back.name, "MY D G.FINAL");
  assert.equal(back.slant, -12);
  for (const x of [3, 120]) for (let c = 0; c < 3; c++) assert.ok(Math.abs(back.rgba[(160 * 60 + x) * 4 + c] - rgba[(160 * 60 + x) * 4 + c]) <= 3);
  assert.throws(() => encodePicture(rgba, "", 301), /Slant/);
  const torn = picture.slice(); torn[900] ^= 1;
  assert.equal(decodePicture(torn), null);

  const app = bundledApps().find(a => a.name === "SSTV");
  assert.ok(app.size <= SSTV_OFFSET && app.tail === SSTV_TAIL);
  const slots = Array.from({ length: SLOT_COUNT }, () => new Uint8Array(SLOT_BYTES).fill(255));
  const erased = [];
  const link = { async send(cmd, at, data) {
    if (cmd === FLASH_READ) {
      const offset = at * FLASH_BLOCK - SLOT_BASE, start = offset % SLOT_BYTES;
      return { data: slots[Math.floor(offset / SLOT_BYTES)].slice(start, start + FLASH_BLOCK) };
    }
    if (cmd === APP_ERASE) { assert.ok(downloads.length); erased.push(at); slots[at].fill(255); }
    else { assert.equal(cmd, APP_WRITE); slots[erased.at(-1)].set(data, at); }
    return { data: new Uint8Array() };
  } };
  await assert.rejects(() => writePicture(link, picture, () => {}), /Apps & firmware page first/);
  assert.equal(erased.length, 0);
  slots[6].set(app.bytes);
  assert.equal(await writePicture(link, picture, () => {}), true);
  assert.deepEqual([...erased], [6]);
  assert.ok(sameBytes(slots[6].subarray(0, app.size), app.bytes));
  assert.ok(sameBytes(slots[6].subarray(SSTV_OFFSET, SSTV_OFFSET + SSTV_BYTES), picture));
  assert.equal(await writePicture(link, picture, () => {}), false);
  assert.equal(erased.length, 1);
`));

test("Satellite RX predicts timed passes and packs signed Doppler correction", () => run(`
  const tle = "1 25544U 98067A   26311.20783432  .00014294  00000+0  26479-3 0  9992\\n"
    + "2 25544  51.6321 312.3516 0007247 357.8301   2.2655 15.49235271593925";
  const now = Date.UTC(2026, 10, 8, 4) / 1000 - SECONDS_2000;
  const options = { name: "ISS", hz: 437800000, lat: 12.15, lon: -68.27, alt: 0, wide: true, tle };
  const { bytes, passes } = predictSatellite(options, now);
  assert.equal(String.fromCharCode(...bytes.subarray(0, 4)), "SRX1");
  assert.equal(bytes.length, SAT_PLAN_BYTES);
  assert.equal(bytes[4], passes.length);
  assert.ok(passes.length >= 3);
  assert.ok(passes.every(p => p.start >= now && p.end <= now + 48 * 3600 && p.peak >= 10));
  assert.ok(passes.every(p => p.points[0][2] > 0 && p.points.at(-1)[2] < 0));
  const view = new DataView(bytes.buffer);
  assert.equal(view.getInt16(SAT_PLAN_HEADER + 16, true), passes[0].points[0][2]);
  assert.equal(view.getUint16(SAT_PLAN_BYTES - 2), crc16(bytes.subarray(0, SAT_PLAN_BYTES - 2)));
  assert.throws(() => predictSatellite(options, now + 15 * 86400), /stale/);
  assert.throws(() => predictSatellite({ ...options, tle: tle.slice(0, -1) + "0" }, now), /checksums/);
`));

test("all built-in RTTTL tunes fit the radio", () => run(`
  assert.equal(Object.keys(TUNE_PRESETS).length, 21);
  for (const preset of Object.values(TUNE_PRESETS)) {
    const tune = importRtttl(preset);
    assert.ok(tune.length > 0);
    assert.ok(tune.split("\\n").length <= 48);
    const encoded = parseBootTune(tune);
    assert.equal(encoded.length, TUNE_BYTES);
    assert.ok(encoded.some(byte => byte !== 0));
  }
`));

test("MIDI import respects tempo and running status", () => run(`
  const midi = Uint8Array.from([
    77,84,104,100, 0,0,0,6, 0,0, 0,1, 0,96,
    77,84,114,107, 0,0,0,18,
    0,0xff,0x51,3,0x07,0xa1,0x20,
    0,0x90,69,100, 96,69,0,
    0,0xff,0x2f,0
  ]);
  assert.equal(importMidi(midi.buffer), "25, 17");
  assert.throws(() => importMidi(midi.slice(0, 18).buffer), /track|Truncated/);
`));

test("legacy firmware gates themes and background, and verifies the shared artwork", () => run(`
  port = new AppearanceRadio(false);
  await readAppearance();
  assert.equal(appearance.independent, false);
  assert.ok($("radioTheme").disabled && $("backgroundFile").disabled);
  assert.equal(appearance.startup, appearance.background);
  pendingArt.background = { bytes: new Uint8Array(ART_BYTES), name: "unsupported" };
  await writeAppearance();
  assert.equal(port.artWrites.length, 0);
  assert.match($("appearanceStatus").textContent, /shared artwork/);
  const pixels = new Uint8Array(ART_BYTES).fill(0x31);
  pendingArt = { startup: { bytes: pixels, name: "startup" } };
  await writeAppearance();
  assert.ok(sameBytes(port.startup, pixels));
  assert.equal(port.artWrites.length, 80);
  assert.ok(port.artWrites.every(kind => kind === "startup"));
  assert.equal(downloads.length, 1);
  assert.equal(loadAppearanceBackup(JSON.parse(downloads[0].data)).images.startup.bytes[0], 0x27);
`));

test("extended firmware changes the background and theme independently", () => run(`
  port = new AppearanceRadio(true);
  await readAppearance();
  assert.equal(appearance.theme, 1);
  assert.equal($("radioTheme").disabled, false);
  const original = port.settings.slice();
  $("radioTheme").value = "2";
  const pixels = new Uint8Array(ART_BYTES).fill(0x77);
  pendingArt = { background: { bytes: pixels, name: "background" } };
  await writeAppearance();
  assert.ok(sameBytes(port.background, pixels));
  assert.ok(port.startup.every(byte => byte === 0x27));
  original[BOOT_THEME_BYTE] = 42;
  assert.ok(sameBytes(port.settings, original));
  assert.equal(port.settingsWrites, 1);
  const backup = loadAppearanceBackup(JSON.parse(downloads[0].data));
  assert.equal(backup.theme, 1);
  assert.equal(backup.images.background.bytes[0], 0x19);
`));

test("read-back detects corrupted artwork and leaves the backup available", () => run(`
  port = new AppearanceRadio(true);
  await readAppearance();
  port.corruptArtwork = true;
  pendingArt = { startup: { bytes: new Uint8Array(ART_BYTES), name: "startup" } };
  await writeAppearance();
  assert.match($("appearanceStatus").textContent, /Read-back failed/);
  assert.equal(downloads.length, 1);
  assert.ok(pendingArt.startup);
`));

test("an asynchronous backup failure stops before any radio write", () => run(`
  port = new AppearanceRadio(true);
  await readAppearance();
  pendingArt = { startup: { bytes: new Uint8Array(ART_BYTES), name: "startup" } };
  saveFile = async () => { throw new Error("Could not save the backup"); };
  await writeAppearance();
  assert.match($("appearanceStatus").textContent, /Could not save the backup/);
  assert.equal(port.artWrites.length, 0);
  assert.equal(port.settingsWrites, 0);
  assert.ok(pendingArt.startup);
`));

test("the last partial sector verifies channel 1000 without requesting reserved records", () => run(`
  const table = new Uint8Array(TABLE_BYTES).fill(0xFF);
  table[TABLE_BYTES - REC] = 0x12;
  port = new FakeRadio(new Uint8Array(TABLE_BYTES).fill(0xFF));
  await withLink(async link => {
    assert.equal((await writeSectors(link, table, [7])).length, 0);
    await link.end();
  });
  assert.equal(port.writes, 104);
  assert.ok(sameBytes(port.flash.subarray(0, TABLE_BYTES), table));
`));

test("startup tune edits preserve other settings and back up the old tune", () => run(`
  port = new AppearanceRadio(false);
  port.settings[BOOT_THEME_BYTE] = 2;
  port.settings[BOOT_SOUND_BYTE] = 1;
  await readAppearance();
  const original = port.settings.slice();
  $("bootTune").value = "20, 4\\n0, 1\\n32, 6";
  tuneDirty = true;
  $("bootSound").value = "0";
  await writeAppearance();
  assert.equal(port.settingsWrites, 1);
  original[BOOT_SOUND_BYTE] = 0;
  original.set(parseBootTune("20, 4\\n0, 1\\n32, 6"), TUNE_OFFSET);
  assert.ok(sameBytes(port.settings, original));
  const backup = loadAppearanceBackup(JSON.parse(downloads[0].data));
  assert.equal(backup.sound, 1);
  assert.equal(backup.tune.length, TUNE_BYTES);
  assert.throws(() => parseBootTune("46, 1"), /note 0/);
  assert.throws(() => parseBootTune("1, 0"), /duration/);
`));

test("sun mode preserves the startup display setting", () => run(`
  port = new AppearanceRadio(true);
  await readAppearance();
  $("radioTheme").value = "3";
  await writeAppearance();
  assert.equal(port.settings[BOOT_THEME_BYTE], 14);
  assert.equal(port.settingsWrites, 1);
  assert.equal(loadAppearanceBackup(JSON.parse(downloads[0].data)).theme, 1);
`));

test("white backgrounds are committed and backups can clear them", () => run(`
  port = new AppearanceRadio(true);
  port.background.fill(0xFF);
  port.backgroundPresent = false;
  await readAppearance();
  pendingArt = { background: { bytes: new Uint8Array(ART_BYTES).fill(0xFF), name: "white" } };
  await writeAppearance();
  assert.equal(port.backgroundPresent, true);
  const backup = loadAppearanceBackup(JSON.parse(downloads[0].data));
  assert.equal(backup.backgroundPresent, false);
  assert.equal(backup.images.background.bytes[0], 0xFF);
  pendingBackgroundClear = true;
  await writeAppearance();
  assert.equal(port.backgroundPresent, false);
`));

test("failed background verification leaves it inactive", () => run(`
  port = new AppearanceRadio(true);
  await readAppearance();
  port.corruptArtwork = true;
  pendingArt = { background: { bytes: new Uint8Array(ART_BYTES), name: "background" } };
  await writeAppearance();
  assert.match($("appearanceStatus").textContent, /Read-back failed/);
  assert.equal(port.backgroundPresent, false);
  assert.equal(downloads.length, 1);
`));

test("theme backups preserve the last dark palette when restoring Sun", () => run(`
  port = new AppearanceRadio(true);
  port.settings[BOOT_THEME_BYTE] = 0x2E;
  await readAppearance();
  $("radioTheme").value = "1";
  await writeAppearance();
  assert.equal(port.settings[BOOT_THEME_BYTE], 0x16);
  const backup = loadAppearanceBackup(JSON.parse(downloads[0].data));
  assert.equal(backup.theme, 3);
  assert.equal(backup.darkTheme, 2);
  $("radioTheme").value = String(backup.theme);
  pendingDarkTheme = backup.darkTheme;
  await writeAppearance();
  assert.equal(port.settings[BOOT_THEME_BYTE], 0x2E);
`));

/* A radio with nine app slots that answers FLASH_READ, APP_ERASE and APP_WRITE like the firmware. */
const SLOT_LINK = `
  function slotRadio(names = []) {
    const slots = Array.from({ length: SLOT_COUNT }, () => new Uint8Array(SLOT_BYTES).fill(255));
    names.forEach((name, slot) => { if (name) slots[slot].set(catalogApp(name).bytes); });
    const log = [];
    let target = -1;
    const link = {
      async send(cmd, at, data) {
        if (cmd === FLASH_READ) {
          const offset = at * FLASH_BLOCK - SLOT_BASE, slot = Math.floor(offset / SLOT_BYTES), start = offset % SLOT_BYTES;
          return { data: slots[slot].slice(start, start + FLASH_BLOCK) };
        }
        if (cmd === APP_ERASE) {
          assert.ok(downloads.length, "the backup must be saved before the first erase");
          target = at; slots[at].fill(255); log.push("erase " + at);
        } else {
          assert.equal(cmd, APP_WRITE);
          assert.equal(data.length, APP_BLOCK);
          slots[target].set(data, at); log.push("write " + target + ":" + at);
        }
        return { data: new Uint8Array() };
      },
    };
    return { slots, log, link };
  }
`;

test("the bundled catalog parses, and presets keep installed apps where they are", () => run(`
  const names = appCatalog().map(a => a.name);
  for (const name of STANDARD_APPS) assert.ok(names.includes(name), name);
  assert.equal(new Set(appCatalog().map(a => a.hash)).size, 1, "every bundled app targets one firmware build");
  assert.ok(appCatalog().every(a => a.size + a.tail <= SLOT_BYTES));
  const state = Array.from({ length: SLOT_COUNT }, () => ({ name: "", size: 0, hash: 0, empty: true, unknown: false }));
  state[6] = { name: "TEXT", size: 7000, hash: 1, empty: false, unknown: false };
  state[2] = { name: "ARCADE", size: 19000, hash: 1, empty: false, unknown: false };
  const plan = presetPlan(STANDARD_APPS, state);
  assert.equal(plan[6], "app:TEXT", "TEXT stays in its slot so its drafts survive");
  assert.equal(plan.filter(p => p.startsWith("app:")).length, 9);
  assert.equal(new Set(plan).size, 9);
  assert.deepEqual(presetPlan([], state), ["app:SETTINGS", ...Array(SLOT_COUNT - 1).fill("empty")], "SETTINGS is always part of a preset");
  const dup = Array(SLOT_COUNT).fill("keep");
  dup[0] = "app:TEXT";
  assert.match(checkSlotPlan(dup, state).errors[0], /TEXT would be in slots 1 and 7/);
  assert.match(checkSlotPlan(dup, state).notes.join(" "), /different firmware/);
`));

test("writing apps backs up changed slots once, keeps app data on updates and empties slots", () => run(`
  ${SLOT_LINK}
  const { slots, log, link } = slotRadio(["SETTINGS", "TEXT", "SPECTRUM", "FM"]);
  slots[1].set(encodeDrafts("OK\\nON MY WAY"), DRAFTS_OFFSET);       // TEXT drafts in its tail
  slots[3][SLOT_BYTES - 1] = 0x42;                                    // stray byte in FM's slot
  const before = slots.map(s => s.slice());
  slotPlan = ["keep", "app:TEXT", "empty", "app:ARCADE", "keep", "app:RADIO WATCH", "keep", "keep", "keep"];
  const result = await applySlotPlan(link, () => {});
  assert.deepEqual(result.written, [2, 3, 5]);
  assert.equal(downloads.length, 1);
  const saved = unpackSlotBackup(downloads[0].data);
  assert.deepEqual(Object.keys(saved).map(Number), [2, 3, 5]);
  assert.ok(sameBytes(saved[3], before[3]));
  assert.ok(sameBytes(slots[0], before[0]) && sameBytes(slots[1], before[1]), "unchanged slots are left alone");
  assert.ok(slots[2].every(b => b === 255));
  assert.equal(appSlotName(slots[3]), "ARCADE");
  assert.equal(slots[3][SLOT_BYTES - 1], 255, "a different app doesn't inherit the old slot's data");
  assert.equal(appSlotName(slots[5]), "RADIO WATCH");
  const firstWrite = log.findIndex(l => l.startsWith("write 3"));
  assert.equal(log.filter(l => l.startsWith("write 3")).at(-1), "write 3:0", "the header goes last");
  assert.ok(firstWrite > log.indexOf("erase 3"));
  assert.deepEqual(result.state.map(s => s.name), ["SETTINGS", "TEXT", "", "ARCADE", "", "RADIO WATCH", "", "", ""]);
  // An update of the same app keeps its data tail.
  const old = slots[1].slice();
  old.fill(0, 200, 300);                                              // pretend an older TEXT build
  slots[1].set(old);
  slotPlan = Array(SLOT_COUNT).fill("keep"); slotPlan[1] = "app:TEXT";
  const again = await applySlotPlan(link, () => {});
  assert.deepEqual(again.written, [1]);
  assert.equal(decodeDrafts(slots[1].subarray(DRAFTS_OFFSET)).join("|"), "OK|ON MY WAY");
  assert.ok(sameBytes(slots[1].subarray(0, catalogApp("TEXT").size), catalogApp("TEXT").bytes));
  // Nothing to do writes nothing and saves no backup.
  const count = downloads.length;
  assert.deepEqual((await applySlotPlan(link, () => {})).written, []);
  assert.equal(downloads.length, count);
  // A backup restores exactly.
  slotBackups = unpackSlotBackup(downloads[0].data);
  slotPlan = Array(SLOT_COUNT).fill("keep");
  for (const s of Object.keys(slotBackups)) slotPlan[s] = "backup";
  await applySlotPlan(link, () => {});
  for (const s of [2, 3, 5]) assert.ok(sameBytes(slots[s], before[s]), "slot " + s);
`));

test("SETTINGS is permanent: its slot can only be kept or updated", () => run(`
  ${SLOT_LINK}
  const { slots, log, link } = slotRadio(["TEXT", "", "SETTINGS", "FM"]);
  const before = slots.map(s => s.slice());
  slotBackups = { 2: slots[3].slice() };
  for (const choice of ["empty", "app:ARCADE", "backup"]) {
    slotPlan = Array(SLOT_COUNT).fill("keep"); slotPlan[2] = choice;
    // The page may not have read the slots yet: the write reads them itself and must still refuse.
    await assert.rejects(() => applySlotPlan(link, () => {}), /SETTINGS is permanent.*slot 3/, choice);
  }
  // Moving it would erase the working copy first, so that is refused too.
  slotPlan = Array(SLOT_COUNT).fill("keep"); slotPlan[2] = "app:ARCADE"; slotPlan[5] = "app:SETTINGS";
  await assert.rejects(() => applySlotPlan(link, () => {}), /SETTINGS is permanent/);
  assert.equal(log.length, 0); assert.equal(downloads.length, 0);
  slots.forEach((s, i) => assert.ok(sameBytes(s, before[i])));
  // The menus for that slot offer nothing else; other slots don't offer SETTINGS.
  slotState = await readSlotState(link);
  assert.deepEqual(slotOffers(2).apps.map(a => a.name), ["SETTINGS"]);
  assert.equal(slotOffers(2).empty, false);
  assert.equal(slotOffers(0).empty, true);
  assert.ok(slotOffers(0).apps.length > 5 && !slotOffers(0).apps.some(a => a.name === "SETTINGS"));
  // Clearing the radio leaves SETTINGS where it is, and it can still be updated.
  slotPlan = presetPlan([]);
  assert.equal(slotPlan[2], "app:SETTINGS");
  slots[2][200] ^= 1;
  const result = await applySlotPlan(link, () => {});
  assert.deepEqual(result.written, [0, 2, 3]);
  assert.deepEqual(result.state.map(s => s.name).filter(Boolean), ["SETTINGS"]);
  assert.ok(sameBytes(slots[2], before[2]));
`));

test("a radio without SETTINGS gets it back before other apps are written", () => run(`
  ${SLOT_LINK}
  const { slots, log, link } = slotRadio(["TEXT"]);
  slotState = await readSlotState(link);
  slotPlan = Array(SLOT_COUNT).fill("keep"); slotPlan[1] = "app:FM";
  await assert.rejects(() => applySlotPlan(link, () => {}), /SETTINGS is permanent.*Choose a slot/);
  assert.equal(log.length, 0);
  slotPlan = lockSettings(slotPlan, slotState);
  assert.deepEqual(slotPlan.slice(0, 4), ["keep", "app:FM", "app:SETTINGS", "keep"]);
  const { state } = await applySlotPlan(link, () => {});
  assert.deepEqual(state.map(s => s.name).slice(0, 4), ["TEXT", "FM", "SETTINGS", ""]);
  // A plan made before reading is put right once the radio's own SETTINGS slot is known.
  assert.deepEqual(lockSettings(["app:SETTINGS", "keep", "empty", "app:ARCADE", ...Array(5).fill("keep")], state).slice(0, 4),
    ["keep", "keep", "keep", "app:ARCADE"]);
  // No free slot: the plan is left alone and the check explains it.
  const full = Array.from({ length: SLOT_COUNT }, (_, i) => ({ name: "APP" + i, size: 10, hash: 1, empty: false, unknown: false }));
  assert.deepEqual(lockSettings(Array(SLOT_COUNT).fill("keep"), full), Array(SLOT_COUNT).fill("keep"));
`));

test("a plan that installs an app twice is refused before anything is erased", () => run(`
  ${SLOT_LINK}
  const { log, link } = slotRadio(["SETTINGS", "TEXT"]);
  slotPlan = Array(SLOT_COUNT).fill("keep"); slotPlan[4] = "app:TEXT";
  await assert.rejects(() => applySlotPlan(link, () => {}), /TEXT would be in slots 2 and 5/);
  assert.equal(log.length, 0);
  assert.equal(downloads.length, 0);
`));

test("firmware files are checked like flash_bf.py and the bundled baseline matches its SHA-256", () => run(`
  const bundled = JSON.parse(BUNDLED_FIRMWARE);
  const bytes = fromBase64(bundled.b64);
  assert.equal(await sha256Hex(bytes), bundled.sha256);
  const region = parseBf(bytes);
  assert.equal(region.length, bytes.length - 16);
  const bad = bytes.slice(); bad[0] = 2;
  assert.throws(() => parseBf(bad), /single application/);
  const badReset = bytes.slice(); badReset.set([0, 0, 0, 0], 20);
  assert.throws(() => parseBf(badReset), /start address/);
  assert.throws(() => parseBf(new Uint8Array(10)), /too short/);
`));

test("the bootloader flasher sends every page in order, skips echoes and stops on an error", () => run(`
  class FakeBootloader {
    constructor(failAt = -1) { this.pages = []; this.cmds = []; this.failAt = failAt; this.rx = []; }
    get writable() { const self = this; return this._w || (this._w = new WritableStream({ write(c) { self.feed(c); } })); }
    get readable() { const self = this; return this._r || (this._r = new ReadableStream({ start(c) { self.ctrl = c; } })); }
    async open() { this._w = null; this._r = null; void this.writable; void this.readable; this.isOpen = true; }
    async setSignals() {}
    async close() { this.isOpen = false; }
    send(bytes) { if (this.isOpen) this.ctrl.enqueue(Uint8Array.from(bytes)); }
    feed(chunk) {
      this.rx.push(...chunk);
      while (this.rx.length >= 8) {
        if (this.rx[0] !== BOOT_HEADER) { this.rx.shift(); continue; }
        const n = this.rx[3] << 8 | this.rx[4];
        if (this.rx.length < 8 + n) return;
        const f = this.rx.splice(0, 8 + n);
        assert.equal(f.at(-1), BOOT_FOOTER);
        assert.equal(f[5 + n] << 8 | f[6 + n], crc16(f.slice(1, 5 + n)));
        this.send(f);                                  // the bootloader echoes every frame
        const [cmd, args] = [f[1], f[2]];
        this.cmds.push(cmd);
        if (cmd === BOOT_UPDATE) {
          assert.equal(args, this.pages.length);
          this.pages.push(f.slice(5, 5 + n));
        }
        const status = cmd === BOOT_UPDATE && args === this.failAt ? 0xE3 : BOOT_ACK;
        const head = cmd === BOOT_UPDATE && status !== BOOT_ACK ? [0xE3, 0, 0, 0] : [cmd, status, 0, 0];
        const c = crc16(head);
        this.send([BOOT_HEADER, ...head, c >> 8, c & 255, BOOT_FOOTER]);
      }
    }
  }
  const region = Uint8Array.from({ length: 2500 }, (_, i) => i * 7 & 255);
  const progress = [];
  const boot = new FakeBootloader();
  assert.equal(await flashFirmware(boot, region, f => progress.push(f)), 3);
  assert.deepEqual(boot.cmds, [BOOT_HANDSHAKE, BOOT_PACKAGES, BOOT_UPDATE, BOOT_UPDATE, BOOT_UPDATE, BOOT_END]);
  assert.equal(boot.pages.length, 3);
  assert.ok(boot.pages.every(p => p.length === BOOT_CHUNK));
  const sent = new Uint8Array(3 * BOOT_CHUNK); boot.pages.forEach((p, i) => sent.set(p, i * BOOT_CHUNK));
  assert.ok(sameBytes(sent.subarray(0, region.length), region));
  assert.ok(sent.subarray(region.length).every(b => b === 0));
  assert.equal(progress.at(-1), 1);
  const failing = new FakeBootloader(1);
  await assert.rejects(() => flashFirmware(failing, region), /couldn't write its flash/);
  assert.ok(!failing.cmds.includes(BOOT_END), "a failed page never sends the restart");
`));

// Loadable themes: four of the library's themes live on the radio.
const rustDefaults = fs.readFileSync(path.resolve(__dirname, "../firmware-source/src/ui/theme.rs"), "utf8")
  .match(/static THEMES[\s\S]*?\n\];/)[0].match(/c\(\d+, \d+, \d+\)/g).map(c => c.match(/\d+/g).map(Number));

test("the default theme set is the one built into the firmware", () => run(`
  const rust = ${JSON.stringify(rustDefaults)};
  assert.equal(rust.length, 40);
  const set = defaultThemes();
  for (let slot = 0; slot < 4; slot++) {
    for (let color = 0; color < 10; color++) {
      const [r, g, b] = rust[slot * 10 + color];
      const word = (r >> 3) << 11 | (g >> 2) << 5 | b >> 3;
      assert.equal(set[slot][color * 2] | set[slot][color * 2 + 1] << 8, word, "slot " + slot + " color " + color);
    }
  }
  assert.deepEqual(Array.from(set, themeName), ["NIGHT OPS", "RECON", "NAVAL", "LIGHT"]);
`));

test("every library theme stays readable in the screen's 16-bit color", () => run(`
  const light = ([r, g, b]) => [r & 0xF8, g & 0xFC, b & 0xF8].map(v => v / 255)
    .map(v => v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)
    .reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
  const contrast = (a, b) => { const [x, y] = [light(a), light(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
  assert.equal(THEME_LIBRARY.length, 14);
  for (const { name, colors: c } of THEME_LIBRARY) {
    for (const back of ["bg", "card", "card_hi"]) assert.ok(contrast(c.text, c[back]) >= 4, name + " text on " + back);
    for (const key of ["accent", "alert"]) assert.ok(contrast(c[key], c.card) >= 3, name + " " + key + " on card");
    assert.ok(name.length <= 12 && /^[A-Z ]+$/.test(name));
  }
`));

test("a theme set survives packing and rejects damage", () => run(`
  const set = [0, 2, 3, 1].map(i => themeRecord(THEME_LIBRARY[i]));
  const bytes = packThemeSet(set);
  assert.equal(bytes.length, 132);
  assert.deepEqual(Array.from(unpackThemeSet(bytes), themeName), ["DARK", "HI CONTRAST", "NIGHT RED", "LIGHT"]);
  assert.equal(unpackThemeSet(new Uint8Array(132).fill(255)), null);
  bytes[128] ^= 1;
  assert.equal(unpackThemeSet(bytes), null);
`));

test("reading appearance shows which themes are loaded", () => run(`
  port = new AppearanceRadio(true);
  await readAppearance();
  assert.deepEqual(Array.from(appearance.themes, themeName), ["NIGHT OPS", "RECON", "NAVAL", "LIGHT"]);
  port.themes.set(packThemeSet([4, 3, 0, 2].map(i => themeRecord(THEME_LIBRARY[i]))));
  await readAppearance();
  assert.deepEqual(Array.from(appearance.themes, themeName), ["NIGHT OPS", "NIGHT RED", "DARK", "HI CONTRAST"]);
`));

test("firmware without loadable themes keeps the rest of the dialog working", () => run(`
  port = new AppearanceRadio(true);
  port.themes = null;
  await readAppearance();
  assert.equal(appearance.themes, null);
  $("radioTheme").value = "2";
  await writeAppearance();
  assert.match($("appearanceStatus").textContent, /verified/);
  assert.equal((port.settings[BOOT_THEME_BYTE] >> 2) & 3, 2);
`));

test("choosing a theme that is already loaded swaps the two places", () => run(`
  port = new AppearanceRadio(true);
  await readAppearance();
  chooseTheme(0, themeKey(themeRecord(THEME_LIBRARY[5]))); // Recon, now in place 1
  assert.deepEqual(Array.from(pendingThemes, themeName), ["RECON", "NIGHT OPS", "NAVAL", "LIGHT"]);
  chooseTheme(2, themeKey(themeRecord(THEME_LIBRARY[0])));
  assert.deepEqual(Array.from(pendingThemes, themeName), ["RECON", "NIGHT OPS", "DARK", "LIGHT"]);
  chooseTheme(2, themeKey(themeRecord(THEME_LIBRARY[6])));
  chooseTheme(0, themeKey(themeRecord(THEME_LIBRARY[4])));
  assert.equal(pendingThemes, null, "back to what the radio has, so nothing to write");
`));

test("loaded themes are backed up, written and read back without touching settings", () => run(`
  port = new AppearanceRadio(true);
  const settings = port.settings.slice();
  await readAppearance();
  chooseTheme(1, themeKey(themeRecord(THEME_LIBRARY[3])));
  await writeAppearance();
  assert.match($("appearanceStatus").textContent, /verified/);
  assert.equal(port.themeWrites, 1);
  assert.equal(port.settingsWrites, 0);
  assert.ok(sameBytes(port.settings, settings));
  assert.deepEqual(Array.from(unpackThemeSet(port.themes), themeName), ["NIGHT OPS", "NIGHT RED", "NAVAL", "LIGHT"]);
  assert.deepEqual(Array.from(appearance.themes, themeName), ["NIGHT OPS", "NIGHT RED", "NAVAL", "LIGHT"]);
  assert.equal(pendingThemes, null);
  const backup = loadAppearanceBackup(JSON.parse(downloads[0].data));
  assert.deepEqual(Array.from(backup.themes, themeName), ["NIGHT OPS", "RECON", "NAVAL", "LIGHT"]);
  assert.throws(() => loadAppearanceBackup({ format: "baofeng-custom-cps-appearance-v1", themes: btoa("short") }), /themes/);
`));

test("a theme set that reads back wrong is reported", () => run(`
  port = new AppearanceRadio(true);
  await readAppearance();
  port.corruptThemes = true;
  chooseTheme(1, themeKey(themeRecord(THEME_LIBRARY[3])));
  await writeAppearance();
  assert.match($("appearanceStatus").textContent, /Themes failed read-back/);
  assert.equal(downloads.length, 1);
`));

// One 168-byte settings record is shared by Radio settings, Side keys, Startup tone and Appearance.
const firmware = path.resolve(__dirname, "../firmware-source");
const keyFn = fs.readFileSync(path.join(firmware, "src/app/keyfn.rs"), "utf8");
const settingsApp = fs.readFileSync(path.join(firmware, "apps/settings/common.rs"), "utf8");

test("side key menus offer exactly the codes this firmware runs", () => {
  // from_u8 in keyfn.rs, with POWER_CODE and TEXT_CODE resolved.
  const consts = Object.fromEntries([...keyFn.matchAll(/const (\w+): u8 = (\d+);/g)].map(m => [m[1], Number(m[2])]));
  const arms = keyFn.slice(keyFn.indexOf("fn from_u8")).split("_ => KeyFunction::None")[0];
  const codes = [...arms.matchAll(/^\s*(\w+) => KeyFunction::(\w+),/gm)].map(m => Number(consts[m[1]] ?? m[1])).sort((a, b) => a - b);
  assert.equal(codes.length, 11);
  const labels = Object.fromEntries([...settingsApp.match(/fn key_function_label[\s\S]*?\n}/)[0].matchAll(/(\d+) => "([^"]+)"/g)].map(m => [m[1], m[2]]));
  return run(`
    const codes = ${JSON.stringify(codes)}, labels = ${JSON.stringify(labels)};
    assert.deepEqual(keyChoices("short").map(f => f.code).sort((a, b) => a - b), [0, ...codes]);
    assert.ok(!keyChoices("long").some(f => f.code === 4), "the repeater tone only works while a short-press key is held");
    for (const code of codes) {
      const f = KEY_FUNCTIONS.find(f => f.code === code);
      assert.equal(f.menu, labels[code]);
      assert.ok(f.name && f.about);
    }
  `);
});

test("settings decode like the firmware and change only their own bytes", () => run(`
  const record = Uint8Array.from({ length: SETTINGS_BYTES }, (_, i) => (i * 37 + 11) & 255);
  record.set([3, 1, 0, 0, 2, 1, 0, 5, 8, 1, 2, 7, 2, 1, 0xFE, 1, 3, 2, 0, 4, 5], 0);
  record.set([5, 0, 8, 11, 6, 0], 23);
  record[30] = 0xEE; record[31] = 1; record[66] = 40;
  const expected = { sql: 3, tot: 8, dual: 1, rit: -2, backlight: 3, autolock: 2, roger: 2, mic: 40, s1short: 5, s2long: 11, bandlong: 0, bootscreen: 2 };
  for (const [key, value] of Object.entries(expected)) assert.equal(settingValue(key, record), value, key);
  const before = record.slice();
  for (const field of SETTING_FIELDS) {
    if (field.kind === "location") continue;
    const now = settingValue(field.key, record);
    const other = field.kind === "switch" ? 1 - now : now === field.min ? field.min + 1 : field.min;
    const next = applySettingEdits(record, { [field.key]: other });
    assert.equal(settingValue(field.key, next), other, field.key);
    const touched = [...next.keys()].filter(i => next[i] !== record[i]);
    assert.deepEqual(touched, field.key === "bootscreen" ? [30, 31] : [field.at], field.key);
    assert.throws(() => applySettingEdits(record, { [field.key]: field.max + 1 }), /can't be/);
  }
  assert.ok(sameBytes(record, before), "the record passed in is left alone");
  // The startup screen shares its byte with the theme, and None silences the startup sound as the radio does.
  assert.equal(applySettingEdits(record, { bootscreen: 1 })[30], 0xED);
  assert.equal(applySettingEdits(record, { bootscreen: 0 })[31], 0);
  // Location: 1e-5 degrees, or not set.
  const placed = applySettingEdits(record, { lat: 40.6892, lon: -74.0445 });
  assert.equal(new DataView(placed.buffer).getInt32(32, true), 4068920);
  assert.equal(new DataView(placed.buffer).getInt32(36, true), -7404450);
  assert.equal(settingValue("lon", placed), -74.0445);
  assert.equal(settingValue("lat", applySettingEdits(placed, { lat: null })), null);
  assert.throws(() => applySettingEdits(record, { lat: 91 }), /can't be/);
  // Never offered: battery calibration.
  assert.ok(!SETTING_FIELDS.some(f => [21, 22].includes(f.at)));
`));

test("the band lock is set here, and the TX blocked tag follows it", () => run(`
  const radioSource = ${JSON.stringify(fs.readFileSync(path.join(firmware, "src/device/radio.rs"), "utf8"))};
  const names = ["Ce", "Fcc", "Gb", "Mhz430", "Mhz438", "Pmr", "GmrsFrsMurs", "Ca"];
  names.forEach((name, i) => {                              // the same plans as the firmware
    const at = radioSource.indexOf("BandLock::" + name + " =>", radioSource.indexOf("fn tx_ranges"));
    const body = radioSource.slice(at, radioSource.indexOf("])", at));
    const ranges = [...body.matchAll(/r\\((\\d[\\d_]*), (\\d[\\d_]*)\\)/g)].map(m => [1, 2].map(k => Number(m[k].replaceAll("_", ""))));
    assert.deepEqual(BAND_LOCKS[i][1].map(r => r.map(Math.round)), ranges, name);
  });
  const on = freq => txAllowed({ freq, duplex: "", offset: "0" });
  radioChoice = "ar5rm";
  assert.ok(["137.000", "156.800", "173.900", "223.500", "446.100", "519.900"].every(on), "unlocked");
  assert.ok(!["121.500", "136.000", "136.975", "225.000", "243.000", "259.900"].some(on), "airband");
  assert.ok(!["300.000", "530.000"].some(on), "no power calibration there");
  const allowed = [...${JSON.stringify(fs.readFileSync(path.join(firmware, "src/device/tx_bands.rs"), "utf8"))}.split("cfg(test)")[0].matchAll(/(\\d[\\d_]+)\\.\\.=(\\d[\\d_]+)/g)];
  assert.deepEqual(TX_BANDS.map(r => r.map(Math.round)), allowed.map(m => [1, 2].map(k => Number(m[k].replaceAll("_", "")))), "the firmware's limits");
  settingEdits.bandlock = 5;
  assert.ok(on("446.100") && !on("146.520"));
  settingEdits.bandlock = 8; assert.ok(!on("446.100"));
  settingEdits = {};
  settingsRecord = new Uint8Array(168); settingsRecord[29] = 9; assert.ok(on("156.800"));
  assert.equal(applySettingEdits(new Uint8Array(168), { bandlock: 9 })[29], 9);
  settingsRecord = null;
  for (const id in RADIOS) assert.equal(RADIOS[id].settings.some(f => f.key === "bandlock"), ["ar5rm", "uv21r"].includes(id), id);
  radioChoice = "uv5rm"; assert.ok(!on("156.800"));
`));

test("a radio starts with the transmit block it was left with", () => {
  const app = fs.readFileSync(path.join(firmware, "src/app/mod.rs"), "utf8");
  assert.ok(!/tx_forbid: true/.test(app));
});

test("settings ranges match the radio's own SETTINGS app", () => run(`
  const src = ${JSON.stringify(settingsApp.slice(settingsApp.indexOf("fn adjust"), settingsApp.indexOf("fn scalar_floor")))};
  const pairs = { Sql: "sql", Mic: "mic", Tot: "tot", ScanMd: "scanmode", Rit: "rit", Save: "save", ChDisp: "chdisp", Roge: "roger",
    VoxDly: "voxdelay", VoxLv: "voxlevel", Rtone: "rtone", Rptrl: "rptrl", AutoLk: "autolock", Abr: "backlight", BootMode: "bootscreen" };
  for (const [item, key] of Object.entries(pairs)) {
    const m = src.match(new RegExp(item + " => clamp_step\\\\(cur, up, (-?\\\\d+), (\\\\d+)\\\\)"));
    const f = settingField(key);
    assert.deepEqual([f.min, f.max], [Number(m[1]), Number(m[2])], item);
    if (f.options) assert.equal(f.options.length, f.max - f.min + 1, item);
  }
`));

test("settings are re-read, backed up, written and read back, and nothing else moves", () => run(`
  port = new AppearanceRadio(true);
  await readSettings();
  assert.ok(sameBytes(settingsRecord, port.settings));
  editSetting("s1short", 8); editSetting("sql", 5); editSetting("sql", settingValue("sql", settingsRecord));
  assert.deepEqual(Object.keys(settingEdits), ["s1short"], "an edit put back is no edit");
  port.settings[100] = 0x33;                                  // changed on the radio since the read
  const before = port.settings.slice();
  await writeSettings();
  assert.match($("settingsStatus").textContent, /verified/);
  before[23] = 8;
  assert.ok(sameBytes(port.settings, before));
  assert.equal(port.settingsWrites, 1);
  assert.equal(downloads.length, 1);
  assert.deepEqual(Object.keys(settingEdits), []);
  assert.ok(sameBytes(settingsRecord, before));
  // Its backup stages the old values again.
  stageSettingsBackup(JSON.parse(downloads[0].data));
  assert.equal(settingEdits.s1short, settingValue("s1short", Uint8Array.of(...Array(23).fill(0), 0xF1)));
  assert.throws(() => stageSettingsBackup({ format: "other" }), /settings backup/);
`));

test("settings that read back wrong are reported and stay pending", () => run(`
  port = new AppearanceRadio(true);
  await readSettings();
  port.corruptSettings = true;
  editSetting("beep", 0);
  await writeSettings();
  assert.match($("settingsStatus").textContent, /read back/);
  assert.equal($("settingsStatus").className, "err");
  assert.equal(downloads.length, 1);
  assert.equal(settingEdits.beep, 0);
`));

test("a settings backup that isn't saved stops the write", () => run(`
  port = new AppearanceRadio(true);
  await readSettings();
  editSetting("beep", 0);
  saveFile = async () => false;
  await writeSettings();
  assert.match($("settingsStatus").textContent, /nothing was written/);
  assert.equal(port.settingsWrites, 0);
`));

test("a startup tune can be written with the settings, without reading artwork", () => run(`
  port = new AppearanceRadio(true);
  port.settings[BOOT_THEME_BYTE] = 2;
  await readSettings();
  $("bootTune").value = "20, 4\\n0, 1"; tuneDirty = true;
  $("bootSound").value = "0";
  const before = port.settings.slice();
  await writeSettings();
  before.set(parseBootTune("20, 4\\n0, 1"), TUNE_OFFSET); before[BOOT_SOUND_BYTE] = 0;
  assert.ok(sameBytes(port.settings, before));
  assert.equal(tuneDirty, false);
  $("bootSound").value = "1"; editSetting("bootscreen", 0);
  await writeSettings();
  assert.match($("settingsStatus").textContent, /startup screen/);
  assert.equal(port.settingsWrites, 1);
`));

test("the note strip edits one note at a time within the radio's limits", () => run(`
  let notes = tuneNotes("25, 4\\n0, 2\\n37, 255");
  assert.deepEqual(notes, [{ note: 25, length: 4 }, { note: 0, length: 2 }, { note: 37, length: 255 }]);
  assert.equal(noteName(1), "A2"); assert.equal(noteName(25), "A4"); assert.equal(noteName(45), "F6"); assert.equal(noteName(0), "Rest");
  notes = changeNote(notes, 0, { note: 99, length: 0 });
  assert.deepEqual(notes[0], { note: 45, length: 1 });
  notes = insertNote(notes, 0);
  assert.deepEqual(notes.length, 4); assert.deepEqual(notes[1], { note: 45, length: 1 });
  notes = removeNote(notes, 1);
  assert.equal(notesText(notes), "45, 1\\n0, 2\\n37, 255");
  assert.throws(() => insertNote(Array(48).fill({ note: 1, length: 1 }), 3), /48/);
  assert.equal(tuneNotes("not a tune"), null);
`));

test("theme files are checked before they reach the library", () => run(`
  const theme = readThemeFile({ format: "ar5rm-theme-v1", name: "harbor 2", colors: { ...THEME_LIBRARY[0].colors, bg: "#0a141e" } });
  assert.equal(theme.name, "HARBOR 2");
  assert.deepEqual(Array.from(theme.colors.bg), [10, 20, 30]);
  assert.deepEqual(readThemeFile(JSON.parse(themeFile(theme))), theme);
  const bad = (patch, why) => assert.throws(() => readThemeFile({ format: "ar5rm-theme-v1", name: "OK", colors: THEME_LIBRARY[0].colors, ...patch }), why);
  bad({ format: "x" }, /theme file/);
  bad({ name: "" }, /name/); bad({ name: "THIRTEEN CHAR" }, /12/); bad({ name: "caf\\u00e9" }, /letters/);
  bad({ colors: { ...THEME_LIBRARY[0].colors, bg: undefined } }, /Background/);
  bad({ colors: { ...THEME_LIBRARY[0].colors, text: "white" } }, /Text/);
  bad({ colors: { ...THEME_LIBRARY[0].colors, text: [0, 0, 256] } }, /Text/);
  addThemes([{ name: "HARBOR", colors: THEME_LIBRARY[6].colors }]);
  assert.throws(() => addThemes([{ name: "BAD", colors: {} }]), /Background/);
  assert.equal(themeLibrary().length, THEME_LIBRARY.length + YETI_AS_AR5RM.length + 1);
`));

test("hard to read colors are named, and every library theme passes", () => run(`
  for (const { name, colors } of THEME_LIBRARY) assert.deepEqual(themeWarnings(colors), [], name);
  const colors = { ...THEME_LIBRARY[0].colors, text: [70, 70, 70], alert: [24, 25, 27] };
  const warnings = themeWarnings(colors).join(" ");
  assert.match(warnings, /Text is hard to read on/);
  assert.match(warnings, /Alert/);
`));

test("a custom theme can be loaded in a slot and written", () => run(`
  port = new AppearanceRadio(true);
  await readAppearance();
  const mine = { name: "HARBOR", colors: { ...THEME_LIBRARY[6].colors, accent: [0, 200, 200] } };
  addThemes([mine]);
  chooseTheme(1, themeKey(themeRecord(mine)));
  await writeAppearance();
  assert.match($("appearanceStatus").textContent, /verified/);
  assert.equal(themeName(unpackThemeSet(port.themes)[1]), "HARBOR");
`));

test("themes can be picked and written without reading the appearance first", () => run(`
  port = new AppearanceRadio(true);
  const settings = port.settings.slice();
  renderAppearance();
  assert.ok([0, 1, 2, 3].every(i => !$("themeSlot" + i).disabled), "the four places are open before a read");
  assert.equal($("appearanceWrite").disabled, true, "nothing to write yet");
  chooseTheme(1, themeKey(themeRecord(THEME_LIBRARY[3])));
  renderAppearance();
  assert.equal($("appearanceWrite").disabled, false);
  assert.deepEqual(pendingAppearance(), ["Themes"]);
  await writeAppearance();
  assert.match($("appearanceStatus").textContent, /verified/);
  assert.deepEqual(Array.from(unpackThemeSet(port.themes), themeName), ["NIGHT OPS", "NIGHT RED", "NAVAL", "LIGHT"]);
  assert.equal(port.artWrites.length, 0); assert.equal(port.settingsWrites, 0);
  assert.ok(sameBytes(port.settings, settings));
  assert.deepEqual(Array.from(loadAppearanceBackup(JSON.parse(downloads[0].data)).themes, themeName), ["NIGHT OPS", "RECON", "NAVAL", "LIGHT"]);
  assert.deepEqual(pendingAppearance(), []);
  $("radioTheme").value = "2";
  await writeAppearance();
  assert.match($("appearanceStatus").textContent, /verified/);
  assert.equal(port.themeWrites, 1);
  settings[BOOT_THEME_BYTE] = settings[BOOT_THEME_BYTE] & 0xC3 | 2 << 2 | 2 << 4;
  assert.ok(sameBytes(port.settings, settings));
`));

test("themes picked before a read are kept by it", () => run(`
  port = new AppearanceRadio(true);
  chooseTheme(0, themeKey(themeRecord(THEME_LIBRARY[6])));   // Naval, which the radio has in place 3
  await readAppearance();
  assert.deepEqual(Array.from(pendingThemes, themeName), ["NAVAL", "RECON", "NIGHT OPS", "LIGHT"]);
  assert.ok(!havePicks());
`));

test("a radio that can't load themes says so and keeps its settings", () => run(`
  port = new AppearanceRadio(true);
  port.themes = null;
  chooseTheme(0, themeKey(themeRecord(THEME_LIBRARY[1])));
  await writeAppearance();
  assert.match($("appearanceStatus").textContent, /can't load themes, so nothing was written/);
  assert.equal(downloads.length + port.settingsWrites, 0);
`));

test("a theme on the radio can be edited from its place", () => run(`
  port = new AppearanceRadio(true);
  await readAppearance();
  editTheme(2);
  assert.equal(themeDraft.name, "NAVAL 2", "a library theme becomes a copy");
  assert.equal($("themeTarget").value, "2");
  assert.deepEqual(themeDraft.colors, THEME_LIBRARY[6].colors);
  const mine = { name: "HARBOR", colors: { ...THEME_LIBRARY[6].colors, accent: [0, 200, 200] } };
  addThemes([mine]); chooseTheme(1, themeKey(themeRecord(mine)));
  editTheme(1);
  assert.equal(themeDraft.name, "HARBOR", "your own theme keeps its name");
  assert.deepEqual(themeDraft.colors.accent, [0, 200, 200]);
`));

test("downloaded apps update in place, then fill empty slots, and never displace another app", () => run(`
  const slot = name => ({ name, size: 100, hash: 1, empty: !name, unknown: false });
  const state = ["SETTINGS", "TEXT", "", "SPECTRUM", "FM", "ARCADE", "PUZZLES", "FOX HUNT", "BAND SWEEP"].map(slot);
  const placed = placeApps(["TEXT", "RADIO WATCH", "RPT FINDER"], Array(9).fill("keep"), state);
  assert.equal(placed.plan[1], "app:TEXT");
  assert.equal(placed.plan[2], "app:RADIO WATCH");
  assert.deepEqual(placed.left, ["RPT FINDER"]);
  assert.equal(placed.plan.filter(p => p !== "keep").length, 2);
  // Staging only chooses: nothing is sent to the radio.
  const bytes = catalogApp("TEXT").bytes.slice(); bytes[bytes.length - 1] ^= 1;
  stageApps([{ name: "text.app", bytes }], "release v9");
  assert.ok(sameBytes(catalogApp("TEXT").bytes, bytes));
  assert.throws(() => stageApps([{ name: "x", bytes: new Uint8Array(200) }], "release v9"), /isn't an app/);
  const bundled = JSON.parse(BUNDLED_FIRMWARE), fw = fromBase64(bundled.b64);
  await assert.rejects(() => stageFirmware({ name: "new.BF", bytes: fw, sha256: "00", source: "release v9" }), /SHA-256/);
  assert.equal(firmwareChoice, null);
  await stageFirmware({ name: "new.BF", bytes: fw, sha256: bundled.sha256.toUpperCase(), source: "release v9" });
  assert.equal(firmwareChoice.sha, bundled.sha256);
  assert.match(firmwareChoice.label, /release v9/);
  // Apps staged after firmware keep the bootloader instruction on screen, slots read or not.
  stageApps([{ name: "text.app", bytes }], "release v9");
  assert.match($("appsStatus").textContent, /bootloader.*TEXT from release v9 is ready/);
  slotState = state;
  stageApps([{ name: "text.app", bytes }], "release v9");
  assert.match($("appsStatus").textContent, /bootloader.*1 downloaded app is in the plan/);
`));

test("modules missing from a build leave the page whole", () => run(`
  const box = { textContent: "", replaceChildren(...c) { this.children = c; } };
  assert.equal(mountModule(undefined, box, {}, "Updates"), null);
  assert.match($("updatesPanel") && box.textContent, /not included in this build/);
`));

test("one busy flag covers every radio action", () => run(`
  port = new AppearanceRadio(true);
  setBusy(true);
  await readSettings();
  assert.equal(settingsRecord, null);
  assert.equal(port.handshakes, 0);
  setBusy(false);
`));

test("Every built-in app has a description, and the newer packs keep their saved data", () => run(`
  const apps = bundledApps();
  for (const app of apps) assert.ok(app.about, app.name + " has no description");
  for (const name of ["ARCADE", "PUZZLES", "ARCADE 2", "BOARD GAMES", "BRAIN GAMES", "MORSE", "GAMES"]) {
    const app = apps.find(a => a.name === name);
    assert.ok(app, name + " isn't in the page");
    assert.equal(app.tail, 4096);
    assert.ok(app.size <= SLOT_BYTES - 4096, name + " reaches its saved data");
  }
  for (const name of ["TOOLBOX", "ACTIVITY LOG", "GAMES DATA"]) assert.equal(apps.find(a => a.name === name).tail, 0);
`));

const gamesRadio = `
  const { abi } = profile();
  const radioWith = names => Array.from({ length: SLOT_COUNT }, (_, i) => names[i]
    ? { name: names[i], size: 1000, hash: abi, empty: false, unknown: false } : { name: "", size: 0, hash: 0, empty: true, unknown: false });
  const keep = Array(SLOT_COUNT).fill("keep"), errors = (plan, state) => checkSlotPlan(plan, state).errors;
`;

test("GAMES brings its second slot along, and takes it away again", () => run(`${gamesRadio}
  const state = radioWith(["SETTINGS", "TEXT", "", "FM", ""]);
  let plan = chooseApp(keep, 1, "app:GAMES", state);
  assert.deepEqual(plan.slice(0, 5), ["keep", "app:GAMES", "app:GAMES DATA", "keep", "keep"]);
  assert.deepEqual(errors(plan, state), []);
  plan = chooseApp(plan, 1, "keep", state);
  assert.deepEqual(plan, keep, "changing your mind takes both out of the plan");
  assert.deepEqual(chooseApp(keep, 4, "app:GAMES DATA", state).slice(0, 5), ["keep", "keep", "app:GAMES", "keep", "app:GAMES DATA"]);

  const both = radioWith(["SETTINGS", "GAMES", "FM", "GAMES DATA"]);
  plan = chooseApp(keep, 1, "app:GAMES", both);
  assert.equal(plan[3], "app:GAMES DATA", "they are updated together");
  plan = chooseApp(keep, 1, "app:TEXT", both);
  assert.deepEqual(plan.slice(0, 4), ["keep", "app:TEXT", "keep", "empty"]);
  assert.deepEqual(chooseApp(plan, 1, "keep", both), keep);
  assert.deepEqual(chooseApp(keep, 2, "app:TEXT", both).slice(0, 4), ["keep", "keep", "app:TEXT", "keep"], "another slot leaves them alone");
`));

test("RX TOOLS is offered as one app that says what's inside, and flags the apps it already holds", () => run(`${gamesRadio}
  const app = bundledApps().find(a => a.name === "RX TOOLS");
  assert.ok(app, "RX TOOLS isn't in the page");
  assert.equal(app.tail, 0);
  for (const name of APP_HOLDS["RX TOOLS"]) assert.ok(bundledApps().some(a => a.name === name), name);
  assert.equal(APP_HOLDS["RX TOOLS"].length, 7);
  const kit = bundledApps().find(a => a.name === "FIELD KIT");
  assert.ok(kit, "FIELD KIT isn't in the page");
  assert.equal(kit.tail, 0);
  assert.match(APP_ABOUT["RX TOOLS"], /Nine apps in one slot.*Scanner and Noise Check/);
  assert.match(APP_ABOUT["FIELD KIT"], /Ten apps in one slot.*Units and Coax/);
  const fun = bundledApps().find(a => a.name === "FUN BOX");
  assert.ok(fun, "FUN BOX isn't in the page");
  assert.equal(fun.tail, 0);
  assert.match(APP_ABOUT["FUN BOX"], /Ten games and toys in one slot.*Chess.*Blackjack and Show/);
  for (const [name, about] of [["RADIO LAB", /Ten apps in one slot.*QR Code and Calculator/], ["GAME ROOM", /Ten games in one slot.*Dungeon and Caverns/],
    ["TRAIL KIT", /Ten apps in one slot.*CPR Pace and Big Sign/], ["GAME VAULT", /Ten games in one slot.*Switches and Stacker/]]) {
    const folder = bundledApps().find(a => a.name === name);
    assert.ok(folder, name + " isn't in the page");
    assert.equal(folder.tail, 0);
    assert.match(APP_ABOUT[name], about);
  }
  const state = radioWith(["SETTINGS", "WEATHER", "SIGNAL GRAPH", "TEXT"]);
  const plan = keep.map((c, i) => i === 4 ? "app:RX TOOLS" : c), check = checkSlotPlan(plan, state);
  assert.deepEqual(check.errors, []);
  assert.match(check.notes.join(), /RX TOOLS already has WEATHER and SIGNAL GRAPH, so slots 2 and 3 could hold other apps/);
  assert.doesNotMatch(checkSlotPlan(keep, state).notes.join(), /RX TOOLS/);
  assert.match(checkSlotPlan(plan, radioWith(["SETTINGS", "FOX HUNT"])).notes.join(), /RX TOOLS already has FOX HUNT, so slot 2 could hold another app/);
`));

test("half of GAMES can't be written", () => run(`${gamesRadio}
  const full = radioWith(["SETTINGS", "TEXT", "FM", "SSTV", "TX LAB", "WEATHER", "SPECTRUM", "ARCADE", "PUZZLES"]);
  let plan = chooseApp(keep, 7, "app:GAMES", full);
  assert.deepEqual(plan.filter(c => c !== "keep"), ["app:GAMES"], "nothing is replaced without being chosen");
  assert.match(errors(plan, full).join(), /GAMES also needs a slot for GAMES DATA/);
  plan = chooseApp(plan, 8, "app:GAMES DATA", full);
  assert.deepEqual(errors(plan, full), []);
  assert.equal(plan[7], "app:GAMES");

  const both = radioWith(["SETTINGS", "GAMES", "FM", "GAMES DATA"]);
  const change = (slot, choice) => keep.map((c, i) => i === slot ? choice : c);
  assert.match(errors(change(3, "empty"), both).join(), /GAMES also needs a slot for GAMES DATA/);
  assert.match(errors(change(1, "app:GAMES"), both).join(), /updated together/);
  const broken = radioWith(["SETTINGS", "GAMES", "FM"]);
  assert.deepEqual(errors(change(2, "app:TEXT"), broken), [], "other slots can still be changed");
  assert.match(checkSlotPlan(keep, broken).notes.join(), /GAMES also needs a slot for GAMES DATA/);
`));

test("downloads and presets keep the two halves of GAMES together", () => run(`${gamesRadio}
  const one = radioWith(["SETTINGS", "TEXT", "FM", "SSTV", "TX LAB", "WEATHER", "SPECTRUM", "ARCADE"]);
  assert.deepEqual(placeApps(["GAMES", "GAMES DATA"], keep, one), { plan: keep, left: ["GAMES", "GAMES DATA"] });
  assert.deepEqual(placeApps(["GAMES", "RPT FINDER"], keep, one), { plan: [...keep.slice(0, 8), "app:RPT FINDER"], left: ["GAMES", "GAMES DATA"] }, "one free slot still takes an app that fits");
  const two = radioWith(["SETTINGS", "TEXT", "FM"]);
  assert.deepEqual(placeApps(["GAMES"], keep, two).plan.slice(3, 6), ["app:GAMES", "app:GAMES DATA", "keep"]);
  const both = radioWith(["SETTINGS", "GAMES", "FM", "GAMES DATA"]);
  assert.deepEqual(placeApps(["GAMES DATA"], keep, both).plan.slice(0, 4), ["keep", "app:GAMES", "keep", "app:GAMES DATA"]);
  assert.deepEqual(presetPlan(["GAMES"], two).slice(0, 4), ["app:SETTINGS", "app:GAMES", "app:GAMES DATA", "empty"]);
`));

test("every ready-made picture and animation has a startup tone the radio can play", () => {
  const art = [...page.matchAll(/data-(?:ready|picture|animation)="([^"]+)"/g)].map(m => m[1]).sort();
  const listed = page.match(/<select id="tunePreset">([\s\S]*?)<\/select>/)[1];
  const offered = [...listed.matchAll(/<optgroup[^>]*>([\s\S]*?)<\/optgroup>/g)].flatMap(g => [...g[1].matchAll(/value="([^"]+)"/g)].map(m => m[1]));
  assert.equal(art.length, 66);
  assert.deepEqual(offered.sort(), art);
  return run(`
    assert.equal(Object.keys(ART_TUNES).sort().join(), "${art.join()}");
    for (const name of Object.keys(ART_TUNES)) {
      assert.ok(!TUNE_PRESETS[name], name);
      const text = artTune(name), bytes = parseBootTune(text), notes = tuneNotes(text);
      assert.equal(formatBootTune(bytes), text, name);
      assert.equal(notes.length, ART_TUNES[name].split(" ").length, name);
      assert.ok(notes.length <= 48 && notes.some(n => n.note), name);
      assert.ok(notes.reduce((t, n) => t + n.length, 0) <= 128, name + " is longer than an animation");
    }
  `);
});

test("a ready-made tone reaches the radio's settings and changes nothing else in them", () => run(`
  const radio = new AppearanceRadio(true), before = radio.settings.slice();
  port = radio;
  await readSettings();
  $("bootTune").value = artTune("liftoff"); tuneDirty = true;
  await writeSettings();
  const want = before.slice(); want.set(parseBootTune(artTune("liftoff")), TUNE_OFFSET);
  assert.ok(sameBytes(radio.settings, want));
  assert.equal(radio.settingsWrites, 1);
`));
