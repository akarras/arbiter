//! The interactive map panel: its markup, data block, CSS and JS.
//!
//! A replay names its map but does not contain the terrain, so the panel
//! draws what the tracker stream records: resources, buildings and units on
//! a plain field. Positions are only logged at birth, at death, and about
//! every 11 s for units in combat, so the script estimates the rest.

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::chart::{escape_html, escape_json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitClass {
    Army,
    Worker,
    Building,
    /// Overlords: drawn, but in none of the per-player counts.
    Supply,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitEnd {
    /// Still on the map when the replay ends.
    Alive,
    Killed,
    /// Left without a kill: morphed, merged, cancelled or changed owner.
    Gone,
}

/// One unit's life. Times are seconds, coordinates are map cells with `y`
/// pointing up.
#[derive(Debug, Clone, PartialEq)]
pub struct MapUnit {
    /// Index into the chart's players.
    pub player: usize,
    pub class: UnitClass,
    /// `(from, name)`, starting with the unit's first type.
    pub names: Vec<(f64, String)>,
    pub end: UnitEnd,
    pub end_secs: f64,
    /// Known positions in time order, starting with where it appeared.
    pub track: Vec<(f64, i32, i32)>,
}

/// A mineral field or geyser.
#[derive(Debug, Clone, PartialEq)]
pub struct Resource {
    pub gas: bool,
    pub x: i32,
    pub y: i32,
    /// When it was mined out, if it was.
    pub gone_secs: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapData {
    pub resources: Vec<Resource>,
    pub units: Vec<MapUnit>,
}

/// `players` are the display names, in chart order. Renders nothing when the
/// replay has no tracker data.
pub fn render(html: &mut String, map: &MapData, players: &[&str]) {
    if map.units.is_empty() {
        return;
    }
    html.push_str(
        "<section class=\"panel\" id=\"panel-map\">\n<div class=\"head\"><div class=\"titles\"><h2>Map</h2><p class=\"unit\">Press play, or click any chart to jump to that moment</p></div></div>\n\
         <div class=\"mapwrap\"><div class=\"plot\"><canvas id=\"map\" role=\"img\" aria-label=\"Unit and building positions\"></canvas><div id=\"tip-map\" class=\"tooltip\" hidden></div></div>\n\
         <div class=\"mapside\"><div class=\"playbar\"><button id=\"map-play\" type=\"button\">Play</button>\
         <select id=\"map-speed\" aria-label=\"Playback speed\"><option value=\"4\">4&times;</option><option value=\"8\">8&times;</option><option value=\"16\" selected>16&times;</option><option value=\"32\">32&times;</option></select>\
         <output id=\"map-time\">0:00</output></div>\n\
         <input id=\"map-seek\" type=\"range\" min=\"0\" step=\"1\" value=\"0\" aria-label=\"Match time\">\n\
         <table><tr><th>Show</th><th>Army</th><th>Workers</th><th>Buildings</th></tr>\n",
    );
    for (i, name) in players.iter().enumerate() {
        let _ = writeln!(
            html,
            "<tr><td><label><input type=\"checkbox\" data-player=\"{i}\" checked><span class=\"swatch\" style=\"background:var(--series-{})\"></span><span class=\"name\">{}</span></label></td><td>0</td><td>0</td><td>0</td></tr>",
            i % 8 + 1,
            escape_html(name)
        );
    }
    html.push_str(
        "</table>\n<ul class=\"klegend\"><li><span class=\"mark square\"></span>Building</li><li><span class=\"mark\"></span>Army</li><li><span class=\"mark small\"></span>Worker</li><li>&times; Killed</li></ul>\n\
         <p class=\"unit\">Replays only record positions for units in combat. Faded units are shown at an estimated position.</p></div></div>\n</section>\n",
    );
    let _ = writeln!(html, "<script id=\"map-data\" type=\"application/json\">{}</script>", render_json(map));
}

/// Compact arrays, since a long team game has thousands of units:
/// `units` rows are `[player, class, end, endSecs, names, track]` with
/// `names` as flat `secs, nameIndex` pairs and `track` as flat
/// `secs, x, y` triples; `resources` rows are `[gas, x, y, goneSecs]`,
/// with -1 for never.
fn render_json(map: &MapData) -> String {
    let mut names: Vec<&str> = Vec::new();
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut json = String::from("{\"units\":[");
    for (i, u) in map.units.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        let _ = write!(json, "[{},{},{},{:.0},[", u.player, u.class as u8, u.end as u8, u.end_secs);
        for (j, (secs, name)) in u.names.iter().enumerate() {
            let id = *index.entry(name).or_insert_with(|| {
                names.push(name);
                names.len() - 1
            });
            let _ = write!(json, "{}{secs:.0},{id}", if j > 0 { "," } else { "" });
        }
        json.push_str("],[");
        for (j, (secs, x, y)) in u.track.iter().enumerate() {
            let _ = write!(json, "{}{secs:.0},{x},{y}", if j > 0 { "," } else { "" });
        }
        json.push_str("]]");
    }
    json.push_str("],\"resources\":[");
    for (i, r) in map.resources.iter().enumerate() {
        let _ = write!(json, "{}[{},{},{},{:.0}]", if i > 0 { "," } else { "" }, u8::from(r.gas), r.x, r.y, r.gone_secs.unwrap_or(-1.0));
    }
    json.push_str("],\"names\":[");
    for (i, n) in names.iter().enumerate() {
        let _ = write!(json, "{}\"{}\"", if i > 0 { "," } else { "" }, escape_json(n));
    }
    json.push_str("]}");
    json
}

pub const CSS: &str = r#"
.mapwrap{display:flex;flex-wrap:wrap;gap:16px 24px;align-items:flex-start}
.mapwrap .plot{flex:1 1 420px;min-width:0;max-width:640px}
#map{display:block;width:100%;border-radius:8px;background:var(--page);border:1px solid var(--grid);box-sizing:border-box}
.mapside{flex:1 1 280px;min-width:0;display:flex;flex-direction:column;gap:12px}
.playbar{display:flex;align-items:center;gap:8px}
.playbar button{font:inherit;font-weight:600;min-width:76px;padding:6px 14px;border:1px solid var(--axis);border-radius:6px;background:var(--text);color:var(--page);cursor:pointer}
.playbar output{margin-left:auto;font-size:18px;font-weight:600;font-variant-numeric:tabular-nums}
#map-seek{width:100%;margin:0;accent-color:var(--series-1)}
.mapside table{width:100%}
.mapside td:first-child{max-width:0;width:50%}
.mapside th{position:static}
.mapside label{display:flex;align-items:center;gap:6px;cursor:pointer;color:var(--text)}
.mapside label input{margin:0;accent-color:var(--text-2)}
.mapside .name{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.mark{width:8px;height:8px;border-radius:50%;background:var(--text-2)}
.mark.small{width:5px;height:5px}
.mark.square{border-radius:1px}
.now{stroke:var(--text);stroke-width:1.5;pointer-events:none}
"#;

/// Talks to the chart script through two document events: `arbiter:seek`
/// (a chart was clicked) and `arbiter:time` (the map moved).
pub const JS: &str = r#"
(() => {
  const dataEl = document.getElementById('map-data');
  if (!dataEl) return;
  const map = JSON.parse(dataEl.textContent);
  const main = JSON.parse(document.getElementById('data').textContent);
  const duration = Math.floor(main.duration);
  const byId = id => document.getElementById(id);
  const canvas = byId('map'), ctx = canvas.getContext('2d'), tip = byId('tip-map');
  const playBtn = byId('map-play'), speed = byId('map-speed'), seek = byId('map-seek'), clock = byId('map-time');
  const boxes = [...document.querySelectorAll('.mapside input[data-player]')];
  const cells = boxes.map(b => [...b.closest('tr').querySelectorAll('td')].slice(1));
  const ARMY = 0, BUILDING = 2, KILLED = 1;
  const SPEED = 4;      // cells per second, about an average unit's pace
  const FRESH = 12;     // seconds around a sighting that count as known
  const DEATH = 12;     // seconds a kill stays marked
  const fmtTime = s => Math.floor(s / 60) + ':' + String(Math.floor(s) % 60).padStart(2, '0');

  // Buildings first, so units are painted over them.
  const units = map.units.map(u => ({player: u[0], cls: u[1], end: u[2], t1: u[3], names: u[4], track: u[5], t0: u[5][0]}));
  units.sort((a, b) => (b.cls === BUILDING) - (a.cls === BUILDING));

  // The replay's own map size is unreliable, so fit the view to the data.
  let minX = Infinity, maxX = -Infinity, minY = Infinity, maxY = -Infinity;
  const grow = (x, y) => { minX = Math.min(minX, x); maxX = Math.max(maxX, x); minY = Math.min(minY, y); maxY = Math.max(maxY, y); };
  for (const r of map.resources) grow(r[1], r[2]);
  for (const u of units) for (let i = 0; i < u.track.length; i += 3) grow(u.track[i + 1], u.track[i + 2]);
  minX -= 5; maxX += 5; minY -= 5; maxY += 5;

  let t = 0, playing = false, lastFrame = 0, queued = false, scale = 1, colours = {}, drawn = [];
  seek.max = duration;

  function readColours() {
    const s = getComputedStyle(playBtn), v = n => s.getPropertyValue(n).trim();
    colours = {players: main.players.map((_, i) => v('--series-' + (i % 8 + 1))), text: v('--text'), page: v('--page'), minerals: v('--muted'), gas: v('--axis')};
  }
  function resize() {
    const w = canvas.clientWidth;
    if (!w) return;
    const dpr = window.devicePixelRatio || 1;
    scale = w / (maxX - minX);
    const h = Math.round((maxY - minY) * scale);
    canvas.style.height = h + 'px';
    canvas.width = Math.round(w * dpr); canvas.height = Math.round(h * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    request();
  }
  const px = x => (x - minX) * scale, py = y => (maxY - y) * scale;

  // Between two sightings a unit is held at the first, then walked to the
  // second just in time. `known` says whether a sighting is close by.
  function locate(u) {
    const k = u.track;
    let lo = 0, hi = k.length / 3 - 1;
    while (lo < hi) { const mid = (lo + hi + 1) >> 1; if (k[mid * 3] <= t) lo = mid; else hi = mid - 1; }
    const i = lo * 3;
    let x = k[i + 1], y = k[i + 2], known = u.cls === BUILDING || t - k[i] <= FRESH;
    if (i + 3 < k.length) {
      const dx = k[i + 4] - x, dy = k[i + 5] - y, left = k[i + 3] - t;
      const walk = Math.min(k[i + 3] - k[i], Math.hypot(dx, dy) / SPEED);
      if (walk > 0 && left < walk) { const f = 1 - left / walk; x += dx * f; y += dy * f; }
      known = known || left <= FRESH;
    }
    return [x, y, known];
  }
  function nameAt(u) {
    let n = u.names[1];
    for (let i = 2; i < u.names.length; i += 2) if (u.names[i] <= t) n = u.names[i + 1];
    return map.names[n];
  }

  function paint() {
    queued = false;
    const w = canvas.clientWidth, h = canvas.clientHeight, zoom = Math.max(.8, Math.min(1.4, w / 520));
    ctx.clearRect(0, 0, w, h);
    ctx.globalAlpha = 1;
    for (const r of map.resources) {
      if (r[3] >= 0 && r[3] <= t) continue;
      ctx.fillStyle = r[0] ? colours.gas : colours.minerals;
      const s = (r[0] ? 5 : 2.5) * zoom;
      ctx.fillRect(px(r[1]) - s / 2, py(r[2]) - s / 2, s, s);
    }
    const counts = main.players.map(() => [0, 0, 0, 0]);
    const dead = [];
    drawn = [];
    for (const u of units) {
      if (u.t0 > t) continue;
      const shown = boxes[u.player].checked;
      if (u.end && u.t1 <= t) {
        if (shown && u.end === KILLED && t - u.t1 < DEATH) dead.push(u);
        continue;
      }
      counts[u.player][u.cls]++;
      if (!shown) continue;
      const [x, y, known] = locate(u), cx = px(x), cy = py(y);
      ctx.globalAlpha = known ? 1 : .5;
      ctx.fillStyle = colours.players[u.player];
      if (u.cls === BUILDING) {
        const s = 5.5 * zoom;
        ctx.fillRect(cx - s / 2, cy - s / 2, s, s);
      } else {
        const r = (u.cls === ARMY ? 2.8 : 1.5) * zoom;
        ctx.beginPath(); ctx.arc(cx, cy, r, 0, 7); ctx.fill();
        if (u.cls === ARMY) { ctx.strokeStyle = colours.page; ctx.lineWidth = .75; ctx.stroke(); }
      }
      drawn.push([cx, cy, u]);
    }
    ctx.lineWidth = 1.5;
    for (const u of dead) {
      const cx = px(u.track[u.track.length - 2]), cy = py(u.track[u.track.length - 1]), s = 3 * zoom;
      ctx.globalAlpha = 1 - (t - u.t1) / DEATH;
      ctx.strokeStyle = colours.players[u.player];
      ctx.beginPath(); ctx.moveTo(cx - s, cy - s); ctx.lineTo(cx + s, cy + s); ctx.moveTo(cx + s, cy - s); ctx.lineTo(cx - s, cy + s); ctx.stroke();
    }
    ctx.globalAlpha = 1;
    counts.forEach((c, i) => c.slice(0, 3).forEach((n, k) => { cells[i][k].textContent = n; }));
    clock.textContent = fmtTime(t);
    if (hover) showTip();
  }
  function request() { if (!queued) { queued = true; requestAnimationFrame(paint); } }

  function setTime(v) {
    t = Math.max(0, Math.min(duration, v));
    seek.value = t;
    seek.setAttribute('aria-valuetext', fmtTime(t));
    document.dispatchEvent(new CustomEvent('arbiter:time', {detail: t}));
    request();
  }
  function setPlaying(on) {
    playing = on;
    playBtn.textContent = on ? 'Pause' : 'Play';
    if (!on) return;
    if (t >= duration) setTime(0);
    lastFrame = performance.now();
    requestAnimationFrame(step);
  }
  function step(now) {
    if (!playing) return;
    // A hidden tab stops frames; cap the gap so it resumes where it left off.
    const dt = Math.max(0, Math.min(.25, (now - lastFrame) / 1000));
    lastFrame = now;
    setTime(t + dt * +speed.value);
    if (t >= duration) setPlaying(false); else requestAnimationFrame(step);
  }

  let hover = null;
  function showTip() {
    const groups = new Map();
    for (const [x, y, u] of drawn) {
      if (Math.hypot(x - hover[0], y - hover[1]) > 9) continue;
      const key = u.player + ':' + nameAt(u);
      const g = groups.get(key) || {player: u.player, name: nameAt(u), n: 0};
      g.n++; groups.set(key, g);
    }
    if (!groups.size) { tip.hidden = true; return; }
    const all = [...groups.values()].sort((a, b) => b.n - a.n);
    tip.replaceChildren(...all.slice(0, 8).map(g => {
      const row = document.createElement('div'); row.className = 'row';
      const sw = document.createElement('span'); sw.className = 'swatch'; sw.style.background = 'var(--series-' + (g.player % 8 + 1) + ')';
      const text = document.createElement('span'); text.textContent = (g.n > 1 ? g.n + ' × ' : '') + g.name;
      const who = document.createElement('span'); who.className = 't'; who.textContent = main.players[g.player].name;
      row.append(sw, text, who);
      return row;
    }));
    if (all.length > 8) { const more = document.createElement('div'); more.className = 't'; more.textContent = '+' + (all.length - 8) + ' more'; tip.append(more); }
    tip.hidden = false;
    const w = canvas.clientWidth, h = canvas.clientHeight;
    tip.style.left = Math.max(0, hover[0] + 14 + tip.offsetWidth > w ? hover[0] - 14 - tip.offsetWidth : hover[0] + 14) + 'px';
    tip.style.top = Math.max(0, Math.min(hover[1] + 14, h - tip.offsetHeight)) + 'px';
  }
  canvas.addEventListener('pointermove', e => { const r = canvas.getBoundingClientRect(); hover = [e.clientX - r.left, e.clientY - r.top]; showTip(); });
  canvas.addEventListener('pointerleave', () => { hover = null; tip.hidden = true; });

  playBtn.addEventListener('click', () => setPlaying(!playing));
  seek.addEventListener('input', () => { setPlaying(false); setTime(+seek.value); });
  for (const b of boxes) b.addEventListener('change', request);
  document.addEventListener('arbiter:seek', e => { setPlaying(false); setTime(e.detail); });
  matchMedia('(prefers-color-scheme:dark)').addEventListener('change', () => { readColours(); request(); });
  let lastWidth = 0;
  new ResizeObserver(() => { if (canvas.clientWidth !== lastWidth) { lastWidth = canvas.clientWidth; resize(); } }).observe(canvas);
  readColours();
  resize();
})();
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(name: &str) -> MapUnit {
        MapUnit {
            player: 0,
            class: UnitClass::Army,
            names: vec![(5.0, name.to_string())],
            end: UnitEnd::Killed,
            end_secs: 30.0,
            track: vec![(5.0, 10, 20), (30.0, 40, 50)],
        }
    }

    #[test]
    fn renders_nothing_without_units() {
        let mut html = String::new();
        render(&mut html, &MapData::default(), &["Bob"]);
        assert!(html.is_empty());
    }

    #[test]
    fn json_is_compact_and_shares_names() {
        let map = MapData { units: vec![unit("Marine"), unit("Marine")], resources: vec![Resource { gas: true, x: 1, y: 2, gone_secs: None }] };
        let json: serde_json::Value = serde_json::from_str(&render_json(&map)).unwrap();
        assert_eq!(json["names"], serde_json::json!(["Marine"]));
        assert_eq!(json["units"][1], serde_json::json!([0, 0, 1, 30, [5, 0], [5, 10, 20, 30, 40, 50]]));
        assert_eq!(json["resources"][0], serde_json::json!([1, 1, 2, -1]));
    }

    #[test]
    fn names_are_escaped_in_markup_and_data() {
        let mut html = String::new();
        render(&mut html, &MapData { units: vec![unit("</script>")], resources: vec![] }, &["<b>Bob"]);
        assert!(!html.contains("<b>Bob"));
        assert_eq!(html.matches("</script>").count(), 1);
    }
}
