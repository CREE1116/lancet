(() => {
  const KO = document.documentElement.lang === 'ko';
  const T = (en, ko) => (KO ? ko : en);
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const sleep = ms => new Promise(r => setTimeout(r, ms));

  /* analytics (community referrer + conversion events; works with GoatCounter / Plausible / Umami) */
  const getSource = () => {
    try {
      const saved = sessionStorage.getItem('lancet_src');
      if (saved) return saved;
      const params = new URLSearchParams(location.search);
      const utm = params.get('utm_source') || params.get('ref') || params.get('src');
      let src = utm ? utm.toLowerCase() : '';
      if (!src && document.referrer) {
        const host = new URL(document.referrer).hostname.replace(/^www\./, '');
        if (host && host !== location.hostname) src = host;
      }
      src = src || 'direct';
      sessionStorage.setItem('lancet_src', src);
      return src;
    } catch { return 'direct'; }
  };
  const trafficSource = getSource();
  const track = ev => {
    try {
      if (window.goatcounter && typeof window.goatcounter.count === 'function') {
        window.goatcounter.count({ path: `ev/${ev}`, title: `${ev} (${trafficSource})`, event: true });
      }
      if (typeof window.plausible === 'function') {
        window.plausible(ev, { props: { source: trafficSource } });
      }
      if (window.umami && typeof window.umami.track === 'function') {
        window.umami.track(ev, { source: trafficSource });
      }
    } catch {}
  };

  /* install tabs */
  const cmd = $('#cmd');
  const cmdBox = cmd.closest('.cmd');
  let activeMethod = 'macos';
  $$('.tabs button').forEach(b => b.addEventListener('click', () => {
    $$('.tabs button').forEach(x => x.setAttribute('aria-selected', x === b));
    cmd.textContent = b.dataset.cmd;
    cmdBox.classList.toggle('is-prompt', b.dataset.prompt === 'true');
    activeMethod = b.dataset.method || b.textContent.trim().toLowerCase();
    track(`install_tab:${activeMethod}`);
  }));
  $('#copy').addEventListener('click', async e => {
    try {
      await navigator.clipboard.writeText(cmd.textContent);
      e.target.textContent = T('Copied', '복사됨');
      track(`install_copy:${activeMethod}`);
    } catch { e.target.textContent = T('Select & copy', '직접 선택해 복사'); }
    setTimeout(() => e.target.textContent = T('Copy', '복사'), 1400);
  });

  /* (agent rules copy removed; skill + MCP setup is in #start and 'for Agent' tab) */

  /* GitHub Star count + click tracking */
  $$('.gh, .badge-star').forEach(el => el.addEventListener('click', () => track('github_star_click')));
  const fmtStars = n => (n >= 1000 ? (n / 1000).toFixed(1).replace(/\.0$/, '') + 'k' : String(n));
  const applyStars = count => {
    const badge = $('.badge-star');
    const el = $('[data-gh-stars]');
    if (!badge || !el || typeof count !== 'number') return;
    el.textContent = fmtStars(count);
    badge.hidden = false;
  };
  try {
    const cached = sessionStorage.getItem('lancet_stars');
    const validCache = cached && Date.now() - JSON.parse(cached).ts < 600000;
    if (validCache) applyStars(JSON.parse(cached).n);
    else {
      fetch('https://api.github.com/repos/CREE1116/lancet')
        .then(r => (r.ok ? r.json() : null))
        .then(d => {
          if (d && typeof d.stargazers_count === 'number') {
            sessionStorage.setItem('lancet_stars', JSON.stringify({ n: d.stargazers_count, ts: Date.now() }));
            applyStars(d.stargazers_count);
          }
        })
        .catch(() => {});
    }
  } catch {}

  /* hero terminal: real output, recorded from the lancet repository */
  const session = [
    ['cmd', 'lancet rg -c write_if_rev src'],
    ['out', '<span class="t-path">src/change.rs</span>:2\n<span class="t-path">src/edit.rs</span>:3'],
    ['cmd', 'lancet refs write_if_rev src'],
    ['out', 'Definitions (1):\n  <span class="t-d">[def:function]</span> <span class="t-path">src/edit.rs</span>:366:8: pub fn <span class="t-hl">write_if_rev</span>(path: &amp;Path, expect_rev: &amp;str, data: &amp;[u8]) -> Result&lt;(), WriteError&gt; {\nReferences (2 shown of 2):\n  <span class="t-d">[ref]</span> <span class="t-path">src/change.rs</span>:153:19 (in write_one)\n  <span class="t-d">[ref]</span> <span class="t-path">src/change.rs</span>:203:26 (in undo_one)'],
    ['cmd', 'lancet read src/change.rs --symbol eol'],
    ['out', '<span class="t-d"># src/change.rs [function eol] rev 379e16ff07f90b01</span>\n<span class="t-d">  49 |</span> /// The file&#39;s line ending, from its first line, for text an edit inserts.\n<span class="t-d">  50 |</span> pub fn eol(src: &amp;str) -&gt; &amp;&#39;static str {\n<span class="t-d">  51 |</span>     match src.find(&#39;\\n&#39;) {\n<span class="t-d">  52 |</span>         Some(i) if src[..i].ends_with(&#39;\\r&#39;) =&gt; &quot;\\r\\n&quot;,\n<span class="t-d">  53 |</span>         _ =&gt; &quot;\\n&quot;,\n<span class="t-d">  54 |</span>     }\n<span class="t-d">  55 |</span> }'],
    ['cmd', "lancet edit src/net.rs --old-string 'retries = 5' \\\n    --new-string 'retries = 8' --rev 8931d053b93204af --apply"],
    ['out', '<span class="t-err">error: file changed since rev 8931d053b93204af (now acc3b5e3464e515b); read it again before editing</span>'],
  ];
  const term = $('#term');
  async function runTerm() {
    if (reduce) {
      term.innerHTML = session.map(([k, t]) => k === 'cmd' ? `<span class="t-p">$</span> <span class="t-c">${t}</span>` : t).join('\n') + '\n';
      return;
    }
    for (;;) {
      term.innerHTML = '';
      for (const [kind, text] of session) {
        if (kind === 'cmd') {
          const line = document.createElement('span');
          line.innerHTML = '<span class="t-p">$</span> <span class="t-c"></span><span class="cursor"></span>';
          term.appendChild(line);
          const c = line.querySelector('.t-c');
          for (const ch of text) { c.textContent += ch; await sleep(ch === ' ' ? 18 : 26); }
          await sleep(380);
          line.querySelector('.cursor').remove();
          term.insertAdjacentText('beforeend', '\n');
        } else {
          const o = document.createElement('span');
          o.innerHTML = text + '\n\n';
          term.appendChild(o);
          term.scrollTop = term.scrollHeight;
          await sleep(1300);
        }
      }
      const end = document.createElement('span');
      end.innerHTML = '<span class="t-p">$</span> <span class="cursor"></span>';
      term.appendChild(end);
      await sleep(4200);
    }
  }
  runTerm();

  /* explainer */
  const files = $('#files');
  const N = 32 * 14;
  let seed = 7;
  const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const cells = Array.from({ length: N }, () => {
    const i = document.createElement('i');
    files.appendChild(i);
    const r = rnd();
    return { el: i, cand: r < 0.09, hit: r < 0.08, live: r > 0.985 };
  });
  const grams = ['spi', 'pin', 'in_', 'n_l', '_lo', 'loc', 'ock'];
  const gramBox = $('#grams');
  const caption = $('#caption');
  const fmt = n => n.toLocaleString('en-US');
  function countTo(el, target, ms) {
    if (reduce) { el.textContent = fmt(target); return; }
    const t0 = performance.now();
    const tick = t => {
      const p = Math.max(0, Math.min(1, (t - t0) / ms)); // rAF time can precede t0
      el.textContent = fmt(Math.round(target * (1 - Math.pow(1 - p, 3))));
      if (p < 1 && running) requestAnimationFrame(tick);
      else el.textContent = fmt(target);
    };
    requestAnimationFrame(tick);
  }

  let running = true, current = 0, token = 0;
  const DUR = [11000, 9000, 12000];
  const scenes = $$('.scene');
  const tabs = $$('.scene-tab');

  function resetScene(i) {
    if (i === 0) {
      gramBox.innerHTML = '';
      cells.forEach(c => c.el.className = '');
      ['#c-cand', '#c-hit'].forEach(s => $(s).textContent = '0');
    }
    $$('.fade', scenes[i]).forEach(f => f.classList.remove('reveal'));
    if (i === 2) { $('#laneA').innerHTML = ''; $('#laneB').innerHTML = ''; $('#filerev').textContent = 'rev e70d…'; }
  }
  function step(lane, left, cls, html) {
    const s = document.createElement('div');
    s.className = 'step fade ' + (cls || '');
    s.style.left = left;
    s.innerHTML = html;
    $(lane).appendChild(s);
    requestAnimationFrame(() => requestAnimationFrame(() => s.classList.add('reveal')));
  }
  function setRev(t) { const r = $('#filerev'); r.textContent = 'rev ' + t; r.classList.add('flash'); setTimeout(() => r.classList.remove('flash'), 500); }

  const timelines = [
    [
      [300, () => { caption.innerHTML = T('A query becomes the <b>trigrams</b> every match must contain.', '쿼리를 "결과라면 꼭 들어 있어야 하는" <b>트라이그램</b>으로 쪼갭니다.'); }],
      ...grams.map((g, k) => [500 + k * 140, () => { const s = document.createElement('span'); s.className = 'gram fade'; s.textContent = g; gramBox.appendChild(s); requestAnimationFrame(() => requestAnimationFrame(() => s.classList.add('reveal'))); }]),
      [2000, () => { caption.innerHTML = T('The index intersects their posting lists: <b>91% of files are never opened</b>.', '인덱스에서 교집합을 구하면 <b>파일 91%는 아예 안 엽니다</b>.'); cells.forEach(c => c.el.classList.add(c.cand ? 'cand' : 'dim')); countTo($('#c-cand'), 7814, 1200); }],
      [4300, () => { caption.innerHTML = T('Files edited after <code>lancet index</code> are spotted by mtime, size, ctime and inode, and <b>scanned live</b>.', '<code>lancet index</code> 뒤에 바뀐 파일은 mtime·size·ctime·inode로 잡아내서 <b>바로 스캔</b>합니다.'); cells.forEach(c => { if (c.live) c.el.className = 'live'; }); }],
      [6600, () => { caption.innerHTML = T('Every candidate goes through the same check a full scan uses. <b>Same answer as ripgrep</b>, a fraction of the I/O.', '남은 후보는 전체 스캔과 같은 기준으로 확인합니다. 결과는 <b>ripgrep과 같고</b>, 읽는 양은 훨씬 적습니다.'); cells.forEach(c => { if (c.hit || c.live) c.el.className = c.hit ? 'hit' : 'live'; }); countTo($('#c-hit'), 7073, 1000); }],
    ],
    [
      [300, () => { caption.innerHTML = T('A search hit is a <b>path and a line</b>…', '검색 결과는 <b>경로와 줄 번호</b>. 그 줄이…'); $('[data-scene="1"] [data-at="1"]').classList.add('reveal'); }],
      [2600, () => { caption.innerHTML = T('…that is the <b>same line</b> in <code>read</code>, which also returns the file\'s <b>rev</b>…', '…<code>read</code>에서도 <b>같은 줄</b>입니다. 파일 <b>rev</b>도 같이 받고요.'); $('[data-scene="1"] [data-at="2"]').classList.add('reveal'); }],
      [5200, () => { caption.innerHTML = T('…and <code>edit</code> changes exactly that, only if the file is <b>still at that rev</b>.', '<code>edit</code>는 파일이 <b>그 rev 그대로일 때만</b> 그 부분을 고칩니다.'); $('[data-scene="1"] [data-at="3"]').classList.add('reveal'); }],
    ],
    [
      [300, () => { caption.innerHTML = T('Two agents read the same file at the same <b>rev</b>.', '에이전트 둘이 같은 <b>rev</b>에서 파일을 읽습니다.'); step('#laneA', '1%', '', 'read · rev e70d'); step('#laneB', '1%', '', 'read · rev e70d'); }],
      [2200, () => { caption.innerHTML = T('Agent A writes first: the rev still matches, so the write lands.', 'A가 먼저 씁니다. rev가 그대로니까 반영.'); step('#laneA', '27%', 'ok', '✓ edit --rev e70d'); setRev('1486…'); }],
      [4300, () => { caption.innerHTML = T('Agent B\'s rev is now stale: <b>conflict, 0 bytes written</b>. Nothing is overwritten.', 'B의 rev는 이제 옛날 것. <b>conflict가 나고 한 바이트도 안 씁니다</b>.'); step('#laneB', '27%', 'no', '✗ conflict · 0 bytes'); }],
      [6400, () => { caption.innerHTML = T('B reads again, redoes its change on A\'s version, and lands it.', 'B는 다시 읽고, A가 고친 위에 자기 수정을 다시 얹어서 반영합니다.'); step('#laneB', '55%', '', 'read · rev 1486'); }],
      [7800, () => { step('#laneB', '77%', 'ok', '✓ edit --rev 1486'); setRev('9c02…'); $('[data-scene="2"] [data-at="5"]').classList.add('reveal'); caption.innerHTML = T('Measured with 4 agents and 800 updates each way:', '에이전트 4개로 업데이트 800번씩 돌려 본 결과:'); }],
    ],
  ];

  async function play(i) {
    const my = ++token;
    current = i;
    scenes.forEach((s, k) => s.classList.toggle('on', k === i));
    tabs.forEach((t, k) => { t.setAttribute('aria-selected', k === i); t.querySelector('.prog').style.transition = 'none'; t.querySelector('.prog').style.width = k < i ? '100%' : '0'; });
    resetScene(i);
    if (reduce || !running) { timelines[i].forEach(([, f]) => f()); tabs[i].querySelector('.prog').style.width = '100%'; return; }
    const prog = tabs[i].querySelector('.prog');
    requestAnimationFrame(() => { prog.style.transition = `width ${DUR[i]}ms linear`; prog.style.width = '100%'; });
    let t = 0;
    for (const [at, f] of timelines[i]) {
      await sleep(at - t); t = at;
      if (my !== token) return;
      f();
    }
    await sleep(DUR[i] - t);
    if (my === token && running) play((i + 1) % scenes.length);
  }
  tabs.forEach(t => t.addEventListener('click', () => play(+t.dataset.i)));
  const btn = $('#play');
  function setRunning(v) {
    running = v;
    btn.textContent = v ? T('❚❚ pause', '❚❚ 일시정지') : T('▶ play', '▶ 재생');
    btn.setAttribute('aria-label', v ? T('Pause animation', '애니메이션 일시정지') : T('Play animation', '애니메이션 재생'));
    play(current);
  }
  btn.addEventListener('click', () => setRunning(!running));
  if (reduce) { running = false; btn.textContent = T('▶ play', '▶ 재생'); }
  // Start the explainer when it scrolls into view.
  let started = false;
  new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting && !started) { started = true; play(0); } }), { threshold: 0.35 }).observe($('#explainer'));

  /* playground: replays real lancet output recorded by scripts/record_playground.py */
  const pg = $('#pg');
  if (pg) (async () => {
    const out = $('#pg-out'), input = $('#pg-in'), srcBox = $('#pg-src'), tree = $('#pg-tree');
    const note = $('#pg-note'), chipBox = $('#pg-chips');
    let data;
    try { data = await (await fetch(pg.dataset.src)).json(); }
    catch { out.textContent = T('Could not load the recorded outputs.', '녹화된 출력을 불러오지 못했습니다.'); return; }

    const esc = s => s.replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
    const all = [...data.common, data.edit_a, data.edit_b];
    const by = p => all.find(c => c.startsWith('lancet ' + p));
    const short = r => r.slice(0, 8) + '…';
    let state, file, marks, busy = false, ran = false;

    const NOTES = [
      ['fd', T("fd's flags, fd's output.", 'fd의 플래그, fd의 출력 그대로.')],
      ['rg', T("ripgrep's flags, ripgrep's output, byte for byte. With an index, only files that can match are opened.", 'ripgrep의 플래그와 출력을 바이트 단위로 그대로. 인덱스가 있으면 맞을 수 있는 파일만 엽니다.')],
      ['read src/config.rs --symbol', T('Just the function, not the whole file: less context for the model.', '파일 전체가 아니라 함수 하나만. 모델이 읽을 양이 줄어듭니다.')],
      ['read', T('The line numbers are the ones rg printed and edit takes. The rev names these exact bytes; pass it to edit.', '줄 번호는 rg가 출력한 것, edit이 받는 것과 같습니다. rev는 지금 이 내용을 가리키며, edit에 넘깁니다.')],
      ['refs', T('The definition and every use, with the function each use is in.', '정의와 모든 사용처, 각 사용처가 들어 있는 함수까지.')],
      ['ast', T('Matches the syntax tree, not text: spacing and comments do not matter.', '텍스트가 아니라 구문 트리로 찾습니다. 공백·주석은 상관없습니다.')],
      ['outline', T('The shape of a directory without reading every file.', '파일을 다 읽지 않고 디렉터리의 구조를 봅니다.')],
    ];
    const noteFor = (cmd, rec) => {
      if (cmd.includes('--rewrite')) return T('A rewrite is a dry-run diff until you add --apply, and it is refused if it would add a syntax error.', '리라이트는 --apply 전까지 diff만 보여 주고, 구문 오류를 만들면 거부됩니다.');
      if (cmd.startsWith('lancet edit') && rec.exit === 0) return T('Written, because the file still had that rev. Now let agent B, which read the file before this edit, try to write.', '파일이 아직 그 rev였기 때문에 썼습니다. 이제 이 편집 전에 파일을 읽어 둔 에이전트 B가 써 보게 하세요.');
      if (cmd.startsWith('lancet edit')) return T("Refused and nothing written: the file is not the one this rev names. Instead of silently undoing agent A's change, B reads again and retries.", '거부되고 아무것도 쓰지 않았습니다. 이 rev의 파일이 아니기 때문입니다. B는 A의 변경을 몰래 지우는 대신 다시 읽고 재시도합니다.');
      const n = NOTES.find(([p]) => cmd.startsWith('lancet ' + p));
      return n ? n[1] : '';
    };

    const paint = t => esc(t).split('\n').map(l =>
      /^error:/.test(l) ? `<span class="t-err">${l}</span>`
      : /^\+(?!\+\+ )/.test(l) ? `<span class="t-add">${l}</span>`
      : /^-(?!-- )/.test(l) ? `<span class="t-del">${l}</span>`
      : /^(@@|--- |\+\+\+ |\[lancet|#)/.test(l) ? `<span class="t-d">${l}</span>`
      : l.replace(/^(\s*\d+ \|)/, '<span class="t-d">$1</span>').replace(/(src\/[\w.]+)(?=:\d|\s\[)/g, '<span class="t-path">$1</span>')
    ).join('\n');

    function show(f) {
      file = f;
      $$('button', tree).forEach(b => b.setAttribute('aria-selected', String(b.dataset.f === f)));
      const lines = data.states[state].files[f].replace(/\n$/, '').split('\n');
      const m = marks.get(f) || new Set();
      srcBox.innerHTML = lines.map((l, i) =>
        `<div${m.has(i + 1) ? ' class="hl"' : ''}><span class="ln">${i + 1}</span>${esc(l) || ' '}</div>`).join('');
      $('#pg-file').textContent = f;
      $('#pg-rev').textContent = 'rev ' + data.states[state].revs[f];
    }
    // Which file and lines an output talks about, to show them in the viewer.
    function focus(text) {
      const m = new Map(), add = (f, n) => (m.get(f) || m.set(f, new Set()).get(f)).add(n);
      let first;
      for (const x of text.matchAll(/(src\/[\w.]+):(\d+):/g)) { first ??= x[1]; add(x[1], +x[2]); }
      const head = text.match(/^# (src\/[\w.]+) \[/m);
      if (head) { first = head[1]; for (const x of text.matchAll(/^\s*(\d+) \|/gm)) add(head[1], +x[1]); }
      const diff = text.match(/^\+\+\+ b\/(\S+)/m);
      if (diff) {
        first = diff[1];
        let n = 0;
        for (const l of text.split('\n')) {
          const h = l.match(/^@@ -\d+(?:,\d+)? \+(\d+)/);
          if (h) n = +h[1];
          else if (n && l.startsWith('+') && !l.startsWith('+++')) add(diff[1], n++);
          else if (n && !l.startsWith('-')) n++;
        }
      }
      return [first, m];
    }

    function chips() {
      const groups = [
        [T('Find', '찾기'), [['rg -w retries', by('rg')], ['fd -e rs', by('fd')], ['refs retry_limit', by('refs')], ["ast '$X.unwrap()'", by('ast') ], ['outline src', by('outline')]]],
        [T('Read', '읽기'), [['read src/net.rs', by('read src/net.rs')], ['read --symbol load', by('read src/config.rs')]]],
        [T('Change', '고치기'), [['ast … --rewrite', all.find(c => c.includes('--rewrite'))],
          state === 'before'
            ? [T('agent A: edit --rev ' + short(data.rev), '에이전트 A: edit --rev ' + short(data.rev)), data.edit_a, 'go']
            : [T('agent B: edit with the rev it read before', '에이전트 B: 예전에 읽은 rev로 edit'), data.edit_b, 'go']]],
      ];
      chipBox.innerHTML = groups.map(([g, cs]) => `<div class="pg-group"><span>${g}</span>${
        cs.map(([label, cmd, cls]) => `<button type="button" class="chip${cls ? ' ' + cls : ''}" data-cmd="${esc(cmd)}" title="${esc(cmd)}">${esc(label)}</button>`).join('')
      }</div>`).join('') + `<button type="button" class="chip reset" data-reset>${T('reset', '처음부터')}</button>`;
    }

    function print(html) {
      out.insertAdjacentHTML('beforeend', html);
      out.scrollTop = out.scrollHeight;
    }
    function reset() {
      state = 'before'; marks = new Map(); out.innerHTML = ''; note.textContent = '';
      print(`<span class="t-d">${esc(T('# a three-file Rust project: src/main.rs, src/config.rs, src/net.rs\n# click a command below or type one; "help" lists them',
        '# 파일 세 개짜리 Rust 프로젝트: src/main.rs, src/config.rs, src/net.rs\n# 아래 명령을 누르거나 직접 입력하세요. "help"로 목록을 봅니다'))}</span>\n`);
      show('src/net.rs'); chips();
    }

    const HINTS = [
      [/^(cat|head|tail|less|bat)\b/, 'lancet read src/net.rs'],
      [/^(grep|ag|ack)\b/, 'lancet rg -w retries'],
      [/^(find|ls|tree)\b/, 'lancet fd -e rs'],
      [/^(sed|perl|awk)\b/, data.edit_a],
      [/^(ast-grep|sg)\b/, by('ast')],
    ];
    async function run(raw) {
      const line = raw.trim().replace(/^\$\s*/, '').replace(/\s+/g, ' ');
      if (!line) return;
      print(`<span class="t-p">$</span> <span class="t-c">${esc(line)}</span>\n`);
      if (!ran) { ran = true; track('playground_run'); }
      if (line === 'clear') { out.innerHTML = ''; return; }
      if (line === 'reset') { reset(); return; }
      if (line === 'help' || line === 'lancet' || line === 'lancet --help') {
        const list = [...data.common, state === 'before' ? data.edit_a : data.edit_b];
        print(`<span class="t-d">${esc(T('# recorded commands (this page replays real output; install lancet to run anything):', '# 녹화된 명령 (이 페이지는 실제 출력을 재생합니다. 다른 명령은 lancet을 설치해서):'))}</span>\n${esc(list.join('\n'))}\n\n`);
        return;
      }
      const cmd = /^lancet\b/.test(line) ? line : (/^(rg|fd|read|edit|ast|refs|outline)\b/.test(line) ? 'lancet ' + line : line);
      const rec = data.states[state].outputs[cmd];
      if (!rec) {
        const h = HINTS.find(([re]) => re.test(line));
        const msg = h
          ? T(`# lancet covers this: try  ${h[1]}`, `# lancet으로 하면:  ${h[1]}`)
          : T('# not recorded. This page replays the commands below on these three files; type "help" for the list.', '# 녹화되지 않은 명령입니다. 이 페이지는 아래 명령만 재생합니다. "help"로 목록을 보세요.');
        print(`<span class="t-d">${esc(msg)}</span>\n\n`);
        return;
      }
      print(paint(rec.out.replace(/\n+$/, '')) + (rec.exit ? `\n<span class="t-d">[exit ${rec.exit}]</span>` : '') + '\n\n');
      if (cmd === data.edit_a && rec.exit === 0) state = 'after';
      let [f, m] = focus(rec.out);
      if (cmd.startsWith('lancet edit')) { f = 'src/net.rs'; if (rec.exit) m = new Map(); }
      marks = m;
      show(f && data.states[state].files[f] != null ? f : file);
      note.textContent = noteFor(cmd, rec);
      chips();
      if (cmd.startsWith('lancet edit') && rec.exit === 0) { const r = $('#pg-rev'); r.classList.add('flash'); setTimeout(() => r.classList.remove('flash'), 900); }
    }

    tree.innerHTML = Object.keys(data.states.before.files).map(f =>
      `<button type="button" role="tab" data-f="${f}">${f.replace('src/', '')}</button>`).join('');
    tree.addEventListener('click', e => { const b = e.target.closest('button'); if (b) show(b.dataset.f); });
    $('#pg-form').addEventListener('submit', e => { e.preventDefault(); const v = input.value; input.value = ''; run(v); });
    chipBox.addEventListener('click', async e => {
      const b = e.target.closest('button');
      if (!b || busy) return;
      if (b.hasAttribute('data-reset')) { reset(); return; }
      busy = true;
      const c = b.dataset.cmd;
      if (!reduce) for (let i = 1; i <= c.length; i += 3) { input.value = c.slice(0, i); await sleep(12); }
      input.value = '';
      await run(c);
      busy = false;
    });
    reset();
  })();

  /* benchmark chart: rows rewritten by bench/publish.py from the latest release benchmark */
  const data = [
  /*b:site_rows*/
    ['Linux v6.12', 'C', 86680, '8.0 s · 172 MB', [2.5, 5.9], [4, 194], '5.8×'],
    ['LLVM 19.1', 'C++', 146319, '7.3 s · 152 MB', [4.0, 5.2], [13, 282], '2.1×'],
    ['rust 1.83', 'Rust', 49964, '3.6 s · 33 MB', [1.2, 4.2], [1, 82], '2.0×'],
    ['kubernetes 1.31', 'Go', 26232, '2.6 s · 40 MB', [2.3, 5.2], [4, 65], '2.1×'],
    ['VS Code 1.95', 'TypeScript', 7708, '1.0 s · 18 MB', [1.6, 5.0], [2, 25], '3.3×'],
    ['Django 5.1', 'Python', 6815, '0.5 s · 8 MB', [2.1, 5.0], [3, 24], '1.6×'],
    ['CPython 3.13', 'C / Python', 4882, '0.7 s · 14 MB', [1.6, 5.5], [2, 17], '2.3×'],
    ['Spring 6.1', 'Java', 10163, '0.9 s · 16 MB', [2.2, 4.3], [4, 27], '5.2×'],
  /*/b*/
  ];
  $('#bench-rows').innerHTML = data.map(d => `<tr><td>${d[0]} <span style="color:var(--text-3)">(${d[1]})</span></td><td class="num">${fmt(d[2])}</td><td class="num">${d[3]}</td><td class="num">${d[4][0].toFixed(1)}–${d[4][1].toFixed(1)}×</td><td class="num">${d[5][0]}–${d[5][1]}×</td><td class="num">${d[6]}</td></tr>`).join('');

  const tip = $('#tip');
  function drawChart() {
    const host = $('#bench-chart');
    const W = Math.max(320, host.clientWidth), narrow = W < 620;
    const L = narrow ? 112 : 170, R = 56, rowH = 46, top = 26;
    const H = top + data.length * rowH + 10;
    const lo = Math.log10(Math.min(1, ...data.map(d => d[4][0]))), hi = Math.log10(Math.max(1000, ...data.map(d => d[5][1])));
    const x = v => L + (Math.log10(v) - lo) / (hi - lo) * (W - L - R);
    const ticks = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000].filter(t => !narrow || [1, 10, 100, 1000].includes(t));
    let s = `<svg viewBox="0 0 ${W} ${H}" width="${W}" height="${H}"><g class="grid">`;
    for (const t of ticks) s += `<line x1="${x(t)}" x2="${x(t)}" y1="${top - 8}" y2="${H - 6}"/><text x="${x(t)}" y="${top - 13}" text-anchor="middle">${t}×</text>`;
    s += `</g>`;
    data.forEach((d, i) => {
      const y = top + i * rowH;
      s += `<rect class="hitrow" data-i="${i}" x="0" y="${y}" width="${W}" height="${rowH}"/>`;
      s += `<text class="corpus" x="0" y="${y + 20}">${d[0]}</text><text class="sub" x="0" y="${y + 35}">${d[1]} · ${fmt(d[2])} ${T('files', '파일')}</text>`;
      const ya = y + 16, yt = y + 30;
      s += `<line class="bar" x1="${x(d[4][0])}" x2="${x(d[4][1])}" y1="${ya}" y2="${ya}" stroke="var(--series-1)"/>`;
      s += `<line class="bar" x1="${x(d[5][0])}" x2="${x(d[5][1])}" y1="${yt}" y2="${yt}" stroke="var(--series-2)"/>`;
      s += `<text class="val" x="${x(d[4][1]) + 8}" y="${ya + 4}">${d[4][1].toFixed(1)}×</text>`;
      s += `<text class="val" x="${x(d[5][1]) + 8}" y="${yt + 4}">${d[5][1]}×</text>`;
    });
    s += `</svg>`;
    host.innerHTML = s;
    $$('.hitrow', host).forEach(r => {
      r.addEventListener('mousemove', e => {
        const d = data[+r.dataset.i];
        tip.innerHTML = `<b>${d[0]} <span style="color:var(--text-3);font-weight:400">${d[1]}</span></b>
          <div><span>${T('auto vs rg', 'auto 대 rg')}</span><span>${d[4][0].toFixed(1)}–${d[4][1].toFixed(1)}×</span></div>
          <div><span>${T('trust vs rg', 'trust 대 rg')}</span><span>${d[5][0]}–${d[5][1]}×</span></div>
          <div><span>${T('files', '파일 수')}</span><span>${fmt(d[2])}</span></div>
          <div><span>${T('index build · size', '인덱스 빌드 · 크기')}</span><span>${d[3]}</span></div>
          <div><span>${T('AST vs ast-grep', 'AST 대 ast-grep')}</span><span>${d[6]}</span></div>`;
        const box = $('.chart').getBoundingClientRect();
        let tx = e.clientX - box.left + 16, ty = e.clientY - box.top + 12;
        if (tx + 250 > box.width) tx = e.clientX - box.left - 256;
        tip.style.left = tx + 'px'; tip.style.top = ty + 'px'; tip.style.opacity = 1;
      });
      r.addEventListener('mouseleave', () => tip.style.opacity = 0);
    });
  }
  drawChart();
  let rz; addEventListener('resize', () => { clearTimeout(rz); rz = setTimeout(drawChart, 120); });
})();
