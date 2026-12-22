/* ---------- startup animation ----------
   Turns a GIF, pictures or a video clip into the format in STARTUP_ANIMATION.md, previews the encoded bytes and
   writes them to the radio. A "region" here is the animation's bytes from offset 0 to the end of its last frame. */
const ANIM_BASE = 0x1C5000, ANIM_REGION = 0x2A000, ANIM_CHUNK = 512, ANIM_SECTOR = 4096;
const ANIM_HEADER_AT = 0xE00, ANIM_FRAMES_AT = 0x1000, ANIM_CLAIM_AT = 0x29000;
const ANIM_WRITE = 0x6D, ANIM_PROBE = 0xFFFF, ANIM_READ_BYTES = 64;
const ANIM_MARK = [0x41, 0x4E, 0x4D, 0x31];        // ANM1
const ANIM_CLAIM_MARK = [0x41, 0x4E, 0x4D, 0x52];  // ANMR
const ANIM_W = 160, ANIM_H = 128, ANIM_COLORS = 16;
const ANIM_MIN_UNITS = 3, ANIM_MAX_UNITS = 200, ANIM_MAX_REPEATS = 10;
const ANIM_PLAY_UNITS = 1000;   // ten seconds, counting repeats
const ANIM_KEEP_FRAMES = 400;   // decoded frames held in memory
const ANIM_FILE = "ar-5rm-startup-animation-v1";

const animMaxFrames = scale => scale === 1 ? 16 : 64;
const animFrameBytes = scale => scale === 1 ? 10240 : 2560;
const animUsed = ({ count, scale }) => ANIM_FRAMES_AT + count * animFrameBytes(scale);
const animMaxUnits = count => Math.min(ANIM_MAX_UNITS, Math.floor(ANIM_PLAY_UNITS / count));
const animMaxRepeats = (count, units) => Math.max(1, Math.min(ANIM_MAX_REPEATS, Math.floor(ANIM_PLAY_UNITS / (count * units))));
const animClamp = (value, low, high) => Math.min(high, Math.max(low, value));
const animSame = (a, b) => a.length === b.length && a.every((byte, i) => byte === b[i]);

/* ---------- format ---------- */
function animHeader(bytes) {
  if (!ANIM_MARK.every((byte, i) => bytes[i] === byte)) return null;
  const [count, units, repeats, scale] = bytes.subarray(4, 8);
  if (scale !== 1 && scale !== 2) return null;
  if (count < 1 || count > animMaxFrames(scale) || units < ANIM_MIN_UNITS || units > ANIM_MAX_UNITS || repeats < 1 || repeats > ANIM_MAX_REPEATS) return null;
  return { count, units, repeats, scale };
}

function animEncode({ frames, units, repeats, scale }) {
  const size = animFrameBytes(scale), max = animMaxFrames(scale);
  if (!frames.length) throw new Error("The animation has no frames.");
  if (frames.length > max) throw new Error(`An animation of this size can have ${max} frames at most.`);
  const bytes = new Uint8Array(ANIM_FRAMES_AT + frames.length * size).fill(0xFF);
  bytes.set([...ANIM_MARK, frames.length, units, repeats, scale], ANIM_HEADER_AT);
  if (!Number.isInteger(units) || !Number.isInteger(repeats) || !animHeader(bytes.subarray(ANIM_HEADER_AT))) {
    throw new Error("The animation's timing is out of range.");
  }
  frames.forEach(({ palette, pixels }, f) => {
    for (let i = 0; i < ANIM_COLORS; i++) {
      bytes[f * 32 + i * 2] = palette[i] & 255;
      bytes[f * 32 + i * 2 + 1] = palette[i] >> 8;
    }
    const at = ANIM_FRAMES_AT + f * size;
    for (let i = 0; i < size; i++) bytes[at + i] = pixels[i * 2] << 4 | pixels[i * 2 + 1];
  });
  return bytes;
}

function animDecode(region) {
  const head = animHeader(region.subarray(ANIM_HEADER_AT));
  if (!head || region.length < animUsed(head)) throw new Error("That is not a complete animation.");
  const size = animFrameBytes(head.scale);
  const frames = Array.from({ length: head.count }, (_, f) => {
    const palette = Uint16Array.from({ length: ANIM_COLORS }, (_, i) => region[f * 32 + i * 2] | region[f * 32 + i * 2 + 1] << 8);
    const pixels = new Uint8Array(size * 2), at = ANIM_FRAMES_AT + f * size;
    for (let i = 0; i < size; i++) { pixels[i * 2] = region[at + i] >> 4; pixels[i * 2 + 1] = region[at + i] & 15; }
    return { palette, pixels };
  });
  return { ...head, frames };
}

/* One frame as the radio's 160x128 RGB565 pixels. */
function animScreen(doc, index) {
  const { palette, pixels } = doc.frames[index], out = new Uint16Array(ANIM_W * ANIM_H);
  const shift = doc.scale - 1, width = ANIM_W >> shift;
  for (let y = 0, p = 0; y < ANIM_H; y++) for (let x = 0; x < ANIM_W; x++) out[p++] = palette[pixels[(y >> shift) * width + (x >> shift)]];
  return out;
}

/* ---------- saved files: JSON, { format, crc, data } with the region in base64 and its CRC-16 ---------- */
function animPack(region) {
  let binary = "";
  for (let at = 0; at < region.length; at += 8192) binary += String.fromCharCode(...region.subarray(at, at + 8192));
  return JSON.stringify({ format: ANIM_FILE, crc: crc16(region), data: btoa(binary) });
}

function animUnpack(text) {
  let doc = null, region;
  try { doc = JSON.parse(text); } catch { /* reported below */ }
  if (doc?.format !== ANIM_FILE) throw new Error("Choose a startup animation file saved by this CPS.");
  const damaged = () => new Error("That animation file is damaged.");
  if (typeof doc.data !== "string" || doc.data.length > ANIM_REGION * 2) throw damaged();
  try { region = Uint8Array.from(atob(doc.data), ch => ch.charCodeAt(0)); } catch { throw damaged(); }
  const head = region.length > ANIM_FRAMES_AT ? animHeader(region.subarray(ANIM_HEADER_AT)) : null;
  if (!head || region.length !== animUsed(head) || crc16(region) !== doc.crc) throw damaged();
  return region;
}

/* ---------- radio ---------- */
async function animProbe(link) {
  try {
    await link.send(ANIM_WRITE, ANIM_PROBE);
  } catch (error) {
    if (error.radioCode !== 3) throw error;
    throw new Error("The firmware on this radio can't play startup animations. Install the current firmware from Apps & firmware first.");
  }
}

async function animFlashRead(link, at, size, tick = () => {}) {
  const bytes = new Uint8Array(size);
  for (let i = 0; i < size; i += ANIM_READ_BYTES) {
    const { data } = await link.send(FLASH_READ, (ANIM_BASE + at + i) / FLASH_BLOCK);
    if (data.length !== ANIM_READ_BYTES) throw new Error("The radio sent an unexpected flash reply.");
    bytes.set(data, i);
    tick(1);
  }
  return bytes;
}

async function animChunkWrite(link, chunk, block) {
  const { data } = await link.send(ANIM_WRITE, chunk, block, 5000);
  if (data.length) throw new Error("The radio sent an unexpected reply to a write.");
}

const animClaim = () => { const chunk = new Uint8Array(ANIM_CHUNK).fill(0xFF); chunk.set(ANIM_CLAIM_MARK); return chunk; };
const animReadHeader = async link => animHeader(await animFlashRead(link, ANIM_HEADER_AT, ANIM_READ_BYTES));
const animPaletteBytes = head => Math.ceil(head.count / 2) * 64;

async function animReadRegion(link, head, tick) {
  const region = new Uint8Array(animUsed(head)).fill(0xFF);
  region.set(await animFlashRead(link, 0, animPaletteBytes(head), tick));
  region.set([...ANIM_MARK, head.count, head.units, head.repeats, head.scale], ANIM_HEADER_AT);
  region.set(await animFlashRead(link, ANIM_FRAMES_AT, animUsed(head) - ANIM_FRAMES_AT, tick), ANIM_FRAMES_AT);
  return region;
}

const animForeign = () => new Error("The radio's animation area isn't blank and the CPS didn't write what is there, so nothing was changed.");

/* Reads everything but the claim chunk, and stops at the first byte that isn't blank. */
async function animCheckBlank(link, tick) {
  for (let at = 0; at < ANIM_REGION; at += ANIM_CHUNK) {
    if (at === ANIM_CLAIM_AT) continue;
    if ((await animFlashRead(link, at, ANIM_CHUNK, tick)).some(byte => byte !== 0xFF)) throw animForeign();
  }
}

async function animBackup(region, save) {
  const name = `startup-animation-backup-${stamp()}.json`;
  if (await save(name, animPack(region), "application/json") === false) throw new Error("The backup wasn't saved, so nothing was changed.");
  return name;
}

/* The animation on the radio, or null. */
async function animRead(link, { onProgress = () => {} }) {
  await animProbe(link);
  const head = await animReadHeader(link);
  if (!head) return null;
  const total = (animPaletteBytes(head) + animUsed(head) - ANIM_FRAMES_AT) / ANIM_READ_BYTES;
  let done = 0;
  return animReadRegion(link, head, n => onProgress((done += n) / total, "Reading the animation"));
}

async function animUpload(link, region, { save, onProgress = () => {} }) {
  const reads = bytes => bytes / ANIM_READ_BYTES, writeCost = 7;   // a 512-byte write takes about as long as seven reads
  const chunks = [0, 1, 2, 3];
  for (let at = ANIM_FRAMES_AT; at < region.length; at += ANIM_CHUNK) chunks.push(at / ANIM_CHUNK);
  chunks.push(ANIM_HEADER_AT / ANIM_CHUNK);

  await animProbe(link);
  const claim = animClaim();
  const found = await animFlashRead(link, ANIM_CLAIM_AT, ANIM_CHUNK);
  const claimed = animSame(found, claim);
  const head = claimed ? await animReadHeader(link) : null;
  const before = !claimed ? reads(ANIM_REGION) + writeCost : head ? reads(animPaletteBytes(head) + animUsed(head) - ANIM_FRAMES_AT) : 0;
  const total = before + chunks.length * writeCost + reads(region.length);
  let done = 0, label = "";
  const tick = n => onProgress(Math.min(1, (done += n) / total), label);

  let backup = "";
  if (!claimed) {
    label = "First animation on this radio: checking that its area is empty";
    if (found.some((byte, i) => byte !== 0xFF && byte !== claim[i])) throw animForeign();
    await animCheckBlank(link, tick);
    await animChunkWrite(link, ANIM_CLAIM_AT / ANIM_CHUNK, claim);
    if (!animSame(await animFlashRead(link, ANIM_CLAIM_AT, ANIM_CHUNK), claim)) {
      throw new Error("The mark that reserves the animation area doesn't match what was sent, so nothing else was written. Try again.");
    }
  } else if (head) {
    label = "Backing up the animation on the radio";
    const old = await animReadRegion(link, head, tick);
    if (animSame(old, region)) { onProgress(1, label); return { written: false, backup }; }
    backup = await animBackup(old, save);
  }

  label = "Writing";
  for (const chunk of chunks) {
    await animChunkWrite(link, chunk, region.subarray(chunk * ANIM_CHUNK, (chunk + 1) * ANIM_CHUNK));
    tick(writeCost);
  }
  label = "Checking what was written";
  if (!animSame(await animFlashRead(link, 0, region.length, tick), region)) {
    throw new Error("The animation on the radio doesn't match what was sent. Write it again.");
  }
  onProgress(1, label);
  return { written: true, backup };
}

/* Returns false if there was nothing to remove. */
async function animRemove(link, { save, onProgress = () => {} }) {
  await animProbe(link);
  const head = await animReadHeader(link);
  if (!head) return false;
  if (!animSame(await animFlashRead(link, ANIM_CLAIM_AT, ANIM_CHUNK), animClaim())) throw animForeign();
  const total = (animPaletteBytes(head) + animUsed(head) - ANIM_FRAMES_AT) / ANIM_READ_BYTES;
  let done = 0;
  await animBackup(await animReadRegion(link, head, n => onProgress((done += n) / total, "Backing up the animation on the radio")), save);
  await animChunkWrite(link, 0, new Uint8Array(ANIM_CHUNK).fill(0xFF));
  if (await animReadHeader(link)) throw new Error("The animation is still on the radio. Try again.");
  return true;
}

/* ---------- GIF, for browsers without ImageDecoder ---------- */
function animGif(bytes) {
  const wrong = () => new Error("The CPS can't read that GIF.");
  if (bytes.length < 13 || !/^GIF8[79]a$/.test(String.fromCharCode(...bytes.subarray(0, 6)))) throw wrong();
  const u16 = at => bytes[at] | bytes[at + 1] << 8;
  const width = u16(6), height = u16(8);
  if (!width || !height || width * height > 1 << 24) throw wrong();
  let at = 13, global = null, control = { delay: 0, disposal: 0, clear: -1 };
  const table = flags => { const size = 3 << (flags & 7) + 1, colors = bytes.subarray(at, at + size); at += size; return colors; };
  if (bytes[10] & 0x80) global = table(bytes[10]);
  const images = [];
  /* Sub-blocks joined, or null if the file ends first. */
  const data = () => {
    const parts = [];
    let size = 0;
    while (at < bytes.length) {
      const n = bytes[at++];
      if (!n) {
        const out = new Uint8Array(size);
        let to = 0;
        for (const part of parts) { out.set(part, to); to += part.length; }
        return out;
      }
      if (at + n > bytes.length) return null;
      parts.push(bytes.subarray(at, at + n));
      size += n; at += n;
    }
    return null;
  };
  while (at < bytes.length) {
    const kind = bytes[at++];
    if (kind === 0x21) {
      const type = bytes[at++], block = data();
      if (!block) break;
      if (type === 0xF9 && block.length >= 4) {
        control = { disposal: block[0] >> 2 & 7, clear: block[0] & 1 ? block[3] : -1, delay: block[1] | block[2] << 8 };
      }
    } else if (kind === 0x2C) {
      const [x, y, w, h] = [u16(at), u16(at + 2), u16(at + 4), u16(at + 6)], flags = bytes[at + 8];
      at += 9;
      const colors = flags & 0x80 ? table(flags) : global, bits = bytes[at++], packed = data();
      if (!packed) break;
      if (colors && bits >= 1 && bits <= 11) images.push({ x, y, w, h, colors, bits, packed, interlaced: Boolean(flags & 0x40), ...control });
      control = { delay: 0, disposal: 0, clear: -1 };
    } else break;
  }
  if (!images.length) throw wrong();
  const durations = images.map(i => i.delay < 2 ? 100 : i.delay * 10); // browsers do the same with tiny delays

  /* Yields the whole canvas after each frame. The buffer is reused. */
  function* frames() {
    const rgba = new Uint8ClampedArray(width * height * 4);
    for (const image of images) {
      const { x, y, w, h, colors, clear } = image;
      const keep = image.disposal === 3 ? rgba.slice() : null;
      const pixels = animLzw(image.packed, image.bits, w * h);
      for (let i = 0, row = 0, pass = 0; i < h; i++) {
        const line = y + row;
        if (line < height) {
          for (let c = 0; c < w && x + c < width; c++) {
            const color = pixels[i * w + c];
            if (color === clear || color === 0xFFFF || color * 3 + 2 >= colors.length) continue;
            const to = (line * width + x + c) * 4;
            rgba[to] = colors[color * 3]; rgba[to + 1] = colors[color * 3 + 1]; rgba[to + 2] = colors[color * 3 + 2]; rgba[to + 3] = 255;
          }
        }
        if (!image.interlaced) row++;
        else {
          row += [8, 8, 4, 2][pass];
          while (row >= h && pass < 3) row = [4, 2, 1][pass++];
        }
      }
      yield rgba;
      if (keep) rgba.set(keep);
      else if (image.disposal === 2) {
        for (let r = y; r < Math.min(height, y + h); r++) rgba.fill(0, (r * width + x) * 4, (r * width + Math.min(width, x + w)) * 4);
      }
    }
  }
  const play = each => { let i = 0; for (const rgba of frames()) { each(rgba, i, durations[i]); i++; } };
  return { width, height, count: images.length, durations, frames, play };
}

/* Color indexes; 0xFFFF where the data ran out. */
function animLzw(data, bits, size) {
  const out = new Uint16Array(size).fill(0xFFFF), prefix = new Uint16Array(4096), last = new Uint8Array(4096 * 2), stack = new Uint16Array(4097);
  const clear = 1 << bits, end = clear + 1;
  let width = bits + 1, next = end + 1, previous = -1, first = 0, acc = 0, have = 0, to = 0;
  for (let i = 0; i < clear; i++) last[i] = i;
  for (const byte of data) {
    acc |= byte << have; have += 8;
    while (have >= width) {
      let code = acc & (1 << width) - 1;
      acc >>>= width; have -= width;
      if (code === clear) { width = bits + 1; next = end + 1; previous = -1; continue; }
      if (code === end || to >= size) return out;
      if (previous < 0) {
        if (code > clear) return out;
        out[to++] = first = code; previous = code; continue;
      }
      if (code > next) return out;
      const incoming = code;
      let depth = 0;
      if (code === next) { stack[depth++] = first; code = previous; }
      while (code > end) { stack[depth++] = last[code]; code = prefix[code]; }
      stack[depth++] = first = code;
      while (depth && to < size) out[to++] = stack[--depth];
      if (next < 4096) {
        prefix[next] = previous; last[next] = first;
        if (++next === 1 << width && width < 12) width++;
      }
      previous = incoming;
    }
  }
  return out;
}

/* ---------- choosing frames ---------- */
/* durations: ms per source frame, or null for a video. Returns how many frames to use, their time in 10 ms units,
   and which: picks (source frame numbers) or times (ms into the video). */
function animPlan({ durations, start, end, max, count = 0 }) {
  const span = Math.max(1, end - start), real = Math.max(1, Math.round(span / 10)), target = Math.min(real, ANIM_PLAY_UNITS);
  const parts = [];
  let at = 0;
  (durations || []).forEach((ms, index) => {
    const long = Math.min(end, at + ms) - Math.max(start, at);
    if (long > 0) parts.push({ index, from: at, to: at + ms, long });
    at += ms;
  });
  const longs = parts.map(p => p.long), even = longs.length > 0 && Math.max(...longs) <= 1.5 * Math.min(...longs);
  let n, units;
  if (count) n = animClamp(count, 1, max);
  else if (even && parts.length <= max) n = parts.length;
  else {
    units = Math.max(ANIM_MIN_UNITS, Math.ceil(target / max));
    if (longs.length && target === real) {
      // Uneven timing: use a step that every frame's time is a multiple of, if that fits.
      let step = longs.map(ms => Math.round(ms / 10)).reduce((a, b) => { while (b) [a, b] = [b, a % b]; return a; });
      for (let u = Math.min(step, ANIM_MAX_UNITS); u >= units; u--) if (step % u === 0) { units = u; break; }
    }
    n = animClamp(Math.round(target / units), 1, Math.min(max, Math.floor(ANIM_PLAY_UNITS / units)));
  }
  units ??= animClamp(Math.round(target / n), ANIM_MIN_UNITS, animMaxUnits(n));
  const times = Array.from({ length: n }, (_, i) => start + (i + 0.5) * span / n);
  const picks = !durations ? null : even && n === parts.length ? parts.map(p => p.index)
    : times.map(t => (parts.find(p => t < p.to) || parts[parts.length - 1]).index);
  return { count: n, units, times, picks, available: parts.length, faster: target < real };
}

/* ---------- pixels ---------- */
/* RGBA to RGB at w x h, averaged by area, over black. */
function animResample(rgba, sw, sh, w, h, mode) {
  const scale = (mode === "fill" ? Math.max : Math.min)(w / sw, h / sh);
  const axis = (source, target) => {
    const size = Math.max(1, Math.round(source * scale)), offset = Math.floor((target - size) / 2), step = source / size;
    return Array.from({ length: target }, (_, i) => {
      const from = (i - offset) * step, to = from + step, parts = [];
      if (i < offset || i >= offset + size) return parts;
      for (let s = Math.floor(from); s < to - 1e-9 && s < source; s++) parts.push([s, (Math.min(to, s + 1) - Math.max(from, s)) / step]);
      return parts;
    });
  };
  const columns = axis(sw, w), rows = axis(sh, h), out = new Uint8Array(w * h * 3);
  const lines = new Map();
  const line = y => {
    if (lines.has(y)) return lines.get(y);
    const row = new Float32Array(w * 3);
    columns.forEach((parts, x) => {
      for (const [s, weight] of parts) {
        const at = (y * sw + s) * 4, opaque = weight * rgba[at + 3] / 255;
        row[x * 3] += rgba[at] * opaque; row[x * 3 + 1] += rgba[at + 1] * opaque; row[x * 3 + 2] += rgba[at + 2] * opaque;
      }
    });
    lines.set(y, row);
    if (lines.size > 4) lines.delete(lines.keys().next().value);
    return row;
  };
  const sum = new Float32Array(w * 3);
  rows.forEach((parts, y) => {
    if (!parts.length) return;
    sum.fill(0);
    for (const [s, weight] of parts) { const row = line(s); for (let i = 0; i < sum.length; i++) sum[i] += row[i] * weight; }
    for (let i = 0; i < sum.length; i++) out[y * w * 3 + i] = Math.round(sum[i]);
  });
  return out;
}

/* Every RGB565 color in OKLab with a and b doubled, so that distance matches what the eye sees and grays don't turn
   into dark blues and greens. Built on first use. */
let animLabTable = null;
function animLab() {
  if (animLabTable) return animLabTable;
  const linear = Float64Array.from({ length: 256 }, (_, v) => v <= 10 ? v / 3294.6 : ((v / 255 + 0.055) / 1.055) ** 2.4);
  const five = v => linear[v << 3 | v >> 2], six = v => linear[v << 2 | v >> 4];
  const table = new Float32Array(65536 * 3);
  for (let c = 0; c < 65536; c++) {
    const r = five(c >> 11), g = six(c >> 5 & 63), b = five(c & 31);
    const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
    const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
    const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
    table[c * 3] = 0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s;
    table[c * 3 + 1] = 2 * (1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s);
    table[c * 3 + 2] = 2 * (0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s);
  }
  return (animLabTable = table);
}
function animLabTo565(L, a, b) {
  a /= 2; b /= 2;
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3, m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3, s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
  const channel = (v, max) => { v = animClamp(v, 0, 1); return Math.round((v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055) * max); };
  return channel(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, 31) << 11
    | channel(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, 63) << 5
    | channel(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s, 31);
}

const ANIM_BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/* Sixteen RGB565 colors for one frame, and each pixel's index. Starting from the previous frame's palette and keeping
   its colors where they barely moved, plus a dither pattern fixed to the screen, is what stops still areas shimmering. */
function animQuantize(rgb, w, h, { dither = false, previous = null } = {}) {
  const lab = animLab(), pixels = w * h, words = new Uint16Array(pixels), counts = new Uint32Array(65536);
  for (let p = 0; p < pixels; p++) {
    const word = Math.round(rgb[p * 3] * 31 / 255) << 11 | Math.round(rgb[p * 3 + 1] * 63 / 255) << 5 | Math.round(rgb[p * 3 + 2] * 31 / 255);
    words[p] = word;
    counts[word]++;
  }
  const colors = [];
  for (let c = 0; c < 65536; c++) if (counts[c]) colors.push(c);
  const slots = new Uint8Array(65536), out = new Uint8Array(pixels);
  if (colors.length <= ANIM_COLORS) {
    const palette = new Uint16Array(ANIM_COLORS);
    colors.forEach((c, i) => { palette[i] = c; slots[c] = i; });
    for (let p = 0; p < pixels; p++) out[p] = slots[words[p]];
    return { palette, pixels: out };
  }

  /* Split the group with the most error along its widest axis until there are sixteen. */
  const group = members => {
    let weight = 0;
    const mean = [0, 0, 0], spread = [0, 0, 0];
    for (const c of members) { weight += counts[c]; for (let k = 0; k < 3; k++) mean[k] += lab[c * 3 + k] * counts[c]; }
    for (let k = 0; k < 3; k++) mean[k] /= weight;
    for (const c of members) for (let k = 0; k < 3; k++) spread[k] += (lab[c * 3 + k] - mean[k]) ** 2 * counts[c];
    return { members, mean, spread, error: members.length > 1 ? spread[0] + spread[1] + spread[2] : 0 };
  };
  const groups = [group(colors)];
  while (groups.length < ANIM_COLORS) {
    const worst = groups.reduce((a, b) => b.error > a.error ? b : a);
    if (!worst.error) break;
    const k = worst.spread.indexOf(Math.max(...worst.spread)), low = [], high = [];
    for (const c of worst.members) (lab[c * 3 + k] < worst.mean[k] ? low : high).push(c);
    if (!low.length || !high.length) break;
    groups.splice(groups.indexOf(worst), 1, group(low), group(high));
  }

  const nearest = (centers, L, a, b) => {
    let best = 0, distance = Infinity;
    for (let i = 0; i < centers.length; i += 3) {
      const d = (centers[i] - L) ** 2 + (centers[i + 1] - a) ** 2 + (centers[i + 2] - b) ** 2;
      if (d < distance) { distance = d; best = i / 3; }
    }
    return [best, distance];
  };
  const refine = centers => {
    let error = 0, member;
    for (let round = 0; round < 8; round++) {
      const sums = new Float64Array(centers.length), weights = new Float64Array(centers.length / 3);
      error = 0;
      member = new Uint8Array(colors.length);
      colors.forEach((c, i) => {
        const [slot, d] = nearest(centers, lab[c * 3], lab[c * 3 + 1], lab[c * 3 + 2]), n = counts[c];
        member[i] = slot; error += d * n; weights[slot] += n;
        for (let k = 0; k < 3; k++) sums[slot * 3 + k] += lab[c * 3 + k] * n;
      });
      for (let i = 0; i < weights.length; i++) if (weights[i]) for (let k = 0; k < 3; k++) centers[i * 3 + k] = sums[i * 3 + k] / weights[i];
    }
    return { centers, member, error };
  };
  const paletteLab = palette => Float64Array.from(Array.from(palette).flatMap(c => [...lab.subarray(c * 3, c * 3 + 3)]));
  let result = refine(Float64Array.from(groups.flatMap(g => g.mean)));
  if (previous) {
    const carried = refine(paletteLab(previous.palette));
    if (carried.error <= result.error * 1.2 + pixels * 2e-6) result = { ...carried, carried: true };
  }

  /* A color that makes up most of its group is used as it is, so black bars and flat artwork stay exact. */
  const slotsUsed = result.centers.length / 3, top = new Int32Array(slotsUsed).fill(-1), weights = new Float64Array(slotsUsed);
  colors.forEach((c, i) => { const s = result.member[i]; weights[s] += counts[c]; if (top[s] < 0 || counts[c] > counts[top[s]]) top[s] = c; });
  const palette = new Uint16Array(ANIM_COLORS);
  for (let s = 0; s < slotsUsed; s++) {
    const [L, a, b] = result.centers.subarray(s * 3, s * 3 + 3), old = result.carried ? previous.palette[s] : -1;
    if (weights[s] && counts[top[s]] > weights[s] / 2) palette[s] = top[s];
    else if (old >= 0 && Math.hypot(lab[old * 3] - L, lab[old * 3 + 1] - a, lab[old * 3 + 2] - b) < 0.02) palette[s] = old;
    else palette[s] = animLabTo565(L, a, b);
  }

  const centers = paletteLab(palette);
  if (!dither) {
    for (const c of colors) slots[c] = nearest(centers, lab[c * 3], lab[c * 3 + 1], lab[c * 3 + 2])[0];
    for (let p = 0; p < pixels; p++) out[p] = slots[words[p]];
    return { palette, pixels: out };
  }
  /* Ordered dithering: each color becomes a 4x4 mix of palette colors, darkest first, chosen by screen position.
     Colors that are close enough already stay flat, and a color wanted only once or twice in 16 is dropped: it shows as specks. */
  const mixes = new Map();
  for (const c of colors) {
    const want = lab.subarray(c * 3, c * 3 + 3), [flat, distance] = nearest(centers, ...want);
    if (distance < 3e-4) { mixes.set(c, new Uint8Array(16).fill(flat)); continue; }
    const mix = [], debt = [0, 0, 0];
    for (let i = 0; i < 16; i++) {
      const [slot] = nearest(centers, want[0] + debt[0] * 0.7, want[1] + debt[1] * 0.7, want[2] + debt[2] * 0.7);
      mix.push(slot);
      for (let k = 0; k < 3; k++) debt[k] += want[k] - centers[slot * 3 + k];
    }
    const tally = new Uint8Array(ANIM_COLORS);
    for (const slot of mix) tally[slot]++;
    const main = tally.indexOf(Math.max(...tally));
    mixes.set(c, Uint8Array.from(mix.map(slot => tally[slot] < 3 ? main : slot).sort((x, y) => centers[x * 3] - centers[y * 3] || x - y)));
  }
  for (let y = 0, p = 0; y < h; y++) for (let x = 0; x < w; x++, p++) out[p] = mixes.get(words[p])[ANIM_BAYER[(y & 3) * 4 + (x & 3)]];
  return { palette, pixels: out };
}

/* ---------- opening files ----------
   A source: { name, kind, durations (ms, or null for a video), total (ms), frame(i or ms) -> { rgba, w, h }, close() }.
   Frames are kept no larger than the radio's screen needs when filled. */
function animWorkSize(w, h) {
  let scale = Math.min(1, Math.max(ANIM_W / w, ANIM_H / h));
  const area = w * h * scale * scale, limit = ANIM_W * ANIM_H * 4;
  if (area > limit) scale *= Math.sqrt(limit / area);
  return [Math.max(1, Math.round(w * scale)), Math.max(1, Math.round(h * scale))];
}
function animShrinker() {
  const canvas = document.createElement("canvas"), context = canvas.getContext("2d", { willReadFrequently: true });
  return (image, width, height) => {
    const [w, h] = animWorkSize(width, height);
    canvas.width = w; canvas.height = h;
    context.imageSmoothingQuality = "high";
    context.drawImage(image, 0, 0, w, h);
    return { rgba: context.getImageData(0, 0, w, h).data, w, h };
  };
}
const animPause = () => new Promise(resolve => setTimeout(resolve, 0));

/* Keeps every frame, or an even share of a very long file with the time of those it leaves out. */
function animKeeper(count) {
  const every = Math.ceil(count / ANIM_KEEP_FRAMES), frames = [], durations = [];
  return {
    wants: i => i % every === 0,
    add(i, ms, make) { if (i % every === 0) { frames.push(make()); durations.push(ms); } else durations[durations.length - 1] += ms; },
    source: (name, kind) => ({ name, kind, durations, total: durations.reduce((a, b) => a + b, 0), frame: async i => frames[i], close() {} }),
  };
}

async function animOpenWithDecoder(file, type, onProgress) {
  const decoder = new ImageDecoder({ data: await file.arrayBuffer(), type }), shrink = animShrinker();
  try {
    await decoder.tracks.ready;   // there is no selected track before this
    await decoder.completed;
    const count = decoder.tracks.selectedTrack.frameCount, keep = animKeeper(count);
    if (!count) throw new Error("That file has no pictures in it.");
    for (let i = 0; i < count; i++) {
      const { image } = await decoder.decode({ frameIndex: i });
      try {
        keep.add(i, image.duration ? image.duration / 1000 : count > 1 ? 100 : 2000, () => shrink(image, image.displayWidth, image.displayHeight));
      } finally { image.close(); }
      if (i % 8 === 0) { onProgress(i / count); await animPause(); }
    }
    return keep.source(file.name, count > 1 ? "clip" : "still");
  } finally { decoder.close(); }
}

async function animOpenGif(file, onProgress) {
  const gif = animGif(new Uint8Array(await file.arrayBuffer())), keep = animKeeper(gif.count);
  const canvas = document.createElement("canvas"), shrink = animShrinker();
  canvas.width = gif.width; canvas.height = gif.height;
  const context = canvas.getContext("2d");
  let i = 0;
  for (const rgba of gif.frames()) {
    keep.add(i, gif.count > 1 ? gif.durations[i] : 2000, () => {
      context.putImageData(new ImageData(rgba, gif.width, gif.height), 0, 0);
      return shrink(canvas, gif.width, gif.height);
    });
    if (++i % 8 === 0) { onProgress(i / gif.count); await animPause(); }
  }
  return keep.source(file.name, gif.count > 1 ? "clip" : "still");
}

async function animOpenStills(files) {
  const shrink = animShrinker(), keep = animKeeper(files.length);
  for (const [i, file] of files.entries()) {
    let bitmap;
    try { bitmap = await createImageBitmap(file); } catch { throw new Error(`The CPS can't read ${file.name} as a picture.`); }
    keep.add(i, files.length > 1 ? 500 : 2000, () => shrink(bitmap, bitmap.width, bitmap.height));
    bitmap.close();
  }
  return keep.source(files.length > 1 ? `${files.length} pictures` : files[0].name, "still");
}

async function animOpenVideo(file) {
  const video = document.createElement("video"), url = URL.createObjectURL(file), shrink = animShrinker(), kept = new Map();
  const event = (name, start) => new Promise((resolve, reject) => {
    const finish = error => { clearTimeout(timer); video.removeEventListener(name, good); video.removeEventListener("error", bad); error ? reject(error) : resolve(); };
    const good = () => finish(), bad = () => finish(new Error("This browser can't play that video. Try an MP4 or WebM file."));
    const timer = setTimeout(() => finish(new Error("The video took too long to open.")), 15000);
    video.addEventListener(name, good); video.addEventListener("error", bad);
    start();
  });
  let queue = Promise.resolve();
  const seek = seconds => event("seeked", () => { video.currentTime = seconds; });
  const close = () => { video.removeAttribute("src"); video.load(); URL.revokeObjectURL(url); kept.clear(); };
  try {
    video.muted = true; video.playsInline = true; video.preload = "auto";
    await event("loadeddata", () => { video.src = url; });
    if (!isFinite(video.duration)) { await seek(1e7); if (!isFinite(video.duration)) throw new Error("The CPS can't tell how long that video is."); }
    if (!video.videoWidth) throw new Error("That file has sound but no picture.");
  } catch (error) { close(); throw error; }
  return {
    name: file.name, kind: "clip", durations: null, total: video.duration * 1000, close,
    /* One seek at a time: a new build can start while an abandoned one still waits for its frame. */
    frame(ms) {
      const key = Math.round(ms);
      const wanted = queue.then(async () => {
        if (!kept.has(key)) {
          await seek(Math.min(key / 1000, video.duration - 0.001));
          if (kept.size > 200) kept.clear();
          kept.set(key, shrink(video, video.videoWidth, video.videoHeight));
        }
        return kept.get(key);
      });
      queue = wanted.catch(() => {});
      return wanted;
    },
  };
}

async function animOpen(files, onProgress) {
  if (files.length > 1) {
    if (files.length > animMaxFrames(2)) throw new Error(`Choose up to ${animMaxFrames(2)} pictures.`);
    const odd = files.find(f => !f.type.startsWith("image/"));
    if (odd) throw new Error(`Choose one video or GIF, or several pictures. ${odd.name} is not a picture.`);
    return animOpenStills([...files].sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true })));
  }
  const [file] = files, start = new Uint8Array(await file.slice(0, 6).arrayBuffer());
  const gif = String.fromCharCode(...start).startsWith("GIF8");
  if (!gif && file.type.startsWith("video/")) return animOpenVideo(file);
  const type = gif ? "image/gif" : file.type;
  if (typeof ImageDecoder !== "undefined" && type.startsWith("image/") && await ImageDecoder.isTypeSupported(type).catch(() => false)) {
    try { return await animOpenWithDecoder(file, type, onProgress); } catch (error) { console.warn("ImageDecoder:", error); /* the ways below may still read it */ }
  }
  return gif ? animOpenGif(file, onProgress) : animOpenStills([file]);
}

/* ---------- the panel ---------- */
const ANIM_STYLE = `
.anim-panel { container: anim / inline-size; display: grid; gap: 16px; min-width: 0; }
.anim-panel p, .anim-panel .muted { margin: 0; }
.anim-main { display: grid; grid-template-columns: 336px minmax(0, 1fr); gap: 20px 24px; align-items: start; }
.anim-stage { display: grid; gap: 10px; min-width: 0; }
.anim-panel .anim-screen { position: relative; width: 100%; aspect-ratio: 336 / 272; padding: 7px; border: 1px solid var(--line-2); border-radius: var(--r); background: #06090b; }
.anim-panel .anim-screen canvas { display: block; width: 100%; height: 100%; margin: 0; border: 0; border-radius: 0; box-shadow: none; background: #000; image-rendering: pixelated; }
.anim-empty { position: absolute; inset: 7px; display: grid; place-content: center; padding: 20px; color: var(--muted); font-size: 13px; text-align: center; }
.anim-transport { display: grid; grid-template-columns: 74px minmax(0, 1fr) auto; align-items: center; gap: 10px; }
.anim-transport button { min-height: 30px; padding: 3px 0; }
.anim-panel input[type=range] { appearance: none; width: 100%; height: 20px; margin: 0; padding: 0; border: 0; border-radius: var(--r-sm); background: linear-gradient(var(--line-2), var(--line-2)) center / 100% 4px no-repeat; box-shadow: none; cursor: pointer; }
.anim-panel input[type=range]:focus-visible { outline: 2px solid var(--accent-hi, var(--accent)); outline-offset: 2px; }
.anim-panel input[type=range]:disabled { opacity: .5; cursor: default; }
.anim-panel input[type=range]::-webkit-slider-runnable-track { height: 18px; border: 0; background: none; }
.anim-panel input[type=range]::-webkit-slider-thumb { appearance: none; width: 9px; height: 18px; margin: 0; border: 0; border-radius: 2px; background: var(--accent); }
.anim-panel input[type=range]::-moz-range-track { height: 18px; border: 0; background: none; }
.anim-panel input[type=range]::-moz-range-thumb { width: 9px; height: 18px; border: 0; border-radius: 2px; background: var(--accent); }
.anim-count { min-width: 56px; color: var(--muted); font: 12px var(--mono); text-align: right; }
.anim-facts { display: grid; grid-template-columns: repeat(3, auto); justify-content: space-between; gap: 2px 16px; margin: 0; padding: 10px 12px; border: 1px solid var(--line); border-radius: var(--r); background: var(--bg-2); }
.anim-facts dt { grid-row: 1; color: var(--muted); font-size: 12px; }
.anim-facts dd { margin: 0; color: var(--ink); font: 600 14px var(--font); font-variant-numeric: tabular-nums; }
.anim-space { grid-column: 1 / -1; height: 4px; margin-top: 8px; border-radius: 2px; background: var(--line-2); overflow: hidden; }
.anim-space i { display: block; height: 100%; background: var(--accent); }
.anim-controls { display: grid; gap: 16px; min-width: 0; }
.anim-controls fieldset { display: grid; gap: 16px; min-width: 0; margin: 0; padding: 0; border: 0; }
.anim-field { display: grid; gap: 6px; min-width: 0; }
.anim-label { color: var(--ink-2); font-size: 12.5px; font-weight: 600; }
.anim-field input[type=number] { width: 100%; }
.anim-open { display: flex; align-items: center; gap: 12px; min-width: 0; padding: 10px; border: 1px dashed var(--line-2); border-radius: var(--r); background: var(--bg-2); }
.anim-open.anim-over { border-color: var(--accent); }
.anim-open button { flex: none; }
.anim-open span { min-width: 0; color: var(--muted); font-size: 12.5px; overflow-wrap: anywhere; }
.anim-pair { display: grid; grid-template-columns: 1fr 1fr; }
.anim-panel .anim-pair button { box-shadow: none; display: grid; gap: 1px; justify-items: start; justify-content: start; align-content: start; min-height: 0; padding: 8px 12px; border-radius: var(--r) 0 0 var(--r); text-align: left; white-space: normal; background: var(--bg-2); }
.anim-panel .anim-pair button + button { margin-left: -1px; border-radius: 0 var(--r) var(--r) 0; }
.anim-pair small { color: var(--muted); font-size: 12px; font-weight: 400; }
.anim-panel .anim-pair button[aria-pressed=true], .anim-panel .anim-pair button[aria-pressed=true]:hover:not(:disabled) { z-index: 1; color: var(--ink); border-color: var(--accent); background: var(--accent-wash, var(--raised)); }
.anim-range { display: grid; grid-template-columns: 38px minmax(0, 1fr) 54px; align-items: center; gap: 4px 10px; color: var(--muted); font-size: 12.5px; }
.anim-range output { color: var(--ink-2); font: 12px var(--mono); text-align: right; }
.anim-numbers { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; align-items: end; }
.anim-check { display: flex; align-items: center; gap: 9px; color: var(--ink-2); font-size: 13px; font-weight: 500; cursor: pointer; }
.anim-panel [hidden] { display: none; }
.anim-check input { flex: none; width: 15px; height: 15px; margin: 0; }
.anim-controls button.link { justify-self: start; }
.anim-note { color: var(--muted); font-size: 12.5px; }
.anim-strip { display: flex; flex-wrap: wrap; gap: 4px; }
.anim-strip:empty { display: none; }
.anim-panel .anim-strip canvas { width: 40px; height: 32px; margin: 0; border: 0; border-radius: 0; box-shadow: none; outline: 1px solid var(--line-2); background: #000; cursor: pointer; }
.anim-panel .anim-strip canvas.anim-now { outline: 2px solid var(--accent); }
.anim-actions { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding-top: 14px; border-top: 1px solid var(--line); }
.anim-gap { flex: 1; }
.anim-panel progress { width: 100%; }
.anim-status { padding: 9px 12px; border: 1px solid var(--line); border-radius: var(--r); background: var(--bg-2); color: var(--ink-2); font-size: 13px; }
.anim-status:empty { display: none; }
.anim-status.ok { border-color: var(--ok); color: var(--ok); }
.anim-status.err { border-color: var(--err); color: var(--err); }
@container anim (max-width: 680px) { .anim-main { grid-template-columns: minmax(0, 1fr); } .anim-stage { max-width: 336px; width: 100%; margin: 0 auto; } }
@container anim (max-width: 480px) { .anim-strip { flex-wrap: nowrap; overflow-x: auto; padding: 2px 2px 8px; } .anim-strip canvas { flex: none; } .anim-gap { display: none; } .anim-actions button { flex: 1 1 45%; } .anim-panel .anim-numbers { gap: 8px; } }`;

function animEl(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (key === "on") for (const [name, run] of Object.entries(value)) node.addEventListener(name, run);
    else if (key.includes("-") || key === "role") node.setAttribute(key, value);
    else node[key] = value;
  }
  node.append(...children.filter(Boolean));
  return node;
}
const animSeconds = ms => (ms / 1000).toFixed(ms < 9995 && ms % 100 ? 2 : 1) + " s";

function mountAnimation(element, host) {
  if (!document.getElementById("anim-style")) document.head.append(animEl("style", { id: "anim-style", textContent: ANIM_STYLE }));
  const canReach = "serial" in navigator;
  let source = null, plan = null;           // what was opened, and the frames taken from it
  let region = null, doc = null;            // the encoded animation and its decoded form, which the preview shows
  let changed = false, active = false, building = 0, buildTimer = 0;
  let options = { scale: 1, fit: "fit", dither: true, start: 0, end: 0, count: 0, units: 0, repeats: 1 };
  let playing = true, clock = 0, lastTick = 0, shown = -1, screens = [], ticking = false;

  /* ----- controls ----- */
  const button = (text, run, className = "") => animEl("button", { type: "button", className, textContent: text, on: { click: run } });
  const choice = (label, key, entries) => {
    const buttons = entries.map(([value, title, detail]) => {
      const node = animEl("button", { type: "button", on: { click() { if (options[key] !== value) { options[key] = value; if (key === "scale") options.count = 0; rebuild(); } } } },
        animEl("span", { textContent: title }), animEl("small", { textContent: detail }));
      return { value, node };
    });
    return { sync: () => buttons.forEach(b => b.node.setAttribute("aria-pressed", options[key] === b.value)),
      node: animEl("div", { className: "anim-field", role: "group", "aria-label": label }, animEl("span", { className: "anim-label", textContent: label }),
        animEl("div", { className: "anim-pair" }, ...buttons.map(b => b.node))) };
  };
  const number = (label, props, change) => {
    const input = animEl("input", { type: "number", ...props, on: { change() { const value = Number(input.value); if (input.value !== "" && isFinite(value)) change(value); sync(); } } });
    return { input, node: animEl("label", { className: "anim-field" }, animEl("span", { className: "anim-label", textContent: label }), input) };
  };
  const picker = animEl("input", { type: "file", multiple: true, hidden: true, accept: "image/*,video/*", on: { change() { if (picker.files.length) openMedia([...picker.files]); picker.value = ""; } } });
  const chosen = animEl("span", { textContent: "An animated GIF, WebP or PNG, a short video, or several pictures, which play in name order." });
  const choose = button("Choose files", () => picker.click());
  const drop = animEl("div", { className: "anim-open", on: {
    dragover(event) { event.preventDefault(); drop.classList.toggle("anim-over", true); },
    dragleave() { drop.classList.toggle("anim-over", false); },
    drop(event) { event.preventDefault(); event.stopPropagation(); drop.classList.toggle("anim-over", false); if (event.dataTransfer.files.length) openMedia([...event.dataTransfer.files]); },
  } }, choose, chosen, picker);
  const opener = animEl("input", { type: "file", accept: ".json,application/json", hidden: true, on: { change() { if (opener.files[0]) openSaved(opener.files[0]); opener.value = ""; } } });
  const size = choice("Resolution", "scale", [[1, "Full", "160 × 128, up to 16 frames"], [2, "Half", "80 × 64, up to 64 frames"]]);
  const fit = choice("Picture", "fit", [["fit", "Fit", "Whole picture, black bars"], ["fill", "Fill", "Whole screen, edges cropped"]]);
  const dither = animEl("input", { type: "checkbox", checked: true, on: { change() { options.dither = dither.checked; rebuild(); } } });
  const slider = (label, key) => {
    const text = animEl("output"), input = animEl("input", { type: "range", min: 0, step: 10, "aria-label": `${label} of the part to use`, on: { input() {
      options[key] = Number(input.value);
      const least = Math.min(source.total, 100);
      if (key === "start") { options.start = Math.min(options.start, source.total - least); options.end = Math.max(options.end, options.start + least); }
      else { options.end = Math.max(options.end, least); options.start = Math.min(options.start, options.end - least); }
      options.count = 0;
      say("");
      rebuild();
    } } });
    return { nodes: [animEl("span", { textContent: label }), input, text], sync() { input.max = Math.ceil(source.total); input.value = options[key]; text.textContent = animSeconds(Math.round(options[key] / 10) * 10); } };
  };
  const from = slider("Start", "start"), until = slider("End", "end");
  const part = animEl("div", { className: "anim-field" }, animEl("span", { className: "anim-label", textContent: "Part to use" }), animEl("div", { className: "anim-range" }, ...from.nodes, ...until.nodes));
  const frameCount = number("Frames", { min: 1, step: 1 }, value => { options.count = animClamp(Math.round(value), 1, animMaxFrames(options.scale)); rebuild(); });
  const frameTime = number("Time each, ms", { min: 30, step: 10 }, value => { options.units = animClamp(Math.round(value / 10), ANIM_MIN_UNITS, animMaxUnits(doc.count)); retime(); });
  const times = number("Times to play", { min: 1, step: 1 }, value => { options.repeats = animClamp(Math.round(value), 1, ANIM_MAX_REPEATS); retime(); });
  const natural = button("Use the original timing", () => { options.units = 0; options.count = 0; rebuild(); }, "link");
  const note = animEl("p", { className: "anim-note" });
  const media = animEl("div", { className: "anim-controls" }, size.node, fit.node, part);
  const ditherRow = animEl("label", { className: "anim-check" }, dither, animEl("span", { textContent: "Dither, for smoother shading" }));
  const timing = animEl("fieldset", {}, media, animEl("div", { className: "anim-numbers" }, frameCount.node, frameTime.node, times.node), note, natural, ditherRow);

  /* ----- preview ----- */
  const canvas = animEl("canvas", { width: ANIM_W, height: ANIM_H, "aria-label": "Preview at the radio's resolution", role: "img" });
  const empty = animEl("p", { className: "anim-empty" });
  const play = button("Pause", () => { playing = !playing; if (playing && clock >= length()) clock = 0; lastTick = 0; sync(); tickSoon(); });
  const scrub = animEl("input", { type: "range", min: 0, step: 1, "aria-label": "Frame", on: { input() { jump(Number(scrub.value)); } } });
  const counter = animEl("span", { className: "anim-count" });
  const facts = { frames: animEl("dd"), time: animEl("dd"), space: animEl("dd"), bar: animEl("i") };
  const strip = animEl("div", { className: "anim-strip", "aria-hidden": "true" });
  const stats = animEl("dl", { className: "anim-facts" }, animEl("dt", { textContent: "Frames" }), facts.frames, animEl("dt", { textContent: "Plays for" }), facts.time,
    animEl("dt", { textContent: "Space used" }), facts.space, animEl("div", { className: "anim-space" }, facts.bar));
  const transport = animEl("div", { className: "anim-transport" }, play, scrub, counter);

  /* ----- actions ----- */
  const write = button("Write to radio", () => radio("Asking the radio…", async link => {
    const sent = region;
    const { written, backup } = await animUpload(link, sent, { save, onProgress: step });
    if (sent === region) changed = false;
    say(!written ? "This animation is already on the radio." : (backup ? `Written and checked. The old one was saved as ${backup}.` : "Written and checked.")
      + " It plays at startup when the startup display is set to the picture.", "ok");
  }), "primary");
  const read = button("Read from radio", () => radio("Asking the radio…", async link => {
    const found = await animRead(link, { onProgress: step });
    if (!found) return say("There is no startup animation on this radio.");
    show(found, "This is the animation on the radio.");
  }));
  const remove = button("Remove from radio", () => radio("Asking the radio…", async link => {
    say(await animRemove(link, { save, onProgress: step }) ? "Removed. A copy was saved first. The radio shows its startup picture again." : "There is no startup animation on this radio.", "ok");
  }), "danger");
  const saveButton = button("Save to file", async () => {
    try {
      const saved = region;
      if (await save(`startup-animation-${host.stamp()}.json`, animPack(saved), "application/json") === false) return;
      if (saved === region) changed = false;
      say("Saved. Open the file here to use it again.", "ok");
    } catch (error) { say(host.describeError(error), "err"); }
  });
  const openButton = button("Open saved file", () => opener.click());
  const bar = animEl("progress", { max: 1, value: 0, hidden: true, "aria-label": "Progress" });
  const status = animEl("p", { className: "anim-status", role: "status" });

  element.replaceChildren(animEl("div", { className: "anim-panel" },
    animEl("div", { className: "anim-main" },
      animEl("div", { className: "anim-stage" }, animEl("div", { className: "anim-screen" }, canvas, empty), transport, stats),
      animEl("div", { className: "anim-controls" }, drop, timing)),
    strip,
    animEl("div", { className: "anim-actions" }, write, read, animEl("span", { className: "anim-gap" }), openButton, saveButton, remove, opener),
    bar, status, canReach ? null : animEl("p", { className: "anim-note", textContent: "Open the CPS in Chrome or Edge to connect to your radio." })));

  /* ----- state ----- */
  const save = (name, data, type) => host.saveFile(name, data, type);
  function say(text, kind = "") { status.textContent = text; status.className = "anim-status" + (kind ? " " + kind : ""); }
  let started = 0;
  function step(fraction, label) {
    bar.value = fraction;
    const spent = (performance.now() - started) / 1000, left = Math.ceil(spent * (1 - fraction) / fraction);
    say(`${label}. Keep the cable connected.${spent > 3 && fraction > 0.03 && left > 1 ? ` About ${left} s left.` : ""}`);
  }
  const length = () => doc ? doc.count * doc.units * 10 * doc.repeats : 0;

  function sync() {
    const idle = !active && !building;
    [size, fit].forEach(c => c.sync());
    choose.disabled = openButton.disabled = active;
    write.disabled = !canReach || !region || !idle;
    read.disabled = remove.disabled = !canReach || !idle;
    saveButton.disabled = !region || !idle;
    timing.hidden = !doc;
    timing.disabled = active;
    media.hidden = !source;
    ditherRow.hidden = !source;
    part.hidden = !source || source.kind !== "clip";
    empty.hidden = Boolean(doc);
    empty.textContent = building || active ? "Preparing the frames…" : "Choose a GIF, pictures or a video to see it as the radio will show it.";
    transport.hidden = stats.hidden = !doc;
    if (source && source.kind === "clip") { from.sync(); until.sync(); }
    if (!doc) return;
    frameCount.input.disabled = !source || building > 0;
    frameTime.input.disabled = times.input.disabled = building > 0;
    frameCount.input.max = animMaxFrames(doc.scale);
    frameCount.input.value = doc.count;
    frameTime.input.max = animMaxUnits(doc.count) * 10;
    frameTime.input.value = doc.units * 10;
    times.input.max = animMaxRepeats(doc.count, doc.units);
    times.input.value = doc.repeats;
    natural.hidden = !source || !(options.count || options.units);
    const notes = [];
    if (source && plan) {
      if (plan.available > plan.count) notes.push(`Uses ${plan.count} of ${plan.available} frames, evenly spaced.`);
      if (plan.faster && !options.units) notes.push("Sped up to fit in 10 seconds.");
    }
    if (options.repeats > doc.repeats) notes.push(`Plays ${doc.repeats === 1 ? "once" : doc.repeats + " times"}, because the limit is 10 seconds in all.`);
    note.textContent = notes.join(" ");
    note.hidden = !notes.length;
    facts.frames.textContent = String(doc.count);
    facts.time.textContent = animSeconds(length());
    facts.space.textContent = `${Math.ceil(animUsed(doc) / 1024)} of 164 KB`;
    facts.bar.style.width = animUsed(doc) / ANIM_CLAIM_AT * 100 + "%";
    play.textContent = playing ? "Pause" : "Play";
    scrub.max = doc.count - 1;
  }

  /* Takes encoded bytes; everything shown comes from decoding them. */
  function present(bytes) {
    region = bytes;
    doc = animDecode(bytes);
    screens = doc.frames.map((_, i) => {
      const words = animScreen(doc, i), image = canvas.getContext("2d").createImageData(ANIM_W, ANIM_H);
      for (let p = 0; p < words.length; p++) {
        const c = words[p], r = c >> 11, g = c >> 5 & 63, b = c & 31;
        image.data.set([r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2, 255], p * 4);
      }
      return image;
    });
    strip.replaceChildren(...screens.map((image, i) => {
      const cell = animEl("canvas", { width: ANIM_W, height: ANIM_H, on: { click: () => jump(i) } });
      cell.getContext("2d").putImageData(image, 0, 0);
      return cell;
    }));
    shown = -1;
    if (clock >= length()) clock = 0;
    paint();
    tickSoon();
  }
  function paint() {
    if (!doc) return;
    const index = Math.min(doc.count * doc.repeats - 1, Math.floor(clock / (doc.units * 10))) % doc.count;
    if (index === shown) return;
    strip.children[shown]?.classList.remove("anim-now");
    strip.children[index]?.classList.add("anim-now");
    shown = index;
    canvas.getContext("2d").putImageData(screens[index], 0, 0);
    scrub.value = index;
    counter.textContent = `${index + 1} / ${doc.count}`;
  }
  function jump(index) { playing = false; clock = index * doc.units * 10; paint(); sync(); }
  /* Plays the set number of times, rests on the last frame, then starts over. */
  function tick(now) {
    ticking = false;
    if (!doc || !playing || canvas.isConnected === false) { lastTick = 0; return; }
    if (lastTick) clock += now - lastTick;
    lastTick = now;
    if (clock >= length() + 900) clock = 0;
    paint();
    tickSoon();
  }
  function tickSoon() { if (!ticking && playing && doc) { ticking = true; requestAnimationFrame(tick); } }

  function retime() {
    const units = Math.min(options.units || plan?.units || doc.units, animMaxUnits(doc.count)), repeats = Math.min(options.repeats, animMaxRepeats(doc.count, units));
    if (units !== doc.units || repeats !== doc.repeats) {
      region = region.slice();
      region[ANIM_HEADER_AT + 5] = doc.units = units;
      region[ANIM_HEADER_AT + 6] = doc.repeats = repeats;
      changed = true;
      clock = 0;
    }
    sync();
  }

  function rebuild() {
    clearTimeout(buildTimer);
    const turn = ++building;
    sync();
    buildTimer = setTimeout(() => build(turn), 120);
  }
  async function build(turn) {
    const { scale } = options, opened = source, w = ANIM_W / scale, h = ANIM_H / scale;
    try {
      const next = animPlan({ durations: opened.durations, start: options.start, end: options.end, max: animMaxFrames(scale), count: options.count });
      const frames = [], wanted = next.picks || next.times;
      let rested = performance.now();
      for (let i = 0; i < wanted.length; i++) {
        if (i && wanted[i] === wanted[i - 1]) { frames.push(frames[i - 1]); continue; }
        const { rgba, w: sw, h: sh } = await opened.frame(wanted[i]);
        frames.push(animQuantize(animResample(rgba, sw, sh, w, h, options.fit), w, h, { dither: options.dither, previous: frames[i - 1] }));
        if (performance.now() - rested > 30) {
          bar.hidden = false; bar.value = (i + 1) / wanted.length;
          await animPause();
          rested = performance.now();
        }
        if (turn !== building) return;
      }
      const units = Math.min(options.units || next.units, animMaxUnits(next.count));
      const bytes = animEncode({ frames, units, repeats: Math.min(options.repeats, animMaxRepeats(next.count, units)), scale });
      if (turn !== building) return;
      plan = next;
      changed = true;
      building = 0;
      present(bytes);
    } catch (error) {
      if (turn !== building) return;
      building = 0;
      say(host.describeError(error), "err");
    }
    bar.hidden = true;
    sync();
  }

  async function openMedia(files) {
    if (active) return;
    active = true;
    say("Opening…");
    bar.hidden = false; bar.value = 0;
    sync();
    try {
      const opened = await animOpen(files, f => { bar.value = f; });
      source?.close();
      source = opened;
      chosen.textContent = opened.name;
      const count = opened.durations?.length ?? Infinity;
      options = { ...options, scale: count <= animMaxFrames(1) ? 1 : 2, start: 0, end: opened.kind === "clip" ? Math.min(opened.total, ANIM_PLAY_UNITS * 10) : opened.total, count: 0, units: 0, repeats: 1 };
      plan = null; clock = 0;
      playing = !(typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches);
      say(opened.kind === "clip" && opened.total > ANIM_PLAY_UNITS * 10 ? `${opened.name} is ${animSeconds(opened.total)} long. The first 10 seconds are used; move Start and End to pick another part.` : "");
      rebuild();
    } catch (error) {
      bar.hidden = true;
      say(host.describeError(error), "err");
    }
    active = false;
    sync();
  }

  /* An encoded animation from the radio or a file. Only its timing can be changed. */
  function show(bytes, message) {
    const opened = bytes.slice(), head = animHeader(opened.subarray(ANIM_HEADER_AT));
    const units = Math.min(head.units, animMaxUnits(head.count)), repeats = Math.min(head.repeats, animMaxRepeats(head.count, units));
    const shorter = units !== head.units || repeats !== head.repeats;
    opened[ANIM_HEADER_AT + 5] = units; opened[ANIM_HEADER_AT + 6] = repeats;
    clearTimeout(buildTimer);
    building = 0;
    source?.close();
    source = plan = null;
    chosen.textContent = "Only the timing of an encoded animation can be changed. Choose files to make a new one.";
    options = { ...options, scale: head.scale, units, repeats, count: 0 };
    clock = 0;
    changed = shorter;
    present(opened);
    say(message + (shorter ? " Its timing was shortened to the 10 second limit." : ""), "ok");
    sync();
  }
  async function openSaved(file) {
    try { show(animUnpack(await file.text()), `Opened ${file.name}.`); } catch (error) { say(host.describeError(error), "err"); }
  }

  async function radio(message, run) {
    if (active || building) return;
    if (host.isBusy()) { say("Wait until the radio is done, then try again.", "err"); return; }
    active = true;
    host.setBusy(true);
    started = performance.now();
    bar.value = 0; bar.hidden = false;
    say(message);
    sync();
    try {
      await host.withLink(async link => {
        try { await run(link); } finally { await link.end(); }
      });
    } catch (error) {
      say(host.describeError(error), "err");
    } finally {
      active = false;
      host.setBusy(false);
      bar.hidden = true;
      sync();
    }
  }

  sync();
  return { refresh: sync, dirty: () => changed, open: openMedia };
}
