const backendEl = document.getElementById("backend");
const searchEl = document.getElementById("search");
const tbody = document.querySelector("#list tbody");
const form = document.getElementById("add-form");
const statusEl = document.getElementById("status");
const consoleEl = document.getElementById("console");
const randomBtn = document.getElementById("random-fill");

const BACKENDS = ["http://localhost:8081", "http://localhost:8082"];
const urlFor = (b, path = "") => b + "/api/pokemon" + path;

function logTiming(method, url, ms, status) {
  const time = new Date().toLocaleTimeString();
  const ok = status !== "ERR" && Number(status) < 400;
  const line = document.createElement("div");
  line.className = "console-line";
  line.innerHTML = `<span class="c-time">${time}</span> <span class="c-method">${method}</span> <span class="c-url">${escapeHtml(url)}</span> <span class="c-ms">${ms} ms</span> <span class="c-status ${ok ? "ok" : "err"}">${status}</span>`;
  consoleEl.prepend(line);
}

async function callBoth(path, options = {}) {
  const method = options.method || "GET";
  return Promise.all(BACKENDS.map(async (b) => {
    const url = urlFor(b, path);
    const start = performance.now();
    try {
      const res = await fetch(url, options);
      const ms = Math.round(performance.now() - start);
      logTiming(method, url, ms, res.status);
      return { backend: b, res };
    } catch (err) {
      const ms = Math.round(performance.now() - start);
      logTiming(method, url, ms, "ERR");
      return { backend: b, error: err };
    }
  }));
}

async function load() {
  const q = searchEl.value.trim();
  const path = q ? `?q=${encodeURIComponent(q)}` : "";
  statusEl.textContent = "Loading…";
  const results = await callBoth(path, { headers: { Accept: "application/json" } });
  const mine = results.find((r) => r.backend === backendEl.value);
  try {
    if (mine.error || !mine.res.ok) throw new Error("HTTP " + (mine.res ? mine.res.status : "ERR"));
    const data = await mine.res.json();
    render(data);
    statusEl.textContent = `${data.length} pokemon`;
  } catch (err) {
    statusEl.textContent = "Error: " + err.message;
  }
}

function render(items) {
  tbody.innerHTML = "";
  for (const p of items) {
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td>${p.id}</td>
      <td>${escapeHtml(p.name)}</td>
      <td>${escapeHtml(p.type)}</td>
      <td>${escapeHtml(p.species)}</td>
      <td>${escapeHtml(p.description)}</td>
      <td><button class="danger" data-del="${p.id}">Delete</button></td>`;
    tbody.appendChild(tr);
  }
}

function escapeHtml(s) {
  return String(s).replace(/[&<>"']/g, (c) => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;",
  }[c]));
}

searchEl.addEventListener("input", debounce(load, 200));
backendEl.addEventListener("change", load);

form.addEventListener("submit", async (e) => {
  e.preventDefault();
  const body = {
    name: form.name.value,
    type: form.type.value,
    species: form.species.value,
    description: form.description.value,
  };
  const results = await callBoth("", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  const mine = results.find((r) => r.backend === backendEl.value);
  if (mine.res && mine.res.ok) {
    form.reset();
    load();
  } else {
    statusEl.textContent = "Create failed: HTTP " + (mine.res ? mine.res.status : "ERR");
  }
});

tbody.addEventListener("click", async (e) => {
  const id = e.target.getAttribute("data-del");
  if (!id) return;
  if (!confirm("Delete pokemon #" + id + "?")) return;
  const results = await callBoth(`/${id}`, { method: "DELETE" });
  const mine = results.find((r) => r.backend === backendEl.value);
  if (mine.res && (mine.res.status === 204 || mine.res.ok)) load();
  else statusEl.textContent = "Delete failed: HTTP " + (mine.res ? mine.res.status : "ERR");
});

function debounce(fn, ms) {
  let t;
  return (...a) => { clearTimeout(t); t = setTimeout(() => fn(...a), ms); };
}

const SAMPLE_NAMES = ["Pikachu", "Charmander", "Squirtle", "Jigglypuff", "Meowth", "Snorlax", "Eevee", "Vulpix", "Oddish", "Mankey"];
const SAMPLE_TYPES = ["Electric", "Fire", "Water", "Normal", "Psychic", "Grass", "Rock", "Ice", "Fighting", "Ghost"];
const SAMPLE_SPECIES = ["Mouse", "Lizard", "Tiny Turtle", "Balloon", "Scratch Cat", "Sleeping", "Evolution", "Fox", "Weed", "Pig Monkey"];
const SAMPLE_DESC = [
  "It has small electric sacs on its cheeks.",
  "Obviously prefers hot places.",
  "After birth, its tail grows flames.",
  "Its body is round and elastic.",
  "It loves shiny coins above all else.",
];

function pick(arr) { return arr[Math.floor(Math.random() * arr.length)]; }

randomBtn.addEventListener("click", () => {
  const suffix = Math.floor(Math.random() * 1000);
  form.name.value = pick(SAMPLE_NAMES) + "-" + suffix;
  form.type.value = pick(SAMPLE_TYPES);
  form.species.value = pick(SAMPLE_SPECIES);
  form.description.value = pick(SAMPLE_DESC);
});

load();
