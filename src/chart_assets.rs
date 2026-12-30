//! Static CSS and JS for the chart page. Kept apart from the Rust assembly in
//! `chart.rs` so each file has one job.

pub const CHART_CSS: &str = r#"
.legend{list-style:none;display:grid;grid-template-columns:repeat(auto-fit,minmax(min(300px,100%),1fr));gap:12px;margin-top:0;margin-bottom:0;padding:0}
.legend li{background:var(--surface);border:1px solid var(--border);border-radius:10px;padding:14px 16px;min-width:0}
.who{display:flex;align-items:center;gap:8px}
.who .name{font-size:16px;font-weight:600;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.who .race{color:var(--text-2);flex:none}
.result{margin-left:auto;flex:none;display:flex;align-items:center;gap:6px;font-size:12px;font-weight:600;padding:2px 8px;border:1px solid var(--border);border-radius:99px}
.result::before{content:"";width:7px;height:7px;border-radius:50%;background:var(--muted)}
.result.win::before{background:var(--good)}
.result.loss::before{background:var(--bad)}
.stats{display:flex;flex-wrap:wrap;gap:8px 24px;margin:12px 0 0}
.stats div{display:flex;flex-direction:column-reverse}
.stats dt{color:var(--text-2);font-size:12px}
.stats dd{margin:0;font-size:18px;font-weight:600}
@media (min-width:760px){
.legend.compact{display:block;background:var(--surface);border:1px solid var(--border);border-radius:10px;padding:10px 16px 6px}
.compact li{display:grid;grid-template-columns:minmax(0,2fr) minmax(0,3fr);gap:24px;align-items:end;background:none;border:0;border-radius:0;padding:5px 0}
.compact li+li{border-top:1px solid var(--grid)}
.compact .who .name{font-size:14px}
.compact .result{padding:0;border:0;width:88px}
.compact .stats{display:grid;grid-template-columns:repeat(5,minmax(0,1fr));gap:0 12px;margin:0;text-align:right}
.compact .stats div{grid-column:var(--col);flex-direction:column}
.compact .stats dd{font-size:14px;font-variant-numeric:tabular-nums}
.compact li+li dt{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}
}
.swatch{width:12px;height:12px;border-radius:3px;display:inline-block;flex:none}
.swatch.key{height:3px;border-radius:2px}
.swatch.dash{height:0;border-top:2px dashed var(--text-2);border-radius:0;width:16px}
.swatch.shade{background:var(--series-8);opacity:.3}
.panels{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:12px;align-items:start;margin-top:12px}
#panel-apm,#panel-map,#panel-detail{grid-column:1/-1}
@media (max-width:820px){.panels{grid-template-columns:minmax(0,1fr)}}
.panel{min-width:0;background:var(--surface);border:1px solid var(--border);border-radius:10px;padding:14px 16px}
.panel h2{font-size:15px;font-weight:600;margin:0}
.panel .unit{color:var(--text-2);font-size:12px;margin:0}
.panel .head{display:flex;align-items:center;gap:2px 12px;flex-wrap:wrap;margin-bottom:8px}
.panel .titles{flex:1 1 180px;min-width:0}
.panel select{font:inherit;max-width:100%;padding:6px 8px;border:1px solid var(--axis);border-radius:6px;background:var(--page);color:var(--text)}
.plot{position:relative}
svg{width:100%;height:240px;display:block;user-select:none;cursor:crosshair}
.grid{stroke:var(--grid);stroke-width:1}
.axis{stroke:var(--axis);stroke-width:1}
.tick{fill:var(--text-2);font-size:12px;font-variant-numeric:tabular-nums}
.line{fill:none;stroke-width:2;stroke-linejoin:round;stroke-linecap:round}
.area{stroke:var(--surface);stroke-width:1;stroke-linejoin:round}
.epm{fill:none;stroke:var(--text);stroke-width:2;stroke-dasharray:5 4}
.band{fill:var(--series-8);opacity:.16}
.label{fill:var(--text);font-size:12px}
.xhair{stroke:var(--muted);pointer-events:none}
.brush{fill:var(--series-1);opacity:.16;pointer-events:none}
.tooltip{position:absolute;top:8px;z-index:1;pointer-events:none;background:var(--surface);color:var(--text);border:1px solid var(--axis);border-radius:8px;padding:8px 10px;font-size:12px;font-variant-numeric:tabular-nums;box-shadow:0 4px 14px rgba(0,0,0,.18);white-space:nowrap}
.tooltip .t{color:var(--text-2);margin-bottom:2px}
.tooltip .row{display:flex;align-items:center;gap:6px}
.tooltip .v{margin-left:auto;padding-left:12px;font-weight:600}
.klegend{display:flex;flex-wrap:wrap;gap:4px 14px;margin:0;padding:0;list-style:none;font-size:12px;color:var(--text-2)}
.klegend li{display:flex;align-items:center;gap:6px;min-width:0}
#panel-detail .klegend{margin-top:8px}
.empty{color:var(--text-2);margin:0;text-align:center;padding:48px 0}
#zoom{position:fixed;z-index:2;right:24px;bottom:20px;margin:0;font:inherit;font-weight:600;font-variant-numeric:tabular-nums;padding:9px 16px;border:0;border-radius:99px;background:var(--text);color:var(--page);cursor:pointer;box-shadow:0 4px 14px rgba(0,0,0,.25)}
#zoom[hidden]{display:none}
.table{margin:8px 0 0;color:var(--text-2)}
.table summary{cursor:pointer;font-size:12px;width:max-content}
.table summary:hover{color:var(--text)}
.table .scroll{max-height:280px;overflow:auto;margin-top:8px}
table{border-collapse:collapse;font-variant-numeric:tabular-nums;font-size:12px}
th,td{text-align:right;padding:3px 12px;border-bottom:1px solid var(--grid)}
th{position:sticky;top:0;background:var(--surface);color:var(--text);font-weight:600}
th:first-child,td:first-child{text-align:left;padding-left:0}
@media (pointer:coarse){.hint{display:none}}
@media print{#zoom{display:none}.panel,.legend li{break-inside:avoid}}
"#;

pub const JS: &str = r#"
(() => {
  const dataEl = document.getElementById('data');
  if (!dataEl) return;
  const data = JSON.parse(dataEl.textContent);
  const NS = 'http://www.w3.org/2000/svg';
  // Each svg is drawn at its real pixel width (see `measure`), so text and
  // strokes keep their size whether a panel fills the page or half of it.
  const H = 240, M = {top: 10, right: 14, bottom: 28, left: 48}, LABEL_W = 110;
  const ph = H - M.top - M.bottom;
  const colour = i => 'var(--series-' + (i % 8 + 1) + ')';
  // Zero-based like `colour`, matching the legend `render_detail` writes.
  const KIND_COLOURS = [0, 1, 2, 3, 4].map(colour);
  let view = {x0: 0, x1: data.duration};
  const sel = document.getElementById('detail-player');
  // `detailPlayer` is a player index (matches `Detail.player`), not an
  // index into `data.details` — the two can differ, so every lookup goes
  // through `currentDetail()` rather than `data.details[detailPlayer]`.
  let detailPlayer = sel ? +sel.value : (data.details[0] ? data.details[0].player : 0);
  const currentDetail = () => data.details.find(x => x.player === detailPlayer);
  const escapeHtml = s => s.replace(/[&<>"']/g, c => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'}[c]));
  const fmtTime = s => { s = Math.round(s); return Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0'); };
  const niceStep = (range, target) => {
    const raw = Math.max(range, 1e-9) / target, pow = Math.pow(10, Math.floor(Math.log10(raw)));
    for (const m of [1, 2, 5, 10]) if (m * pow >= raw) return m * pow;
    return 10 * pow;
  };
  const timeStep = (range, max) => { for (const s of [5, 10, 15, 30, 60, 120, 300, 600, 900]) if (range / s <= max) return s; return 1800; };
  const fmtNum = v => Math.round(v).toLocaleString('en-US');
  const fmtTick = v => v >= 10000 ? +(v / 1000).toFixed(1) + 'K' : fmtNum(v);
  const clip = s => s.length > 14 ? s.slice(0, 13) + '…' : s;
  const nearest = (pts, t) => {
    let best = null, bd = Infinity;
    for (const p of pts) { const d = Math.abs(p[0] - t); if (d < bd) { bd = d; best = p; } }
    return best;
  };

  // One drawable per <svg>: panels are line charts, the detail is stacked.
  const drawables = [];
  for (const p of data.panels) {
    const svg = document.getElementById('svg-' + p.id);
    if (svg) drawables.push({svg, tip: document.getElementById('tip-' + p.id), panel: p, kind: 'lines'});
  }
  const detailSvg = document.getElementById('svg-detail');
  if (detailSvg && data.details.length) drawables.push({svg: detailSvg, tip: document.getElementById('tip-detail'), kind: 'detail'});
  // Registered once per drawable here, not inside `draw`: `draw` clears the
  // svg's innerHTML on every redraw, which does not remove a listener bound
  // to the svg element itself, so binding it inside `draw` would stack a
  // new handler on every zoom/reset.
  for (const d of drawables) {
    d.svg.addEventListener('dblclick', resetZoom);
  }

  const zoomBtn = document.getElementById('zoom');
  function setView(x0, x1) {
    view = {x0, x1};
    const zoomed = x0 > 0 || x1 < data.duration;
    zoomBtn.hidden = !zoomed;
    if (zoomed) zoomBtn.textContent = fmtTime(x0) + '–' + fmtTime(x1) + ' · Reset zoom';
    hideHover();
    drawAll();
  }
  function resetZoom() { setView(0, data.duration); }
  zoomBtn.addEventListener('click', resetZoom);

  // Names sit at the line ends only on a wide plot with few players; every
  // panel also carries a legend, so narrower ones lose nothing.
  function measure(d) {
    d.W = Math.max(240, Math.round(d.svg.clientWidth) || 960);
    d.labels = d.kind === 'lines' && data.players.length <= 4 && d.W >= 700;
    d.pw = d.W - M.left - (d.labels ? LABEL_W : M.right);
    d.svg.setAttribute('viewBox', '0 0 ' + d.W + ' ' + H);
  }

  function el(svg, tag, attrs, text) {
    const e = document.createElementNS(NS, tag);
    for (const k in attrs) e.setAttribute(k, attrs[k]);
    if (text !== undefined) e.textContent = text;
    svg.appendChild(e);
    return e;
  }

  function frame(d, ymax) {
    const {svg, pw} = d, {x0, x1} = view;
    const ystep = niceStep(ymax, 4), ytop = Math.max(ystep, Math.ceil(ymax / ystep) * ystep);
    const sx = t => M.left + (t - x0) / (x1 - x0) * pw;
    const sy = v => M.top + ph - v / ytop * ph;
    for (let v = 0; v <= ytop + 1e-9; v += ystep) {
      el(svg, 'line', {x1: M.left, x2: M.left + pw, y1: sy(v), y2: sy(v), class: 'grid'});
      el(svg, 'text', {x: M.left - 8, y: sy(v) + 4, class: 'tick', 'text-anchor': 'end'}, fmtTick(v));
    }
    const ts = timeStep(x1 - x0, Math.max(3, Math.min(8, Math.floor(pw / 60))));
    for (let t = Math.ceil(x0 / ts) * ts; t <= x1 + 1e-9; t += ts) {
      el(svg, 'line', {x1: sx(t), x2: sx(t), y1: M.top + ph, y2: M.top + ph + 5, class: 'axis'});
      el(svg, 'text', {x: sx(t), y: M.top + ph + 18, class: 'tick', 'text-anchor': 'middle'}, fmtTime(t));
    }
    el(svg, 'line', {x1: M.left, x2: M.left + pw, y1: M.top + ph, y2: M.top + ph, class: 'axis'});
    d.sx = sx; d.sy = sy;
  }

  function pathOf(pts, sx, sy) {
    return pts.map((p, j) => (j ? 'L' : 'M') + sx(p[0]).toFixed(1) + ' ' + sy(p[1]).toFixed(1)).join(' ');
  }

  function drawLines(d) {
    const {svg, panel} = d, {x0, x1} = view;
    const visible = panel.series.map(s => s.points.filter(p => p[0] >= x0 && p[0] <= x1));
    const ymax = visible.flat().reduce((m, p) => Math.max(m, p[1]), 1);
    frame(d, ymax);
    const labelYs = [];
    panel.series.forEach((s, i) => {
      const pts = visible[i];
      if (!pts.length) return;
      el(svg, 'path', {d: pathOf(pts, d.sx, d.sy), class: 'line', style: 'stroke:' + colour(s.player)});
      if (d.labels) {
        const last = pts[pts.length - 1];
        let y = d.sy(last[1]) + 4;
        while (labelYs.some(o => Math.abs(o - y) < 14)) y += 14;
        labelYs.push(y);
        el(svg, 'text', {x: d.sx(last[0]) + 8, y, class: 'label'}, clip(s.label));
      }
    });
  }

  function drawDetail(d) {
    const {x0, x1} = view;
    const det = currentDetail();
    if (!det) {
      frame(d, 1);
      return;
    }
    const {svg} = d;
    const n = det.breakdown.length ? det.breakdown[0].points.length : 0;
    // cumulative stacks share the breakdown's sample times
    const cum = det.breakdown.map(() => []);
    for (let i = 0; i < n; i++) {
      let acc = 0;
      det.breakdown.forEach((s, k) => { acc += s.points[i][1]; cum[k].push([s.points[i][0], acc]); });
    }
    const top = cum.length ? cum[cum.length - 1] : [];
    const inView = p => p[0] >= x0 && p[0] <= x1;
    const ymax = top.filter(inView).concat(det.epm.filter(inView)).reduce((m, p) => Math.max(m, p[1]), 1);
    frame(d, ymax);
    for (const [from, to] of det.blocks) {
      const a = Math.max(from, x0), b = Math.min(to, x1);
      if (b <= a) continue;
      el(svg, 'rect', {x: d.sx(a), y: M.top, width: d.sx(b) - d.sx(a), height: ph, class: 'band'});
    }
    for (let k = cum.length - 1; k >= 0; k--) {
      const upper = cum[k].filter(inView);
      if (!upper.length) continue;
      const lower = k ? cum[k - 1].filter(inView) : upper.map(p => [p[0], 0]);
      const dpath = pathOf(upper, d.sx, d.sy) + ' ' + lower.slice().reverse().map(p => 'L' + d.sx(p[0]).toFixed(1) + ' ' + d.sy(p[1]).toFixed(1)).join(' ') + ' Z';
      el(svg, 'path', {d: dpath, class: 'area', style: 'fill:' + KIND_COLOURS[k]});
    }
    const epm = det.epm.filter(inView);
    if (epm.length) el(svg, 'path', {d: pathOf(epm, d.sx, d.sy), class: 'epm'});
  }

  function draw(d) {
    d.svg.innerHTML = '';
    measure(d);
    if (d.kind === 'lines') drawLines(d); else drawDetail(d);
    el(d.svg, 'line', {class: 'now', y1: M.top, y2: M.top + ph, visibility: 'hidden'});
    placeNow(d);
    el(d.svg, 'line', {class: 'xhair', y1: M.top, y2: M.top + ph, x1: 0, x2: 0, visibility: 'hidden'});
    el(d.svg, 'rect', {class: 'brush', y: M.top, height: ph, x: 0, width: 0});
    const hit = el(d.svg, 'rect', {x: M.left, y: M.top, width: d.pw, height: ph, fill: 'transparent'});
    hit.addEventListener('mousemove', e => onMove(d, e));
    hit.addEventListener('mouseleave', hideHover);
    hit.addEventListener('mousedown', e => onDown(d, e));
  }
  // Marks the map's current time on every chart, once the map has moved.
  let now = null;
  function placeNow(d) {
    const line = d.svg.querySelector('.now');
    const shown = now !== null && now >= view.x0 && now <= view.x1;
    line.setAttribute('visibility', shown ? 'visible' : 'hidden');
    if (shown) { line.setAttribute('x1', d.sx(now)); line.setAttribute('x2', d.sx(now)); }
  }
  document.addEventListener('arbiter:time', e => { now = e.detail; drawables.forEach(placeNow); });
  function drawAll() { drawables.forEach(draw); }

  const toSvgX = (svg, e) => {
    const pt = svg.createSVGPoint();
    pt.x = e.clientX; pt.y = e.clientY;
    return pt.matrixTransform(svg.getScreenCTM().inverse()).x;
  };
  const xToTime = (d, x) => view.x0 + (x - M.left) / d.pw * (view.x1 - view.x0);

  function onMove(d, e) {
    const rawT = xToTime(d, toSvgX(d.svg, e));
    // Snap to the nearest sample of the panel's first series (the first
    // breakdown series for the detail panel) so the crosshair, the tooltip
    // header time, and every row's nearest-sample lookup all agree on the
    // same instant, instead of drifting with the raw mouse position.
    const refPoints = d.kind === 'lines' ? (d.panel.series[0] ? d.panel.series[0].points : []) : (currentDetail() && currentDetail().breakdown[0] ? currentDetail().breakdown[0].points : []);
    const snapped = nearest(refPoints, rawT);
    const t = snapped ? snapped[0] : rawT;
    const x = d.sx(t);
    for (const o of drawables) {
      const xh = o.svg.querySelector('.xhair');
      const ox = o.sx(t);
      xh.setAttribute('x1', ox); xh.setAttribute('x2', ox); xh.setAttribute('visibility', 'visible');
      if (o !== d) o.tip.hidden = true;
    }
    let rows = '<div class="t">' + fmtTime(t) + '</div>';
    if (d.kind === 'lines') {
      d.panel.series.forEach((s, i) => {
        const p = nearest(s.points, t);
        rows += '<div class="row"><span class="swatch" style="background:' + colour(s.player) + '"></span><span>' + escapeHtml(s.label) + '</span><span class="v">' + (p ? fmtNum(p[1]) : '-') + '</span></div>';
      });
    } else {
      const det = currentDetail();
      if (!det) return;
      det.breakdown.forEach((s, k) => {
        const p = nearest(s.points, t);
        rows += '<div class="row"><span class="swatch" style="background:' + KIND_COLOURS[k] + '"></span><span>' + escapeHtml(s.label) + '</span><span class="v">' + (p ? fmtNum(p[1]) : '-') + '</span></div>';
      });
      const p = nearest(det.epm, t);
      rows += '<div class="row"><span class="swatch dash"></span><span>EPM</span><span class="v">' + (p ? fmtNum(p[1]) : '-') + '</span></div>';
    }
    d.tip.innerHTML = rows;
    d.tip.hidden = false;
    const rect = d.svg.getBoundingClientRect(), px = x / d.W * rect.width;
    d.tip.style.left = (px + 12 + d.tip.offsetWidth > rect.width ? px - 12 - d.tip.offsetWidth : px + 12) + 'px';
  }
  function hideHover() {
    for (const o of drawables) {
      o.tip.hidden = true;
      const xh = o.svg.querySelector('.xhair');
      if (xh) xh.setAttribute('visibility', 'hidden');
    }
  }
  function onDown(d, e) {
    if (e.button !== 0) return;
    e.preventDefault();
    const clamp = x => Math.min(Math.max(x, M.left), M.left + d.pw);
    const startX = clamp(toSvgX(d.svg, e));
    const brush = d.svg.querySelector('.brush');
    const move = ev => {
      const x = clamp(toSvgX(d.svg, ev));
      brush.setAttribute('x', Math.min(startX, x)); brush.setAttribute('width', Math.abs(x - startX));
    };
    const up = ev => {
      window.removeEventListener('mousemove', move); window.removeEventListener('mouseup', up);
      const x = clamp(toSvgX(d.svg, ev));
      brush.setAttribute('width', 0);
      if (Math.abs(x - startX) < 6) {
        document.dispatchEvent(new CustomEvent('arbiter:seek', {detail: xToTime(d, x)}));
        return;
      }
      const a = xToTime(d, Math.min(startX, x)), b = xToTime(d, Math.max(startX, x));
      if (b - a < 10) return;
      setView(a, b);
    };
    window.addEventListener('mousemove', move);
    window.addEventListener('mouseup', up);
  }

  if (sel) sel.addEventListener('change', () => { detailPlayer = +sel.value; const d = drawables.find(o => o.kind === 'detail'); if (d) draw(d); });
  drawAll();
  const resized = new ResizeObserver(() => {
    for (const d of drawables) if (Math.max(240, Math.round(d.svg.clientWidth)) !== d.W) { d.tip.hidden = true; draw(d); }
  });
  for (const d of drawables) resized.observe(d.svg);
})();
"#;
