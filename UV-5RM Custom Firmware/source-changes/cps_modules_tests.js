// Run with node --test cps_modules_tests.js after generating AR-5RM_CPS.html.
// Tests cps_updates.js (GitHub updates) and cps_anim.js (startup animation, see STARTUP_ANIMATION.md).
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const test = require("node:test");

const page = fs.readFileSync(process.env.CPS_PAGE || path.resolve(__dirname, "../../AR-5RM_CPS.html"), "utf8");
let script = page.match(/<script>([\s\S]*?)<\/script>/)[1].split("/* ---------- wiring")[0];
for (const [file, mount] of [["cps_updates.js", "function mountUpdates("], ["cps_anim.js", "function mountAnimation("]]) {
  if (!script.includes(mount)) script += "\n" + fs.readFileSync(path.join(__dirname, file), "utf8");
}
const fakeRadio = fs.readFileSync(path.join(__dirname, "uploader_tests.js"), "utf8").split("(async function")[0];

/* Enough of a DOM for the mount functions. */
class FakeElement {
  constructor(tag) {
    Object.assign(this, { tagName: tag.toUpperCase(), children: [], attrs: {}, listeners: {}, style: { setProperty() {} }, dataset: {},
      value: "", textContent: "", className: "", hidden: false, disabled: false, checked: false });
    this.classList = { toggle: (name, on) => { this.attrs["class:" + name] = on; }, add() {}, remove() {} };
  }
  append(...nodes) { this.children.push(...nodes); }
  replaceChildren(...nodes) { this.children = nodes; if (!nodes.length) this.textContent = ""; }
  remove() {}
  setAttribute(name, value) { this.attrs[name] = String(value); }
  removeAttribute(name) { delete this.attrs[name]; }
  addEventListener(name, run) { (this.listeners[name] ||= []).push(run); }
  async fire(name) { for (const run of this.listeners[name] || []) await run({ target: this, preventDefault() {}, stopPropagation() {} }); }
  getContext() {
    return { fillRect() {}, clearRect() {}, drawImage() {}, putImageData() {}, strokeRect() {}, fillText() {},
      createImageData: (w, h) => ({ width: w, height: h, data: new Uint8ClampedArray(w * h * 4) }) };
  }
  all() { return [this, ...this.children.flatMap(c => c instanceof FakeElement ? c.all() : [])]; }
  text() { return this.textContent + this.children.map(c => c instanceof FakeElement ? c.text() : String(c)).join(" "); }
  button(label) {
    const found = this.all().find(e => e.tagName === "BUTTON" && e.text().includes(label));
    assert.ok(found, `no "${label}" button`);
    return found;
  }
}

function run(body, extra = {}) {
  const controls = new Map();
  const head = new FakeElement("head");
  const document = {
    head, body: new FakeElement("body"),
    getElementById(id) {
      if (/^(up|anim)-/.test(id)) return head.children.find(c => c.id === id) || null;
      if (!controls.has(id)) controls.set(id, new FakeElement("div"));
      return controls.get(id);
    },
    createElement: tag => new FakeElement(tag),
    createTextNode: text => text,
    addEventListener() {},
  };
  const ctx = vm.createContext({
    assert, document, FakeElement, navigator: { serial: {}, onLine: true }, performance, setTimeout, clearTimeout,
    requestAnimationFrame: () => 0, cancelAnimationFrame() {}, AbortController, DOMException, Headers, URL, Response,
    TextEncoder, TextDecoder, ReadableStream, WritableStream, atob, btoa, crypto: globalThis.crypto, console,
    fetch: () => { throw new Error("unexpected network call"); }, ...extra,
  });
  return vm.runInContext(`
    ${script}
    ${fakeRadio}
    const same = (a, b) => assert.ok(sameBytes(a, b), "bytes differ");
    const settle = async () => { for (let i = 0; i < 60; i++) await new Promise(r => setTimeout(r, 0)); };

    /* The animation region as STARTUP_ANIMATION.md describes it: 512-byte writes that only clear bits, with a
       4 KB erase before chunks 0, 8, 16... */
    class AnimRadio extends FakeRadio {
      constructor(claimed = true) {
        super(new Uint8Array());
        Object.assign(this, { nor: new Uint8Array(0x2A000).fill(0xFF), supported: true, chunks: [], erased: [], blocks: [],
          dieAfter: Infinity, badBit: -1, log: [], probes: 0 });
        if (claimed) this.nor.set([0x41, 0x4E, 0x4D, 0x52], 0x29000);
      }
      handle(cmd, addr, data, crc, body) {
        assert.equal(crc, crc16(body));
        if (cmd === 0x44) {
          const at = addr * 64 - 0x1C5000;
          assert.ok(at >= 0 && at + 64 <= this.nor.length, "read outside the region");
          this.blocks.push(at);
          return this.reply(this.frame(cmd, addr, this.nor.subarray(at, at + 64)));
        }
        if (cmd !== 0x6D) return super.handle(cmd, addr, data, crc, body);
        if (!this.supported) return this.reply(this.frame(0xEE, addr, [3]));
        if (addr === 0xFFFF && !data.length) { this.probes++; return this.reply(this.frame(cmd, addr)); }
        if (addr > 335 || data.length !== 512) return this.reply(this.frame(0xEE, addr, [2]));
        this.log.push("write");
        if (addr % 8 === 0) { this.nor.fill(0xFF, addr * 512, addr * 512 + 4096); this.erased.push(addr / 8); }
        for (let i = 0; i < 512; i++) this.nor[addr * 512 + i] &= data[i];
        if (this.badBit >= addr * 512 && this.badBit < addr * 512 + 512) this.nor[this.badBit] ^= 1;
        this.chunks.push(addr);
        this.reply(this.frame(cmd, addr));
      }
      /* The same commands without the serial framing. Dying is immediate here: the real link waits ten seconds. */
      link() {
        return {
          send: async (cmd, addr, data = new Uint8Array()) => {
            if (cmd === 0x6D && this.chunks.length >= this.dieAfter) throw new Error("Lost contact with the radio.");
            let out;
            this.isOpen = true;
            this.reply = bytes => { out = bytes; };
            const f = makeFrame(cmd, addr, data);
            this.handle(cmd, addr, [...data], crc16(f.subarray(1, -2)), f.subarray(1, -2));
            if (out[1] === 0xEE) throw Object.assign(new Error("The radio refused a command."), { radioCode: out[6] });
            return { cmd, addr, data: Uint8Array.from(out.slice(6, -2)) };
          },
          end: async () => {},
        };
      }
    }
    const saved = [];
    const save = async (name, data) => { saved.push({ name, data }); };
    /* n frames of flat stripes, so every frame and row differs. */
    const sample = (n, scale, units = 10, repeats = 1, seed = 0) => {
      const [w, h] = scale === 1 ? [160, 128] : [80, 64];
      return animEncode({ units, repeats, scale, frames: Array.from({ length: n }, (_, f) => ({
        palette: Array.from({ length: 16 }, (_, i) => (f * 4096 + i * 257 + seed) & 0xFFFF),
        pixels: Uint8Array.from({ length: w * h }, (_, p) => (p + Math.floor(p / w) + f + seed) & 15) })) });
    };
    (async () => { ${body} })();
  `, ctx);
}

/* ---------- animation: format ---------- */
test("encoding matches the document byte for byte at full resolution", () => run(`
  const palette = Array.from({ length: 16 }, (_, i) => 0x1200 + i);
  const pixels = new Uint8Array(160 * 128);
  pixels[0] = 0xA; pixels[1] = 0x5; pixels[159] = 0xC; pixels[160] = 0xD; pixels[160 * 128 - 1] = 0xE;
  const blank = { palette: Array(16).fill(0), pixels: new Uint8Array(160 * 128).fill(3) };
  const bytes = animEncode({ frames: [{ palette, pixels }, blank], units: 12, repeats: 3, scale: 1 });
  assert.equal(bytes.length, 0x1000 + 2 * 10240);
  assert.deepEqual([...bytes.subarray(0, 4)], [0x00, 0x12, 0x01, 0x12]);
  assert.deepEqual([...bytes.subarray(30, 34)], [0x0F, 0x12, 0, 0]);
  assert.ok(bytes.subarray(64, 0xE00).every(b => b === 0xFF));
  assert.deepEqual([...bytes.subarray(0xE00, 0xE08)], [0x41, 0x4E, 0x4D, 0x31, 2, 12, 3, 1]);
  assert.ok(bytes.subarray(0xE08, 0x1000).every(b => b === 0xFF));
  assert.equal(bytes[0x1000], 0xA5);
  assert.equal(bytes[0x1000 + 79], 0x0C);
  assert.equal(bytes[0x1000 + 80], 0xD0);
  assert.equal(bytes[0x1000 + 10239], 0x0E);
  assert.equal(bytes[0x1000 + 10240], 0x33);
`));

test("half resolution frames are 2560 bytes, 80 pixels to a row", () => run(`
  const pixels = new Uint8Array(80 * 64);
  pixels[80] = 9;
  const frames = Array.from({ length: 64 }, () => ({ palette: Array(16).fill(0xF800), pixels }));
  const bytes = animEncode({ frames, units: 3, repeats: 1, scale: 2 });
  assert.equal(bytes.length, 0x1000 + 64 * 2560);
  assert.ok(bytes.length <= 0x2A000);
  assert.deepEqual([...bytes.subarray(2046, 2050)], [0x00, 0xF8, 0xFF, 0xFF]);
  assert.equal(bytes[0x1000 + 40], 0x90);
  assert.equal(bytes[0x1000 + 63 * 2560 + 40], 0x90);
`));

test("limits are enforced and out-of-range headers mean no animation", () => run(`
  assert.throws(() => sample(17, 1), /16/);
  assert.throws(() => sample(65, 2), /64/);
  assert.throws(() => sample(0, 1), /frame/);
  for (const [units, repeats] of [[2, 1], [201, 1], [10, 0], [10, 11]]) assert.throws(() => sample(1, 1, units, repeats));
  assert.equal(sample(16, 1).length, 0x1000 + 163840);
  const head = sample(16, 1, 200, 10).slice(0xE00, 0x1000);
  assert.equal(JSON.stringify(animHeader(head)), JSON.stringify({ count: 16, units: 200, repeats: 10, scale: 1 }));
  for (const [at, value] of [[0, 0x42], [3, 0x32], [4, 0], [4, 17], [5, 2], [5, 201], [6, 0], [6, 11], [7, 0], [7, 3]]) {
    const bad = head.slice(); bad[at] = value;
    assert.equal(animHeader(bad), null, at + "=" + value);
  }
  assert.equal(animHeader(new Uint8Array(512).fill(0xFF)), null);
  const half = sample(64, 2).slice(0xE00, 0x1000);
  assert.equal(animHeader(half).count, 64);
  half[4] = 65; assert.equal(animHeader(half), null);
`));

test("decoding gives back what was encoded, with half resolution doubled", () => run(`
  const pixels = Uint8Array.from({ length: 80 * 64 }, (_, i) => i % 16);
  const palette = Array.from({ length: 16 }, (_, i) => i * 4000);
  const doc = animDecode(animEncode({ frames: [{ palette, pixels }], units: 5, repeats: 2, scale: 2 }));
  assert.equal(doc.units, 5); assert.equal(doc.repeats, 2); assert.equal(doc.scale, 2);
  assert.ok(sameBytes(doc.frames[0].pixels, pixels));
  const screen = animScreen(doc, 0);
  assert.equal(screen.length, 160 * 128);
  assert.equal(screen[0], screen[161]);
  assert.equal(screen[2], palette[1]);
  assert.equal(screen[160 * 2], palette[80 % 16]);
`));

/* ---------- animation: radio ---------- */
test("writes palettes, then frames, then the header, and erases as it goes", () => run(`
  const radio = new AnimRadio(), region = sample(3, 1);
  const result = await animUpload(radio.link(), region, { save });
  const frames = Array.from({ length: 60 }, (_, i) => 8 + i);
  assert.equal(radio.chunks.join(), [0, 1, 2, 3, ...frames, 7].join());
  assert.equal(radio.erased.join(), "0,1,2,3,4,5,6,7,8");
  same(radio.nor.subarray(0, region.length), region);
  assert.ok(radio.nor.subarray(region.length, 0x29000).every(b => b === 0xFF));
  assert.equal(radio.probes, 1);
  assert.equal(saved.length, 0);
  assert.equal(result.written, true);
`));

test("the first write claims a blank region, checks the claim, then goes on", () => run(`
  const radio = new AnimRadio(false), region = sample(1, 2);
  await animUpload(radio.link(), region, { save });
  assert.equal(radio.chunks.join(), "328,0,1,2,3,8,9,10,11,12,7");
  assert.equal(String.fromCharCode(...radio.nor.subarray(0x29000, 0x29004)), "ANMR");
  assert.ok(radio.nor.subarray(0x29004).every(b => b === 0xFF));
  assert.equal(new Set(radio.blocks).size, 2688, "the whole region was read");
  same(radio.nor.subarray(0, region.length), region);

  const bad = new AnimRadio(false);
  bad.badBit = 0x29002;
  await assert.rejects(() => animUpload(bad.link(), region, { save }), /doesn't match/);
  assert.equal(bad.chunks.join(), "328");
`));

test("a claim cut short counts as blank", () => run(`
  const region = sample(1, 2), claim = [0x41, 0x4E, 0x4D, 0x52];
  for (const bytes of [[0], [0, 1], [0, 1, 2], [3], [1, 3]]) {
    const radio = new AnimRadio(false);
    for (const i of bytes) radio.nor[0x29000 + i] = claim[i];
    await animUpload(radio.link(), region, { save });
    assert.equal(radio.chunks[0], 328);
    assert.equal([...radio.nor.subarray(0x29000, 0x29004)].join(), claim.join());
    same(radio.nor.subarray(0, region.length), region);
  }
`));

test("a full write and read-back work over the real frame format", () => run(`
  port = new AnimRadio();
  const region = sample(2, 2), seen = [];
  await withLink(async link => { await animUpload(link, region, { save, onProgress: f => seen.push(f) }); await link.end(); });
  same(port.nor.subarray(0, region.length), region);
  assert.ok(seen.every((f, i) => f >= 0 && f <= 1 && (!i || f >= seen[i - 1])));
  assert.equal(seen.at(-1), 1);
`));

test("an interrupted write leaves no valid animation at any point", () => run(`
  // Any interruption can also be followed by a complete write.
  const old = sample(2, 2, 20, 2, 7), region = sample(4, 2);
  const total = 4 + 4 * 5 + 1;
  for (let dieAfter = 1; dieAfter < total; dieAfter++) {
    const radio = new AnimRadio();
    radio.nor.set(old);
    radio.dieAfter = dieAfter;
    await assert.rejects(() => animUpload(radio.link(), region, { save }), /Lost contact/);
    assert.equal(radio.chunks.length, dieAfter);
    assert.equal(animHeader(radio.nor.subarray(0xE00)), null, "after " + dieAfter);
    radio.dieAfter = Infinity;
    await animUpload(radio.link(), region, { save });
    same(radio.nor.subarray(0, region.length), region);
  }
  assert.equal(saved.length, total - 1, "leftovers are not backed up");
  const first = new AnimRadio(false);
  first.dieAfter = 9;
  await assert.rejects(() => animUpload(first.link(), region, { save }), /Lost contact/);
  first.dieAfter = Infinity;
  await animUpload(first.link(), region, { save });
  same(first.nor.subarray(0, region.length), region);
`));

test("a longer animation can replace a shorter one, and one can follow a removal", () => run(`
  const radio = new AnimRadio(false), short = sample(2, 2), long = sample(16, 1);
  await animUpload(radio.link(), long, { save });
  await animUpload(radio.link(), short, { save });
  await animUpload(radio.link(), long, { save });
  same(radio.nor.subarray(0, long.length), long);
  assert.equal(await animRemove(radio.link(), { save }), true);
  await animUpload(radio.link(), short, { save });
  same(radio.nor.subarray(0, short.length), short);
  assert.equal(radio.chunks.filter(c => c === 328).length, 1);
  assert.equal(saved.length, 3);
`));

test("data that isn't ours stops the write and is left alone", () => run(`
  const region = sample(3, 2);
  const cases = [0, 0x900, 0x1000, 0x20000, 0x28FFF, 0x29003, 0x29004, 0x29200, 0x29FFF].map(at => nor => { nor[at] = 0x12; });
  cases.push(nor => nor.set(sample(2, 2)));                      // a valid header, but no claim
  cases.push(nor => { nor.set([0x41, 0x4E], 0x29000); nor[5] = 0; }); // half a claim and something else
  for (const spoil of cases) {
    const radio = new AnimRadio(false);
    spoil(radio.nor);
    const before = radio.nor.slice();
    await assert.rejects(() => animUpload(radio.link(), region, { save }), /isn't blank/);
    assert.equal(radio.chunks.length, 0);
    same(radio.nor, before);
    assert.equal(saved.length, 0);
  }
  const radio = new AnimRadio(false);
  radio.nor.set(region);
  await assert.rejects(() => animRemove(radio.link(), { save }), /isn't blank/);
  assert.equal(radio.chunks.length, 0);
`));

test("an existing animation is saved to a file before anything changes", () => run(`
  const radio = new AnimRadio(), old = sample(5, 2, 20, 2, 9);
  radio.nor.set(old);
  const next = sample(1, 1);
  await animUpload(radio.link(), next, { save: async (name, data) => { radio.log.push("backup"); saved.push({ name, data }); } });
  assert.equal(radio.log[0], "backup");
  assert.equal(radio.log.filter(x => x === "backup").length, 1);
  assert.match(saved[0].name, /^startup-animation-backup-.*\\.json$/);
  same(animUnpack(saved[0].data), old);
  same(radio.nor.subarray(0, next.length), next);

  for (const fail of [async () => false, async () => { throw new Error("disk full"); }]) {
    const other = new AnimRadio();
    other.nor.set(old);
    await assert.rejects(() => animUpload(other.link(), next, { save: fail }), /backup|disk full/);
    await assert.rejects(() => animRemove(other.link(), { save: fail }), /backup|disk full/);
    assert.equal(other.chunks.length, 0);
  }
`));

test("writing what is already there changes nothing", () => run(`
  const radio = new AnimRadio(), region = sample(2, 2);
  radio.nor.set(region);
  assert.equal((await animUpload(radio.link(), region, { save })).written, false);
  assert.equal(radio.chunks.length + saved.length, 0);
`));

test("a bad read-back is reported", () => run(`
  const region = sample(2, 2);
  for (const at of [5, 0x1003, region.length - 1]) {
    const radio = new AnimRadio();
    radio.badBit = at;
    await assert.rejects(() => animUpload(radio.link(), region, { save }), /doesn't match/);
  }
`));

test("firmware without animations is told apart from other errors", () => run(`
  const radio = new AnimRadio();
  radio.supported = false;
  for (const action of [() => animUpload(radio.link(), sample(1, 2), { save }), () => animRemove(radio.link(), { save }), () => animRead(radio.link(), {})]) {
    await assert.rejects(action, /Apps & firmware/);
  }
  assert.equal(radio.blocks.length, 0);
  const broken = { send: async () => { throw new Error("Lost contact"); } };
  await assert.rejects(() => animUpload(broken, sample(1, 2), { save }), /Lost contact/);
`));

test("removing backs up, then writes only a blank chunk 0", () => run(`
  const radio = new AnimRadio(), old = sample(2, 2);
  radio.nor.set(old);
  assert.equal(await animRemove(radio.link(), { save }), true);
  assert.equal(radio.chunks.join(), "0");
  assert.equal(animHeader(radio.nor.subarray(0xE00)), null);
  same(animUnpack(saved[0].data), old);
  assert.equal(await animRemove(radio.link(), { save }), false);
  assert.equal(await animRemove(new AnimRadio(false).link(), { save }), false);
  assert.equal(radio.chunks.length, 1);
  assert.equal(radio.nor[0x29000], 0x41, "the claim stays");
`));

test("reading asks only for the bytes in use", () => run(`
  const radio = new AnimRadio(), region = sample(3, 2, 7, 4);
  radio.nor.set(region);
  same(await animRead(radio.link(), {}), region);
  assert.equal(radio.blocks.length, 1 + 2 + 3 * 40);
  assert.equal(new Set(radio.blocks).size, radio.blocks.length);
  const empty = new AnimRadio(false);
  assert.equal(await animRead(empty.link(), {}), null);
  assert.equal(empty.blocks.length, 1);
`));

test("saved files round-trip and damaged ones are refused", () => run(`
  const region = sample(3, 2), text = animPack(region), doc = JSON.parse(text);
  same(animUnpack(text), region);
  const broken = change => { const copy = structuredCopy(doc); change(copy); return JSON.stringify(copy); };
  function structuredCopy(value) { return JSON.parse(JSON.stringify(value)); }
  assert.throws(() => animUnpack("not json"), /animation file/);
  assert.throws(() => animUnpack("null"), /animation file/);
  assert.throws(() => animUnpack(broken(d => { d.format = "other"; })), /animation file/);
  assert.throws(() => animUnpack(broken(d => { d.data = "%%%"; })), /damaged/);
  assert.throws(() => animUnpack(broken(d => { d.data = 5; })), /damaged/);
  assert.throws(() => animUnpack(broken(d => { d.data = d.data.slice(0, -400); })), /damaged/);
  assert.throws(() => animUnpack(broken(d => { d.crc ^= 1; })), /damaged/);
  const long = new Uint8Array(region.length + 512).fill(0xFF); long.set(region);
  assert.throws(() => animUnpack(JSON.stringify({ format: doc.format, crc: crc16(long), data: btoa(String.fromCharCode(...long)) })), /damaged/);
  const odd = region.slice(); odd[0xE07] = 3;
  assert.throws(() => animUnpack(JSON.stringify({ format: doc.format, crc: crc16(odd), data: btoa(String.fromCharCode(...odd)) })), /damaged/);
`));

/* ---------- animation: GIF ---------- */
// Builds GIFs with uncompressed-style LZW: a clear code often enough that codes never grow.
const gifTools = `
  function lzw(pixels, bits) {
    const clear = 1 << bits, codes = [];
    pixels.forEach((p, i) => { if (i % (clear - 2) === 0) codes.push(clear); codes.push(p); });
    codes.push(clear + 1);
    const out = []; let acc = 0, n = 0;
    for (const c of codes) { acc |= c << n; n += bits + 1; while (n >= 8) { out.push(acc & 255); acc >>= 8; n -= 8; } }
    if (n) out.push(acc & 255);
    const blocks = [bits];
    for (let i = 0; i < out.length; i += 255) { const part = out.slice(i, i + 255); blocks.push(part.length, ...part); }
    return [...blocks, 0];
  }
  const RED = [255,0,0], GREEN = [0,255,0], BLUE = [0,0,255], WHITE = [255,255,255];
  function gif(w, h, frames, global = [RED, GREEN, BLUE, WHITE]) {
    const out = [...new TextEncoder().encode("GIF89a"), w, 0, h, 0, 0x81, 0, 0, ...global.flat()];
    for (const f of frames) {
      out.push(0x21, 0xF9, 4, (f.disposal || 0) << 2 | (f.clear === undefined ? 0 : 1), f.delay ?? 10, 0, f.clear ?? 0, 0);
      out.push(0x2C, f.x || 0, 0, f.y || 0, 0, f.w ?? w, 0, f.h ?? h, 0, (f.interlace ? 0x40 : 0) | (f.local ? 0x81 : 0));
      if (f.local) out.push(...f.local.flat());
      out.push(...lzw(f.pixels, 3));
    }
    return Uint8Array.from([...out, 0x3B]);
  }
  const read = bytes => { const g = animGif(bytes), out = []; g.play((rgba, i, ms) => out.push({ px: [...rgba], ms })); return { ...g, out }; };
  const at = (frame, i) => frame.px.slice(i * 4, i * 4 + 3).join();
`;

test("GIF frames honor transparency and every disposal method", () => run(gifTools + `
  const g = read(gif(2, 2, [
    { pixels: [0, 0, 0, 0], delay: 5 },
    { x: 1, y: 0, w: 1, h: 2, pixels: [1, 3], clear: 3, disposal: 3, delay: 20 },
    { x: 0, y: 1, w: 1, h: 1, pixels: [2], disposal: 2 },
    { x: 1, y: 1, w: 1, h: 1, pixels: [3] },
  ]));
  assert.equal(g.width, 2); assert.equal(g.count, 4);
  assert.equal(g.out.map(f => f.ms).join(), "50,200,100,100");
  assert.equal([0, 1, 2, 3].map(i => at(g.out[0], i)).join("|"), "255,0,0|255,0,0|255,0,0|255,0,0");
  assert.equal(at(g.out[1], 1), "0,255,0");
  assert.equal(at(g.out[1], 3), "255,0,0");
  assert.equal(at(g.out[2], 1), "255,0,0", "restored to previous");
  assert.equal(at(g.out[2], 2), "0,0,255");
  assert.equal(g.out[3].px[2 * 4 + 3], 0, "cleared to background");
  assert.equal(at(g.out[3], 3), "255,255,255");
`));

test("GIF interlacing, local palettes, tiny delays and truncated files", () => run(gifTools + `
  const rows = [0, 1, 2, 3, 0, 1, 2, 3, 1], order = [0, 8, 4, 2, 6, 1, 3, 5, 7];
  const g = read(gif(2, 9, [{ interlace: true, delay: 1, pixels: order.flatMap(r => [rows[r], rows[r]]) }]));
  const colors = [RED, GREEN, BLUE, WHITE];
  rows.forEach((c, r) => assert.equal(at(g.out[0], r * 2 + 1), colors[c].join(), "row " + r));
  assert.equal(g.out[0].ms, 100);
  const local = read(gif(1, 1, [{ pixels: [1], local: [[1,2,3], [9,8,7], [0,0,0], [0,0,0]] }, { pixels: [1] }]));
  assert.equal(at(local.out[0], 0), "9,8,7");
  assert.equal(at(local.out[1], 0), "0,255,0");
  const two = gif(4, 4, [{ pixels: Array(16).fill(0) }, { pixels: Array(16).fill(1) }]);
  assert.equal(read(two.slice(0, -12)).count, 1);
  assert.throws(() => animGif(two.slice(0, 20)), /GIF/);
  assert.throws(() => animGif(new Uint8Array(40)), /GIF/);
`));

test("GIF LZW codes grow past 9 bits and handle the self-referencing code", () => run(`
  const bytes = Uint8Array.from(atob(GIF_B64), c => c.charCodeAt(0));
  const g = animGif(bytes);
  let ok = true, frames = 0;
  g.play((rgba, i) => {
    frames++;
    for (let p = 0; p < 64 * 64; p++) {
      const v = i === 0 ? (p * p + (p >> 3)) & 255 : 7;
      if (rgba[p * 4] !== v || rgba[p * 4 + 1] !== 255 - v || rgba[p * 4 + 3] !== 255) ok = false;
    }
  });
  assert.equal(frames, 2);
  assert.ok(ok);
`, { GIF_B64: fs.readFileSync(path.join(__dirname, "cps_modules_tests.js"), "utf8").match(/^\/\/ GIF: (\S+)$/m)[1] }));

/* ---------- animation: sampling and color ---------- */
test("frames that fit are kept with their own timing", () => run(`
  const plan = animPlan({ durations: Array(10).fill(80), start: 0, end: 800, max: 16 });
  assert.equal(plan.count, 10); assert.equal(plan.units, 8);
  assert.equal(plan.picks.join(), "0,1,2,3,4,5,6,7,8,9");
  // A long hold becomes repeated frames, so the rhythm survives.
  const held = animPlan({ durations: [100, 100, 300], start: 0, end: 500, max: 16 });
  assert.equal(held.count * held.units, 50);
  assert.equal(held.picks.join(), "0,1,2,2,2");
  // 30 fps GIFs alternate 30 and 40 ms. That isn't a rhythm worth repeating frames for.
  assert.equal(animPlan({ durations: [30, 30, 40, 30, 30, 40], start: 0, end: 200, max: 16 }).picks.join(), "0,1,2,3,4,5");
`));

test("too many frames are sampled evenly and keep the duration", () => run(`
  for (const [n, ms, max] of [[120, 40, 16], [200, 50, 64], [90, 33, 16], [65, 100, 64], [500, 20, 64]]) {
    const total = Math.min(n * ms, 10000);
    const plan = animPlan({ durations: Array(n).fill(ms), start: 0, end: total, max });
    assert.ok(plan.count <= max && plan.count > max * 0.45, plan.count + " of " + max);
    assert.ok(Math.abs(plan.count * plan.units * 10 - total) <= plan.units * 5, plan.count * plan.units * 10 + " for " + total);
    const gaps = plan.picks.slice(1).map((p, i) => p - plan.picks[i]);
    assert.ok(Math.max(...gaps) - Math.min(...gaps) <= 1);
  }
  const part = animPlan({ durations: Array(100).fill(100), start: 4000, end: 5000, max: 16 });
  assert.equal(part.picks.join(), "40,41,42,43,44,45,46,47,48,49");
  const clip = animPlan({ durations: null, start: 1000, end: 3000, max: 16 });
  assert.ok(clip.count >= 15 && clip.times[0] >= 1000 && clip.times.at(-1) < 3000);
  assert.ok(Math.abs(clip.count * clip.units * 10 - 2000) <= 80);
`));

test("play time never passes ten seconds", () => run(`
  const plan = animPlan({ durations: Array(400).fill(100), start: 0, end: 40000, max: 64 });
  assert.ok(plan.count * plan.units <= 1000);
  assert.ok(plan.picks.at(-1) > 390);
  assert.equal(animMaxRepeats(10, 100), 1);
  assert.equal(animMaxRepeats(10, 10), 10);
  assert.equal(animMaxRepeats(16, 20), 3);
  assert.equal(animMaxUnits(64), 15);
  assert.equal(animMaxUnits(1), 200);
`));

test("sixteen or fewer colors come through exactly, and more stay close", () => run(`
  const flat = new Uint8Array(80 * 64 * 3);
  for (let p = 0; p < 80 * 64; p++) flat.set([(p % 16) * 16, 255, 0], p * 3);
  const word = (r, g, b) => Math.round(r * 31 / 255) << 11 | Math.round(g * 63 / 255) << 5 | Math.round(b * 31 / 255);
  for (const dither of [false, true]) {
    const q = animQuantize(flat, 80, 64, { dither });
    for (let p = 0; p < 80 * 64; p++) assert.equal(q.palette[q.pixels[p]], word((p % 16) * 16, 255, 0));
  }
  const ramp = new Uint8Array(80 * 64 * 3);
  for (let p = 0; p < 80 * 64; p++) ramp.fill(Math.floor((p % 80) * 255 / 79), p * 3, p * 3 + 3);
  const q = animQuantize(ramp, 80, 64, { dither: false });
  assert.equal(q.palette.length, 16);
  let worst = 0;
  for (let p = 0; p < 80 * 64; p++) worst = Math.max(worst, Math.abs((q.palette[q.pixels[p]] >> 11) * 8.2 - ramp[p * 3]));
  assert.ok(worst < 20, "worst " + worst);
`));

test("the color space round-trips every RGB565 color", () => run(`
  const lab = animLab();
  for (let c = 0; c < 65536; c++) if (animLabTo565(lab[c * 3], lab[c * 3 + 1], lab[c * 3 + 2]) !== c) assert.fail("0x" + c.toString(16));
`));

test("black bars stay black and still areas don't shimmer", () => run(`
  const w = 160, h = 128;
  const scene = shift => {
    const rgb = new Uint8Array(w * h * 3);
    for (let y = 16; y < 112; y++) for (let x = 0; x < w; x++) {
      const inBall = (x - 30 - shift) ** 2 + (y - 64) ** 2 < 100;
      rgb.set(inBall ? [240, 60, 40] : [x, y * 2, 120], (y * w + x) * 3);
    }
    return rgb;
  };
  const a = animQuantize(scene(0), w, h, { dither: true });
  const b = animQuantize(scene(4), w, h, { dither: true, previous: a });
  let changed = 0, still = 0;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const p = y * w + x;
    if (y < 16 || y >= 112) { assert.equal(a.palette[a.pixels[p]], 0); assert.equal(b.palette[b.pixels[p]], 0); }
    if (x > 60) { still++; if (a.palette[a.pixels[p]] !== b.palette[b.pixels[p]]) changed++; }
  }
  assert.ok(changed / still < 0.02, changed + " of " + still + " still pixels changed");
`));

test("fit letterboxes on black and fill crops", () => run(`
  const rgba = new Uint8ClampedArray(20 * 10 * 4);
  for (let p = 0; p < 200; p++) rgba.set([p % 20 < 10 ? 255 : 0, 0, 200, 255], p * 4);
  const fit = animResample(rgba, 20, 10, 160, 128, "fit"), fill = animResample(rgba, 20, 10, 160, 128, "fill");
  const px = (rgb, x, y) => [...rgb.subarray((y * 160 + x) * 3, (y * 160 + x) * 3 + 3)].join();
  assert.equal(px(fit, 10, 5), "0,0,0");
  assert.equal(px(fit, 10, 64), "255,0,200");
  assert.equal(px(fill, 10, 0), "255,0,200");
  assert.equal(px(fill, 150, 127), "0,0,200");
  rgba.fill(0);
  assert.equal(px(animResample(rgba, 20, 10, 160, 128, "fill"), 80, 64), "0,0,0");
`));

/* ---------- updates ---------- */
const updateTools = `
  const enc = text => new TextEncoder().encode(text);
  const files = { "UV-5RM Custom Firmware/apps/fm.app": appFile("FM", 200), "UV-5RM Custom Firmware/apps/text.app": appFile("TEXT", 300),
    "AR-5RM Firmware/AR-5RM_NRF_BASELINE.BF": enc("firmware image"), "AR-5RM_CPS.html": enc("<!doctype html>") };
  function appFile(name, size) { const b = new Uint8Array(size); b.set(enc("OVL1")); b.set(enc(name), 12); return b; }
  const entry = async (path, name) => ({ ...(name ? { name } : {}), path, size: files[path].length, sha256: await sha256Hex(files[path]) });
  const COLORS = Object.fromEntries(THEME_KEYS.map((k, i) => [k, [i, 2 * i, 3 * i]]));
  const manifest = async () => ({
    format: "ar-5rm-updates-v1", version: "0.2.0", date: "2026-12-24", notes: "Animations.",
    firmware: await entry("AR-5RM Firmware/AR-5RM_NRF_BASELINE.BF", "AR-5RM NRF baseline"),
    apps: [await entry("UV-5RM Custom Firmware/apps/fm.app", "FM"), await entry("UV-5RM Custom Firmware/apps/text.app", "TEXT")],
    themes: [{ name: "EMBER", colors: COLORS }], cps: await entry("AR-5RM_CPS.html"),
  });
  const RAW = "https://raw.githubusercontent.com/Pyrodrifter/AR-5RM-Radio-Mod/v0.2.0/";
  const release = (tag, extra = {}) => ({ tag_name: tag, name: "Release " + tag, body: "Notes", draft: false, prerelease: true,
    published_at: "2026-12-24T10:00:00Z", html_url: "https://github.com/Pyrodrifter/AR-5RM-Radio-Mod/releases/tag/" + tag,
    assets: [{ name: "a.BF", size: 5, browser_download_url: "https://github.com/Pyrodrifter/AR-5RM-Radio-Mod/releases/download/" + tag + "/a.BF" }], ...extra });
  const calls = [];
  let api = () => new Response(JSON.stringify([release("v0.2.0")]));
  let doc = null;
  function online() {
    fetch = async (url, options) => {
      calls.push({ url, options });
      if (url.startsWith("https://api.github.com/")) return api();
      assert.ok(url.startsWith("https://raw.githubusercontent.com/Pyrodrifter/AR-5RM-Radio-Mod/"), url);
      const path = decodeURIComponent(url.split("/").slice(6).join("/"));
      if (path === "updates.json") return doc ? new Response(JSON.stringify(doc)) : new Response("404: Not Found", { status: 404 });
      return files[path] ? new Response(files[path]) : new Response("", { status: 404 });
    };
  }
  const events = [];
  const makeHost = () => ({
    isBusy: () => false, setBusy(v) { events.push("busy " + v); }, notice() {}, stamp: () => "S", describeError: e => e.message,
    saveFile: (name, data) => { events.push(["save", name, data.length]); },
    stageFirmware: f => { events.push(["firmware", f.name, f.bytes.length, f.sha256, f.source]); },
    stageApps: (list, source) => { events.push(["apps", list.map(a => a.name + a.bytes.length).join(), source]); },
    addThemes: list => { events.push(["themes", list.map(t => t.name).join()]); },
    baseline: { name: "AR-5RM NRF baseline", sha256: "0".repeat(64) }, apps: [{ name: "FM", bytes: files["UV-5RM Custom Firmware/apps/fm.app"] }],
  });
`;

test("manifests are validated field by field", () => run(updateTools + `
  const good = await manifest();
  const parsed = upCheckManifest(good);
  assert.equal(parsed.version, "0.2.0"); assert.equal(parsed.apps.length, 2); assert.equal(parsed.themes[0].name, "EMBER");
  assert.equal(upCheckManifest({ format: "ar-5rm-updates-v1", version: "1" }).firmware, null);
  const bad = (change, pattern = /updates\\.json/) => {
    const copy = JSON.parse(JSON.stringify(good)); change(copy);
    assert.throws(() => upCheckManifest(copy), pattern);
  };
  assert.throws(() => upCheckManifest(null), /updates\\.json/);
  bad(m => { m.format = "ar-5rm-updates-v2"; }, /newer CPS/);
  bad(m => { m.format = 3; });
  bad(m => { delete m.version; });
  bad(m => { m.date = "yesterday"; });
  bad(m => { m.firmware.sha256 = "abc"; });
  bad(m => { m.firmware.size = 1e7; });
  bad(m => { m.apps[0].size = 40000; });
  bad(m => { m.apps[0].size = 1.5; });
  bad(m => { m.apps[1].name = "FM"; });
  bad(m => { m.apps[0].name = "A NAME THAT IS TOO LONG"; });
  bad(m => { m.apps = {}; });
  bad(m => { m.themes[0].name = "THIRTEEN CHAR"; });
  bad(m => { m.themes[0].colors.bg = [0, 0, 256]; });
  bad(m => { delete m.themes[0].colors.warn; });
`));

test("paths can't leave the release", () => run(updateTools + `
  assert.equal(upFileUrl("v0.2.0", "UV-5RM Custom Firmware/apps/radio watch.app"), RAW + "UV-5RM%20Custom%20Firmware/apps/radio%20watch.app");
  assert.equal(upFileUrl("v0.2.0", "a#b?c%2e.app"), RAW + "a%23b%3Fc%252e.app");
  for (const path of ["../x.BF", "a/../../x", "a/..", "./x", "/x", "//evil.example/x", "https://evil.example/x", "a\\\\..\\\\x", "a//b", "a/", "", "x\\n", 5, null, "a:b"]) {
    assert.throws(() => upFileUrl("v0.2.0", path), /path/, String(path));
    const m = await manifest(); m.apps[0].path = path;
    assert.throws(() => upCheckManifest(m), /path/, String(path));
  }
  for (const tag of ["..", "../../other/repo/main", "a b", "", "v1/../../x", "-/.."]) assert.throws(() => upFileUrl(tag, "x"), /tag/, tag);
`));

test("downloads are checked for size and hash, and send nothing extra", () => run(updateTools + `
  online(); doc = await manifest();
  const item = doc.firmware, progress = [];
  same(await upDownload("v0.2.0", item, { onProgress: n => progress.push(n) }), files[item.path]);
  assert.equal(progress.at(-1), item.size);
  assert.equal(calls[0].options.credentials, "omit");
  assert.equal(calls[0].options.referrerPolicy, "no-referrer");
  assert.ok(!calls[0].options.body && (calls[0].options.method || "GET") === "GET");
  const whole = files[item.path];
  files[item.path] = enc("firmware imagE");
  await assert.rejects(() => upDownload("v0.2.0", item, {}), /SHA-256/);
  files[item.path] = enc("firmware image and more");
  await assert.rejects(() => upDownload("v0.2.0", item, {}), /size/);
  files[item.path] = enc("firm");
  await assert.rejects(() => upDownload("v0.2.0", item, {}), /size/);
  files[item.path] = whole;
  await assert.rejects(() => upDownload("v0.2.0", { ...item, path: "missing.BF" }, {}), /isn't in this release/);
`));

test("rate limits, offline, server errors and cancelling have their own messages", () => run(updateTools + `
  online();
  const reset = Math.floor(Date.now() / 1000) + 1500;
  api = () => new Response("{}", { status: 403, headers: { "x-ratelimit-remaining": "0", "x-ratelimit-reset": String(reset) } });
  await assert.rejects(() => upReleases({}), e => /hourly limit/.test(e.message) && /25 min/.test(e.message));
  api = () => new Response("{}", { status: 429, headers: { "retry-after": "60" } });
  await assert.rejects(() => upReleases({}), e => /limit/.test(e.message) && /1 min/.test(e.message));
  api = () => new Response("{}", { status: 403 });
  await assert.rejects(() => upReleases({}), /refused/);
  api = () => new Response("", { status: 502 });
  await assert.rejects(() => upReleases({}), /502/);
  api = () => new Response("<html>");
  await assert.rejects(() => upReleases({}), /unexpected/);
  fetch = async () => { throw new TypeError("Failed to fetch"); };
  await assert.rejects(() => upReleases({}), /internet connection/);
  const stop = new AbortController();
  fetch = (url, { signal }) => new Promise((_, no) => signal.addEventListener("abort", () => no(new DOMException("x", "AbortError"))));
  const waiting = upReleases({ signal: stop.signal });
  stop.abort();
  await assert.rejects(waiting, /canceled/i);
`));

test("a release without a manifest is not an error", () => run(updateTools + `
  online();
  assert.equal(await upManifest("v0.1.1", {}), null);
  doc = { format: "nope" };
  await assert.rejects(() => upManifest("v0.2.0", {}), /updates\\.json/);
`));

test("foreign links and drafts from the API are dropped", () => run(updateTools + `
  online();
  api = () => new Response(JSON.stringify([
    release("v0.2.0", { html_url: "javascript:alert(1)", assets: [{ name: "x", size: 1, browser_download_url: "https://evil.example/x" },
      { name: "ok", size: 1, browser_download_url: "https://github.com/Pyrodrifter/AR-5RM-Radio-Mod/releases/download/v0.2.0/ok" }] }),
    release("v9", { draft: true }), release("../../x"), null]));
  const list = await upReleases({});
  assert.equal(list.length, 1);
  assert.equal(list[0].assets.map(a => a.name).join(), "ok");
  assert.match(list[0].url, /^https:\\/\\/github\\.com\\/Pyrodrifter\\/AR-5RM-Radio-Mod\\/releases/);
`));

test("release notes become text, never markup", () => run(updateTools + `
  const html = '<img src=x onerror=alert(1)>';
  const nodes = upNotes("## Title " + html + "\\n\\n- **Hold** \`8\`\\n- [repo](https://github.com/Pyrodrifter/x) [bad](javascript:alert(1)) [other](https://evil.example)\\n\\n> [!WARNING]\\n> Careful\\n\\n\`\`\`sh\\n<b>x</b>\\n\`\`\`\\n" + html);
  const all = nodes.flatMap(n => n.all());
  assert.ok(all.every(e => ["H4", "P", "UL", "LI", "STRONG", "CODE", "PRE", "A", "BLOCKQUOTE", "SPAN"].includes(e.tagName)), all.map(e => e.tagName).join());
  assert.ok(all.every(e => e.innerHTML === undefined && !Object.keys(e.attrs).some(k => k.startsWith("on"))));
  const links = all.filter(e => e.tagName === "A");
  assert.equal(links.map(a => a.href).join(), "https://github.com/Pyrodrifter/x");
  const text = nodes.map(n => n.text()).join(" ");
  assert.ok(text.includes(html) && text.includes("Careful") && text.includes("<b>x</b>"));
  assert.ok(!text.includes("**") && !text.includes("[!WARNING]"));
`));

test("nothing touches the network before the user asks", () => run(updateTools + `
  online();
  const element = new FakeElement("div"), panel = mountUpdates(element, makeHost());
  panel.refresh();
  await settle();
  assert.equal(calls.length, 0);
  assert.equal(panel.dirty(), false);
  await element.button("Check for updates").fire("click");
  await settle();
  assert.equal(calls.filter(c => c.url.startsWith("https://api.github.com/")).length, 1);
  assert.match(element.text(), /v0\\.2\\.0/);
  assert.match(element.text(), /Pre-release/);
`));

test("checking on load is remembered, off by default, and survives blocked storage", () => run(updateTools + `
  online();
  const kept = new Map();
  globalThis.localStorage = { getItem: k => kept.get(k) ?? null, setItem: (k, v) => kept.set(k, v), removeItem: k => kept.delete(k) };
  const first = new FakeElement("div");
  mountUpdates(first, makeHost());
  await settle();
  assert.equal(calls.length, 0);
  const box = first.all().find(e => e.tagName === "INPUT" && e.type === "checkbox");
  assert.equal(box.checked, false);
  box.checked = true; await box.fire("change"); await settle();
  assert.equal(calls.length, 0);
  mountUpdates(new FakeElement("div"), makeHost()); await settle();
  assert.ok(calls.length > 0);
  calls.length = 0;
  Object.defineProperty(globalThis, "localStorage", { configurable: true, get() { throw new Error("blocked"); } });
  const blocked = new FakeElement("div");
  mountUpdates(blocked, makeHost()); await settle();
  assert.equal(calls.length, 0);
  const other = blocked.all().find(e => e.tagName === "INPUT" && e.type === "checkbox");
  other.checked = true; await other.fire("change");
  assert.equal(other.checked, false);
`));

test("the chosen items are verified, then handed to the page", () => run(updateTools + `
  online(); doc = await manifest();
  const element = new FakeElement("div");
  mountUpdates(element, makeHost());
  await element.button("Check for updates").fire("click"); await settle();
  const boxes = () => element.all().filter(e => e.tagName === "INPUT" && e.type === "checkbox" && e.dataset.item);
  assert.match(element.text(), /1 item is the same as in this build/);
  await element.button("Show all").fire("click");
  assert.equal(boxes().map(b => b.dataset.item + ":" + b.checked).join(), "firmware:true,app:FM:false,app:TEXT:true,theme:EMBER:false,cps:false");
  assert.match(element.text(), /Same as this build/);
  for (const b of boxes()) { b.checked = true; await b.fire("change"); }
  await element.button("Get selected").fire("click"); await settle();
  const kinds = events.filter(Array.isArray);
  assert.equal(kinds.map(e => e[0]).join(), "save,themes,firmware,apps");
  assert.equal(kinds[2][3], doc.firmware.sha256);
  assert.match(kinds[2][4], /v0\\.2\\.0/);
  assert.equal(kinds[3][1], "FM200,TEXT300");
  assert.equal(events.filter(e => typeof e === "string").join(), "busy true,busy false");

  events.length = 0;
  files["UV-5RM Custom Firmware/apps/text.app"][50] ^= 1;
  await element.button("Get selected").fire("click"); await settle();
  assert.equal(events.filter(Array.isArray).length, 0, "one bad file stops everything");
  assert.match(element.text(), /SHA-256/);
`));

test("an app whose file holds another app is refused", () => run(updateTools + `
  online(); doc = await manifest();
  doc.apps[0].name = "SPECTRUM";
  const element = new FakeElement("div");
  mountUpdates(element, makeHost());
  await element.button("Check for updates").fire("click"); await settle();
  await element.button("Get selected").fire("click"); await settle();
  assert.equal(events.filter(Array.isArray).length, 0);
  assert.match(element.text(), /isn't the SPECTRUM app/);
`));

test("make_update_manifest.py writes what the CPS accepts", t => {
  const { spawnSync } = require("node:child_process");
  const dir = fs.mkdtempSync(path.join(require("node:os").tmpdir(), "cps-manifest-"));
  try {
    const out = path.join(dir, "updates.json"), themes = path.join(dir, "themes.json");
    const colors = Object.fromEntries(["bg", "card", "card_hi", "line", "text", "dim", "accent", "ok", "warn", "alert"].map(k => [k, [1, 2, 3]]));
    fs.writeFileSync(themes, JSON.stringify([{ name: "EMBER", colors }]));
    const made = spawnSync("python", [path.join(__dirname, "make_update_manifest.py"), "--version", "9.9.9", "--notes", "Test.", "--themes", themes, "--out", out], { encoding: "utf8" });
    if (made.error?.code === "ENOENT") return t.skip("no python");
    assert.equal(made.status, 0, made.stderr);
    const root = path.resolve(__dirname, "../.."), hash = file => require("node:crypto").createHash("sha256").update(fs.readFileSync(path.join(root, file))).digest("hex");
    const doc = JSON.parse(fs.readFileSync(out, "utf8"));
    for (const item of [doc.firmware, doc.cps, ...doc.apps]) assert.equal(item.sha256, hash(item.path));
    assert.ok(doc.apps.some(a => a.name === "SEARCH/QT SCAN" && a.path.endsWith("/searchqt.app")));
    return run(`const m = upCheckManifest(JSON.parse(TEXT)); assert.equal(m.version, "9.9.9"); assert.equal(m.themes[0].name, "EMBER");
      assert.equal(m.apps.length, ${doc.apps.length});`, { TEXT: JSON.stringify(doc) });
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});

test("the animation panel mounts without side effects", () => run(updateTools + `
  const element = new FakeElement("div"), panel = mountAnimation(element, { ...makeHost(), withLink: () => assert.fail("no radio yet") });
  panel.refresh();
  assert.equal(panel.dirty(), false);
  assert.equal(element.button("Write to radio").disabled, true);
  assert.equal(element.button("Read from radio").disabled, false);
`));

// A 64x64 two-frame GIF made by Pillow, with real LZW (12-bit codes and long runs).
// GIF: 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

/* ---------- firmware from the other projects ---------- */
const FILES = `
  const answers = {}, asked = [];
  fetch = async url => { asked.push(url); return answers[url] ? new Response(answers[url]) : new Response("", { status: 404 }); };
  const saved = []; saveFile = (name, bytes) => { saved.push([name, bytes.length]); return true; };
  /* A stand-in for one listed file, with contents this test can serve. */
  const serve = async (item, bytes = fromBase64(JSON.parse(BUNDLED_FIRMWARE).b64)) => {
    const copy = { ...item, size: bytes.length, sha: await sha256Hex(bytes) };
    KNOWN_FIRMWARE[copy.sha] = [item.id, item.name];
    answers[firmwareUrl(copy)] = bytes;
    return copy;
  };
  const file = name => FIRMWARE_FILES.find(f => f.name.includes(name));
`;

test("every listed firmware is a fixed file the CPS knows the radio and checksum of", () => run(FILES + `
  assert.ok(FIRMWARE_FILES.length >= 7);
  for (const f of FIRMWARE_FILES) {
    assert.equal(KNOWN_FIRMWARE[f.sha]?.[0], f.id, f.name);
    assert.match(firmwareUrl(f), /^https:\\/\\/raw\\.githubusercontent\\.com\\/[\\w.-]+\\/[\\w.-]+\\/[0-9a-f]{40}\\/[^ ]+\\.BF$/, f.name);
    assert.match(f.file, /^[a-z0-9][\\w-]*(\\.[\\w-]+)*\\.BF$/i, "the desktop app must accept the file name");
    assert.ok(f.size > 50000 && f.size <= UP_MAX.firmware, f.name);
  }
`));

test("the list shows what fits the chosen radio, and keeps the rest apart", () => run(FILES + `
  const mine = id => { chooseRadio(id); return firmwareChoices().mine.map(f => f.id); };
  assert.deepEqual(mine("uv25"), ["uv25"]);
  assert.deepEqual(mine("uv5rm").sort(), ["kestrel", "uv5rm", "yeti"]);
  assert.deepEqual(mine("kestrel").sort(), ["kestrel", "uv5rm", "yeti"], "the same radio, whatever it runs now");
  assert.deepEqual(mine("plus"), ["plus"]);
  assert.deepEqual(mine("uv21r"), []);
  assert.ok(mine("ar5rm").every(id => id === "ar5rm"));
  for (const id in RADIOS) { chooseRadio(id); const { mine, others } = firmwareChoices(); assert.equal(mine.length + others.length, FIRMWARE_FILES.length); }
`));

test("Use downloads one file, checks it and leaves it ready to flash", () => run(FILES + `
  chooseRadio("uv25");
  const item = await serve(file("UV-25"));
  $("fwReady").checked = true;
  await useFirmware(item);
  assert.deepEqual(asked, [firmwareUrl(item)]);
  assert.equal(firmwareChoice.sha, item.sha);
  assert.equal(firmwareChoice.label, item.file);
  assert.equal($("fwReady").checked, false, "the box must be ticked again for new firmware");
  assert.match($("appsStatus").textContent, /ready/);
  assert.equal(busy, false);
`));

test("a changed, short or missing download is refused and the earlier choice stays", () => run(FILES + `
  chooseRadio("uv25");
  const item = await serve(file("UV-25"));
  await useFirmware(item);
  const before = firmwareChoice, good = answers[firmwareUrl(item)];
  const refuse = async (bytes, why) => {
    answers[firmwareUrl(item)] = bytes;
    await useFirmware(item);
    assert.match($("appsStatus").textContent, why);
    assert.equal(firmwareChoice, before);
    assert.equal(busy, false);
  };
  const changed = good.slice(); changed[5000] ^= 1;
  await refuse(changed, /doesn't match/);
  await refuse(good.slice(0, 3000), /doesn't match|wrong size/);
  await refuse(null, /no longer at that address/);
`));

test("firmware for another radio can be saved but not used", () => run(FILES + `
  chooseRadio("uv5rm");
  const item = await serve(file("UV-25"));
  firmwareChoice = null;
  await useFirmware(item);
  assert.equal(firmwareChoice, null);
  assert.match($("appsStatus").textContent, /UV-25/);
  await saveFirmware(item);
  assert.deepEqual(saved, [[item.file, item.size]]);
  assert.match($("appsStatus").textContent, /Saved/);
  saveFile = () => false;
  await saveFirmware(item);
  assert.doesNotMatch($("appsStatus").textContent, /Saved/);
`));

test("the page lists the files with buttons, and the included firmware can be chosen again", () => run(FILES + `
  globalThis.Option = class {};
  renderRadio = renderAppearance = renderSettings = renderTune = renderSlots = () => {};      // other pages have their own tests
  chooseRadio("uv5rm");
  renderFirmwareList();
  const rows = $("fwList").children;
  assert.equal(rows.length, 3);
  for (const row of rows) { row.button("Use"); row.button("Save file"); }
  assert.ok($("fwOthers").children.length >= 4);
  for (const row of $("fwOthers").children) assert.ok(!row.all().some(e => e.tagName === "BUTTON" && e.text() === "Use"));
  chooseRadio("ar5rm");
  firmwareChoice = null;
  renderFirmwareList();
  await $("fwList").children[0].button("Use").fire("click");
  await settle();
  assert.equal(firmwareChoice.sha, JSON.parse(BUNDLED_FIRMWARE).sha256 ?? firmwareChoice.sha);
  assert.deepEqual(asked, [], "the included firmware needs no download");
`));

const readyArt = kind => [...page.matchAll(new RegExp(`data-ready="([^"]+)"><img src="data:image/${kind};base64,([^"]+)"`, "g"))];
test("the ready-made pictures and animations are the files in startup_art", () => {
  for (const [kind, folder, count] of [["png", "pictures", 22], ["gif", "animations", 44]]) {
    const dir = path.join(__dirname, "startup_art", folder), found = readyArt(kind);
    assert.equal(found.length, count);
    assert.deepEqual(found.map(m => `${m[1]}.${kind}`).sort(), fs.readdirSync(dir).sort());
    for (const [, name, data] of found) assert.ok(Buffer.from(data, "base64").equals(fs.readFileSync(path.join(dir, `${name}.${kind}`))), name);
  }
  for (const [, name, data] of readyArt("png")) {
    const png = Buffer.from(data, "base64");
    assert.deepEqual([png.readUInt32BE(16), png.readUInt32BE(20)], [160, 128], name);
  }
  assert.ok(!page.includes("__READY_"));
});

test("the ready-made animations reach the radio's format pixel for pixel", () => run(`
  for (const [name, data] of ready) {
    const gif = animGif(Uint8Array.from(atob(data), c => c.charCodeAt(0))), plan = animPlan({ durations: gif.durations, start: 0, end: 3840, max: 64 });
    assert.deepEqual([gif.width, gif.height, plan.count, plan.units].join(), "80,64,64,6");
    const frames = [], want = [];
    gif.play(rgba => {
      frames.push(animQuantize(animResample(rgba, 80, 64, 80, 64, "fit"), 80, 64, { dither: true, previous: frames.at(-1) }));
      want.push(Uint16Array.from({ length: 5120 }, (_, p) => (rgba[p * 4] >> 3) << 11 | (rgba[p * 4 + 1] >> 2) << 5 | rgba[p * 4 + 2] >> 3));
    });
    const doc = animDecode(animEncode({ frames, units: 6, repeats: 1, scale: 2 }));
    for (const f of [0, 20, 63]) {
      const screen = animScreen(doc, f);
      for (let y = 0; y < 128; y++) for (let x = 0; x < 160; x++) if (screen[y * 160 + x] !== want[f][(y >> 1) * 80 + (x >> 1)]) throw new Error(name + " frame " + f);
    }
  }
`, { ready: readyArt("gif").map(m => [m[1], m[2]]) }));
