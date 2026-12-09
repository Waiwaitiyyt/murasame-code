/* Galgame-style conversation view: sprite over background CG, click-to-advance dialogue box. */
(() => {
  const { ipcRenderer } = require('electron');
  const nodePath = require('path');
  const script = window.galgameScript;

  // Sprite layers live on the original 3600×5100 canvas (same coordinates as the desktop pet).
  // Pose a is the turned three-quarter stance, pose b faces the reader head-on.
  const POSES = {
    a: {
      costumes: {
        sword: ['ムラサメa_1950.png', 1099, 1763],
        uniform: ['ムラサメa_1952.png', 1060, 1763],
        dress: ['ムラサメa_1978.png', 1394, 1742],
      },
      blush: ['ムラサメa_1958.png', 1705, 2122],
      hair: ['ムラサメa_1273.png', 1669, 2053],
    },
    b: {
      costumes: {
        sword: ['ムラサメb_1715.png', 1046, 1762],
        uniform: ['ムラサメb_1716.png', 1431, 1762],
        dress: ['ムラサメb_1717.png', 1256, 1747],
      },
      blush: ['ムラサメb_1719.png', 1715, 2140],
      hair: ['ムラサメb_1261.png', 1645, 2055],
    },
  };
  // Each expression lists the poses that have it; one missing from the current pose switches pose.
  const FACES = {
    base: { a: ['ムラサメa_1292.png', 1675, 2024], b: ['ムラサメb_1306.png', 1693, 2031] },
    smile: { a: ['ムラサメa_1316.png', 1673, 2031], b: ['ムラサメb_1329.png', 1704, 2043] },
    puzzled: { a: ['ムラサメa_1337.png', 1677, 2024] },
    surprised: { a: ['ムラサメa_1368.png', 1675, 2016], b: ['ムラサメb_1376.png', 1694, 2024] },
    flustered: { a: ['ムラサメa_1399.png', 1684, 2020] },
    shy: { a: ['ムラサメa_1455.png', 1682, 2039], b: ['ムラサメb_1406.png', 1703, 2031] },
    serious: { a: ['ムラサメa_1548.png', 1681, 2028], b: ['ムラサメb_1524.png', 1693, 2044] },
    troubled: { a: ['ムラサメa_1596.png', 1685, 2045] },
    angry: { a: ['ムラサメa_1620.png', 1686, 2032] },
    smirk: { a: ['ムラサメa_1644.png', 1678, 2042] },
    hehe: { a: ['ムラサメa_1904.png', 1688, 2031] },
    sad: { b: ['ムラサメb_1429.png', 1709, 2017] },
    sulky: { b: ['ムラサメb_1475.png', 1696, 2038] },
    deadpan: { b: ['ムラサメb_1452.png', 1708, 2056] },
    gentle: { b: ['ムラサメb_1352.png', 1702, 2041] },
    pleading: { b: ['ムラサメb_1616.png', 1697, 2026] },
  };
  const OUTFITS = ['sword', 'uniform', 'dress'];
  const BLUSH_FACES = new Set(['shy', 'flustered', 'pleading']);
  const SPRITE_CENTER_X = 1880;
  const SPRITE_TOP = 1730;
  const SPRITE_VISIBLE_HEIGHT = 1500; // head to waist fills the stage, like a bust shot
  const AUTO_BASE_MS = 300;
  const AUTO_MS_PER_CHAR = 32; // AUTO waits this long per CJK character (ASCII counts ≈ .55)
  const AUTO_MIN_MS = 600;
  const AUTO_MAX_MS = 3500;
  const PORTRAIT_CENTER = { x: 1850, y: 2150, width: 780 };

  const TEXT = {
    zh: { name: '丛雨', you: '你', inputPlaceholder: '向丛雨下达任务，或输入 / 使用命令…（Enter 发送，Shift+Enter 换行）', thinking: '丛雨正在思考', code: '代码已经整理好了，放在记录里，打开 LOG 看看吧。', table: '表格放在记录里了，打开 LOG 看看吧。', failed: '呜……任务没能完成：', stopped: '……好，就先停在这里。', notice: '（详细内容已放进记录）', log: '对话记录', close: '关闭', thought: '思考全文', toolOutput: '工具输出', openLog: '查看记录', empty: '还没有对话记录。', galgame: 'Galgame 模式', normal: '普通模式', outfit: '换装', sword: '刀服', uniform: '制服', dress: '私服' },
    en: { name: 'Murasame', you: 'You', inputPlaceholder: 'Give Murasame a task, or type / for commands… (Enter to send, Shift+Enter for a new line)', thinking: 'Murasame is thinking', code: 'The code is ready. It is in the log, open LOG to read it.', table: 'I put the table in the log. Open LOG to see it.', failed: 'Ugh… I could not finish: ', stopped: '…Very well, I will stop here.', notice: '(Full details are in the log.)', log: 'Backlog', close: 'Close', thought: 'Full reasoning', toolOutput: 'Tool output', openLog: 'Open log', empty: 'No dialogue yet.', galgame: 'Galgame Mode', normal: 'Normal Mode', outfit: 'Change outfit', sword: 'Shrine Outfit', uniform: 'School Uniform', dress: 'Casual Wear' },
    ja: { name: 'ムラサメ', you: 'あなた', inputPlaceholder: 'ムラサメに頼みごとを入力、または / でコマンド…（Enter 送信、Shift+Enter 改行）', thinking: 'ムラサメが考え中', code: 'コードは書き上げたぞ。ログに置いておいたから、LOG で見るがよい。', table: '表はログに置いておいた。LOG で確かめるがよい。', failed: 'むぅ……やり遂げられなかった：', stopped: '……うむ、ここで止めておこう。', notice: '（詳細はログに残しておいた）', log: 'バックログ', close: '閉じる', thought: '思考の全文', toolOutput: 'ツール出力', openLog: 'ログを見る', empty: 'まだ会話はない。', galgame: 'ノベルモード', normal: '通常モード', outfit: '着替え', sword: '巫女服', uniform: '制服', dress: '私服' },
  };

  let host = null; // callbacks supplied by desktop.js
  const lang = () => (TEXT[host?.getLanguage()] ? host.getLanguage() : 'zh');
  const text = (key) => TEXT[lang()][key];

  const state = {
    enabled: false,
    queue: [], // lines of the current turn, in display order
    index: -1,
    typing: false,
    awaiting: false, // the reader asked for the next line before it arrived
    auto: false,
    skip: false,
    hidden: false,
    running: false,
    inputMode: false,
    log: [],
    // streaming bookkeeping
    buffer: '',
    committed: false,
    composer: new script.SegmentComposer(),
    pendingTools: [],
    activity: '',
    pose: 'b', // greet the reader face to face; each reply then alternates the pose
    costume: 'sword',
  };
  let typeTimer = null;
  let advanceTimer = null;
  let fgPath = '';
  let stage;
  const $ = (selector) => stage.querySelector(selector);

  function imageUrl(file) {
    return `file:///${nodePath.join(fgPath, file).replace(/\\/g, '/').replace(/^\//, '')}`;
  }

  function buildStage() {
    stage = document.createElement('div');
    stage.id = 'galgame-stage';
    stage.className = 'galgame-stage';
    stage.hidden = true;
    stage.tabIndex = -1;
    stage.innerHTML = `
      <div class="gal-bg" aria-hidden="true"></div>
      <div class="gal-sprite" aria-hidden="true">${canvasMarkup()}</div>
      <div class="gal-window">
        <div class="gal-portrait" aria-hidden="true">${canvasMarkup()}</div>
        <div class="gal-textbox">
          <div class="gal-name"></div>
          <div class="gal-text" aria-live="polite"></div>
          <form class="gal-input" hidden><textarea rows="3" spellcheck="false"></textarea></form>
          <div class="gal-activity" hidden></div>
          <button type="button" class="gal-extra" hidden></button>
          <span class="gal-next" aria-hidden="true">✿</span>
        </div>
        <span class="gal-corner gal-corner-left" aria-hidden="true"></span>
        <span class="gal-corner gal-corner-right" aria-hidden="true"></span>
      </div>
      <div class="gal-controls">
        <button type="button" data-gal="log">LOG</button>
        <button type="button" data-gal="auto" aria-pressed="false">AUTO</button>
        <button type="button" data-gal="skip" aria-pressed="false">SKIP</button>
        <button type="button" data-gal="hide">HIDE</button>
        <button type="button" data-gal="outfit" aria-haspopup="menu" aria-expanded="false">OUTFIT</button>
        <button type="button" data-gal="stop" hidden>STOP</button>
      </div>
      <div class="gal-outfits" role="menu" hidden></div>
      <section class="gal-log" hidden>
        <div class="gal-log-heading"><b></b><button type="button" data-gal="close-log"></button></div>
        <div class="gal-log-list"></div>
      </section>`;
    document.getElementById('agent').append(stage);
  }

  function canvasMarkup() {
    return Object.keys(POSES).map((pose) => `<div class="gal-canvas" data-pose="${pose}"><img class="gal-body" alt=""><img class="gal-face" alt=""><img class="gal-blush" alt=""><img class="gal-hair" alt=""></div>`).join('');
  }

  function placeImage(img, [file, x, y]) {
    img.src = imageUrl(file);
    img.style.left = `${x}px`;
    img.style.top = `${y}px`;
  }

  function setupSprites() {
    try {
      fgPath = ipcRenderer.sendSync('get-fgimages-path');
      for (const canvas of stage.querySelectorAll('.gal-canvas')) {
        const pose = POSES[canvas.dataset.pose];
        placeImage(canvas.querySelector('.gal-blush'), pose.blush);
        placeImage(canvas.querySelector('.gal-hair'), pose.hair);
      }
      setCostume(ipcRenderer.sendSync('get-costume'));
      setFace('smile');
    } catch { stage.classList.add('no-sprite'); }
  }

  // Dresses both poses in one outfit; `animate` fades the sprite back in like a scene change.
  function setCostume(key, animate = false) {
    state.costume = OUTFITS.includes(key) ? key : 'sword';
    for (const canvas of stage.querySelectorAll('.gal-canvas')) {
      placeImage(canvas.querySelector('.gal-body'), POSES[canvas.dataset.pose].costumes[state.costume]);
    }
    if (animate) {
      const sprite = $('.gal-sprite');
      sprite.style.animation = 'none';
      void sprite.offsetWidth; // restart the fade-in
      sprite.style.animation = '';
    }
    renderOutfits();
  }

  function renderOutfits() {
    const menu = $('.gal-outfits');
    menu.setAttribute('aria-label', text('outfit'));
    menu.replaceChildren(...OUTFITS.map((key) => {
      const item = document.createElement('button');
      item.type = 'button';
      item.setAttribute('role', 'menuitemradio');
      item.dataset.outfit = key;
      item.textContent = text(key);
      item.setAttribute('aria-checked', String(key === state.costume));
      return item;
    }));
    $('[data-gal="outfit"]').title = text('outfit');
  }

  function setOutfitMenu(open) {
    if (open) renderOutfits(); // labels follow the current UI language
    $('.gal-outfits').hidden = !open;
    $('[data-gal="outfit"]').setAttribute('aria-expanded', String(open));
    if (open) $('.gal-outfits [aria-checked="true"]')?.focus();
  }

  // Shows an expression, keeping the current pose when it has that expression.
  function setFace(face) {
    const entry = FACES[face] || FACES.base;
    const pose = entry[state.pose] ? state.pose : Object.keys(entry)[0];
    state.pose = pose;
    for (const canvas of stage.querySelectorAll('.gal-canvas')) {
      const active = canvas.dataset.pose === pose;
      canvas.classList.toggle('off', !active);
      if (!active) continue;
      const img = canvas.querySelector('.gal-face');
      if (img.dataset.face !== face) {
        img.dataset.face = face;
        placeImage(img, entry[pose]);
      }
      canvas.querySelector('.gal-blush').hidden = !BLUSH_FACES.has(face);
    }
  }

  function layoutSprites() {
    const fit = (container, transform) => { for (const canvas of container.children) canvas.style.transform = transform; };
    const sprite = $('.gal-sprite');
    const { width, height } = sprite.getBoundingClientRect();
    if (width && height) {
      const scale = height / SPRITE_VISIBLE_HEIGHT;
      const x = width / 2 - SPRITE_CENTER_X * scale;
      const y = height * 0.02 - SPRITE_TOP * scale;
      fit(sprite, `translate(${x}px, ${y}px) scale(${scale})`);
    }
    const portrait = $('.gal-portrait');
    const box = portrait.getBoundingClientRect();
    if (box.width) {
      const scale = box.width / PORTRAIT_CENTER.width;
      fit(portrait, `translate(${box.width / 2 - PORTRAIT_CENTER.x * scale}px, ${box.height * 0.5 - PORTRAIT_CENTER.y * scale}px) scale(${scale})`);
    }
  }

  // ---------- line queue ----------

  function makeLine(line) {
    return { speaker: 'murasame', face: 'base', ...line };
  }

  function enqueue(line) {
    const entry = makeLine(line);
    state.queue.push(entry);
    state.log.push(entry);
    if (state.enabled && !$('.gal-log').hidden) renderLog();
    if (state.awaiting) { state.awaiting = false; showLine(state.queue.length - 1); }
  }

  function enqueueSpeech(segments, context = 'answer') {
    for (const segment of segments) {
      if (segment.kind === 'block') {
        const line = text(segment.blockKind === 'table' ? 'table' : 'code');
        enqueue({ text: line, face: 'smirk', extra: { kind: 'markdown', content: segment.markdown } });
      } else {
        for (const page of script.toPages(segment.text)) enqueue({ text: page, face: script.pickFace(page, context) });
      }
    }
  }

  function flushTools() {
    if (!state.pendingTools.length) return;
    const summary = script.summarizeTools(state.pendingTools, lang());
    const details = state.pendingTools.map((tool) => `${tool.ok ? '✓' : '✕'} ${tool.name}${tool.target ? ` · ${tool.target}` : ''}\n${tool.result || ''}`).join('\n\n');
    const failed = state.pendingTools.some((tool) => !tool.ok);
    state.pendingTools = [];
    enqueue({ speaker: 'narrator', text: summary, face: failed ? 'troubled' : 'serious', extra: { kind: 'text', content: details, label: text('toolOutput') } });
  }

  function speakerName(line) {
    if (line.speaker === 'murasame') return `【${text('name')}】`;
    if (line.speaker === 'user') return `【${text('you')}】`;
    return '';
  }

  function lineBody(line, content = line.text) {
    return line.speaker === 'murasame' || line.speaker === 'user' ? `「${content}」` : content;
  }

  // Splits a line that overflows the text box at its current size into a part that fits and the rest.
  // Measures real layout, so it adapts to window size, font size and the LOG chip.
  function fitLineToBox(index) {
    const line = state.queue[index];
    const target = $('.gal-text');
    const fits = (content) => { target.textContent = lineBody(line, content); return target.scrollHeight <= target.clientHeight + 1; };
    if (!target.clientHeight || fits(line.text)) return;
    const chars = Array.from(line.text);
    let low = 1;
    let high = chars.length - 1;
    while (low < high) {
      const mid = Math.ceil((low + high) / 2);
      if (fits(chars.slice(0, mid).join(''))) low = mid;
      else high = mid - 1;
    }
    // Balance the pages instead of filling the first one and leaving a short orphan:
    // aim for an even share of the text and break at the punctuation closest to it.
    const share = Math.ceil(chars.length / Math.ceil(chars.length / low));
    let cut = low;
    let best = Infinity;
    for (let i = 1; i <= low; i++) {
      if (!/[。！？!?…」』）)，,、；;：:\s]/.test(chars[i - 1]) || i < share * 0.5) continue;
      const distance = Math.abs(i - share);
      if (distance < best) { best = distance; cut = i; }
    }
    const head = chars.slice(0, cut).join('').trim();
    const rest = chars.slice(cut).join('').trim();
    if (!head || !rest) return;
    const source = line.source || line;
    // The LOG chip belongs to the last page of a split line.
    state.queue.splice(index, 1, { ...line, text: head, extra: null, source }, { ...line, text: rest, source });
  }

  function showLine(index) {
    clearTimers();
    state.index = index;
    state.inputMode = false;
    setInputVisible(false);
    $('.gal-activity').hidden = true;
    $('.gal-name').textContent = speakerName(state.queue[index]);
    $('.gal-textbox').classList.toggle('narration', state.queue[index].speaker === 'narrator');
    const extra = $('.gal-extra');
    extra.hidden = !state.queue[index].extra;
    extra.textContent = text('openLog');
    fitLineToBox(index);
    const line = state.queue[index];
    extra.hidden = !line.extra;
    if (line.speaker !== 'user') setFace(line.face);
    typeText(lineBody(line));
  }

  function typeText(body) {
    const target = $('.gal-text');
    const chars = Array.from(body);
    let shown = 0;
    state.typing = true;
    $('.gal-next').hidden = true;
    target.textContent = '';
    const step = () => {
      shown += state.skip ? chars.length : 1;
      target.textContent = chars.slice(0, shown).join('');
      if (shown >= chars.length) finishTyping();
    };
    if (state.skip) step();
    else typeTimer = setInterval(step, 28);
  }

  function finishTyping() {
    clearInterval(typeTimer);
    typeTimer = null;
    const line = state.queue[state.index];
    if (line && state.typing) $('.gal-text').textContent = lineBody(line);
    state.typing = false;
    $('.gal-next').hidden = false;
    scheduleAutoAdvance();
  }

  function scheduleAutoAdvance() {
    clearTimeout(advanceTimer);
    if (state.typing || state.inputMode || state.hidden || !$('.gal-log').hidden) return;
    const hasNext = state.index + 1 < state.queue.length;
    if (state.skip) {
      if (hasNext) advanceTimer = setTimeout(advance, 70);
      else setSkip(false);
      return;
    }
    if (!state.auto) return;
    if (!hasNext && !state.running) return; // let the reader take over at the end
    // Pause in proportion to the page's length (about half the old pacing), within sensible bounds.
    const length = script.textWidth(state.queue[state.index]?.text || '');
    advanceTimer = setTimeout(advance, Math.min(AUTO_MAX_MS, Math.max(AUTO_MIN_MS, AUTO_BASE_MS + length * AUTO_MS_PER_CHAR)));
  }

  function clearTimers() {
    clearInterval(typeTimer); typeTimer = null;
    clearTimeout(advanceTimer); advanceTimer = null;
  }

  function advance() {
    if (!state.enabled) return;
    if (state.hidden) { setHidden(false); return; }
    if (state.typing) { finishTyping(); return; }
    if (state.inputMode) return;
    if (state.index + 1 < state.queue.length) { showLine(state.index + 1); return; }
    if (state.running) { showThinking(); return; }
    showInput();
  }

  function showThinking() {
    clearTimers();
    state.awaiting = true;
    state.inputMode = false;
    setInputVisible(false);
    $('.gal-name').textContent = `【${text('name')}】`;
    $('.gal-textbox').classList.remove('narration');
    $('.gal-text').innerHTML = '<span class="gal-dots">「<i>…</i><i>…</i>」</span>';
    $('.gal-extra').hidden = true;
    $('.gal-next').hidden = true;
    updateActivity();
    setFace('serious');
  }

  function updateActivity() {
    const activity = $('.gal-activity');
    activity.hidden = !state.awaiting || !state.running;
    activity.textContent = state.activity ? `${text('thinking')} · ${state.activity}` : `${text('thinking')}…`;
  }

  function showInput() {
    clearTimers();
    state.awaiting = false;
    state.inputMode = true;
    if (state.skip) setSkip(false);
    $('.gal-name').textContent = `【${text('you')}】`;
    $('.gal-textbox').classList.remove('narration');
    $('.gal-text').textContent = '';
    $('.gal-extra').hidden = true;
    $('.gal-next').hidden = true;
    $('.gal-activity').hidden = true;
    setInputVisible(true);
    const textarea = $('.gal-input textarea');
    textarea.placeholder = text('inputPlaceholder');
    if (state.enabled && document.getElementById('agent').classList.contains('active')) textarea.focus();
  }

  function setInputVisible(visible) {
    $('.gal-input').hidden = !visible;
    $('.gal-text').hidden = visible;
    stage.classList.toggle('input-mode', visible);
  }

  // ---------- controls ----------

  function setAuto(on) {
    state.auto = on;
    $('[data-gal="auto"]').setAttribute('aria-pressed', String(on));
    if (on) { setSkip(false); if (!state.typing && !state.inputMode) (state.index + 1 < state.queue.length ? advance() : scheduleAutoAdvance()); }
    else clearTimeout(advanceTimer);
  }

  function setSkip(on) {
    state.skip = on;
    $('[data-gal="skip"]').setAttribute('aria-pressed', String(on));
    if (on) { state.auto = false; $('[data-gal="auto"]').setAttribute('aria-pressed', 'false'); if (state.typing) finishTyping(); else scheduleAutoAdvance(); }
  }

  function setHidden(on) {
    state.hidden = on;
    stage.classList.toggle('ui-hidden', on);
    if (!on) scheduleAutoAdvance();
    else clearTimeout(advanceTimer);
  }

  function openLog(focusEntry = null) {
    clearTimeout(advanceTimer);
    $('.gal-log').hidden = false;
    renderLog();
    const list = $('.gal-log-list');
    const target = focusEntry ? list.children[state.log.indexOf(focusEntry.source || focusEntry)] : null;
    if (target) { target.scrollIntoView({ block: 'center' }); target.querySelector('details')?.setAttribute('open', ''); }
    else list.scrollTop = list.scrollHeight;
    $('[data-gal="close-log"]').focus();
  }

  function closeLog() {
    $('.gal-log').hidden = true;
    stage.focus();
    if (state.inputMode) $('.gal-input textarea').focus();
    scheduleAutoAdvance();
  }

  function renderLog() {
    $('.gal-log-heading b').textContent = text('log');
    $('[data-gal="close-log"]').textContent = `${text('close')} ✕`;
    const list = $('.gal-log-list');
    list.replaceChildren();
    if (!state.log.length) {
      const empty = document.createElement('p');
      empty.className = 'gal-log-empty';
      empty.textContent = text('empty');
      list.append(empty);
      return;
    }
    for (const entry of state.log) {
      const item = document.createElement('article');
      item.className = `gal-log-entry ${entry.speaker}`;
      const name = speakerName(entry);
      if (name) { const b = document.createElement('b'); b.textContent = name; item.append(b); }
      if (entry.text) {
        const p = document.createElement('p');
        p.textContent = entry.speaker === 'narrator' ? entry.text : `「${entry.text}」`;
        item.append(p);
      }
      if (entry.extra?.kind === 'markdown' && !entry.extra.label) {
        const body = document.createElement('div');
        body.className = 'gal-log-markdown';
        window.renderMurasameMarkdown(body, entry.extra.content);
        item.append(body);
      } else if (entry.extra) {
        const details = document.createElement('details');
        const summary = document.createElement('summary');
        summary.textContent = entry.extra.label || text('toolOutput');
        details.append(summary);
        if (entry.extra.kind === 'markdown') {
          const body = document.createElement('div');
          body.className = 'gal-log-markdown';
          window.renderMurasameMarkdown(body, entry.extra.content);
          details.append(body);
        } else {
          const pre = document.createElement('pre');
          pre.textContent = entry.extra.content;
          details.append(pre);
        }
        item.append(details);
      }
      list.append(item);
    }
  }

  function submitInput() {
    const textarea = $('.gal-input textarea');
    const value = textarea.value.trim();
    if (!value) return;
    textarea.value = '';
    host.submitPrompt(value);
  }

  function bindEvents() {
    stage.addEventListener('click', (event) => {
      if (event.target.closest('.gal-controls, .gal-outfits, .gal-log, .gal-input, .gal-extra')) return;
      // A click outside the open outfit menu only dismisses it.
      if (!$('.gal-outfits').hidden) { setOutfitMenu(false); return; }
      advance();
    });
    stage.addEventListener('contextmenu', (event) => {
      event.preventDefault();
      if (!$('.gal-log').hidden) closeLog();
      else setHidden(!state.hidden);
    });
    stage.addEventListener('wheel', (event) => {
      if (!$('.gal-log').hidden || event.target.closest('.gal-input')) return;
      if (event.deltaY < 0) openLog();
      else advance();
    }, { passive: true });
    $('.gal-controls').addEventListener('click', (event) => {
      const action = event.target.closest('button')?.dataset.gal;
      if (action === 'log') openLog();
      if (action === 'auto') setAuto(!state.auto);
      if (action === 'skip') setSkip(!state.skip);
      if (action === 'hide') setHidden(true);
      if (action === 'stop') document.getElementById('stop-agent').click();
      if (action === 'outfit') setOutfitMenu($('.gal-outfits').hidden);
      else setOutfitMenu(false);
    });
    $('.gal-outfits').addEventListener('click', (event) => {
      const key = event.target.closest('[data-outfit]')?.dataset.outfit;
      if (!key) return;
      setOutfitMenu(false);
      if (key === state.costume) return;
      setCostume(key, true);
      ipcRenderer.send('set-costume', key); // saved for next time and mirrored on the desktop pet
    });
    // The pet's right-click menu or the tray can change the outfit too.
    ipcRenderer.on('costume-changed', (_event, key) => { if (key !== state.costume) setCostume(key, state.enabled); });
    $('[data-gal="close-log"]').addEventListener('click', closeLog);
    $('.gal-extra').addEventListener('click', () => openLog(state.queue[state.index]));
    const textarea = $('.gal-input textarea');
    $('.gal-input').addEventListener('submit', (event) => { event.preventDefault(); submitInput(); });
    textarea.addEventListener('keydown', (event) => {
      if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) { event.preventDefault(); submitInput(); }
    });
    document.addEventListener('keydown', (event) => {
      if (!state.enabled || stage.hidden || !document.getElementById('agent').classList.contains('active')) return;
      if (!$('.gal-outfits').hidden) { if (event.key === 'Escape') { event.preventDefault(); setOutfitMenu(false); $('[data-gal="outfit"]').focus(); } return; }
      if (document.querySelector('dialog[open]') || event.target.closest?.('textarea, input, select, .app-menu, .background-menu')) return;
      if (event.ctrlKey || event.metaKey || event.altKey) {
        if (event.key === 'Control' && !state.inputMode && !event.repeat) setSkip(true);
        return;
      }
      if (!$('.gal-log').hidden) { if (event.key === 'Escape') { event.preventDefault(); closeLog(); } return; }
      if (['Enter', ' ', 'ArrowDown', 'PageDown'].includes(event.key)) { event.preventDefault(); advance(); }
      else if (event.key === 'ArrowUp' || event.key === 'PageUp') { event.preventDefault(); openLog(); }
      else if (event.key === 'Escape' && state.hidden) setHidden(false);
    });
    document.addEventListener('keyup', (event) => { if (event.key === 'Control' && state.skip) setSkip(false); });
    new ResizeObserver(() => {
      layoutSprites();
      // A shrinking window can push the current page out of the box: re-paginate it.
      const box = $('.gal-text');
      if (state.enabled && !state.inputMode && !state.awaiting && state.queue[state.index] && box.scrollHeight > box.clientHeight + 1) showLine(state.index);
    }).observe(stage);
  }

  // ---------- agent integration ----------

  function resetTurnStream() {
    state.buffer = '';
    state.committed = false;
    state.composer = new script.SegmentComposer();
  }

  function settleBuffer(asThought) {
    if (state.committed) { enqueueSpeech(state.composer.flush()); resetTurnStream(); return; }
    const raw = state.buffer;
    resetTurnStream();
    if (!raw.trim()) return;
    if (asThought) {
      const line = script.compressThought(raw);
      if (line) enqueue({ text: line, face: script.pickFace(line, 'thought'), extra: { kind: 'markdown', content: raw, label: text('thought') } });
    } else {
      const composer = new script.SegmentComposer();
      enqueueSpeech([...composer.push(raw), ...composer.flush()]);
    }
  }

  const galgame = {
    attach(callbacks) {
      host = callbacks;
      buildStage();
      setupSprites();
      bindEvents();
      showInput();
    },

    setEnabled(enabled) {
      state.enabled = enabled;
      stage.hidden = !enabled;
      document.getElementById('agent').classList.toggle('galgame-active', enabled);
      const toggle = document.getElementById('galgame-toggle');
      toggle.textContent = enabled ? text('normal') : text('galgame');
      toggle.setAttribute('aria-pressed', String(enabled));
      if (!enabled) { clearTimers(); setSkip(false); setOutfitMenu(false); return; }
      requestAnimationFrame(layoutSprites);
      if (state.inputMode) showInput();
      else if (state.awaiting) showThinking();
      else if (state.index >= 0 && state.queue[state.index]) showLine(state.index);
      else advance();
    },

    isEnabled: () => state.enabled,

    refreshLanguage() {
      if (!stage) return;
      const toggle = document.getElementById('galgame-toggle');
      toggle.textContent = state.enabled ? text('normal') : text('galgame');
      if (state.inputMode) $('.gal-input textarea').placeholder = text('inputPlaceholder');
      renderOutfits();
      if (!$('.gal-log').hidden) renderLog();
    },

    onUserPrompt(task) {
      state.queue = [];
      state.index = -1;
      state.running = true;
      state.activity = '';
      state.pendingTools = [];
      state.pose = state.pose === 'a' ? 'b' : 'a';
      resetTurnStream();
      $('[data-gal="stop"]').hidden = false;
      state.log.push(makeLine({ speaker: 'user', text: task }));
      if (state.enabled) showThinking();
      else state.awaiting = true;
    },

    onAgentEvent(data) {
      if (data.type === 'text') {
        flushTools();
        state.buffer += data.delta;
        if (state.committed) enqueueSpeech(state.composer.push(data.delta));
        else if (state.buffer.length > 360) {
          // Long text is almost certainly the final answer: start showing it while it streams.
          state.committed = true;
          enqueueSpeech(state.composer.push(state.buffer));
        }
      } else if (data.type === 'action') {
        settleBuffer(true);
        state.activity = script.compressThought(data.title);
      } else if (data.type === 'tool') {
        state.pendingTools.push(data);
        state.activity = script.describeTool(data, lang());
      } else if (data.type === 'done') {
        settleBuffer(false);
        flushTools();
        state.running = false;
        $('[data-gal="stop"]').hidden = true;
        if (data.error) {
          const stopped = /abort/i.test(data.error);
          enqueue({ text: stopped ? text('stopped') : `${text('failed')}${host.translate(data.error)}`, face: 'troubled' });
        }
        if (state.awaiting) { state.awaiting = false; if (state.enabled) showInput(); }
        else if (state.enabled && !state.typing) scheduleAutoAdvance();
      }
      if (state.enabled && state.awaiting) updateActivity();
    },

    onNotice(message, isError) {
      const lines = String(message).split('\n');
      const first = lines[0].trim();
      const long = lines.length > 1;
      state.log.push(makeLine({ speaker: 'narrator', text: long ? `${first} ${text('notice')}` : first, extra: long ? { kind: 'text', content: message, label: first } : null }));
      if (!state.enabled || state.running) return;
      // Commands run while idle: show the notice, then return to the input box on click.
      state.queue = [state.log[state.log.length - 1]];
      state.queue[0].face = isError ? 'troubled' : 'base';
      showLine(0);
    },

    onSessionRendered(messages) {
      clearTimers();
      state.log = [];
      for (const message of messages) {
        if (message.type === 'tool') {
          state.log.push(makeLine({ speaker: 'narrator', text: `（${message.name}）`, extra: { kind: 'text', content: message.content, label: text('toolOutput') } }));
        } else if (message.type === 'action') {
          if (message.content) state.log.push(makeLine({ text: script.compressThought(message.content), extra: { kind: 'markdown', content: message.content, label: text('thought') } }));
        } else if (message.content) {
          state.log.push(makeLine(message.role === 'user' ? { speaker: 'user', text: message.content } : { text: '', extra: { kind: 'markdown', content: message.content } }));
        }
      }
      if (state.running) return;
      state.queue = [];
      state.index = -1;
      if (stage) showInput();
    },
  };

  window.galgame = galgame;
})();
