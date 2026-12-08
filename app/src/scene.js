// Kotobu Beta 18: the vector landscapes (Tokyo and Seoul) and the illustrated lesson map, drawn as SVG text.
// Colours come from CSS variables (--l-* for the landscape, --m-* for the map), so Ink and Paper only swap tokens.
// Every landscape copy gets its own ids (__U__), so gradients never leak between copies on one page.
let MAPART = {};
export function set_art(json) { try { MAPART = JSON.parse(json); } catch (e) { MAPART = {}; } }
const rng = (seed) => () => { seed = (seed * 1664525 + 1013904223) % 4294967296; return seed / 4294967296; };
const SCENE = {};
function skyline(r, x0, x1, base, hMin, hMax, wMin, wMax, fill, winP, winOp) {
  let s = '', w = '', x = x0;
  while (x < x1) {
    const bw = wMin + r() * (wMax - wMin), bh = hMin + r() * (hMax - hMin), top = base - bh;
    const kind = r();
    if (kind < .12) s += `<path d="M${x} ${base}V${top + 10}L${x + bw / 2} ${top}L${x + bw} ${top + 10}V${base}z"/>`;
    else if (kind < .22) s += `<path d="M${x} ${base}V${top}h${bw * .7}l${bw * .3} ${bw * .3}V${base}z"/>`;
    else s += `<rect x="${x.toFixed(1)}" y="${top.toFixed(1)}" width="${bw.toFixed(1)}" height="${bh.toFixed(1)}"/>`;
    if (r() < .25) s += `<rect x="${(x + bw * .4).toFixed(1)}" y="${(top - 10).toFixed(1)}" width="1.6" height="10"/>`;
    for (let wy = top + 7; wy < base - 6; wy += 7) for (let wx = x + 4; wx < x + bw - 5; wx += 6) if (r() < winP) w += `<rect x="${wx.toFixed(1)}" y="${wy.toFixed(1)}" width="2.6" height="3.2"/>`;
    x += bw + 1 + r() * 5;
  }
  return `<g fill="${fill}">${s}</g><g class="lwin" fill="var(--l-win)" opacity="${winOp}">${w}</g>`;
}
function roofsJa(r, y, n) {
  let s = '', x = -30;
  while (x < 1640) {
    const w = 120 + r() * 90, h = 26 + r() * 10, wy = y + h - 2, wh = 600 - wy;
    s += `<g><rect x="${x + 8}" y="${wy}" width="${w - 16}" height="${wh}" fill="var(--l-wall)"/>`;
    for (let k = 0; k < Math.floor((w - 40) / 22); k++) s += `<rect x="${x + 20 + k * 22}" y="${wy + 10}" width="16" height="22" fill="var(--l-shoji)" opacity="${r() < .7 ? 'var(--l-shojiOp)' : .15}"/><path d="M${x + 28 + k * 22} ${wy + 10}v22M${x + 20 + k * 22} ${wy + 21}h16" stroke="var(--l-wall)" stroke-width="1.2"/>`;
    s += `<path d="M${x - 6} ${y + h}Q${x + w / 2} ${y + h - 6} ${x + w + 6} ${y + h}L${x + w - 14} ${y + 4}H${x + 14}z" fill="var(--l-roof)"/><path d="M${x + 14} ${y + 4}H${x + w - 14}" stroke="var(--l-roofHi)" stroke-width="3" stroke-linecap="round"/>`;
    for (let k = 1; k < 9; k++) s += `<path d="M${x + k * w / 9} ${y + 6}L${x - 6 + k * (w + 12) / 9} ${y + h - 2}" stroke="var(--l-roofHi)" stroke-width=".8" opacity=".5"/>`;
    if (r() < .45) s += `<g><path d="M${x + w * .5} ${wy}v8" stroke="var(--l-roofHi)"/><ellipse cx="${x + w * .5}" cy="${wy + 16}" rx="6" ry="8" fill="var(--l-lantern)"/><ellipse class="glow" cx="${x + w * .5}" cy="${wy + 16}" rx="22" ry="22" fill="url(#lg-ja__U__)" opacity="calc(var(--l-glow) * 4)"/></g>`;
    s += '</g>';
    x += w + 6 + r() * 10;
  }
  return s;
}
function roofsKo(r, y) {
  let s = '', x = -30;
  while (x < 1640) {
    const w = 130 + r() * 80, h = 24 + r() * 8, wy = y + h - 4, wh = 600 - wy;
    s += `<rect x="${x + 14}" y="${wy}" width="${w - 28}" height="${wh}" fill="var(--l-wall)"/>`;
    for (let k = 0; k < Math.floor((w - 50) / 26); k++) s += `<rect x="${x + 26 + k * 26}" y="${wy + 10}" width="18" height="24" fill="var(--l-shoji)" opacity="${r() < .7 ? 'var(--l-shojiOp)' : .15}"/><path d="M${x + 26 + k * 26} ${wy + 18}h18M${x + 26 + k * 26} ${wy + 26}h18M${x + 35 + k * 26} ${wy + 10}v24" stroke="var(--l-wall)" stroke-width="1"/>`;
    s += `<rect x="${x + 14}" y="${wy}" width="${w - 28}" height="4" fill="var(--l-beam)"/>`;
    s += `<path d="M${x - 10} ${y + 2}Q${x + 8} ${y + h} ${x + 30} ${y + h}H${x + w - 30}Q${x + w - 8} ${y + h} ${x + w + 10} ${y + 2}Q${x + w - 20} ${y + 12} ${x + w - 30} ${y + 2}H${x + 30}Q${x + 20} ${y + 12} ${x - 10} ${y + 2}z" fill="var(--l-roof)"/>`;
    s += `<path d="M${x + 30} ${y + 1}H${x + w - 30}" stroke="var(--l-roofHi)" stroke-width="3.5" stroke-linecap="round"/>`;
    for (let k = 1; k < 10; k++) s += `<path d="M${x + 20 + k * (w - 40) / 10} ${y + 4}v${h - 6}" stroke="var(--l-roofHi)" stroke-width=".8" opacity=".45"/>`;
    if (r() < .4) s += `<g><ellipse cx="${x + w * .5}" cy="${wy + 16}" rx="7" ry="9" fill="var(--l-lantern)"/><ellipse class="glow" cx="${x + w * .5}" cy="${wy + 16}" rx="22" ry="22" fill="url(#lg-ko__U__)" opacity="calc(var(--l-glow) * 4)"/></g>`;
    x += w + 8 + r() * 10;
  }
  return s;
}
function viaduct(y) {
  let s = `<rect x="0" y="${y}" width="1600" height="11" fill="var(--l-via)"/><rect x="0" y="${y}" width="1600" height="2" fill="var(--l-viaTop)"/><path d="M0 ${y - 7}H1600" stroke="var(--l-viaTop)" stroke-width="1"/>`;
  for (let x = 0; x < 1600; x += 9) s += `<path d="M${x} ${y - 7}v7" stroke="var(--l-viaTop)" stroke-width=".8"/>`;
  for (let x = 20; x < 1600; x += 96) s += `<path d="M${x} ${y + 11}V${y + 70}h14V${y + 30}Q${x + 48} ${y + 14} ${x + 82} ${y + 30}V${y + 70}h14V${y + 11}z" fill="var(--l-via)"/>`;
  return s;
}
function train(y) {
  let cars = '';
  for (let c = 0; c < 5; c++) {
    const x = c * 112;
    cars += `<rect x="${x}" y="${y}" width="108" height="20" rx="${c === 4 ? 10 : 3}" fill="var(--l-train)"/>`;
    for (let k = 0; k < 9; k++) cars += `<rect x="${x + 8 + k * 11}" y="${y + 4}" width="7" height="6" rx="1" fill="var(--l-trainWin)"/>`;
    cars += `<rect x="${x}" y="${y + 13}" width="108" height="2.5" fill="var(--seal)"/>`;
  }
  cars += `<path d="M560 ${y}h10q16 0 22 20h-32z" fill="var(--l-train)"/><circle cx="586" cy="${y + 15}" r="1.8" fill="var(--l-trainWin)"/>`;
  return `<g class="ltrain">${cars}</g>`;
}
function stars(r) {
  let s = '';
  for (let i = 0; i < 90; i++) s += `<circle cx="${(r() * 1600).toFixed(0)}" cy="${(r() * 300).toFixed(0)}" r="${(.5 + r() * 1.1).toFixed(2)}"${i % 7 === 0 ? ' class="tw"' : ''}/>`;
  return `<g fill="var(--l-star)" opacity="var(--l-starOp)">${s}</g>`;
}
function tokyoTower(x, base) {
  // 333 m lattice tower: concave legs, arch between them, two decks, banded orange and white, antenna
  const H = 300, top = base - H, sil = `M${x - 60} ${base}Q${x - 24} ${base - 100} ${x - 9} ${base - 226}H${x + 9}Q${x + 24} ${base - 100} ${x + 60} ${base}H${x + 36}Q${x} ${base - 74} ${x - 36} ${base}Z`;
  let bands = '';
  const n = 11;
  for (let k = 0; k < n; k++) bands += `<rect x="${x - 62}" y="${base - (k + 1) * 226 / n}" width="124" height="${226 / n + .5}" fill="${k % 2 ? 'var(--l-towerB)' : 'var(--l-tower)'}"/>`;
  let lat = '';
  for (let y = base; y > base - 230; y -= 11) lat += `<path d="M${x - 62} ${y}L${x + 62} ${y - 22}M${x + 62} ${y}L${x - 62} ${y - 22}"/>`;
  let ant = '';
  for (let k = 0; k < 8; k++) { const y0 = base - 232 - k * 8.5, w = 5.5 - k * .5; ant += `<rect x="${x - w / 2}" y="${y0 - 8.5}" width="${w}" height="8.6" fill="${k % 2 ? 'var(--l-towerB)' : 'var(--l-tower)'}"/>`; }
  return `<g><ellipse cx="${x}" cy="${base - 140}" rx="95" ry="200" fill="url(#glow-ja__U__)" opacity="calc(var(--l-towerGlow) * 6)"/>
    <clipPath id="tt__U__"><path d="${sil}" clip-rule="evenodd"/></clipPath>
    <g clip-path="url(#tt__U__)">${bands}<g stroke="var(--l-lattice)" stroke-width=".9" opacity=".55">${lat}</g></g>
    <path d="${sil}" fill="none" stroke="var(--l-tower)" stroke-width=".8" opacity=".6"/>
    <rect x="${x - 21}" y="${base - 146}" width="42" height="15" fill="var(--l-towerB)"/><rect x="${x - 21}" y="${base - 141}" width="42" height="5" fill="var(--l-deckWin)"/>
    <rect x="${x - 12}" y="${base - 232}" width="24" height="10" fill="var(--l-towerB)"/><rect x="${x - 12}" y="${base - 229}" width="24" height="3.5" fill="var(--l-deckWin)"/>
    ${ant}<path d="M${x - .8} ${base - 300}h1.6v-10h-1.6z" fill="var(--l-tower)"/><circle cx="${x}" cy="${base - 311}" r="2" fill="var(--l-lantern)"/></g>`;
}
function pagoda(x, base) {
  let s = `<rect x="${x - 2}" y="${base - 190}" width="4" height="40" fill="var(--l-roof)"/>`;
  for (let k = 0; k < 5; k++) {
    const y = base - 28 - k * 30, w = 62 - k * 7;
    s += `<rect x="${x - w / 2 + 8}" y="${y}" width="${w - 16}" height="28" fill="var(--l-pagoda)"/><path d="M${x - w / 2 - 8} ${y + 2}Q${x} ${y - 6} ${x + w / 2 + 8} ${y + 2}L${x + w / 2 - 4} ${y - 8}H${x - w / 2 + 4}z" fill="var(--l-roof)"/>`;
  }
  return s;
}
function namsan(x, base) {
  // Namsan with N Seoul Tower: slim concrete shaft, stacked observation drum, red and white mast
  const t = base - 128;
  let mast = '';
  for (let k = 0; k < 8; k++) mast += `<rect x="${x - 2 + k * .15}" y="${t - 112 - k * 8}" width="${4 - k * .3}" height="8.2" fill="${k % 2 ? 'var(--l-tower2)' : 'var(--l-mast)'}"/>`;
  return `<path d="M${x - 280} ${base}Q${x - 150} ${base - 112} ${x - 30} ${t - 2}Q${x} ${t - 6} ${x + 30} ${t - 2}Q${x + 150} ${base - 112} ${x + 300} ${base}z" fill="var(--l-hill)"/>
    <path d="M${x - 280} ${base}Q${x - 150} ${base - 112} ${x - 30} ${t - 2}Q${x - 90} ${base - 60} ${x - 120} ${base}z" fill="var(--l-hillSh)"/>
    <ellipse cx="${x}" cy="${t - 92}" rx="55" ry="70" fill="url(#wg-ko__U__)" opacity="calc(var(--l-towerGlow) * 6)"/>
    <rect x="${x - 18}" y="${t - 9}" width="36" height="10" fill="var(--l-tower2)"/><rect x="${x - 18}" y="${t - 6}" width="36" height="2.5" fill="var(--l-deckWin)"/>
    <path d="M${x - 5} ${t - 8}L${x - 3.5} ${t - 82}H${x + 3.5}L${x + 5} ${t - 8}z" fill="var(--l-tower2)"/>
    <path d="M${x - 15} ${t - 82}h30l-3 -5h-24z" fill="var(--l-tower2)"/>
    <rect x="${x - 12}" y="${t - 100}" width="24" height="14" rx="2" fill="var(--l-tower2)"/>
    <rect x="${x - 12}" y="${t - 96}" width="24" height="3" fill="var(--l-deckWin)"/><rect x="${x - 12}" y="${t - 91}" width="24" height="2.5" fill="var(--l-deckWin)" opacity=".7"/>
    <path d="M${x - 9} ${t - 100}l2 -5h14l2 5z" fill="var(--l-tower2)"/><rect x="${x - 4}" y="${t - 112}" width="8" height="7" fill="var(--l-tower2)"/>
    ${mast}<circle cx="${x}" cy="${t - 178}" r="1.8" fill="var(--l-lantern)"/>`;
}
function lotte(x, base) {
  const sil = `M${x - 24} ${base}C${x - 21} ${base - 190} ${x - 9} ${base - 300} ${x - 3.5} ${base - 340}L${x - 1} ${base - 328}H${x + 1}L${x + 3.5} ${base - 340}C${x + 9} ${base - 300} ${x + 21} ${base - 190} ${x + 24} ${base}z`;
  let w = '';
  for (let i = 0; i < 32; i++) { const y = base - 12 - i * 10, hw = 23 * Math.pow(1 - i / 34, .8); w += `<rect x="${x - hw + 2}" y="${y}" width="${2 * hw - 4}" height="1.4" fill="var(--l-win)" opacity="calc(var(--l-winOp) * .3)"/>`; }
  return `<path d="${sil}" fill="var(--l-lotte)"/><path d="M${x} ${base}V${base - 326}" stroke="var(--l-lotteHi)" stroke-width="1.2"/>${w}`;
}
function scene(city) {
  if (SCENE[city]) return SCENE[city];
  const r = rng(city === 'ja' ? 7 : 11), MX = city === 'ja' ? 1290 : 1470;
  let s = `<defs><linearGradient id="sky-${city}__U__" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--l-sky1)"/><stop offset=".62" stop-color="var(--l-sky2)"/><stop offset="1" stop-color="var(--l-sky3)"/></linearGradient><radialGradient id="glow-${city}__U__"><stop offset="0" stop-color="var(--l-tower)" stop-opacity=".55"/><stop offset="1" stop-color="var(--l-tower)" stop-opacity="0"/></radialGradient><radialGradient id="lg-${city}__U__"><stop offset="0" stop-color="var(--l-lantern)" stop-opacity=".7"/><stop offset="1" stop-color="var(--l-lantern)" stop-opacity="0"/></radialGradient><radialGradient id="wg-${city}__U__"><stop offset="0" stop-color="var(--l-win)" stop-opacity=".6"/><stop offset="1" stop-color="var(--l-win)" stop-opacity="0"/></radialGradient><linearGradient id="haze-${city}__U__" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--l-haze)" stop-opacity="0"/><stop offset="1" stop-color="var(--l-haze)"/></linearGradient></defs>`;
  s += `<rect width="1600" height="600" fill="url(#sky-${city}__U__)"/>` + stars(r);
  s += `<g opacity="var(--l-moonOp)"><circle cx="${MX}" cy="96" r="60" fill="url(#wg-${city}__U__)" opacity=".35"/><circle cx="${MX}" cy="96" r="22" fill="var(--l-moon)"/></g><circle cx="${MX}" cy="120" r="34" fill="var(--l-sun)" opacity="var(--l-sunOp)"/>`;
  if (city === 'ja') {
    s += `<path d="M0 430Q240 410 420 440L1600 420V600H0z" fill="var(--l-mtn2)"/>`;
    s += `<path d="M90 470Q400 450 522 154L534 150L546 153L556 148L566 152L578 148L598 154Q720 450 1030 470z" fill="var(--l-mtn)"/>`;
    s += `<path d="M560 150L578 148L598 154Q720 450 1030 470H700Q640 330 560 150z" fill="var(--l-mtnSh)"/>`;
    const sn = 'M522 154L534 150L546 153L556 148L566 152L578 148L598 154Q620 200 639 236L630 262L624 240L616 276L609 244L601 284L593 246L585 290L577 248L569 286L561 250L553 292L545 248L537 280L529 246L521 274L513 244L505 266L497 240L481 236Q502 200 522 154z';
    s += `<path d="${sn}" fill="var(--l-snow)"/><clipPath id="fs__U__"><rect x="560" y="140" width="100" height="160"/></clipPath><path d="${sn}" fill="var(--l-snowSh)" clip-path="url(#fs__U__)"/>`;
    s += `<rect y="360" width="1600" height="120" fill="url(#haze-${city}__U__)"/>`;
    s += skyline(r, 0, 1600, 470, 40, 150, 26, 64, 'var(--l-far)', .1, 'calc(var(--l-winOp) * .55)');
    s += pagoda(690, 482) + tokyoTower(1060, 480);
  } else {
    s += `<path d="M0 430L120 330L180 360L260 250L310 290L370 220L420 270L470 240L560 320L640 300L760 390L900 380L1600 420V600H0z" fill="var(--l-mtn)"/>`;
    s += `<path d="M260 250L310 290L300 286L282 300L270 280zM370 220L420 270L400 262L388 276L376 258L360 264z" fill="var(--l-snow)" opacity=".55"/>`;
    s += namsan(1010, 470);
    s += `<rect y="360" width="1600" height="120" fill="url(#haze-${city}__U__)"/>`;
    s += skyline(r, 0, 1600, 470, 40, 140, 26, 60, 'var(--l-far)', .1, 'calc(var(--l-winOp) * .55)');
    s += lotte(1290, 482);
  }
  s += skyline(r, -10, 1610, 486, 20, 90, 30, 74, 'var(--l-mid)', .16, 'var(--l-winOp)');
  s += viaduct(486) + train(466);
  s += city === 'ja' ? roofsJa(r, 516) : roofsKo(r, 516);
  SCENE[city] = `<svg class="lsvg" viewBox="0 0 1600 600" preserveAspectRatio="xMidYMax slice" aria-hidden="true">${s}</svg>`;
  return SCENE[city];
}


let UID = 0;
export function landscape(city) {
  return scene(city === 'ko' ? 'ko' : 'ja').replace(/__U__/g, '_' + (++UID));
}

/* the lesson map: drawn to the width it is shown at. n stops; with `test` the last stop is the unit test. */
export function node_y(i, n, test) { return test && i === n - 1 ? 80 + 135 * (n - 2) + 155 : 80 + 135 * i; }
export function node_x(i, n, test, W) { return test && i === n - 1 ? W / 2 : i % 2 ? Math.round(W * .3) : Math.round(W * .7); }
export function map_height(n, test) { return node_y(n - 1, n, test) + 170; }
function nodes(W, n, test) { const o = []; for (let i = 0; i < n; i++) o.push([node_x(i, n, test, W), node_y(i, n, test)]); return o; }
function spline(P) { const out = []; for (let i = 0; i < P.length - 1; i++) { const p0 = P[i - 1] || P[i], p1 = P[i], p2 = P[i + 1], p3 = P[i + 2] || P[i + 1], k = 1 / 6; out.push([p1, [p1[0] + (p2[0] - p0[0]) * k, p1[1] + (p2[1] - p0[1]) * k], [p2[0] - (p3[0] - p1[0]) * k, p2[1] - (p3[1] - p1[1]) * k], p2]); } return out; }
const bz = (p, t) => { const u = 1 - t; return [0, 1].map((j) => u * u * u * p[0][j] + 3 * u * u * t * p[1][j] + 3 * u * t * t * p[2][j] + t * t * t * p[3][j]); };
const bzd = (p, t) => { const u = 1 - t; return [0, 1].map((j) => 3 * u * u * (p[1][j] - p[0][j]) + 6 * u * t * (p[2][j] - p[1][j]) + 3 * t * t * (p[3][j] - p[2][j])); };
const dP = (p) => `M${p[0][0].toFixed(1)} ${p[0][1].toFixed(1)}C${p[1][0].toFixed(1)} ${p[1][1].toFixed(1)} ${p[2][0].toFixed(1)} ${p[2][1].toFixed(1)} ${p[3][0].toFixed(1)} ${p[3][1].toFixed(1)}`;
function piece(lang, name, x, y, sc, dim) {
  const p = (MAPART[lang] || []).find((q) => q[0] === name); if (!p) return '';
  return `<g transform="translate(${x.toFixed(1)} ${y.toFixed(1)}) scale(${sc})"${dim ? ' class="dim"' : ''}>${p[3]}</g>`;
}
export function map_svg(lang, W, n, test, done, seed) {
  const N = nodes(W, n, test), H = map_height(n, test), pc = W > 500, id = `${lang}${W}${n}${seed}`;
  const Y = (i) => N[Math.min(i, n - 1)][1];
  const mid = (i) => (Y(i) + Y(i + 1)) / 2;
  let s = `<rect width="${W}" height="${H}" fill="var(--m-ground)"/>`;
  // the river crosses between the third and fourth stops (or below the last one in a short unit)
  const ry = n > 3 ? mid(2) : Y(n - 1) + 80;
  // streets between stops, never on the river
  const streets = [];
  for (const i of [0, 3, 5, 7, 9]) if (i + 1 < n && Math.abs(mid(i) - ry) > 60) streets.push(Math.round(mid(i)));
  const av = Math.round(W * .5);
  const ys = [0].concat(streets, [H]);
  for (let a = 0; a < ys.length - 1; a++) {
    const y0 = ys[a] + 13, y1 = ys[a + 1] - 13;
    if (y1 - y0 < 20) continue;
    s += `<rect x="10" y="${y0}" width="${av - 31}" height="${y1 - y0}" rx="8" fill="var(--m-lot)"/><rect x="${av + 21}" y="${y0}" width="${W - av - 31}" height="${y1 - y0}" rx="8" fill="var(--m-lot)"/>`;
  }
  for (const y of streets) s += `<rect x="0" y="${y - 11}" width="${W}" height="22" fill="var(--m-road)"/><path d="M0 ${y}H${W}" stroke="var(--m-roadline)" stroke-width="1.2" stroke-dasharray="10 9"/>`;
  s += `<rect x="${av - 9}" y="0" width="18" height="${H}" fill="var(--m-road)"/>`;
  for (const y of streets) s += `<g fill="var(--m-roadline)">${[0, 1, 2, 3, 4].map((k) => `<rect x="${av - 8}" y="${y - 10 + k * 4.4}" width="16" height="2"/>`).join('')}</g>`;
  // parks
  if (n > 2) s += `<rect x="18" y="${mid(1) - 33}" width="${W * .38}" height="66" rx="10" fill="var(--m-park)"/>`;
  if (n > 5) s += `<rect x="${W * .58}" y="${mid(4) - 39}" width="${W * .38}" height="78" rx="10" fill="var(--m-park)"/>`;
  if (n > 7) s += `<rect x="18" y="${mid(6) - 33}" width="${W * .38}" height="66" rx="10" fill="var(--m-park)"/>`;
  // river: one smooth band with embankments, crossed by the railway on a girder bridge
  const r0 = ry - 14, r1 = ry + 24;
  s += `<path d="M0 ${r0}C${W * .3} ${r0 - 8} ${W * .62} ${r0 + 16} ${W} ${r0 + 2}V${r1}C${W * .62} ${r1 + 14} ${W * .3} ${r1 - 10} 0 ${r1 - 2}Z" fill="var(--m-river1)"/><path d="M0 ${r0}C${W * .3} ${r0 - 8} ${W * .62} ${r0 + 16} ${W} ${r0 + 2}M${W} ${r1}C${W * .62} ${r1 + 14} ${W * .3} ${r1 - 10} 0 ${r1 - 2}" fill="none" stroke="var(--m-bank)" stroke-width="5"/>`;
  s += `<g stroke="var(--m-river2)" stroke-width="2" stroke-linecap="round">${[.07, .22, .78, .9].map((f, i) => `<path d="M${(W * f).toFixed(0)} ${r0 + 16 + (i % 2) * 8}h${20 + i * 5}"/>`).join('')}</g>`;
  s += `<rect x="${av - 12}" y="${r0 - 12}" width="24" height="${r1 - r0 + 26}" fill="var(--m-road)"/><path d="M${av - 12} ${r0 - 12}v${r1 - r0 + 26}M${av + 12} ${r0 - 12}v${r1 - r0 + 26}" stroke="var(--m-bridgeEdge)" stroke-width="2"/>`;
  s += `<clipPath id="rv${id}"><rect x="0" y="${r0 - 16}" width="${W}" height="${r1 - r0 + 34}"/></clipPath>`;
  // track
  const segs = spline([[W * .5, -90]].concat(N, [[W * .5, H + 90]]));
  const all = segs.map(dP).join(' ');
  s += `<g clip-path="url(#rv${id})"><path d="${all}" fill="none" stroke="var(--m-bridgeEdge)" stroke-width="42"/><path d="${all}" fill="none" stroke="var(--m-bridge)" stroke-width="36"/><path d="${all}" fill="none" stroke="var(--m-bridgeEdge)" stroke-width="36" stroke-dasharray="2 9" opacity=".8"/></g>`;
  const tr = (d, lit) => `<path d="${d}" fill="none" stroke="var(--m-ballast)" stroke-width="22" stroke-linecap="round"/>${lit ? `<path d="${d}" fill="none" stroke="var(--seal)" stroke-width="30" opacity=".10" stroke-linecap="round"/>` : ''}<path d="${d}" fill="none" stroke="var(--m-sleeper)" stroke-width="15" stroke-dasharray="2.5 5.5"/><path d="${d}" fill="none" stroke="${lit ? 'var(--seal)' : 'var(--m-rail)'}" stroke-width="10"/><path d="${d}" fill="none" stroke="var(--m-ballast)" stroke-width="6.4"/>`;
  segs.forEach((p, i) => { s += tr(dP(p), i <= done); });
  // scenery on the far side of each stop, lit up to the current stop
  const J = lang === 'ja' ? ['torii', 'temple', 'blocks', 'konbini', 'cafe', 'houses', 'sakura', 'grove'] : ['gate', 'namsan', 'blocks', 'konbini', 'cafe', 'hanoks', 'hanok', 'grove'];
  const sc = pc ? 1.55 : 1.2, L = pc ? W * .08 : 18, R = W - (pc ? W * .08 : 18);
  const off = [-50, -65, -76, -28, -45, -75, -60, -60, -60, -60];
  const pw = (name) => ((MAPART[lang] || []).find((q) => q[0] === name) || [0, 80])[1];
  const last = test ? n - 1 : n;
  for (let i = 0; i < last; i++) {
    const name = J[(i + seed) % 6], right = i % 2 === 1, w = pw(name) * sc;
    s += piece(lang, name, right ? R - w : L + (i % 4 === 2 ? 10 : 0), Y(i) + off[i % off.length], sc, i > done);
  }
  s += piece(lang, J[7], W * .5 - 120, 30, 1, false) + piece(lang, J[6], W * .5 + 70, mid(1) + 50, 1, 2 > done);
  s += piece(lang, J[7], R - 60, H - 210, 1.1, true) + piece(lang, J[6], L + 10, H - 210, 1.1, true);
  if (pc) s += piece(lang, J[2], R - 90, 30, 1.3, false) + piece(lang, J[5], L, ry + 50, 1.3, 3 > done) + piece(lang, J[0], R - 120, H - 290, 1.2, true);
  // unit test plaza with the unit's landmark
  if (test) {
    const [tx, ty] = N[n - 1];
    s += `<circle cx="${tx}" cy="${ty}" r="74" fill="var(--m-plaza)"/><circle cx="${tx}" cy="${ty}" r="74" fill="none" stroke="var(--m-bank)" stroke-width="2" stroke-dasharray="3 6"/>`;
    s += piece(lang, lang === 'ja' ? 'temple' : 'gate', tx - (pc ? 260 : 46 * 1.2), ty + (pc ? -50 : 90), pc ? 1.9 : 1.2, done < n);
  }
  // the little train waits just before the current stop
  if (done > 0 && done < n) {
    const p = segs[done];
    [.86, .72].forEach((t, k) => {
      const [x, y] = bz(p, t), [dx, dy] = bzd(p, t), a = Math.atan2(dy, dx) * 180 / Math.PI;
      s += `<g transform="translate(${x.toFixed(1)} ${y.toFixed(1)}) rotate(${a.toFixed(1)})"><rect x="-15" y="-6.5" width="30" height="13" rx="${k ? 3 : 6}" fill="var(--m-train)" stroke="var(--seal)" stroke-width="1.5"/><rect x="-11" y="-2.5" width="22" height="5" rx="1" fill="var(--seal)" opacity=".8"/></g>`;
    });
  }
  return `<svg class="msvg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}" aria-hidden="true">${s}</svg>`;
}
