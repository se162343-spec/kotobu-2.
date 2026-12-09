// Kotobu Beta 18: the vector landscapes (Tokyo and Seoul) and the illustrated lesson map, drawn as SVG text.
// Colours come from CSS variables (--l-* for the landscape, --m-* for the map), so Ink and Paper only swap tokens.
// Every landscape copy gets its own ids (__U__), so gradients never leak between copies on one page.
let MAPART = {};
export function set_art(json) { try { MAPART = JSON.parse(json); } catch (e) { MAPART = {}; } }
const rng = (seed) => () => { seed = (seed * 1664525 + 1013904223) % 4294967296; return seed / 4294967296; };
const SCENE = {};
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
function skyline(r, x0, x1, base, hMin, hMax, wMin, wMax, fill, winP, winOp, skip) {
  let s = '', w = '', w2 = '', red = '', x = x0;
  while (x < x1) {
    const bw = wMin + r() * (wMax - wMin);
    let bh = hMin + r() * (hMax - hMin);
    if (skip && x + bw > skip[0] && x < skip[1]) bh = Math.min(bh, skip[2]);
    const top = base - bh, kind = r();
    if (kind < .12) s += `<path d="M${x.toFixed(1)} ${base}V${top + 10}L${(x + bw / 2).toFixed(1)} ${top}L${(x + bw).toFixed(1)} ${top + 10}V${base}z"/>`;
    else if (kind < .22) s += `<path d="M${x.toFixed(1)} ${base}V${top}h${(bw * .7).toFixed(1)}l${(bw * .3).toFixed(1)} ${(bw * .3).toFixed(1)}V${base}z"/>`;
    else if (kind < .3) s += `<path d="M${x.toFixed(1)} ${base}V${top + 6}h${(bw * .2).toFixed(1)}v-6h${(bw * .6).toFixed(1)}v6h${(bw * .2).toFixed(1)}V${base}z"/>`;
    else s += `<rect x="${x.toFixed(1)}" y="${top.toFixed(1)}" width="${bw.toFixed(1)}" height="${bh.toFixed(1)}"/>`;
    if (r() < .25) s += `<rect x="${(x + bw * .4).toFixed(1)}" y="${(top - 10).toFixed(1)}" width="1.6" height="10"/>`;
    if (bh > hMax * .78) red += `<circle class="blink" style="animation-delay:-${(r() * 3).toFixed(1)}s" cx="${(x + bw / 2).toFixed(1)}" cy="${(top - 2).toFixed(1)}" r="1.7"/>`;
    // windows come in lit floors, not salt: a floor is lit or dark, and a few rooms are cool white
    for (let wy = top + 7; wy < base - 6; wy += 7) {
      const floor = r() < .55 ? winP * 2.2 : winP * .35;
      for (let wx = x + 4; wx < x + bw - 5; wx += 6) if (r() < floor) {
        const cell = `<rect x="${wx.toFixed(1)}" y="${wy.toFixed(1)}" width="2.6" height="3.2"/>`;
        if (r() < .22) w2 += cell; else w += cell;
      }
    }
    x += bw + 1 + r() * 5;
  }
  return `<g fill="${fill}">${s}</g><g class="lwin" fill="var(--l-win)" opacity="${winOp}">${w}</g><g fill="var(--l-win2)" opacity="${winOp}">${w2}</g><g fill="var(--l-red)" opacity="var(--l-redOp)">${red}</g>`;
}
function train(y) {
  // a six-car commuter train: rounded roof, dark window band with lit seats, seal stripe, doors, skirt, pantographs,
  // a long nose with a headlight that throws a beam down the line at night
  const P = 108, L = 104, n = 6, end = (n - 1) * P + L;
  let g = '';
  for (let c = 0; c < n; c++) {
    const x = c * P, last = c === n - 1;
    const body = last ? `M${x} ${y + 3}Q${x} ${y} ${x + 3} ${y}H${x + L - 6}Q${x + L + 22} ${y + 1} ${x + L + 34} ${y + 20}H${x}z` : `M${x} ${y + 3}Q${x} ${y} ${x + 3} ${y}H${x + L - 3}Q${x + L} ${y} ${x + L} ${y + 3}V${y + 20}H${x}z`;
    g += `<path d="${body}" fill="var(--l-train)"/>`;
    g += `<rect x="${x}" y="${y + 16}" width="${last ? L + 30 : L}" height="4" fill="var(--l-trainSk)"/>`;
    g += `<rect x="${x + 3}" y="${y + 5}" width="${L - 6}" height="7" rx="1.5" fill="var(--l-trainBand)"/>`;
    for (let k = 0; k < 10; k++) if ((k * 7 + c * 3) % 11 !== 0) g += `<rect x="${x + 6 + k * 9.6}" y="${y + 6}" width="6.6" height="5" rx=".8" fill="var(--l-trainWin)"/>`;
    for (const d of [.22, .5, .78]) g += `<path d="M${(x + L * d).toFixed(1)} ${y + 4.5}v11.5" stroke="var(--l-trainSk)" stroke-width="1.1"/>`;
    g += `<rect x="${x}" y="${y + 13}" width="${last ? L + 22 : L}" height="2" fill="var(--seal)"/>`;
    g += `<rect x="${x + 2}" y="${y}" width="${L - 4}" height="1" fill="var(--l-trainHi)"/>`;
    if (c === 1 || c === 4) g += `<path d="M${x + 40} ${y}l6 -6l6 6M${x + 38} ${y - 6}h16" stroke="var(--l-trainSk)" stroke-width="1" fill="none"/>`;
    if (!last) g += `<rect x="${x + L}" y="${y + 4}" width="${P - L}" height="13" fill="var(--l-trainSk)"/>`;
    if (last) g += `<path d="M${x + L - 4} ${y + 2.5}Q${x + L + 16} ${y + 3.5} ${x + L + 25} ${y + 12}H${x + L - 4}z" fill="var(--l-trainBand)"/><circle cx="${x + L + 30}" cy="${y + 16}" r="1.6" fill="var(--l-head)"/>`;
  }
  const beam = `<path d="M${end + 30} ${y + 14}L${end + 230} ${y + 2}V${y + 26}z" fill="url(#hb__U__)" opacity="var(--l-beamOp)"/>`;
  return `<g class="ltrain">${beam}${g}</g>`;
}
function stars(r) {
  let s = '';
  for (let i = 0; i < 140; i++) { const y = r() * 330; s += `<circle cx="${(r() * 1600).toFixed(0)}" cy="${y.toFixed(0)}" r="${(.4 + r() * (y < 160 ? 1.2 : .7)).toFixed(2)}"${i % 6 === 0 ? ` class="tw" style="animation-delay:-${(r() * 3).toFixed(1)}s"` : ''} opacity="${(1 - y / 420).toFixed(2)}"/>`; }
  return `<g fill="var(--l-star)" opacity="var(--l-starOp)">${s}</g>`;
}
function moon(x, y) {
  // a real moon: halo, a disc lit from one side, grey seas, a soft terminator
  const R = 24;
  return `<g opacity="var(--l-moonOp)"><circle cx="${x}" cy="${y}" r="150" fill="url(#mh__U__)"/><circle cx="${x}" cy="${y}" r="52" fill="url(#mh__U__)"/>
    <clipPath id="mc__U__"><circle cx="${x}" cy="${y}" r="${R}"/></clipPath>
    <circle cx="${x}" cy="${y}" r="${R}" fill="var(--l-moon)"/>
    <g clip-path="url(#mc__U__)" fill="var(--l-moonSea)">
      <ellipse cx="${x - 7}" cy="${y - 8}" rx="8" ry="6" opacity=".3"/><ellipse cx="${x + 4}" cy="${y - 2}" rx="6" ry="7" opacity=".26"/><ellipse cx="${x - 2}" cy="${y + 9}" rx="9" ry="5" opacity=".22"/>
      <ellipse cx="${x + 11}" cy="${y + 10}" rx="4" ry="3" opacity=".35"/><circle cx="${x + 6}" cy="${y + 16}" r="2" opacity=".4"/><circle cx="${x - 12}" cy="${y + 4}" r="1.6" opacity=".4"/>
      <circle cx="${x}" cy="${y}" r="${R}" fill="url(#mt__U__)"/></g>
    <circle cx="${x}" cy="${y}" r="${R}" fill="none" stroke="var(--l-moon)" stroke-opacity=".5" stroke-width="1"/></g>
    <g opacity="var(--l-sunOp)"><circle cx="${x}" cy="${y + 20}" r="110" fill="url(#sh__U__)"/><circle cx="${x}" cy="${y + 20}" r="32" fill="var(--l-sun)"/></g>`;
}
function clouds(r, list) {
  // long, layered evening clouds: lit on top (by the moon or the day), soft underneath
  let s = '';
  for (const [cx, cy, w] of list) {
    let c = '';
    for (let k = 0; k < 7; k++) { const dx = (k - 3) * w / 8 + (r() - .5) * 20, ry = 6 + r() * 9; c += `<ellipse cx="${(cx + dx).toFixed(0)}" cy="${(cy - ry * .4).toFixed(0)}" rx="${(w / 6 + r() * w / 8).toFixed(0)}" ry="${ry.toFixed(1)}"/>`; }
    s += `<g class="cloud" fill="var(--l-cloud)" filter="url(#cb__U__)">${c}</g>`;
  }
  return `<g opacity="var(--l-cloudOp)">${s}</g>`;
}
function fuji(r) {
  // Fuji: wide concave slopes, a flat notched summit, a snowcap that runs down the gullies in long fingers,
  // ridges that catch the light, the shadow side away from the moon, a far range and a low cloud belt
  const sil = 'M60 476Q380 456 518 156L530 151L541 154L551 149L561 153L572 149L584 152L600 156Q742 456 1060 476z';
  let s = `<path d="M-20 452Q160 418 330 436Q420 420 520 446L800 430Q1000 412 1180 438Q1400 420 1620 440V600H-20z" fill="var(--l-mtn3)"/>`;
  s += `<path d="${sil}" fill="url(#fj__U__)"/>`;
  s += `<clipPath id="fc__U__"><path d="${sil}"/></clipPath><g clip-path="url(#fc__U__)">`;
  s += `<path d="M0 0H556L551 149Q500 330 300 600H0z" fill="var(--l-mtnSh)" opacity=".7"/>`;
  // ridges and gullies, fanning out from the summit
  let rg = '';
  for (let k = 0; k < 26; k++) { const a = -1 + 2 * k / 25, x0 = 536 + a * 40, x1 = 560 + a * 520; rg += `<path d="M${x0.toFixed(0)} 158Q${(x0 + (x1 - x0) * .3).toFixed(0)} ${(300 + r() * 30).toFixed(0)} ${x1.toFixed(0)} 480"/>`; }
  s += `<g stroke="var(--l-ridge)" stroke-width="1.1" fill="none" opacity=".35">${rg}</g>`;
  // the snowcap: an uneven band, then fingers down the gullies, longer on the ridges
  // the snowcap's lower edge: wedges, snow tongues down the ridges (a few long ones), dark gullies cutting up between them
  let d = 'M380 120H720V220';
  const N = 36;
  for (let k = 1; k <= N; k++) {
    const x = 720 - k * 340 / N, a = Math.abs(x - 552) / 170, line = 222 + a * a * 30;
    let y;
    if (k % 2) { const t = r(); y = line + 10 + t * 26 + (t > .72 ? 30 + r() * 46 : 0); y -= a * 8; }
    else y = line - 4 - r() * 12;
    d += `L${(x + (r() - .5) * 3).toFixed(1)} ${y.toFixed(1)}`;
  }
  d += 'V120z';
  s += `<path d="${d}" fill="url(#fs__U__)"/>`;
  s += `<path d="${d}" fill="var(--l-snowSh)" clip-path="url(#fl__U__)" opacity=".85"/><clipPath id="fl__U__"><path d="M300 100H556L551 149Q520 230 470 330H300z"/></clipPath>`;
  s += `<g stroke="var(--l-snowSh)" stroke-width="1" opacity=".55" fill="none">${[[560, 640], [572, 690], [546, 600], [530, 470], [540, 512], [585, 735]].map(([a, b]) => `<path d="M${a} 156Q${(a * 2 + b) / 3} 190 ${(a + b) / 2} 232"/>`).join('')}</g>`;
  s += `<path d="M518 156L530 151L541 154L551 149L561 153L572 149L584 152L600 156" stroke="var(--l-snowHi)" stroke-width="1.6" fill="none" stroke-linejoin="round"/>`;
  s += `</g>`;
  // a thin cloud belt across the lower slopes
  s += `<g fill="var(--l-belt)" opacity="var(--l-beltOp)"><ellipse cx="420" cy="388" rx="170" ry="7"/><ellipse cx="560" cy="380" rx="120" ry="5"/><ellipse cx="760" cy="396" rx="190" ry="8"/></g>`;
  return s;
}
function seoulMountains(r) {
  // Bukhansan's granite peaks behind the city: rock faces, ridgelines, a little snow on the tops
  const far = 'M-20 440L60 400L130 410L200 372L280 388L360 360L430 378L520 350L600 372L690 356L780 384L880 372L980 396L1100 380L1240 400L1380 384L1500 404L1620 396V600H-20z';
  const near = 'M-20 452L70 380L120 352L150 362L190 318L230 292L262 248L280 256L300 236L322 262L346 270L372 218L392 230L410 214L432 258L470 246L500 270L540 300L590 318L640 306L700 340L770 372L860 384L960 410L1620 430V600H-20z';
  let s = `<path d="${far}" fill="var(--l-mtn3)"/>`;
  s += `<path d="${near}" fill="url(#bk__U__)"/><clipPath id="bc__U__"><path d="${near}"/></clipPath><g clip-path="url(#bc__U__)">`;
  s += `<path d="M262 248L300 236L270 330L190 440H120L230 292zM372 218L410 214L380 320L330 440H280z" fill="var(--l-mtnSh)" opacity=".75"/>`;
  s += `<path d="M300 236L322 262L310 300M410 214L432 258L420 290M262 248L250 300L220 360M372 218L362 280L340 330M470 246L460 300M540 300L520 360" stroke="var(--l-ridge)" stroke-width="1.4" fill="none" opacity=".55"/>`;
  s += `<path d="M262 248L280 256L300 236L322 262L310 266L298 254L284 270L270 262zM372 218L392 230L410 214L432 258L418 250L404 262L392 246L380 254z" fill="var(--l-snow)" opacity=".7"/>`;
  s += `</g>`;
  return s;
}
function namsan(r, x, base) {
  // Namsan, wooded and round, a lit path climbing it, N Seoul Tower on top: slim shaft, observation drum, red and white mast
  const t = base - 136;
  let edge = `M${x - 300} ${base}`;
  for (let k = 0; k <= 40; k++) { const u = k / 40, px = x - 300 + u * 610, py = base - Math.sin(Math.PI * Math.pow(u, .95)) * 136 - (r() * 4); edge += `L${px.toFixed(1)} ${py.toFixed(1)}`; }
  edge += `L${x + 310} ${base}z`;
  let lamps = '';
  for (let k = 0; k < 9; k++) { const u = .16 + k * .042, px = x - 300 + u * 610, py = base - Math.sin(Math.PI * u) * 136 + 16 + (k % 2) * 6; lamps += `<circle cx="${px.toFixed(1)}" cy="${py.toFixed(1)}" r="1.3"/>`; }
  let mast = '';
  for (let k = 0; k < 8; k++) mast += `<rect x="${(x - 2 + k * .15).toFixed(2)}" y="${t - 112 - k * 8}" width="${(4 - k * .3).toFixed(2)}" height="8.2" fill="${k % 2 ? 'var(--l-tower2)' : 'var(--l-mast)'}"/>`;
  return `<path d="${edge}" fill="url(#ns__U__)"/>
    <g fill="var(--l-lantern2)" opacity="var(--l-lampOp)">${lamps}</g>
    <ellipse cx="${x}" cy="${t - 90}" rx="80" ry="110" fill="url(#wg-ko__U__)" opacity="calc(var(--l-towerGlow) * 6)"/>
    <rect x="${x - 20}" y="${t - 10}" width="40" height="11" fill="var(--l-tower2)"/><rect x="${x - 20}" y="${t - 7}" width="40" height="2.5" fill="var(--l-deckWin)"/>
    <path d="M${x - 5.5} ${t - 9}L${x - 3.6} ${t - 82}H${x + 3.6}L${x + 5.5} ${t - 9}z" fill="var(--l-tower2)"/><path d="M${x + .5} ${t - 9}L${x + .5} ${t - 82}H${x + 3.6}L${x + 5.5} ${t - 9}z" fill="var(--l-towerSh)"/>
    <path d="M${x - 15} ${t - 82}h30l-3 -5h-24z" fill="var(--l-tower2)"/>
    <rect x="${x - 13}" y="${t - 101}" width="26" height="15" rx="2" fill="var(--l-tower2)"/>
    <rect x="${x - 13}" y="${t - 97}" width="26" height="3" fill="var(--l-deckWin)"/><rect x="${x - 13}" y="${t - 92}" width="26" height="2.5" fill="var(--l-deckWin)" opacity=".7"/>
    <path d="M${x - 9} ${t - 101}l2 -5h14l2 5z" fill="var(--l-tower2)"/><rect x="${x - 4}" y="${t - 112}" width="8" height="7" fill="var(--l-tower2)"/>
    ${mast}<circle class="blink" cx="${x}" cy="${t - 178}" r="2" fill="var(--l-red)"/>`;
}
function lotte(x, base) {
  // Lotte World Tower: a smooth tapering cone, a seam down the middle, the open lattice crown at the top
  const top = base - 350;
  const sil = `M${x - 25} ${base}C${x - 22} ${base - 190} ${x - 10} ${base - 300} ${x - 4.5} ${top}H${x + 4.5}C${x + 10} ${base - 300} ${x + 22} ${base - 190} ${x + 25} ${base}z`;
  let w = '';
  for (let i = 0; i < 30; i++) { const y = base - 14 - i * 10, hw = 24 * Math.pow(1 - i / 36, .8); w += `<rect x="${(x - hw + 2).toFixed(1)}" y="${y}" width="${(2 * hw - 4).toFixed(1)}" height="1.3"/>`; }
  let crown = '';
  for (let k = 0; k < 6; k++) { const y = top + 4 + k * 7, hw = 4.5 + k * .9; crown += `<path d="M${(x - hw).toFixed(1)} ${y}L${(x + hw).toFixed(1)} ${y + 7}M${(x + hw).toFixed(1)} ${y}L${(x - hw).toFixed(1)} ${y + 7}"/>`; }
  return `<ellipse cx="${x}" cy="${top + 10}" rx="40" ry="60" fill="url(#wg-ko__U__)" opacity="calc(var(--l-towerGlow) * 4)"/>
    <path d="${sil}" fill="url(#lt__U__)"/><path d="M${x} ${base}V${top + 44}" stroke="var(--l-lotteHi)" stroke-width="1.2"/>
    <g fill="var(--l-win)" opacity="calc(var(--l-winOp) * .32)">${w}</g>
    <rect x="${x - 7}" y="${top + 2}" width="14" height="44" fill="var(--l-sky1)" opacity=".85"/>
    <g stroke="var(--l-lotteHi)" stroke-width=".9" opacity=".9">${crown}</g><path d="M${x - 4.5} ${top}L${x - 9} ${top + 46}M${x + 4.5} ${top}L${x + 9} ${top + 46}" stroke="var(--l-lotte)" stroke-width="2"/>
    <circle class="blink" cx="${x}" cy="${top - 2}" r="2" fill="var(--l-red)"/>`;
}
function scene(city) {
  if (SCENE[city]) return SCENE[city];
  const r = rng(city === 'ja' ? 7 : 11), MX = city === 'ja' ? 1290 : 1470, ja = city === 'ja';
  const lg = (id, a, b, x2 = 0, y2 = 1) => `<linearGradient id="${id}__U__" x1="0" y1="0" x2="${x2}" y2="${y2}"><stop offset="0" stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient>`;
  let s = `<defs><linearGradient id="sky-${city}__U__" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--l-sky1)"/><stop offset=".55" stop-color="var(--l-sky2)"/><stop offset=".8" stop-color="var(--l-sky3)"/><stop offset="1" stop-color="var(--l-sky4)"/></linearGradient>
    <radialGradient id="glow-${city}__U__"><stop offset="0" stop-color="var(--l-tower)" stop-opacity=".55"/><stop offset="1" stop-color="var(--l-tower)" stop-opacity="0"/></radialGradient>
    <radialGradient id="lg-${city}__U__"><stop offset="0" stop-color="var(--l-lantern)" stop-opacity=".7"/><stop offset="1" stop-color="var(--l-lantern)" stop-opacity="0"/></radialGradient>
    <radialGradient id="wg-${city}__U__"><stop offset="0" stop-color="var(--l-win)" stop-opacity=".6"/><stop offset="1" stop-color="var(--l-win)" stop-opacity="0"/></radialGradient>
    <filter id="cb__U__" x="-20%" y="-100%" width="140%" height="300%"><feGaussianBlur stdDeviation="4"/></filter><radialGradient id="mh__U__"><stop offset="0" stop-color="var(--l-moon)" stop-opacity=".22"/><stop offset=".4" stop-color="var(--l-moon)" stop-opacity=".07"/><stop offset="1" stop-color="var(--l-moon)" stop-opacity="0"/></radialGradient>
    <radialGradient id="mt__U__" cx=".42" cy=".42" r=".62"><stop offset=".6" stop-color="var(--l-moonSea)" stop-opacity="0"/><stop offset="1" stop-color="var(--l-moonSea)" stop-opacity=".55"/></radialGradient>
    <radialGradient id="sh__U__"><stop offset="0" stop-color="var(--l-sun)" stop-opacity=".55"/><stop offset="1" stop-color="var(--l-sun)" stop-opacity="0"/></radialGradient>
    <radialGradient id="cg__U__" cx=".5" cy="1" r=".7"><stop offset="0" stop-color="var(--l-cityGlow)" stop-opacity="var(--l-cityGlowOp)"/><stop offset="1" stop-color="var(--l-cityGlow)" stop-opacity="0"/></radialGradient>
    <linearGradient id="hb__U__"><stop offset="0" stop-color="var(--l-head)" stop-opacity=".55"/><stop offset="1" stop-color="var(--l-head)" stop-opacity="0"/></linearGradient>
    ${lg('fj', 'var(--l-mtnTop)', 'var(--l-mtn)')}${lg('fs', 'var(--l-snowHi)', 'var(--l-snow)')}${lg('bk', 'var(--l-mtnTop)', 'var(--l-mtn)')}${lg('ns', 'var(--l-hillTop)', 'var(--l-hill)')}${lg('lt', 'var(--l-lotte)', 'var(--l-lotteHi)', 1, 0)}
    <linearGradient id="haze-${city}__U__" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--l-haze)" stop-opacity="0"/><stop offset="1" stop-color="var(--l-haze)"/></linearGradient></defs>`;
  s += `<rect width="1600" height="600" fill="url(#sky-${city}__U__)"/><rect y="200" width="1600" height="300" fill="url(#cg__U__)"/>` + stars(r) + moon(MX, 96);
  s += clouds(r, ja ? [[260, 92, 300], [880, 70, 240], [1460, 190, 260]] : [[180, 120, 260], [760, 80, 320], [1220, 170, 220]]);
  if (ja) {
    s += fuji(r);
    s += `<rect y="350" width="1600" height="130" fill="url(#haze-${city}__U__)"/>`;
    s += skyline(r, 0, 1600, 470, 40, 150, 26, 64, 'var(--l-far)', .1, 'calc(var(--l-winOp) * .55)');
    s += pagoda(690, 482) + tokyoTower(1060, 480);
  } else {
    s += seoulMountains(r);
    s += `<rect y="350" width="1600" height="130" fill="url(#haze-${city}__U__)"/>`;
    s += skyline(r, 0, 1600, 470, 40, 140, 26, 60, 'var(--l-far)', .1, 'calc(var(--l-winOp) * .55)', [700, 1320, 60]);
    s += namsan(r, 1010, 476) + lotte(1290, 482);
  }
  s += skyline(r, -10, 1610, 486, 20, 90, 30, 74, 'var(--l-mid)', .16, 'var(--l-winOp)');
  s += viaduct(486) + train(466);
  s += ja ? roofsJa(r, 516) : roofsKo(r, 516);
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
