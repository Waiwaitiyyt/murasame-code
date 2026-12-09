// Turns streamed agent output into galgame-style dialogue lines.
// Pure logic, shared by the renderer (window.galgameScript) and node tests.

const PAGE_BUDGET = 78; // display width units per dialogue page (CJK char = 1, ASCII ≈ .55)
const MERGE_BUDGET = 46; // short sentences are merged until a page reaches this width

function textWidth(text) {
  let width = 0;
  for (const char of text) width += char.charCodeAt(0) > 0x2e7f ? 1 : 0.55;
  return width;
}

function stripInline(line) {
  return line
    .replace(/^\s{0,3}#{1,6}\s+/, '')
    .replace(/^\s{0,3}>\s?/, '')
    .replace(/^\s*(?:[-*+]|\d+[.)])\s+(?:\[[ xX]\]\s+)?/, '')
    .replace(/!\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
    .replace(/`([^`]+)`/g, '$1')
    .replace(/(\*\*|__)(.+?)\1/g, '$2')
    .replace(/(^|[^*\w])\*(?!\s)([^*]+?)\*(?!\w)/g, '$1$2')
    .replace(/~~(.+?)~~/g, '$1')
    .trim();
}

function joinParagraph(lines) {
  let text = '';
  for (const line of lines) {
    if (!text) { text = line; continue; }
    const cjkBoundary = /[⺀-￿]$/.test(text) && /^[⺀-￿]/.test(line);
    text += cjkBoundary ? line : ` ${line}`;
  }
  return text;
}

/** Incremental markdown → speech/block segments. Feed deltas with push(), finish with flush(). */
class SegmentComposer {
  constructor() { this.pending = ''; this.paragraph = []; this.fence = null; this.block = []; this.table = []; }

  push(delta) {
    this.pending += delta;
    const out = [];
    let newline;
    while ((newline = this.pending.indexOf('\n')) !== -1) {
      this.handleLine(this.pending.slice(0, newline).replace(/\r$/, ''), out);
      this.pending = this.pending.slice(newline + 1);
    }
    return out;
  }

  flush() {
    const out = [];
    if (this.pending) { this.handleLine(this.pending, out); this.pending = ''; }
    if (this.fence) { out.push({ kind: 'block', blockKind: 'code', markdown: [...this.block, this.fence.marker].join('\n') }); this.fence = null; this.block = []; }
    this.flushTable(out);
    this.flushParagraph(out);
    return out;
  }

  handleLine(line, out) {
    const fence = /^\s*(`{3,}|~{3,})(.*)$/.exec(line);
    if (this.fence) {
      this.block.push(line);
      if (fence && fence[1][0] === this.fence.marker[0] && fence[1].length >= this.fence.marker.length && !fence[2].trim()) {
        out.push({ kind: 'block', blockKind: 'code', markdown: this.block.join('\n') });
        this.fence = null; this.block = [];
      }
      return;
    }
    if (fence) {
      this.flushTable(out); this.flushParagraph(out);
      this.fence = { marker: fence[1] }; this.block = [line];
      return;
    }
    if (/^\s*\|/.test(line)) { this.flushParagraph(out); this.table.push(line); return; }
    this.flushTable(out);
    if (!line.trim() || /^\s*([-*_])(\s*\1){2,}\s*$/.test(line)) { this.flushParagraph(out); return; }
    if (/^\s{0,3}(#{1,6}\s|>|[-*+]\s|\d+[.)]\s)/.test(line)) {
      this.flushParagraph(out);
      const text = stripInline(line);
      if (text) out.push({ kind: 'speech', text });
      return;
    }
    const text = stripInline(line);
    if (text) this.paragraph.push(text);
  }

  flushParagraph(out) {
    if (!this.paragraph.length) return;
    out.push({ kind: 'speech', text: joinParagraph(this.paragraph) });
    this.paragraph = [];
  }

  flushTable(out) {
    if (!this.table.length) return;
    out.push({ kind: 'block', blockKind: 'table', markdown: this.table.join('\n') });
    this.table = [];
  }
}

function splitSentences(text) {
  const sentences = [];
  const pattern = /[^。！？!?…]+(?:[。！？!?…]+[」』）)"'”’]*|$)|[。！？!?…]+[」』）)"'”’]*/g;
  for (const match of text.match(pattern) || []) {
    for (const part of match.split(/(?<=[.;:](?:["')\]]*))\s+(?=\S)/)) {
      const trimmed = part.trim();
      if (trimmed) sentences.push(trimmed);
    }
  }
  return sentences;
}

function hardWrap(sentence) {
  if (textWidth(sentence) <= PAGE_BUDGET) return [sentence];
  const pieces = sentence.split(/(?<=[，,；;、：:])\s*/).filter(Boolean);
  const pages = [];
  let current = '';
  for (const piece of pieces) {
    if (current && textWidth(current + piece) > PAGE_BUDGET) { pages.push(current); current = ''; }
    current += current && !/[⺀-￿]$/.test(current) ? ` ${piece}` : piece;
    while (textWidth(current) > PAGE_BUDGET) {
      let cut = 0; let width = 0;
      for (const char of current) { width += textWidth(char); if (width > PAGE_BUDGET) break; cut += char.length; }
      const space = current.lastIndexOf(' ', cut);
      if (space > cut * 0.6) cut = space;
      pages.push(current.slice(0, cut).trim());
      current = current.slice(cut).trim();
    }
  }
  if (current) pages.push(current);
  return pages;
}

/** Splits plain speech text into dialogue pages that fit the text box. */
function toPages(text) {
  const pages = [];
  let current = '';
  for (const sentence of splitSentences(text).flatMap(hardWrap)) {
    const joined = current ? (/[⺀-￿]$/.test(current) ? current + sentence : `${current} ${sentence}`) : sentence;
    if (current && textWidth(joined) > MERGE_BUDGET) { pages.push(current); current = sentence; }
    else current = joined;
  }
  if (current) pages.push(current);
  return pages;
}

function truncate(text, budget) {
  if (textWidth(text) <= budget) return text;
  let out = ''; let width = 0;
  for (const char of text) { width += textWidth(char); if (width > budget - 1) break; out += char; }
  return `${out.trim()}…`;
}

/** Compresses a pre-tool "thinking" message into one or two short sentences. */
function compressThought(markdown) {
  const composer = new SegmentComposer();
  const segments = [...composer.push(markdown), ...composer.flush()];
  const sentences = segments.filter((segment) => segment.kind === 'speech').flatMap((segment) => splitSentences(segment.text));
  if (!sentences.length) return '';
  let result = sentences[0];
  if (sentences[1] && textWidth(result + sentences[1]) <= PAGE_BUDGET) result += /[⺀-￿]$/.test(result) ? sentences[1] : ` ${sentences[1]}`;
  return truncate(result, PAGE_BUDGET);
}

const TOOL_VERBS = {
  zh: { read_file: '读取', write_file: '写入', edit: '修改', bash: '执行', grep_search: '搜索', glob: '查找' },
  en: { read_file: 'read', write_file: 'wrote', edit: 'edited', bash: 'ran', grep_search: 'searched', glob: 'listed' },
  ja: { read_file: 'を読み込み', write_file: 'を書き込み', edit: 'を編集', bash: 'を実行', grep_search: 'を検索', glob: 'を探索' },
};

function describeTool(tool, language) {
  const verbs = TOOL_VERBS[language] || TOOL_VERBS.zh;
  const verb = verbs[tool.name] || tool.name;
  const target = truncate(String(tool.target || '').replace(/\s+/g, ' '), 30);
  if (language === 'ja') return target ? `${target} ${verb}` : verb.replace(/^を/, '');
  return target ? `${verb} ${target}` : verb;
}

/** One narrator line for a batch of tool calls. */
function summarizeTools(tools, language) {
  if (!tools.length) return '';
  const shown = tools.slice(0, 3).map((tool) => describeTool(tool, language));
  const more = tools.length - shown.length;
  const failed = tools.filter((tool) => !tool.ok).length;
  if (language === 'en') {
    const list = shown.join(', ');
    return `(Murasame ${list}${more ? `, and ${more} more` : ''}${failed ? ` — ${failed} failed` : ''}.)`;
  }
  if (language === 'ja') {
    return `（${shown.join('、')}${more ? `、ほか${more}件` : ''}${failed ? `。うち${failed}件は失敗` : ''}）`;
  }
  return `（丛雨${shown.join('，')}${more ? `，以及另外 ${more} 项操作` : ''}${failed ? `。其中 ${failed} 项失败了` : ''}）`;
}

const FACE_RULES = [
  ['troubled', /失败|错误|报错|抱歉|对不起|无法|不行|异常|error|fail|sorry|unable|cannot|can't|失敗|エラー|すまぬ|できぬ|できない/i],
  ['sad', /遗憾|可惜|难过|伤心|寂寞|unfortunately|sadly|残念|悲しい|寂しい/i],
  ['angry', /可恶|生气|笨蛋|混蛋|バカ|ばか|怒|damn/i],
  ['sulky', /讨厌|过分|不理你|むぅ|ずるい|ひどい|拗ね|no fair/i],
  ['deadpan', /又来|真是的|无语|まったく|やれやれ|seriously/i],
  ['flustered', /别误会|才不是|べ、|別に|そ、そんな|不、不/],
  ['shy', /谢谢|喜欢|害羞|ありがと|好き|照れ|thank/i],
  ['hehe', /嘿嘿|呵呵|えへ|ふふ|hehe|haha/i],
  ['smirk', /哼|ふん|当然|当たり前|of course|hmph/i],
  ['surprised', /[哇诶咦]|えっ|なっ|なんと|what\?!|wow|竟然|居然/i],
  ['gentle', /辛苦了|别担心|没关系|慢慢来|放心|お疲れ|心配するな|安心|don't worry|no worries|take your time/i],
  ['smile', /完成|搞定|好了|成功|通过|没问题|done|finished|success|pass|完了|できた|よし|大丈夫/i],
  ['pleading', /拜托|求你|好不好|お願い|頼む/],
  ['puzzled', /[？?]/],
];

/** Picks a sprite expression from a dialogue line. */
function pickFace(text, context = 'answer') {
  for (const [face, pattern] of FACE_RULES) if (pattern.test(text)) return face;
  return context === 'thought' ? 'serious' : 'base';
}

const galgameScript = { SegmentComposer, splitSentences, toPages, compressThought, describeTool, summarizeTools, pickFace, textWidth, stripInline };
if (typeof window !== 'undefined') window.galgameScript = galgameScript;
if (typeof module !== 'undefined') module.exports = galgameScript;
