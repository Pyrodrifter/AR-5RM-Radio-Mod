/* ---------- GitHub updates ----------
   Lists the project's releases and fetches chosen files from the release's tag. Nothing is contacted until the
   user asks (or has switched on checking at start). What a release offers is described by updates.json at the
   repository root, written by make_update_manifest.py:

   { "format": "ar-5rm-updates-v1", "version": "0.2.0", "date": "2026-12-24", "notes": "Short text",
     "firmware": { "name", "path", "size", "sha256" },
     "apps": [{ "name", "path", "size", "sha256" }],       name = the title inside the package
     "themes": [{ "name", "colors": { "bg": [r, g, b], ... } }],
     "cps": { "path", "size", "sha256" } }

   Only format and version are required. Paths are relative to the repository root. Release downloads can't be
   fetched by a page (no CORS header), so files come from raw.githubusercontent.com. */
const UP_REPO = "Pyrodrifter/AR-5RM-Radio-Mod";
const UP_WEB = `https://github.com/${UP_REPO}/`;
const UP_API = `https://api.github.com/repos/${UP_REPO}/releases?per_page=10`;
const UP_RAW = `https://raw.githubusercontent.com/${UP_REPO}/`;
const UP_FORMAT = "ar-5rm-updates-v1", UP_MANIFEST = "updates.json";
const UP_MAX = { list: 4 << 20, manifest: 256 << 10, firmware: 61456, app: 32768, cps: 8 << 20 };
const UP_THEME_COLORS = ["bg", "card", "card_hi", "line", "text", "dim", "accent", "ok", "warn", "alert"];
const UP_IDLE_MS = 30000;
const UP_REMEMBER = "ar5rm-cps-check-updates";

/* ---------- checking what the network says ---------- */
function upFileUrl(tag, path) {
  if (typeof tag !== "string" || !/^[A-Za-z0-9][\w.+-]*(\/[A-Za-z0-9][\w.+-]*)*$/.test(tag) || tag.includes("..")) {
    throw new Error("That release has a tag name the CPS can't use.");
  }
  if (typeof path !== "string" || !path || path.length > 300 || /[\\:\x00-\x1f\x7f]/.test(path)
      || path.split("/").some(part => !part || part === "." || part === "..")) {
    throw new Error("The release's update list has an unsafe file path.");
  }
  return UP_RAW + [...tag.split("/"), ...path.split("/")].map(encodeURIComponent).join("/");
}

function upCheckManifest(doc) {
  const need = (ok, what) => { if (!ok) throw new Error(`This release's ${UP_MANIFEST} is not valid (${what}).`); };
  const isObject = value => value !== null && typeof value === "object" && !Array.isArray(value);
  const text = (value, max) => typeof value === "string" && value.length > 0 && value.length <= max;
  need(isObject(doc), "not an object");
  if (doc.format !== UP_FORMAT && /^ar-5rm-updates-v\d+$/.test(doc.format)) {
    throw new Error("This release needs a newer CPS. Download it from the release page.");
  }
  need(doc.format === UP_FORMAT, "format");
  need(text(doc.version, 40), "version");
  need(doc.date === undefined || /^\d{4}-\d\d-\d\d$/.test(doc.date), "date");
  need(doc.notes === undefined || (typeof doc.notes === "string" && doc.notes.length <= 4000), "notes");
  const file = (item, max, what) => {
    need(isObject(item), what);
    need(Number.isInteger(item.size) && item.size > 0 && item.size <= max, `${what} size`);
    need(typeof item.sha256 === "string" && /^[0-9a-f]{64}$/.test(item.sha256), `${what} SHA-256`);
    upFileUrl("v0", item.path);
    return { path: item.path, size: item.size, sha256: item.sha256 };
  };
  const list = (value, what) => { need(value === undefined || (Array.isArray(value) && value.length <= 64), what); return value || []; };
  const unique = (items, what) => { need(new Set(items.map(i => i.name)).size === items.length, `${what} listed twice`); return items; };
  let firmware = null, cps = null;
  if (doc.firmware != null) {
    firmware = file(doc.firmware, UP_MAX.firmware, "firmware");
    need(text(doc.firmware.name, 60), "firmware name");
    firmware.name = doc.firmware.name;
  }
  if (doc.cps != null) cps = file(doc.cps, UP_MAX.cps, "CPS");
  const apps = unique(list(doc.apps, "apps").map(item => {
    const checked = file(item, UP_MAX.app, "app");
    need(/^[\x20-\x7e]{1,16}$/.test(item.name) && typeof item.name === "string", "app name");
    return { name: item.name, ...checked };
  }), "app");
  const themes = unique(list(doc.themes, "themes").map(item => {
    need(isObject(item) && typeof item.name === "string" && /^[A-Za-z0-9 .+-]{1,12}$/.test(item.name) && isObject(item.colors), "theme name");
    const colors = {};
    for (const key of UP_THEME_COLORS) {
      const rgb = item.colors[key];
      need(Array.isArray(rgb) && rgb.length === 3 && rgb.every(v => Number.isInteger(v) && v >= 0 && v <= 255), "theme colors");
      colors[key] = [...rgb];
    }
    return { name: item.name, colors };
  }), "theme");
  return { version: doc.version, date: doc.date || "", notes: doc.notes || "", firmware, apps, themes, cps };
}

/* ---------- network ---------- */
const upCanceled = () => Object.assign(new Error("Canceled. Nothing was changed."), { upCanceled: true });

function upHttpError(response) {
  const wait = Number(response.headers.get("retry-after"));
  const spent = response.headers.get("x-ratelimit-remaining") === "0";
  if (response.status === 429 || (response.status === 403 && (spent || wait))) {
    const reset = Number(response.headers.get("x-ratelimit-reset")) * 1000;
    const until = wait ? Date.now() + wait * 1000 : reset;
    const minutes = until ? Math.max(1, Math.round((until - Date.now()) / 60000)) : 0;
    const when = minutes
      ? ` Try again in about ${minutes} min, at ${new Date(until).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}.`
      : " Try again later.";
    return new Error(`GitHub's hourly limit for this internet connection is used up.${when}`);
  }
  if (response.status === 403) return new Error("GitHub refused the request.");
  if (response.status === 404) return Object.assign(new Error("That file isn't in this release."), { upMissing: true });
  return new Error(`GitHub answered with an error (${response.status}). Try again later.`);
}

/* Fetches at most limit bytes. No cookies, no referrer, no custom headers. */
async function upFetch(url, { signal, limit, onProgress = () => {}, redirect = "error" }) {
  const stop = new AbortController();
  const forward = () => stop.abort();
  let timer = 0, timedOut = false;
  const alive = () => { clearTimeout(timer); timer = setTimeout(() => { timedOut = true; stop.abort(); }, UP_IDLE_MS); };
  if (signal?.aborted) throw upCanceled();
  signal?.addEventListener("abort", forward);
  try {
    alive();
    const response = await fetch(url, { signal: stop.signal, credentials: "omit", referrerPolicy: "no-referrer", cache: "no-store", redirect });
    if (!response.ok) throw Object.assign(upHttpError(response), { upKnown: true });
    const parts = [], reader = response.body.getReader();
    let size = 0;
    while (true) {
      const { value, done } = await reader.read();
      if (done) break;
      alive();
      size += value.length;
      if (size > limit) throw Object.assign(new Error("The file on GitHub has the wrong size."), { upKnown: true });
      parts.push(value);
      onProgress(size);
    }
    const bytes = new Uint8Array(size);
    let at = 0;
    for (const part of parts) { bytes.set(part, at); at += part.length; }
    return bytes;
  } catch (error) {
    if (signal?.aborted) throw upCanceled();
    if (error.upKnown) throw error;
    if (timedOut) throw new Error("GitHub stopped answering. Try again.");
    throw new Error("Couldn't reach GitHub. Check your internet connection.");
  } finally {
    clearTimeout(timer);
    signal?.removeEventListener("abort", forward);
    stop.abort();
  }
}

function upJson(bytes, what) {
  try { return JSON.parse(new TextDecoder().decode(bytes)); } catch { throw new Error(what); }
}

const upWebLink = url => typeof url === "string" && url.startsWith(UP_WEB) && !url.includes("..") ? url : null;

async function upReleases({ signal }) {
  const strange = "GitHub sent an unexpected reply. Try again later.";
  const doc = upJson(await upFetch(UP_API, { signal, limit: UP_MAX.list, redirect: "follow" }), strange);
  if (!Array.isArray(doc)) throw new Error(strange);
  return doc.filter(r => {
    if (!r || r.draft || typeof r.tag_name !== "string") return false;
    try { return Boolean(upFileUrl(r.tag_name, UP_MANIFEST)); } catch { return false; }
  }).map(r => ({
    tag: r.tag_name,
    title: String(r.name || r.tag_name).slice(0, 200),
    notes: typeof r.body === "string" ? r.body.slice(0, 20000) : "",
    prerelease: Boolean(r.prerelease),
    date: String(r.published_at || "").slice(0, 10),
    url: upWebLink(r.html_url) || UP_WEB + "releases",
    assets: (Array.isArray(r.assets) ? r.assets : []).filter(a => a && upWebLink(a.browser_download_url)).map(a => ({
      name: String(a.name).slice(0, 200), size: Number(a.size) || 0, url: a.browser_download_url,
      sha256: /^sha256:[0-9a-f]{64}$/.test(a.digest) ? a.digest.slice(7) : "",
    })),
  }));
}

/* The release's update list, or null if it was published without one. */
async function upManifest(tag, { signal }) {
  let bytes;
  try {
    bytes = await upFetch(upFileUrl(tag, UP_MANIFEST), { signal, limit: UP_MAX.manifest });
  } catch (error) {
    if (error.upMissing) return null;
    throw error;
  }
  return upCheckManifest(upJson(bytes, `This release's ${UP_MANIFEST} is not valid (not JSON).`));
}

async function upHash(bytes) {
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return [...new Uint8Array(digest)].map(b => b.toString(16).padStart(2, "0")).join("");
}

async function upDownload(tag, item, { signal, onProgress }) {
  const label = item.path.split("/").pop();
  let bytes;
  try {
    bytes = await upFetch(upFileUrl(tag, item.path), { signal, limit: item.size, onProgress });
  } catch (error) {
    if (!error.upCanceled) error.message = `${label}: ${error.message}`;
    throw error;
  }
  if (bytes.length !== item.size) throw new Error(`${label}: the file on GitHub has the wrong size.`);
  if (await upHash(bytes) !== item.sha256) throw new Error(`${label}: the SHA-256 doesn't match the release. Nothing was used.`);
  return bytes;
}

/* ---------- page pieces ---------- */
function upEl(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (key === "on") for (const [name, run] of Object.entries(value)) node.addEventListener(name, run);
    else if (key === "data") Object.assign(node.dataset, value);
    else if (key.includes("-") || key === "role") node.setAttribute(key, value);
    else node[key] = value;
  }
  node.append(...children.filter(child => child !== null && child !== undefined && child !== ""));
  return node;
}
const upLink = (href, text) => upEl("a", { href, target: "_blank", rel: "noopener noreferrer", textContent: text });

/* Release notes as elements: headings, lists, code, bold and links to github.com. Everything else, HTML included, is shown as text. */
function upInline(text) {
  const out = [];
  const pattern = /`([^`]+)`|\*\*([^*]+)\*\*|\[([^\]]+)\]\(([^)\s]+)\)/g;
  let last = 0;
  for (let m; (m = pattern.exec(text));) {
    if (m.index > last) out.push(text.slice(last, m.index));
    if (m[1]) out.push(upEl("code", { textContent: m[1] }));
    else if (m[2]) out.push(upEl("strong", { textContent: m[2].replaceAll("`", "") }));
    else out.push(/^https:\/\/github\.com\//.test(m[4]) ? upLink(m[4], m[3].replace(/[`*]/g, "")) : m[3]);
    last = pattern.lastIndex;
  }
  if (last < text.length) out.push(text.slice(last));
  return out;
}
function upNotes(markdown) {
  const nodes = [];
  let list = null, words = [], quote = null;
  const flush = () => {
    if (words.length) nodes.push(upEl("p", {}, ...upInline(words.join(" "))));
    if (quote) nodes.push(upEl("blockquote", {}, ...upInline(quote.join(" "))));
    words = []; quote = null; list = null;
  };
  const lines = markdown.replace(/\r/g, "").split("\n");
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    let m;
    if (/^\s*```/.test(line)) {
      flush();
      const code = [];
      while (++i < lines.length && !/^\s*```/.test(lines[i])) code.push(lines[i]);
      nodes.push(upEl("pre", { textContent: code.join("\n") }));
    } else if (!line.trim()) flush();
    else if ((m = /^#{1,6}\s+(.*)/.exec(line))) { flush(); nodes.push(upEl("h4", {}, ...upInline(m[1]))); }
    else if ((m = /^\s*>\s?(.*)/.exec(line))) {
      if (!quote) { flush(); quote = []; }
      const kind = /^\[!(\w+)\]\s*$/.exec(m[1]);
      quote.push(kind ? `**${kind[1][0].toUpperCase()}${kind[1].slice(1).toLowerCase()}:**` : m[1]);
    } else if ((m = /^\s*(?:[-*+]|\d+\.)\s+(.*)/.exec(line))) {
      if (!list) { flush(); nodes.push(list = upEl("ul")); }
      list.append(upEl("li", {}, ...upInline(m[1])));
    } else if (list && /^\s+/.test(line)) list.children[list.children.length - 1].append(" ", ...upInline(line.trim()));
    else { if (list || quote) flush(); words.push(line.trim()); }
  }
  flush();
  return nodes;
}

const upSize = bytes => bytes >= 1 << 20 ? (bytes / (1 << 20)).toFixed(1) + " MB" : bytes < 1024 ? bytes + " B" : (bytes / 1024).toFixed(bytes < 10240 ? 1 : 0) + " KB";
function upDate(text) {
  const date = new Date(text + "T12:00:00");
  return isNaN(date) ? "" : date.toLocaleDateString(undefined, { year: "numeric", month: "short", day: "numeric" });
}

function upRemembered(value) {
  try {
    if (value === undefined) return localStorage.getItem(UP_REMEMBER) === "1";
    if (value) localStorage.setItem(UP_REMEMBER, "1"); else localStorage.removeItem(UP_REMEMBER);
    return value;
  } catch { return false; }
}

const UP_STYLE = `
.up-panel { container: up / inline-size; display: grid; gap: 14px; min-width: 0; }
.up-panel p, .up-panel .muted { margin: 0; }
.up-top { display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 10px 20px; }
.up-top label, .up-item { display: flex; align-items: center; gap: 9px; color: var(--ink-2); font-size: 13px; font-weight: 500; cursor: pointer; }
.up-panel input[type=checkbox] { flex: none; width: 15px; height: 15px; margin: 0; }
.up-privacy { color: var(--muted); font-size: 12.5px; }
.up-status { padding: 9px 12px; border: 1px solid var(--line); border-radius: var(--r); background: var(--bg-2); color: var(--ink-2); font-size: 13px; }
.up-status:empty { display: none; }
.up-status.ok { border-color: var(--ok); color: var(--ok); }
.up-status.err { border-color: var(--err); color: var(--err); }
.up-list { display: grid; gap: 8px; min-width: 0; }
.up-list:empty { display: none; }
.up-release { min-width: 0; border: 1px solid var(--line); border-radius: var(--r); background: var(--bg-2); overflow: hidden; }
.up-release.up-open { border-color: var(--line-2); }
.up-panel button.up-head { box-shadow: none; display: grid; grid-template-columns: auto minmax(0, 1fr) auto auto auto; align-items: center; gap: 4px 14px; width: 100%; min-height: 46px; padding: 9px 14px; border: 0; border-radius: 0; background: transparent; color: var(--ink); text-align: left; white-space: normal; }
.up-panel button.up-head:hover:not(:disabled) { background: var(--hover); }
.up-panel button.up-head:focus-visible { outline-offset: -2px; }
.up-panel .up-open > button.up-head { border-bottom: 1px solid var(--line); }
.up-head::after { content: ""; width: 6px; height: 6px; margin: 0 3px 3px 0; border: solid var(--muted); border-width: 0 1.5px 1.5px 0; transform: rotate(45deg); }
.up-open > .up-head::after { margin: 3px 3px 0 0; transform: rotate(-135deg); }
.up-tag { font: 600 14px var(--mono); }
.up-title { min-width: 0; overflow: hidden; color: var(--ink-2); font-weight: 400; font-size: 13px; text-overflow: ellipsis; white-space: nowrap; }
.up-when { color: var(--muted); font-size: 12.5px; font-weight: 400; font-variant-numeric: tabular-nums; white-space: nowrap; }
.up-chip { display: inline-block; padding: 1px 7px; border: 1px solid var(--line-2); border-radius: var(--r-sm); color: var(--muted); font-size: 11px; font-weight: 600; white-space: nowrap; }
.up-chip.up-pre { color: var(--data, var(--ink-2)); }
.up-body { display: grid; gap: 14px; min-width: 0; padding: 14px; }
.up-items { display: grid; border: 1px solid var(--line); border-radius: var(--r); background: var(--surface); }
.up-group { padding: 7px 12px 5px; border-bottom: 1px solid var(--line); color: var(--muted); font-size: 11.5px; font-weight: 600; }
.up-item { min-height: 36px; padding: 5px 12px; border-bottom: 1px solid var(--line); }
.up-items > :last-child { border-bottom: 0; }
.up-item:hover { background: var(--hover); }
.up-item > span:first-of-type { flex: 1; min-width: 0; color: var(--ink); overflow-wrap: anywhere; }
.up-item > .up-size { flex: none; width: 58px; color: var(--muted); font-size: 12px; text-align: right; font-variant-numeric: tabular-nums; }
.up-item > .up-state { flex: none; width: 130px; color: var(--muted); font-size: 12px; text-align: right; }
.up-item > .up-state.up-new { color: var(--accent-hi); }
.up-more { display: flex; flex-wrap: wrap; gap: 4px 12px; padding: 9px 12px; color: var(--muted); font-size: 13px; }
.up-more button { font-size: 13px; }
.up-swatches { display: inline-flex; margin-left: 10px; vertical-align: -2px; border: 1px solid var(--line-2); }
.up-swatches i { width: 11px; height: 11px; }
.up-actions { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; }
.up-actions progress { flex: 1 1 140px; width: auto; }
.up-assets { display: grid; gap: 6px; margin: 0; padding: 0; list-style: none; font-size: 13px; }
.up-assets li { display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 10px; overflow-wrap: anywhere; }
.up-notes > * { max-width: 78ch; }
.up-notes { display: grid; gap: 9px; min-width: 0; padding-top: 14px; border-top: 1px solid var(--line); color: var(--ink-2); font-size: 13px; line-height: 1.55; overflow-wrap: anywhere; }
.up-notes h4 { margin: 6px 0 0; color: var(--ink); font: 600 13.5px var(--font); }
.up-notes h4:first-child { margin-top: 0; }
.up-notes ul { display: grid; gap: 4px; margin: 0; padding-left: 18px; }
.up-notes code, .up-notes pre { font: 12px/1.5 var(--mono); color: var(--ink); }
.up-notes pre { margin: 0; padding: 9px 12px; overflow-x: auto; border: 1px solid var(--line); border-radius: var(--r); background: var(--bg); overflow-wrap: normal; }
.up-notes blockquote { margin: 0; padding: 8px 12px; border-radius: var(--r); background: var(--surface); }
@container up (max-width: 560px) {
  .up-panel button.up-head { grid-template-columns: auto 1fr auto auto; }
  .up-title { grid-column: 1 / -1; grid-row: 2; white-space: normal; }
  .up-item { flex-wrap: wrap; gap: 2px 9px; padding-block: 7px; }
  .up-item > span:first-of-type { flex: 1 1 calc(100% - 100px); }
  .up-item > .up-state { width: auto; margin-left: 24px; text-align: left; }
}`;

/* ---------- the panel ---------- */
function mountUpdates(element, host) {
  if (!document.getElementById("up-style")) document.head.append(upEl("style", { id: "up-style", textContent: UP_STYLE }));
  let cards = [], working = null, checking = null, local = null;

  const status = upEl("p", { className: "up-status", role: "status" });
  const say = (text, kind = "") => { status.textContent = text; status.className = "up-status" + (kind ? " " + kind : ""); };
  const checkButton = upEl("button", { type: "button", className: "primary", textContent: "Check for updates", on: { click: () => checking ? checking.abort() : check() } });
  const auto = upEl("input", { type: "checkbox", checked: upRemembered(), on: { change() {
    if (auto.checked && !upRemembered(true)) { auto.checked = false; say("This browser doesn't let the CPS remember settings, so check by hand.", "err"); }
    else if (!auto.checked) upRemembered(false);
  } } });
  const list = upEl("div", { className: "up-list" });
  element.replaceChildren(upEl("div", { className: "up-panel" },
    upEl("div", { className: "up-top" }, checkButton, upEl("label", {}, auto, upEl("span", { textContent: "Check when the CPS opens" }))),
    upEl("p", { className: "up-privacy" }, "Checking contacts ", upLink(UP_WEB + "releases", "GitHub"), ". Nothing about you or your radio is sent."),
    status, list));

  /* What this build bundles, by SHA-256. */
  const bundled = () => local ||= (async () => {
    const apps = new Map();
    for (const app of host.apps || []) apps.set(app.name, await upHash(app.bytes));
    return { firmware: host.baseline?.sha256?.toLowerCase() || "", apps };
  })();
  function themeKnown(theme) {
    const library = typeof THEME_LIBRARY === "undefined" || !Array.isArray(THEME_LIBRARY) ? [] : THEME_LIBRARY;
    const found = library.find(t => t.name === theme.name);
    return found && UP_THEME_COLORS.every(key => String(found.colors[key]) === String(theme.colors[key]));
  }
  function itemsOf(manifest, mine) {
    const compare = (have, item) => !have ? "missing" : have === item.sha256 ? "same" : "different";
    const items = [];
    if (manifest.firmware) items.push({ key: "firmware", kind: "firmware", label: manifest.firmware.name, state: compare(mine.firmware, manifest.firmware), item: manifest.firmware });
    for (const app of manifest.apps) items.push({ key: "app:" + app.name, kind: "app", label: app.name, state: compare(mine.apps.get(app.name), app), item: app });
    for (const theme of manifest.themes) items.push({ key: "theme:" + theme.name, kind: "theme", label: theme.name, state: themeKnown(theme) ? "library" : "missing", item: theme });
    if (manifest.cps) items.push({ key: "cps", kind: "cps", label: "This program, version " + manifest.version, state: "", item: manifest.cps });
    return items;
  }
  const STATES = { same: "Same as this build", different: "Different", missing: "New", library: "In the theme list" };
  const GROUPS = { firmware: "Firmware", app: "Apps", theme: "Themes", cps: "CPS (saved as a file)" };

  async function check() {
    if (checking || working) return;
    const mine = checking = new AbortController();
    checkButton.textContent = "Cancel";
    checkButton.className = "";
    say("Asking GitHub for releases…");
    try {
      const releases = await upReleases({ signal: mine.signal });
      cards = releases.map(release => ({ release, open: false, manifest: undefined, error: "", items: [], picked: new Set(), note: null }));
      list.replaceChildren(...cards.map(card => (card.node = upEl("section", { className: "up-release" }))));
      cards.forEach(draw);
      say(cards.length ? "" : "No releases have been published yet.");
      if (cards.length) await expand(cards[0], mine.signal);
    } catch (error) {
      say(host.describeError(error), error.upCanceled ? "" : "err");
    } finally {
      checking = null;
      checkButton.textContent = "Check for updates";
      checkButton.className = cards.length ? "" : "primary";
    }
  }

  async function expand(card, signal) {
    card.open = true;
    draw(card);
    if (card.manifest !== undefined || card.loading) return;
    card.loading = true;
    card.error = "";
    draw(card);
    try {
      const manifest = await upManifest(card.release.tag, { signal });
      if (manifest) {
        card.items = itemsOf(manifest, await bundled());
        if (card === cards[0]) select(card);
      }
      card.manifest = manifest;
    } catch (error) {
      card.error = host.describeError(error);
    } finally {
      card.loading = false;
      draw(card);
    }
  }
  const select = card => {
    card.picked = new Set(card.items.filter(i => (i.kind === "firmware" || i.kind === "app") && i.state !== "same").map(i => i.key));
  };

  async function get(card) {
    if (working) return;
    if (host.isBusy()) { card.note = { text: "Wait until the radio is done, then try again.", kind: "err" }; draw(card); return; }
    const chosen = card.items.filter(i => card.picked.has(i.key)), files = chosen.filter(i => i.kind !== "theme");
    const total = files.reduce((sum, i) => sum + i.item.size, 0);
    const { tag } = card.release, source = "GitHub release " + tag;
    working = new AbortController();
    card.note = null;
    card.progress = 0;
    host.setBusy(true);
    cards.forEach(draw);
    let failure = null;
    try {
      let done = 0;
      for (const entry of files) {
        entry.bytes = await upDownload(tag, entry.item, { signal: working.signal, onProgress: n => { if (card.bar) card.bar.value = (done + n) / total; } });
        done += entry.item.size;
        if (entry.kind === "app") upCheckApp(entry.bytes, entry.item.name);
      }
      if (working.signal.aborted) throw upCanceled();
    } catch (error) { failure = error; }
    working = null;
    card.progress = null;
    host.setBusy(false);
    try {
      if (failure) throw failure;
      card.note = { text: await hand(chosen, source), kind: "ok" };
    } catch (error) {
      card.note = { text: host.describeError(error), kind: error.upCanceled ? "" : "err" };
    }
    for (const entry of files) delete entry.bytes;
    cards.forEach(draw);
  }

  /* Everything has been verified. Files and themes first, because staging opens another view. */
  async function hand(chosen, source) {
    const said = [], of = kind => chosen.filter(i => i.kind === kind);
    const [cps] = of("cps"), themes = of("theme"), [firmware] = of("firmware"), apps = of("app");
    if (cps) {
      const saved = await host.saveFile(cps.item.path.split("/").pop(), cps.bytes, "text/html");
      said.push(saved === false ? "The CPS was not saved." : "The CPS was saved. Open the new file to use it.");
    }
    if (themes.length) {
      await host.addThemes(themes.map(t => ({ name: t.item.name, colors: t.item.colors })));
      said.push(themes.length === 1 ? "1 theme was added to the theme list." : `${themes.length} themes were added to the theme list.`);
    }
    if (firmware) await host.stageFirmware({ name: firmware.item.name, bytes: firmware.bytes, sha256: firmware.item.sha256, source });
    if (apps.length) await host.stageApps(apps.map(a => ({ name: a.item.name, bytes: a.bytes })), source);
    if (firmware || apps.length) {
      const what = [firmware && "the firmware", apps.length && (apps.length === 1 ? "1 app" : `${apps.length} apps`)].filter(Boolean).join(" and ");
      said.push(`Checked ${what}. Finish in Apps & firmware; the radio hasn't been changed.`);
    }
    return said.join(" ");
  }

  function draw(card) {
    const { release, node } = card;
    node.className = "up-release" + (card.open ? " up-open" : "");
    const chips = upEl("span", { className: "up-chips" }, release.prerelease ? upEl("span", { className: "up-chip up-pre", textContent: "Pre-release" }) : null);
    const title = release.title === release.tag ? "" : release.title;
    const head = upEl("button", { type: "button", className: "up-head", "aria-expanded": card.open, on: { click() {
      if (card.open) { card.open = false; draw(card); } else expand(card);
    } } }, upEl("span", { className: "up-tag", textContent: release.tag }), upEl("span", { className: "up-title", textContent: title }), chips,
      upEl("span", { className: "up-when", textContent: upDate(release.date) }));
    node.replaceChildren(head, ...(card.open ? [body(card)] : []));
  }

  function body(card) {
    const { release, manifest } = card, parts = [];
    if (card.loading) parts.push(upEl("p", { className: "muted", textContent: "Reading what this release offers…" }));
    if (card.error) {
      parts.push(upEl("p", { className: "up-status err", role: "status", textContent: card.error }),
        upEl("div", { className: "up-actions" }, upEl("button", { type: "button", textContent: "Try again", on: { click: () => expand(card) } })));
    }
    if (manifest) {
      if (manifest.notes) parts.push(upEl("p", { textContent: manifest.notes }));
      parts.push(...chooser(card));
    } else if (!card.loading) parts.push(...assets(card));
    if (release.notes.trim()) parts.push(upEl("div", { className: "up-notes" }, ...upNotes(release.notes)));
    return upEl("div", { className: "up-body" }, ...parts);
  }

  function assets({ release, manifest }) {
    const rows = release.assets.map(a => upEl("li", {}, upLink(a.url, a.name), upEl("span", { className: "up-when", textContent: upSize(a.size) }),
      a.sha256 && a.sha256 === host.baseline?.sha256 ? upEl("span", { className: "up-chip", textContent: "Same firmware as this build" }) : null));
    return [
      manifest === null ? upEl("p", { className: "muted", textContent: "This release can't be installed from here. Download its files in the browser, then open them in the CPS." }) : null,
      rows.length ? upEl("ul", { className: "up-assets" }, ...rows) : null,
      upEl("p", { className: "muted" }, upLink(release.url, "Open the release on GitHub")),
    ].filter(Boolean);
  }

  function chooser(card) {
    const busy = Boolean(working);
    const getButton = upEl("button", { type: "button", className: "primary", on: { click: () => get(card) } });
    const refreshButton = () => {
      getButton.textContent = card.picked.size ? `Get selected (${card.picked.size})` : "Get selected";
      getButton.disabled = busy || !card.picked.size;
    };
    const rows = [];
    let group = "";
    const known = card.items.filter(i => (i.state === "same" || i.state === "library") && !card.picked.has(i.key));
    for (const entry of card.items) {
      if (!card.showAll && known.includes(entry)) continue;
      if (entry.kind !== group) rows.push(upEl("div", { className: "up-group", textContent: GROUPS[group = entry.kind] }));
      const box = upEl("input", { type: "checkbox", checked: card.picked.has(entry.key), disabled: busy, data: { item: entry.key }, on: { change() {
        if (box.checked) card.picked.add(entry.key); else card.picked.delete(entry.key);
        refreshButton();
      } } });
      const label = upEl("span", {}, entry.label);
      if (entry.kind === "theme") {
        label.append(upEl("span", { className: "up-swatches", "aria-hidden": "true" }, ...["bg", "card_hi", "text", "accent"].map(key => {
          const swatch = upEl("i");
          swatch.style.background = `rgb(${entry.item.colors[key].join()})`;
          return swatch;
        })));
      }
      rows.push(upEl("label", { className: "up-item" }, box, label,
        upEl("span", { className: "up-size", textContent: entry.item.size ? upSize(entry.item.size) : "" }),
        upEl("span", { className: "up-state" + (/same|library/.test(entry.state) ? "" : " up-new"), textContent: STATES[entry.state] || "" })));
    }
    if (known.length && !card.showAll) {
      const all = known.length === card.items.filter(i => i.state).length;
      rows.push(upEl("div", { className: "up-more" }, upEl("span", { textContent: `${all ? "Everything here is" : known.length === 1 ? "1 item is" : known.length + " items are"} the same as in this build.` }),
        upEl("button", { type: "button", className: "link", textContent: "Show all", disabled: busy, on: { click() { card.showAll = true; draw(card); } } })));
    }
    refreshButton();
    const working_here = card.progress !== null && card.progress !== undefined;
    card.bar = working_here ? upEl("progress", { max: 1, value: 0, "aria-label": "Download progress" }) : null;
    const actions = upEl("div", { className: "up-actions" }, getButton,
      working_here ? upEl("button", { type: "button", textContent: "Cancel", on: { click: () => working?.abort() } })
        : upEl("button", { type: "button", textContent: "Select what's different", disabled: busy, on: { click() { select(card); draw(card); } } }), card.bar);
    return [rows.length ? upEl("div", { className: "up-items" }, ...rows) : upEl("p", { className: "muted", textContent: "This release lists nothing to install." }),
      actions, card.note ? upEl("p", { className: "up-status " + card.note.kind, role: "status", textContent: card.note.text }) : null].filter(Boolean);
  }

  if (auto.checked) check();
  return {
    refresh() {
      local = null;
      if (working) return;
      for (const card of cards) if (card.manifest) bundled().then(mine => { card.items = itemsOf(card.manifest, mine); draw(card); });
    },
    dirty: () => Boolean(working),
  };
}

/* An app package names itself; it must be the app the list says it is. */
function upCheckApp(bytes, name) {
  const inside = String.fromCharCode(...bytes.subarray(12, 28)).split("\0")[0];
  if (String.fromCharCode(...bytes.subarray(0, 4)) !== "OVL1" || inside !== name) throw new Error(`The file listed for ${name} isn't the ${name} app. Nothing was used.`);
}
