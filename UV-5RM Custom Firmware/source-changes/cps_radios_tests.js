// Run with node --test cps_radios_tests.js after generating AR-5RM_CPS.html.
// Tests cps_radios.js: telling radios apart, what each firmware can do, bands, quick messages and other forks' themes.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const test = require("node:test");

const page = fs.readFileSync(process.env.CPS_PAGE || path.resolve(__dirname, "../../AR-5RM_CPS.html"), "utf8");
const script = page.match(/<script>([\s\S]*?)<\/script>/)[1].split("/* ---------- wiring")[0];
const fakeRadio = fs.readFileSync(path.join(__dirname, "uploader_tests.js"), "utf8").split("(async function")[0];

function run(body) {
  const controls = new Map();
  const document = { getElementById(id) {
    if (!controls.has(id)) controls.set(id, {
      value: "", textContent: "", hidden: false, checked: false, classList: { toggle() {}, add() {}, remove() {} }, showModal() { this.open = true; }, append() {},
      getContext: () => ({ clearRect() {}, putImageData() {}, fillRect() {}, fillText() {},
        createImageData: (w, h) => ({ data: new Uint8ClampedArray(w * h * 4) }) }),
    });
    return controls.get(id);
  }, createElement: undefined };
  const ctx = vm.createContext({
    assert, document, navigator: { serial: {} }, performance, setTimeout, clearTimeout,
    TextEncoder, TextDecoder, ReadableStream, WritableStream, atob, btoa, crypto: globalThis.crypto,
  });
  return vm.runInContext(`
    ${script}
    ${fakeRadio}
    /* Answers the way each firmware's cps/mod.rs (or mini_app.c) does. */
    class AnyRadio extends FakeRadio {
      constructor(kind) {
        super(new Uint8Array());
        this.kind = kind;
        this.slots = ["themes", "background", "old"].includes(kind) ? 1000 : 1016;
        this.settings = new Uint8Array(SETTINGS_BYTES);
        if (kind === "yeti") this.settings[30] = 0x4C;
        this.nor = new Map();                 // 64-byte block number -> bytes, blank when missing
        this.changes = [];                    // every command that alters the radio
        this.seen = [];
        this.appSlot = null;
        this.logo = new Uint8Array(ART_BYTES).fill(0x11);
      }
      raw(block) { return this.nor.get(block) ?? new Uint8Array(64).fill(0xFF); }
      put(at, bytes) {
        for (let i = 0; i < bytes.length; i += 64) this.nor.set((at + i) / 64, Uint8Array.from(bytes.slice(i, i + 64)));
      }
      wipe(at, size) { for (let i = 0; i < size; i += 64) this.nor.delete((at + i) / 64); }
      handle(cmd, addr, data, crc, body) {
        assert.equal(crc, crc16(body));
        const ok = (bytes = []) => this.reply(this.frame(cmd, addr, [...bytes])), no = code => this.reply(this.frame(0xEE, addr, [code]));
        const k = this.kind;
        this.seen.push(cmd);
        if (![0x52, 0x4C, 0x42, 0x44, 0x4B, 0x45].includes(cmd)) this.changes.push(cmd);
        if (cmd === 0x45) return super.handle(cmd, addr, data, crc, body);
        if (cmd === 0x52 || cmd === 0x57) {
          if (addr === 0x9000 && k !== "mini") {
            if (cmd === 0x57) this.settings.set(data);
            return ok(cmd === 0x52 ? this.settings : []);
          }
          if (addr === 0xF000 && k === "themes" && cmd === 0x52) return ok(packThemeSet(defaultThemes()));
          if (addr % 32 || addr / 32 >= this.slots) return no(2);
          if (cmd === 0x52) return ok(this.flash.subarray(addr, addr + 32));
          const sector = addr >> 12;
          if (!(this.mask & 1 << sector)) { this.mask |= 1 << sector; this.flash.fill(0xFF, sector << 12, (sector + 1) << 12); this.erases.push(sector); }
          this.flash.set(data, addr);
          return ok();
        }
        if (cmd === 0x44) return ok(this.raw(addr));
        if (cmd === 0x4B && k === "pro") return ok([0]);
        if (cmd === 0x4C && !["kestrel", "mini"].includes(k)) return ok(this.logo.subarray(addr, addr + 512));
        if (cmd === 0x6C && !["kestrel", "mini"].includes(k)) { this.logo.set(data, addr); return ok(); }
        if (cmd === 0x42 && ["themes", "background"].includes(k)) return ok(addr === 0xFFFF ? [0] : new Uint8Array(512));
        if (cmd === 0x53 && !["themes", "background"].includes(k)) {
          if (addr === 0) this.wipe(0x194000, 0x1000);
          this.put(0x194000 + addr, data);
          return ok();
        }
        if (cmd === 0x54 && k === "yeti") {
          if (addr === 0) this.wipe(0x1E0000, 0x1000);
          this.put(0x1E0000 + addr, data);
          return ok();
        }
        if (cmd === 0x41 && k !== "mini") {
          if (addr >= (k === "kestrel" ? 16 : 9)) return no(2);
          this.appSlot = addr < 9 ? 0x14C000 + addr * 0x8000 : 0x1B0000 + (addr - 9) * 0x8000;
          this.wipe(this.appSlot, 0x8000);
          return ok();
        }
        if (cmd === 0x61 && k !== "mini") { this.put(this.appSlot + addr, data); return ok(); }
        return no(3);
      }
    }
    const downloads = [];
    saveFile = (name, data) => { downloads.push({ name, data }); };
    /* Channel pages draw a table, which these stand-in controls can't. */
    const noDrawing = () => { render = () => {}; document.createElement = () => ({ append() {} }); };
    const meet = async (kind, choice = "auto") => {
      port = new AnyRadio(kind);
      radioChoice = choice;
      await withLink(async link => { await link.end(); });
      return port;
    };
    const channel = (num, freq, extra = {}) => ({ num, name: "CH" + num, freq, duplex: "", offset: "0", tone: "", rtone: "88.5", ctone: "88.5", dcs: "023",
      rxdcs: "023", pol: "NN", mode: "FM", skip: "", powerRaw: 2, powerText: "", note: "", extra: null, csvRow: null, ...extra });
    const packageFor = (name, hash) => {
      const bytes = new Uint8Array(200).fill(7), view = new DataView(bytes.buffer);
      bytes.set(new TextEncoder().encode("OVL1")); view.setUint32(4, hash, true);
      bytes.fill(0, 8, 108); bytes[8] = 1; bytes.set(new TextEncoder().encode(name), 12);
      view.setUint32(28, 108, true); view.setUint32(32, 92, true);
      return bytes;
    };
    (async () => { ${body} })();
  `, ctx);
}

/* ---------- telling radios apart ---------- */
test("each firmware is recognized from its answers, with reads only", () => run(`
  const expect = { themes: "ar5rm", background: "ar5rm", plain: "uv5rm", yeti: "yeti", kestrel: "kestrel", pro: "rhpro", mini: "mini" };
  for (const [kind, id] of Object.entries(expect)) {
    radioAnswer = null;
    const radio = await meet(kind);
    assert.equal(radioAnswer, kind);
    assert.equal(radioId(), id, kind);
    assert.deepEqual(radio.changes, [], kind + " was only read");
    assert.equal(radio.ends, 1);
  }
`));

test("radios that answer alike must be chosen before apps or firmware go on them", () => run(`
  await meet("themes");
  assert.equal(radioCertain(), false, "an AR-5RM and a UV-21R answer the same");
  radioAnswer = null;
  await meet("plain");
  assert.equal(radioCertain(), false);
  radioAnswer = null;
  await meet("yeti");
  assert.equal(radioCertain(), true);
  chooseRadio("uv25");
  assert.equal(radioCertain(), true);
  await meet("plain", "uv25");
  assert.equal(radioId(), "uv25");
`));

test("a radio that isn't the chosen one is refused before anything else happens", () => run(`
  for (const [choice, kind] of [["ar5rm", "yeti"], ["uv25", "themes"], ["yeti", "plain"], ["kestrel", "plain"], ["uv21r", "background"], ["mini", "pro"]]) {
    chooseRadio(choice);
    port = new AnyRadio(kind);
    let ran = false;
    await assert.rejects(() => withLink(async () => { ran = true; }), /set to .*Nothing was written/);
    assert.equal(ran, false);
    assert.deepEqual(port.changes, []);
    assert.equal(port.ends, 1, "the radio is let go");
  }
`));

test("swapping radios clears what was read and stops the first action", () => run(`
  await meet("themes");
  await readSettings();
  editSetting("sql", 5);
  port = new AnyRadio("yeti");
  await writeSettings();
  assert.match($("settingsStatus").textContent, /different radio/);
  assert.deepEqual(port.changes, []);
  assert.equal(settingsRecord, null);
  assert.equal(Object.keys(settingEdits).length, 0);
  assert.equal(radioId(), "yeti");
  await readSettings();
  assert.ok(settingsRecord);
`));

test("a lost or garbled reply is never taken for an answer", () => run(`
  const link = { send: async () => { const e = new Error("bad crc"); e.radioCode = 1; throw e; } };
  await assert.rejects(() => identifyRadio(link), /bad crc/);
  await assert.rejects(() => identifyRadio({ send: async () => { throw new Error("Lost contact"); } }), /Lost contact/);
`));

/* ---------- what each one can do ---------- */
test("each radio offers only the pages its firmware has", () => run(`
  const pages = Object.fromEntries(Object.entries(RADIOS).map(([id, r]) => [id, r.pages]));
  for (const id in pages) { assert.ok(pages[id].includes("channels") && pages[id].includes("updates")); for (const p of pages[id]) assert.ok(PAGES[p], p); }
  assert.equal(pages.ar5rm.length, Object.keys(PAGES).length);
  for (const id of ["uv5rm", "plus", "uv25"]) {
    for (const p of ["settings", "keys", "appearance", "tone", "drafts", "apps"]) assert.ok(pages[id].includes(p), id + " " + p);
    for (const p of ["watch", "satellite", "picture"]) assert.ok(!pages[id].includes(p));
  }
  assert.ok(pages.uv21r.includes("picture") && !pages.yeti.includes("picture"));
  assert.ok(!pages.yeti.includes("tone") && pages.yeti.includes("appearance"));
  assert.ok(!pages.kestrel.includes("appearance") && !pages.kestrel.includes("tone"));
  for (const id of ["rhpro", "mini"]) assert.equal(pages[id].join(), "channels,drafts,updates");
  chooseRadio("mini");
  port = new AnyRadio("mini");
  await readSettings();
  assert.match($("settingsStatus").textContent, /UV-5R Mini/);
  assert.deepEqual(port.changes, []);
`));

test("settings use each firmware's own bytes and ranges", () => run(`
  const record = new Uint8Array(SETTINGS_BYTES);
  chooseRadio("yeti");
  assert.equal(settingField("sql").max, 10);
  assert.equal(settingField("backlight").options.length, 9);
  assert.equal(settingField("save").options.length, 7);
  for (const key of ["bootscreen", "lat", "lon"]) assert.equal(settingField(key), undefined);
  assert.equal(settingValue("bright", record), 8, "an unset brightness is full");
  assert.equal(settingValue("deemph", record), 1);
  assert.equal(applySettingEdits(record, { deemph: 0 })[67], 1);
  assert.equal(applySettingEdits(record, { bright: 3 })[69], 3);
  record[30] = 0x4C;
  assert.equal(applySettingEdits(record, { sql: 10 })[30], 0x4C);
  chooseRadio("kestrel");
  assert.equal(settingField("bright").at, 55);
  assert.equal(settingValue("bright", new Uint8Array(SETTINGS_BYTES).fill(255)), 0);
  assert.equal(applySettingEdits(record, { tz: -7 })[71], 249);
  assert.equal(settingValue("tz", applySettingEdits(record, { tz: -7 })), -7);
  assert.equal(applySettingEdits(record, { colors: 4 })[70], 4);
  assert.equal(settingField("bootscreen"), undefined);
  chooseRadio("uv5rm");
  assert.equal(settingField("bright"), undefined);
  assert.equal(settingField("bootscreen").max, 2);
  for (const id in RADIOS) {
    chooseRadio(id);
    const taken = new Map();
    for (const f of settingFields()) for (let i = 0; i < (f.kind === "location" ? 4 : 1); i++) {
      assert.ok(!taken.has(f.at + i), id + ": " + f.key + " and " + taken.get(f.at + i) + " share a byte");
      taken.set(f.at + i, f.key);
      if (f.options) assert.equal(f.options.length, f.max - f.min + 1, id + " " + f.key);
    }
  }
`));

test("the page redraws after a read on every radio, whatever settings it lacks", () => run(`
  globalThis.Option = class {};
  document.createElement = () => ({ append() {}, classList: { toggle() {} } });
  Object.assign($("tuneStrip"), { replaceChildren() {}, setAttribute() {}, removeAttribute() {}, children: [] });
  for (const id in RADIOS) {
    chooseRadio(id);
    settingsRecord = new Uint8Array(SETTINGS_BYTES);
    assert.doesNotThrow(renderTune, id);
  }
`));

test("side keys list the codes each firmware runs", () => run(`
  const codes = id => { chooseRadio(id); return keyChoices("short").map(f => f.code).sort((a, b) => a - b).join(); };
  assert.equal(codes("ar5rm"), "0,1,2,3,4,5,6,7,8,10,11,12");
  assert.equal(codes("uv21r"), "0,1,2,3,4,5,6,7,8,10,11");
  for (const id of ["uv5rm", "plus", "uv25", "kestrel"]) assert.equal(codes(id), "0,1,2,3,4,5,6,7,8,10");
  assert.equal(codes("yeti"), "0,1,2,3,4,5,6,7,8,9,10");
  const five = id => { chooseRadio(id); return keyChoices("short").find(f => f.code === 5).name; };
  assert.equal(five("ar5rm"), "Broadcast FM");
  assert.equal(five("uv25"), "Text messages");
  assert.equal(five("kestrel"), "Scanner");
  assert.throws(() => applySettingEdits(new Uint8Array(SETTINGS_BYTES), { s1short: 11 }), /can't be/);
`));

test("a settings backup only goes back to the same kind of firmware", () => run(`
  await meet("yeti");
  await readSettings();
  const backup = layout => ({ format: SETTINGS_BACKUP, layout, record: btoa(String.fromCharCode(...new Uint8Array(SETTINGS_BYTES).fill(1))) });
  assert.throws(() => stageSettingsBackup(backup(undefined)), /different firmware/);
  assert.throws(() => stageSettingsBackup(backup("uv5rm")), /different firmware/);
  assert.ok(stageSettingsBackup(backup("yeti")) > 0);
  settingEdits = { sql: 4 };
  await writeSettings();
  assert.equal(JSON.parse(downloads.at(-1).data).layout, "yeti");
  assert.equal(port.settings[0], 4);
  assert.equal(port.settings[30], 0x4C);
`));

test("the UV-21R's upright screen gets upright pictures", () => run(`
  assert.deepEqual([artSize().width, artSize().height], [160, 128]);
  pendingArt = { startup: { name: "wide", bytes: new Uint8Array(ART_BYTES) } };
  chooseRadio("uv21r");
  assert.deepEqual([artSize().width, artSize().height], [128, 160]);
  assert.equal(Object.keys(pendingArt).length, 0, "a picture made for the other shape is dropped");
`));

/* ---------- apps and firmware ---------- */
test("the bundled AR-5RM apps are offered to no other radio", () => run(`
  assert.ok(appCatalog().length > 9);
  const text = catalogApp("TEXT").bytes;
  for (const id in RADIOS) {
    chooseRadio(id);
    if (id !== "ar5rm") assert.deepEqual(appCatalog().map(a => a.name), id === "uv21r" ? ["SETTINGS"] : [], id);
    if (id !== "ar5rm") assert.throws(() => addAppFile(text, "text.app"), /AR-5RM/);
  }
  chooseRadio("uv25");
  assert.throws(() => stageApps([{ name: "text.app", bytes: text }], "release"), /AR-5RM/);
  await assert.rejects(() => stageFirmware({ name: "x.BF", bytes: text, sha256: "", source: "release" }), /AR-5RM/);
`));

test("SETTINGS is permanent on the UV-21R too, with its own build of it", () => run(`
  chooseRadio("ar5rm");
  const ar5rm = catalogApp("SETTINGS").bytes;
  chooseRadio("uv21r");
  const own = catalogApp("SETTINGS");
  assert.equal(own.hash, RADIOS.uv21r.abi);
  assert.ok(!sameBytes(own.bytes, ar5rm), "the AR-5RM's SETTINGS drives other hardware");
  addAppFile(packageFor("LOCATOR", RADIOS.uv21r.abi), "locator.app");
  port = new AnyRadio("themes");
  slotPlan[4] = "app:LOCATOR";
  await runAppsAction("write");
  assert.match($("appsStatus").textContent, /SETTINGS is permanent.*Choose a slot/);
  assert.deepEqual(port.changes, []);
  await runAppsAction("read");
  assert.match($("appsStatus").textContent, /SETTINGS is always installed/);
  assert.deepEqual(slotPlan.slice(0, 5), ["app:SETTINGS", "keep", "keep", "keep", "app:LOCATOR"]);
  await runAppsAction("write");
  assert.match($("appsStatus").textContent, /Wrote and checked slots 1, 5/);
  assert.ok(sameBytes(port.raw(0x14C000 / 64), own.bytes.subarray(0, 64)));
  const changes = port.changes.length;
  for (const choice of ["empty", "app:LOCATOR"]) {
    slotPlan = Array(slotCount()).fill("keep"); slotPlan[0] = choice; slotPlan[4] = "empty";
    await runAppsAction("write");
    assert.match($("appsStatus").textContent, /SETTINGS is permanent, so slot 1/);
  }
  assert.equal(port.changes.length, changes);
  // Neither radio takes the other's build of it.
  assert.throws(() => addAppFile(ar5rm, "settings.app"), /made for the AR-5RM/);
  chooseRadio("ar5rm");
  assert.throws(() => addAppFile(own.bytes, "settings.app"), /made for the UV-21R/);
  assert.ok(sameBytes(catalogApp("SETTINGS").bytes, ar5rm));
`));

test("app files from other projects can be opened and installed, Kestrel in all sixteen slots", () => run(`
  chooseRadio("kestrel");
  assert.equal(slotCount(), 16);
  assert.equal(slotAddress(8), 0x18C000);
  assert.equal(slotAddress(9), 0x1B0000);
  assert.equal(slotPlan.length, 16);
  const app = packageFor("LOCATOR", RADIOS.kestrel.abi);
  assert.equal(addAppFile(app, "locator.app").warning, "");
  slotPlan[12] = "app:LOCATOR";
  port = new AnyRadio("kestrel");
  await runAppsAction("write");
  assert.match($("appsStatus").textContent, /Wrote and checked slot 13/);
  assert.equal(slotState[12].name, "LOCATOR");
  assert.ok(sameBytes(port.raw(0x1B0000 / 64 + 3 * 512), app.subarray(0, 64)));
  chooseRadio("yeti");
  assert.equal(slotPlan.length, 9);
  assert.match(addAppFile(packageFor("PAGER", 1), "pager.app").warning, /different firmware/);
`));

test("apps aren't written while it's unsure which radio this is", () => run(`
  await meet("themes");
  slotPlan[0] = "app:TEXT";
  port = new AnyRadio("themes");
  await runAppsAction("write");
  assert.match($("appsStatus").textContent, /Choose your radio/);
  assert.deepEqual(port.changes, []);
  // Chosen before connecting, then found to be something else: the AR-5RM plan is dropped.
  radioAnswer = null; radioChoice = "auto";
  slotPlan[0] = "app:TEXT";
  port = new AnyRadio("kestrel");
  await runAppsAction("write");
  assert.deepEqual(port.changes, []);
  assert.equal(slotPlan.length, 16);
`));

test("known firmware files are held to their radio, and flashing needs a chosen one", () => run(`
  const bundled = JSON.parse(BUNDLED_FIRMWARE), bytes = fromBase64(bundled.b64);
  assert.equal(KNOWN_FIRMWARE[bundled.sha256][0], "ar5rm", "the bundled baseline is in the list");
  for (const [sha, [id, name]] of Object.entries(KNOWN_FIRMWARE)) assert.ok(/^[0-9a-f]{64}$/.test(sha) && RADIOS[id].flash && name);
  chooseRadio("uv25");
  await assert.rejects(() => chooseFirmware(bytes, "baseline.BF"), /AR-5RM.*UV-25/s);
  assert.equal(firmwareChoice, null);
  chooseRadio("ar5rm");
  await chooseFirmware(bytes, "baseline.BF");
  assert.ok(firmwareChoice);
  let opened = 0;
  port = { open() { opened++; throw new Error("opened"); } };
  chooseRadio("auto");
  await chooseFirmware(bytes, "baseline.BF");
  await runAppsAction("flash");
  assert.match($("appsStatus").textContent, /Choose your radio/);
  assert.equal(opened, 0);
`));

test("the UI choices are known AR-5RM firmware, and a damaged one is refused", async () => {
  await run(`
    const choices = uiChoices();
    assert.deepEqual(choices.map(ui => ui.id), ["current", "clean", "rounded", "original", "yetifeng", "kestrel"]);
    chooseRadio("ar5rm");
    for (const ui of choices) {
      await chooseUi(ui.id);
      assert.equal(firmwareChoice.sha, ui.sha256);
      assert.equal(firmwareChoice.madeFor, "ar5rm", ui.name + " is in the list of known firmware");
      assert.equal($("fwReady").checked, false);
    }
    assert.equal(new Set(choices.map(ui => ui.sha256)).size, 6);
    chooseRadio("uv21r");
    await assert.rejects(() => chooseUi("clean"), /AR-5RM.*UV-21R/);
    renderUiChoices();
    assert.equal($("uiPanel").hidden, true);
  `);
  // An image that doesn't hash to what was published.
  await run(`
    chooseRadio("ar5rm");
    const before = firmwareChoice?.sha;
    sha256Hex = async () => "0".repeat(64);
    await assert.rejects(() => chooseUi("original"), /damaged/);
    assert.equal(firmwareChoice?.sha, before);
  `);
});

test("a UI is shown in any theme, and its colors go to theme place 1", () => run(`
  chooseRadio("ar5rm");
  const word = (record, key) => { const i = THEME_KEYS.indexOf(key) * 2; return record[i] | record[i + 1] << 8; };
  for (const ui of uiChoices()) {
    assert.ok(THEME_LIBRARY.some(theme => theme.name === ui.theme));
    for (const { name, colors } of THEME_LIBRARY) {
      const record = themeRecord({ name, colors });
      for (const page of Object.keys(UI_PAGES)) {
        const pixels = uiPixels(ui.shots, page, record);
        assert.equal(pixels.length, 160 * 128);
        const has = key => pixels.includes(word(record, key)), where = ui.name + " " + page + " in " + name;
        // Yetifeng's menu rows are a mix of two of the theme's colors, and Original's selected row has no accent.
        assert.ok(page === "menu" ? has("text") || has("accent") : has("text") && has("accent"), where);
      }
    }
  }
  const own = uiChoices().find(ui => ui.id === "original");
  useUiColors(own);
  assert.equal(themeName(themePicks[0]), "ORIGINAL RED");
  assert.deepEqual(pendingAppearance(), ["Themes", "Theme in use"]);
  assert.ok(onlyThemes());
  uiColors = themeKey(themeRecord(THEME_LIBRARY.find(theme => theme.name === "PURPLE")));
  useUiColors(own);
  assert.equal(themeName(themePicks[0]), "PURPLE");
  appearance = { themes: null };
  assert.throws(() => useUiColors(own), /Flash the UI first/);
`));

test("firmware moves between projects on the same radio, never to another radio", () => run(`
  const firmware = parseBf(fromBase64(JSON.parse(BUNDLED_FIRMWARE).b64)) && fromBase64(JSON.parse(BUNDLED_FIRMWARE).b64), sha = await sha256Hex(firmware);
  const tryOn = async (madeFor, id) => {
    KNOWN_FIRMWARE[sha] = [madeFor, "a test build"];
    chooseRadio(id);
    try { await chooseFirmware(firmware, "x.BF"); return true; } catch (e) { assert.match(e.message, /made for/); return false; }
  };
  assert.equal(await tryOn("kestrel", "uv5rm"), true);
  assert.equal(await tryOn("uv5rm", "yeti"), true);
  assert.equal(await tryOn("plus", "ar5rm"), false, "both show 5RHNRF, but they are different radios");
  assert.equal(await tryOn("uv25", "uv5rm"), false);
  assert.equal(await tryOn("ar5rm", "uv21r"), false);
`));

test("pictures from a backup only go back on a screen of the same shape", () => run(`
  const bytes = new Uint8Array(ART_BYTES), wide = JSON.parse(packAppearanceBackup({ startup: bytes }));
  assert.equal(wide.screen, undefined, "AR-5RM backups stay as they were");
  chooseRadio("uv21r");
  assert.throws(() => loadAppearanceBackup(wide), /another shape/);
  const upright = JSON.parse(packAppearanceBackup({ startup: bytes }));
  assert.ok(loadAppearanceBackup(upright).images.startup);
  chooseRadio("ar5rm");
  assert.throws(() => loadAppearanceBackup(upright), /another shape/);
`));

/* ---------- channels with bands ---------- */
test("uploading keeps the bands a radio already has", () => run(`
  noDrawing();
  const radio = await meet("plain", "uv25");
  radio.flash.set(encodeBand({ name: "HAM 2M", short: "2M" }), 1000 * REC);
  const kept = { ...channel(1000, "146.520000"), bands: 1 };
  radio.flash.set(encode(kept), 999 * REC);
  chans = [channel(1000, "146.520000"), channel(990, "147.000000")];   // from a file that says nothing about bands
  sourceName = "file";
  await startUpload();
  assert.ok(pendingTarget, $("notice").textContent);
  assert.equal(pendingTarget.length, 1016 * REC);
  await finishUpload();
  assert.match($("notice").textContent, /verified/);
  assert.deepEqual(decodeBands(radio.flash.subarray(0, 1016 * REC)), [{ name: "HAM 2M", short: "2M" }]);
  assert.equal(decode(radio.flash, 999).bands, 1, "still in its band");
  assert.equal(decode(radio.flash, 989).bands, 0, "a new channel is in no band");
  assert.equal(downloads[0].data.length, 1016 * REC, "the backup has the bands too");
`));

test("an AR-5RM keeps its 1000 plain channels", () => run(`
  noDrawing();
  const radio = await meet("themes", "ar5rm");
  chans = [channel(1000, "146.520000")]; sourceName = "file";
  await startUpload();
  assert.equal(pendingTarget.length, 1000 * REC);
  await finishUpload();
  assert.match($("notice").textContent, /verified/);
  assert.equal(radio.flash[999 * REC + 17], 0xFF);
`));

test("bands can be renamed, added and removed without mixing up channels", () => run(`
  await meet("plain", "uv5rm");
  chans = [channel(1, "146.520000", { bands: 0b101 }), channel(2, "147.000000", { bands: 0xFFFF })];
  bands = [{ name: "HAM", short: "HAM" }, { name: "GMRS", short: "GMRS" }, { name: "AIR", short: "AIR" }];
  setBands([{ name: "AIRBAND", short: "AIR", was: 2 }, { name: "HAM", short: "HAM", was: 0 }, { name: "MARINE", short: "SEA" }]);
  assert.equal(chans[0].bands, 0b011);
  assert.equal(chans[1].bands, 0b011, "nothing starts in the new band");
  assert.deepEqual(bands.map(b => b.name), ["AIRBAND", "HAM", "MARINE"]);
  assert.throws(() => setBands([{ name: "A", short: "A" }, { name: "A", short: "B" }]), /twice/);
  assert.throws(() => setBands([{ name: "", short: "A" }]), /name/);
  assert.throws(() => setBands(Array.from({ length: 17 }, (_, i) => ({ name: "B" + i, short: "B" }))), /16/);
  assert.equal(bands.length, 3);
`));

test("a CSV carries bands in the columns the other channel pages use", () => run(`
  await meet("plain", "uv5rm");
  chans = [channel(1, "146.520000", { bands: 0b10 }), channel(2, "147.000000", { bands: 0b11 })];
  bands = [{ name: "HAM", short: "HAM" }, { name: "GMRS/FRS", short: "GMRS" }];
  const text = exportCsv();
  assert.match(text.split("\\r\\n")[0], /,Bands,BandList$/);
  assert.match(text, /HAM=HAM\\|GMRS\\/FRS=GMRS/);
  const back = channelsFromCsv(text);
  assert.deepEqual(back.chans.map(c => c.bands), [2, 3]);
  assert.deepEqual(back.bands, bands);
  noDrawing();
  loadCsvText(text, "x.csv");
  assert.equal(exportCsv(), text, "unedited rows come back byte for byte");
  bands = null; for (const c of chans) c.bands = undefined;
  csvBase = null;
  assert.doesNotMatch(exportCsv(), /Bands/);
`));

test("bulk edit adds channels to a band and takes them out, and leaves the rest alone", () => run(`
  await meet("plain", "uv5rm");
  bands = [{ name: "HAM", short: "HAM" }, { name: "GMRS", short: "GMRS" }];
  const list = [channel(1, "146.520000", { bands: 1 }), channel(2, "147.000000")];
  assert.deepEqual(applyBulk(list, { band: { on: true, index: 1 } }), []);
  assert.deepEqual(list.map(c => c.bands), [3, 2]);
  applyBulk(list, { band: { on: false, index: 0 } });
  assert.deepEqual(list.map(c => c.bands), [2, 2]);
  assert.equal(list[0].freq, "146.520000");
`));

test("renaming a band reaches the rows of a file nobody edited", () => run(`
  noDrawing();
  await meet("plain", "uv5rm");
  chans = [channel(1, "146.520000", { bands: 1 })]; bands = [{ name: "HAM", short: "HAM" }];
  loadCsvText(exportCsv(), "x.csv");
  setBands([{ name: "HAM 2M", short: "2M", was: 0 }]);
  assert.match(exportCsv(), /,HAM 2M,HAM 2M=2M/);
`));

/* ---------- quick messages ---------- */
test("quick messages are backed up, written and read back in the radio's own form", () => run(`
  const radio = await meet("mini", "mini");
  assert.equal(quickMessages(), true);
  await runDraftAction(false);
  assert.match($("draftsStatus").textContent, /built-in/);
  $("textDrafts").value = "On my way\\nCALL ME";
  await runDraftAction(true);
  assert.match($("draftsStatus").textContent, /written and verified/, $("draftsStatus").textContent);
  const first = radio.raw(0x194000 / 64);
  assert.equal(first[0], 0x51); assert.equal(first[1], 9);
  assert.equal(String.fromCharCode(...first.subarray(2, 11)), "ON MY WAY");
  assert.equal(radio.raw(0x194000 / 64 + 2)[0], 0xFF, "the rest stay built in");
  assert.ok(downloads.length);
  await runDraftAction(false);
  assert.equal($("textDrafts").value, "ON MY WAY\\nCALL ME");
  assert.throws(() => encodeQuick(Array(11).fill("A").join("\\n")), /ten/);
  assert.throws(() => encodeQuick("A".repeat(51)), /50/);
`));

/* ---------- themes from other projects ---------- */
test("Yetifeng's themes convert to readable AR-5RM themes", () => run(`
  assert.equal(YETI_THEMES.length, 13);
  const names = new Set(themeLibrary().map(t => t.name));
  assert.equal(names.size, themeLibrary().length, "no two themes share a name");
  for (const theme of YETI_AS_AR5RM) {
    assert.deepEqual(themeWarnings(checkTheme(theme).colors), [], theme.name);
    assert.ok(names.has(theme.name));
  }
`));

test("Yetifeng's own themes are packed as its installer packs them", () => run(`
  const blob = packYetiThemes(YETI_THEMES.map(yetiRecord));
  assert.equal(blob.length, 4096);
  assert.equal(await sha256Hex(blob), "9e0d85610a0f25de8b24f39286a6854ae0a6ccf15a640c658cc3d6038957ab91");
  const back = unpackYetiThemes(blob);
  assert.deepEqual(back.map(yetiName), YETI_THEMES.map(t => t.name));
  assert.equal(unpackYetiThemes(new Uint8Array(4096).fill(255)), null);
  assert.throws(() => packYetiThemes([]), /at least one/);
`));

test("Yetifeng radios get the chosen themes, with a backup and a read-back", () => run(`
  const radio = await meet("yeti");
  radio.put(0x1E0000, packYetiThemes(YETI_THEMES.slice(0, 2).map(yetiRecord)));
  await readAppearance();
  assert.match($("appearanceStatus").textContent, /Read complete/);
  assert.deepEqual(yetiOnRadio.map(yetiName), ["COLORBLIND", "CYBERPUNK"]);
  toggleYetiTheme("COLORBLIND"); toggleYetiTheme("LCARS");
  assert.ok(pendingAppearance().includes("Themes"));
  const settings = radio.settings.slice(), logo = radio.logo.slice();
  await writeAppearance();
  assert.match($("appearanceStatus").textContent, /verified/);
  assert.deepEqual(yetiOnRadio.map(yetiName), ["CYBERPUNK", "LCARS"]);
  assert.ok(downloads.some(d => /themes/.test(d.name)));
  assert.ok(sameBytes(radio.settings, settings) && sameBytes(radio.logo, logo));
  assert.deepEqual(pendingAppearance(), []);
`));

test("the firmware list names a project, what it fits and where it lives", () => run(`
  assert.ok(OTHER_FIRMWARE.length >= 8);
  for (const f of OTHER_FIRMWARE) {
    assert.ok(f.name && f.by && f.about && f.fits);
    assert.match(f.url, /^https:\\/\\/github\\.com\\/[\\w.-]+\\/[\\w.-]+$/);
  }
`));
