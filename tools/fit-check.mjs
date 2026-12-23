// The fit check and the UI checks of the Music Index web apps (musicindex ADR 0065 R-FIT-3,
// R-FIT-5 and R-FIT-7, and musicindex ADR 0148 R-UICHECK-1 to R-UICHECK-4).
//
// The website and Studio each keep a copy of this file from one musicindex-lib
// commit. A check in each app compares the bytes of the copy with that commit.
// The module runs in a browser with no build step and no dependency.
//
// edgeCuts, overflows, overlaps, wordBreaks, unsizedIcons, stableElements and axeRun run in the page. Each
// returns a list of findings, a list of keys or the axe result, and does not exit. The walk script of the
// app exits with a status that is not zero when a list has a fault (R-FIT-5 item 2).
//
// Each of these helpers uses no name from outside its own body. Thus a walk
// script can send the source of a helper to the page through the DevTools protocol:
//
//   import { edgeCuts } from './fit-check.mjs';
//   Runtime.evaluate({ expression: `(${edgeCuts})(${JSON.stringify(options)})`, returnByValue: true })
//
// A page can also import the module and call the helpers directly.
//
// unnamedControls, controlNames, termListFaults, labelFindings, contrastFindings, axeFindings, findingKey,
// baselineEntries, baselineFindings and mergeGateRuns run in the walk script. Each takes the result of a protocol call,
// a term list, a list of names, a list of findings or a baseline list, and does not call the protocol
// (ADR 0148 R-UICHECK-1 item 2).
//
// Each finding is an object { fault, text, detail }. The fault is 'edge-cut',
// 'overflow', 'overlap', 'word-break', 'unsized-icon', 'unnamed-control', 'forbidden-label',
// 'unlisted-label', 'label-two-jobs', 'term-list-format', 'low-contrast', 'axe', 'baseline-gone' or
// 'baseline-format'. An overflow finding also has `box` with the value 'window', 'control' or 'clip'.
// A 'clip' finding identifies a box that cuts text or a control at its right edge. A finding with
// `report: true` is a report line and not a fault (ADR 0148 R-UICHECK-2 item 5 and R-UICHECK-3 item 3).
// fitMessage runs in the walk script and gives the failure message of R-FIT-3 item 4, R-FIT-7 item 6 or
// ADR 0148 R-UICHECK-1 item 3, or the message of a baseline finding of ADR 0148 R-UICHECK-4.

// The attribute for a text that the app must break inside a word, for example a
// URL or a GUID (R-FIT-3 item 3). wordBreaks does not count a break in an element
// with this attribute or in its descendants. wordBreaks has the same name in its
// default options, because a helper cannot use this constant in the page.
export const ALLOW_BREAK_ATTRIBUTE = 'data-fit-allow-break';

// Gives each text and each control that is nearer than `inset` px to the left
// edge or the right edge of its group. A negative distance is a cut. The helper
// first opens each disclosure in a group. The content of a dialog in a group is
// not content of that group, because the dialog shows in the top layer.
// An ancestor that clips its content, such as a summary with an ellipsis, also
// clips the box that the helper measures.
// A visually hidden element and its content are not in the list. The element has a box of at
// most 1 px by 1 px and clips its content with overflow, clip or clip-path, as the
// `.visually-hidden` class of an app does. A screen reader reads it, and a person does not see it.
// The defaults are those of Studio: a group is `.group`, and a row has 12 px of
// inner space (Studio ADR 0029 items 11 and 12).
export function edgeCuts({ groups = '.group', inset = 12, openDetails = true } = {}) {
  const shown = (e) => (e.checkVisibility ? e.checkVisibility() : !!e.offsetParent);
  const hidden = (e) => {
    for (let a = e; a && a !== document.body; a = a.parentElement) {
      const r = a.getBoundingClientRect();
      if (r.width > 1 || r.height > 1) continue;
      const s = getComputedStyle(a);
      if (s.overflowX !== 'visible' || s.clip !== 'auto' || s.clipPath !== 'none') return true;
    }
    return false;
  };
  const found = [];
  if (openDetails) {
    for (const group of document.querySelectorAll(groups)) {
      group.querySelectorAll('details').forEach((d) => { d.open = true; });
    }
  }
  for (const group of document.querySelectorAll(groups)) {
    if (!shown(group)) continue;
    const g = group.getBoundingClientRect();
    const visible = (node, r) => {
      let left = r.left;
      let right = r.right;
      for (let e = node.parentElement; e && e !== group; e = e.parentElement) {
        if (getComputedStyle(e).overflowX === 'visible') continue;
        const b = e.getBoundingClientRect();
        left = Math.max(left, b.left);
        right = Math.min(right, b.right);
      }
      return { left, right, width: Math.max(0, right - left), height: r.height };
    };
    // Gives true and adds one finding when a box of the node is too near an edge.
    const test = (r, text) => {
      if (r.width === 0 || r.height === 0) return false;
      const left = Math.round(r.left - g.left);
      const right = Math.round(g.right - r.right);
      if (r.left - g.left >= inset && g.right - r.right >= inset) return false;
      found.push({ fault: 'edge-cut', text, detail: `${left} px from the left edge, ${right} px from the right edge` });
      return true;
    };
    const inDialog = (node) => { const d = node.closest('dialog'); return !!d && group.contains(d); };
    const walker = document.createTreeWalker(group, NodeFilter.SHOW_TEXT);
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      const text = n.textContent.trim();
      if (!text || inDialog(n.parentElement) || hidden(n.parentElement)) continue;
      const range = document.createRange();
      range.selectNodeContents(n);
      for (const r of range.getClientRects()) if (test(visible(n, r), text.slice(0, 60))) break;
    }
    for (const c of group.querySelectorAll('input, select, textarea')) {
      if (inDialog(c) || !shown(c) || hidden(c)) continue;
      test(visible(c, c.getBoundingClientRect()), c.outerHTML.slice(0, 70));
    }
  }
  return found;
}

// Gives each visible element that goes further than the right edge of the window.
// An element in a box that clips or scrolls its content is not in this part of the list. A visually
// hidden element, as edgeCuts finds it, is not in the list.
// The list holds only the outermost element of each fault, not its descendants.
// When the page scrolls to the side and no element is in the list, the list holds
// the page.
// The list also holds each visible control with content that is wider than the
// control, when the control does not clip its content. Then the content goes into
// the next control, for example a count in a segment.
//
// The list also holds each box with overflow-x `hidden` or `clip` that cuts a text or a control at its
// right edge (box: 'clip'). These cuts are not in the list: an ellipsis that a person can see, a line
// clamp, content in a scroll area, content in a closed box, and content that matches the selector
// `allowCut`. The helper does not find a cut at the left, top or bottom edge.
export function overflows({
  controls = 'button, [role=button], [role=radio], [role=tab], .segment',
  allowCut = '',
} = {}) {
  const shown = (e) => (e.checkVisibility ? e.checkVisibility() : !!e.offsetParent);
  const label = (e) => (e.getAttribute('aria-label') || e.textContent || '').trim().replace(/\s+/g, ' ').slice(0, 60) || e.outerHTML.slice(0, 70);
  const hidden = (e) => {
    for (let a = e; a && a !== document.body; a = a.parentElement) {
      const r = a.getBoundingClientRect();
      if (r.width > 1 || r.height > 1) continue;
      const s = getComputedStyle(a);
      if (s.overflowX !== 'visible' || s.clip !== 'auto' || s.clipPath !== 'none') return true;
    }
    return false;
  };
  const width = document.documentElement.clientWidth;
  const found = [];
  const outer = [];
  for (const e of document.querySelectorAll('body *')) {
    if (!shown(e)) continue;
    const r = e.getBoundingClientRect();
    if (r.width === 0 || r.right <= width + 0.5) continue;
    if (outer.some((o) => o.contains(e)) || hidden(e)) continue;
    let clipped = false;
    for (let a = e.parentElement; a && a !== document.body; a = a.parentElement) {
      if (getComputedStyle(a).overflowX !== 'visible' && a.getBoundingClientRect().right <= width + 0.5) { clipped = true; break; }
    }
    if (clipped) continue;
    outer.push(e);
    found.push({ fault: 'overflow', box: 'window', text: e.outerHTML.slice(0, 70), detail: `${Math.round(r.right - width)} px` });
  }
  const scroll = document.documentElement.scrollWidth;
  const pageOverflow = found.length === 0 && scroll > width;
  if (pageOverflow) {
    found.push({ fault: 'overflow', box: 'window', text: 'the page', detail: `${scroll - width} px` });
  }
  for (const c of document.querySelectorAll(controls)) {
    if (!shown(c) || getComputedStyle(c).overflowX !== 'visible') continue;
    if (c.scrollWidth <= c.clientWidth + 1) continue;
    found.push({ fault: 'overflow', box: 'control', text: label(c), detail: `content ${c.scrollWidth} px in a box of ${c.clientWidth} px` });
  }

  const styles = new Map();
  const style = (e) => {
    if (!styles.has(e)) styles.set(e, getComputedStyle(e));
    return styles.get(e);
  };
  const inline = (s) => s.display.startsWith('inline') || s.display === 'contents';
  const outOfFlow = (s) => s.display !== 'contents' && (s.position === 'absolute' || s.position === 'fixed')
    ? s.position : '';
  const containsPositioned = (s, position) => s.display !== 'contents'
    && ((position === 'absolute' && s.position !== 'static')
      || s.transform !== 'none' || s.translate !== 'none' || s.rotate !== 'none' || s.scale !== 'none'
      || s.filter !== 'none' || s.perspective !== 'none'
      || /\b(paint|layout|strict|content)\b/.test(s.contain));
  const visibility = { visibilityProperty: true, opacityProperty: true, checkVisibilityCSS: true, checkOpacity: true };
  const visibleContent = (e) => {
    if (style(e).visibility !== 'visible') return false;
    // A text node can have a rectangle in a `display: contents` element.
    let box = e;
    while (style(box).display === 'contents') box = box.parentElement;
    return box.checkVisibility
      ? box.checkVisibility(box === e ? visibility : { opacityProperty: true, checkOpacity: true })
      : shown(box);
  };
  const paddingBox = (e, s) => {
    const r = e.getBoundingClientRect();
    return {
      left: r.left + parseFloat(s.borderLeftWidth),
      right: r.right - parseFloat(s.borderRightWidth),
      top: r.top + parseFloat(s.borderTopWidth),
      bottom: r.bottom - parseFloat(s.borderBottomWidth),
    };
  };
  const clips = new Map();
  const record = (box, node, text, size) => {
    if (!clips.has(box)) clips.set(box, { text, size: 0, items: new Set() });
    const cut = clips.get(box);
    cut.size = Math.max(cut.size, size);
    // Count the label of a cut control with its control.
    if (node.nodeType === Node.TEXT_NODE) {
      for (let e = node.parentElement; e && e !== box; e = e.parentElement) {
        if (cut.items.has(e)) return;
      }
    }
    cut.items.add(node);
  };
  const inspect = (node, text, rect, start, escaping, inLine) => {
    let { left, right, top, bottom } = rect;
    if (left >= right || top >= bottom) return;
    const cuts = [];
    for (let a = start; a && a !== document.documentElement; a = a.parentElement) {
      const s = style(a);
      if (escaping) {
        inLine = false;
        if (!containsPositioned(s, escaping)) continue;
      }
      const clipX = s.overflowX === 'hidden' || s.overflowX === 'clip';
      if (s.display !== 'inline' && s.display !== 'contents'
          && (s.overflowX !== 'visible' || s.overflowY !== 'visible')) {
        const b = paddingBox(a, s);
        if (clipX && (b.right - b.left <= 1 || b.bottom - b.top <= 1)) return;
        if (s.overflowY !== 'visible') {
          top = Math.max(top, b.top);
          bottom = Math.min(bottom, b.bottom);
          if (top >= bottom) return;
        }
        if (clipX && left < right && right > b.right + 1) {
          const ellipsis = inLine && s.textOverflow !== 'clip' && !/flex|grid/.test(s.display);
          const clamp = [s.webkitLineClamp, s.lineClamp].some((value) => value && value !== 'none');
          if (!ellipsis && !clamp) cuts.push([a, right - b.right]);
        }
        if (s.overflowX !== 'visible' && left < right) {
          left = Math.max(left, b.left);
          right = Math.min(right, b.right);
          if (!clipX && left >= right) return;
        }
      }
      escaping = outOfFlow(s);
      inLine &&= inline(s);
    }
    if (pageOverflow && left < right && right > width + 0.5) return;
    for (const [box, size] of cuts) record(box, node, text, size);
  };
  const selector = ['button, input, select, textarea, a[href]', controls].filter(Boolean).join(', ');
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
  const range = document.createRange();
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const isText = node.nodeType === Node.TEXT_NODE;
    const e = isText ? node.parentElement : node;
    if (!isText && !node.matches(selector)) continue;
    const text = isText ? node.textContent.trim().replace(/\s+/g, ' ') : label(e);
    if (!text || (allowCut && e.closest(allowCut)) || outer.some((o) => o.contains(e))
        || !visibleContent(e) || hidden(e)) continue;
    if (isText) range.selectNodeContents(node);
    const rects = isText ? range.getClientRects() : e.getClientRects();
    for (const rect of rects) {
      inspect(node, text.slice(0, 60), rect, isText ? e : e.parentElement,
        isText ? '' : outOfFlow(style(e)), isText || inline(style(e)));
    }
  }
  for (const [e, { text, size, items }] of clips) {
    const tag = e.tagName.toLowerCase();
    const box = e.id ? `${tag}#${e.id}` : [tag, ...e.classList].join('.');
    const other = items.size - 1;
    const extra = other ? ` and ${other} more` : '';
    found.push({ fault: 'overflow', box: 'clip', text, detail: `${Math.round(size)} px at ${box}${extra}` });
  }
  return found;
}

// Gives each pair of visible controls with boxes that intersect by more than 1 px
// in the two directions. A pair in which one control contains the other is not in
// the list. A disabled control or a control with a low opacity is in the list.
// A control under a layer is not in the list: the layer is an open modal dialog, or
// an open dialog or popover that covers the control and does not contain it.
// For a text field (input or textarea), the helper uses its content box, not its
// border box. Thus a control in the padding of a field, such as a clear button, is
// not in the list, because the text of the field never goes under it.
// The helper uses only the visible part of each control. Each ancestor with an
// overflow value that is not `visible` cuts the box on the axis of that value.
// A control with no visible part, such as a row below the end of a scroll area,
// is not in the list.
// The pinned box of a control is the nearest ancestor or self with the computed
// position `fixed` or `sticky`. A pair of controls with two different pinned boxes is
// not in the list, because the overlap changes when the page scrolls. For example,
// a page button scrolls below a sticky toolbar. A control with no pinned box has a
// different pinned box from a control in a toolbar. Two controls in one toolbar are
// in the list. Two controls in two different boxes with the position `fixed` are
// also in the list, because a scroll does not move the two boxes.
export function overlaps({ controls = 'button, a, input, select, textarea, [role=button], [role=radio], [role=tab]' } = {}) {
  const shown = (e) => (e.checkVisibility ? e.checkVisibility() : !!e.offsetParent);
  const label = (e) => (e.getAttribute('aria-label') || e.textContent || e.getAttribute('placeholder') || '').trim().replace(/\s+/g, ' ').slice(0, 40) || e.outerHTML.slice(0, 70);
  const cross = (a, b) => ({
    width: Math.min(a.right, b.right) - Math.max(a.left, b.left),
    height: Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top),
  });
  const layers = [...document.querySelectorAll('dialog, [popover]')].filter((l) => {
    if (l.tagName === 'DIALOG' && l.open) return true;
    try { return l.matches(':popover-open'); } catch (_) { return false; }
  });
  const under = (e, r) => layers.some((l) => {
    if (l.contains(e)) return false;
    if (l.matches(':modal')) return true;
    const c = cross(l.getBoundingClientRect(), r);
    return c.width > 0 && c.height > 0;
  });
  // The content box of a text field: the border box without the border and the padding.
  const content = (e, r) => {
    if (!e.matches('input, textarea')) return r;
    const s = getComputedStyle(e);
    const px = (name) => parseFloat(s.getPropertyValue(name)) || 0;
    return {
      left: r.left + px('border-left-width') + px('padding-left'),
      right: r.right - px('border-right-width') - px('padding-right'),
      top: r.top + px('border-top-width') + px('padding-top'),
      bottom: r.bottom - px('border-bottom-width') - px('padding-bottom'),
    };
  };
  // The part of the box that the ancestors that clip or scroll do not cut.
  const clip = (e, box) => {
    let { left, right, top, bottom } = box;
    for (let a = e.parentElement; a; a = a.parentElement) {
      const s = getComputedStyle(a);
      if (s.overflowX === 'visible' && s.overflowY === 'visible') continue;
      const b = a.getBoundingClientRect();
      if (s.overflowX !== 'visible') { left = Math.max(left, b.left); right = Math.min(right, b.right); }
      if (s.overflowY !== 'visible') { top = Math.max(top, b.top); bottom = Math.min(bottom, b.bottom); }
    }
    return { left, right, top, bottom };
  };
  const pinned = (e) => {
    for (let a = e; a; a = a.parentElement) {
      const p = getComputedStyle(a).position;
      if (p === 'fixed' || p === 'sticky') return { box: a, fixed: p === 'fixed' };
    }
    return { box: null, fixed: false };
  };
  const items = [];
  for (const e of document.querySelectorAll(controls)) {
    if (!shown(e)) continue;
    const r = e.getBoundingClientRect();
    if (r.width === 0 || r.height === 0 || under(e, r)) continue;
    const box = clip(e, content(e, r));
    if (box.right - box.left <= 0 || box.bottom - box.top <= 0) continue;
    items.push({ e, r, box, pin: pinned(e) });
  }
  const found = [];
  for (let i = 0; i < items.length; i++) {
    for (let j = i + 1; j < items.length; j++) {
      const a = items[i];
      const b = items[j];
      if (a.e.contains(b.e) || b.e.contains(a.e)) continue;
      if (a.pin.box !== b.pin.box && !(a.pin.fixed && b.pin.fixed)) continue;
      const c = cross(a.box, b.box);
      if (c.width <= 1 || c.height <= 1) continue;
      found.push({ fault: 'overlap', text: `"${label(a.e)}" and "${label(b.e)}"`, detail: `${Math.round(c.width)} x ${Math.round(c.height)} px` });
    }
  }
  return found;
}

// Gives each word that a line break divides: a line ends between two letters or
// digits of one word. A break at a space or at a hyphen is not in the list.
// A text in an element that matches `allow` is not in the list (R-FIT-3 item 3).
export function wordBreaks({ allow = '[data-fit-allow-break]' } = {}) {
  const shown = (e) => (e.checkVisibility ? e.checkVisibility() : !!e.offsetParent);
  const word = /[\p{L}\p{M}\p{N}]{2,}/gu;
  const found = [];
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    const parent = n.parentElement;
    if (!parent || !n.textContent.trim() || !shown(parent) || parent.closest(allow)) continue;
    for (const m of n.textContent.matchAll(word)) {
      const range = document.createRange();
      range.setStart(n, m.index);
      range.setEnd(n, m.index + m[0].length);
      const rects = [...range.getClientRects()].filter((r) => r.width > 0 && r.height > 0);
      if (rects.length < 2) continue;
      const tops = rects.map((r) => r.top);
      const lowest = Math.min(...rects.map((r) => r.height));
      if (Math.max(...tops) - Math.min(...tops) < lowest / 2) continue;
      found.push({ fault: 'word-break', text: m[0].slice(0, 60), detail: n.textContent.trim().slice(0, 70) });
    }
  }
  return found;
}

// Gives each visible svg element whose width or height has no author value
// (R-FIT-7 item 3). An author value comes from a width or height attribute or from a
// CSS rule. An svg element in an other svg element is not in the list.
// The helper reads the computed value with computedStyleMap(). Chromium gives the
// keyword `auto` when no attribute and no CSS rule sets the size (R-FIT-7 item 4).
// getComputedStyle() gives the drawn size in pixels, and cannot show the cause.
// `text` is the class of the element, or `svg`. `detail` is the start of the text of
// the nearest ancestor with text.
export function unsizedIcons() {
  const shown = (e) => (e.checkVisibility ? e.checkVisibility() : !!e.offsetParent);
  const found = [];
  for (const e of document.querySelectorAll('svg')) {
    if (e.parentElement?.closest('svg') || !shown(e)) continue;
    if (!e.computedStyleMap) {
      throw new Error('musicindex ADR 0065 R-FIT-7 item 4: unsizedIcons needs computedStyleMap(). Run the walk in Chromium.');
    }
    const style = e.computedStyleMap();
    if (String(style.get('width')) !== 'auto' && String(style.get('height')) !== 'auto') continue;
    let near = e.parentElement;
    while (near && !near.textContent.trim()) near = near.parentElement;
    found.push({
      fault: 'unsized-icon',
      text: (e.getAttribute('class') || '').trim() || 'svg',
      detail: near ? near.textContent.trim().replace(/\s+/g, ' ').slice(0, 60) : '',
    });
  }
  return found;
}

// Gives a stable key for the element of each axe selector in `targets` (ADR 0148 R-UICHECK-4 item 4).
// An axe selector can hold page data, for example span[title="Jun 21, 2025"], so the same fault gets a
// different selector when the data changes. The key is the tag and the classes, or the id, of the element
// and of its two nearest ancestors with a class or an id, for example
// "button.recent-feed-tile > span.recent-feed-copy > span.recent-feed-meta". The key stops at an ancestor
// with an id. A target is an axe target or its text. When the page has no element for the selector, the key
// is the selector. The walk puts the key in the field `element` of the finding before the baseline compare.
export function stableElements(targets) {
  const part = (n) => (n.id ? `#${n.id}` : `${n.tagName.toLowerCase()}${[...n.classList].map((c) => `.${c}`).join('')}`);
  return targets.map((target) => {
    const selector = [target].flat(Infinity).join(' ');
    let e = null;
    try { e = document.querySelector(selector); } catch (_) { e = null; }
    if (!e) return selector;
    const parts = [part(e)];
    for (let a = e.parentElement; a && a !== document.body && parts.length < 3; a = a.parentElement) {
      if (a.id || a.classList.length) parts.unshift(part(a));
      if (a.id) break;
    }
    return parts.join(' > ');
  });
}

// Gives the failure message of R-FIT-3 item 4, R-FIT-7 item 6 or ADR 0148 R-UICHECK-1 item 3
// for one finding at one window width.
// `page` names the page or the sheet for the findings of ADR 0148. The fit findings do not use it.
export function fitMessage(finding, width, page = 'the page') {
  const head = `musicindex ADR 0065 R-FIT-3: at ${width} px`;
  const where = `on ${page} at ${width} px`;
  switch (finding.fault) {
    case 'unnamed-control':
      return `musicindex ADR 0148 R-UICHECK-1: ${where} a ${finding.text} control has no name`
        + `${finding.detail ? ` (in "${finding.detail}")` : ''}.\n`
        + 'Give the control a visible text, an aria-label or a label element.';
    case 'forbidden-label':
      return `musicindex ADR 0148 R-UICHECK-2: ${where} the control "${finding.text}" has a name that the term list forbids for the job "${finding.detail}".\n`
        + `Use the label "${finding.label}" of the term list, or change the term list.`;
    case 'unlisted-label':
      return `musicindex ADR 0148 R-UICHECK-2 item 5: ${where} the control name "${finding.text}" is not in the term list. This is a report line.\n`
        + 'Add the name to the term list, or change the control.';
    case 'label-two-jobs':
      return `musicindex ADR 0148 R-UICHECK-2: the term list gives the label "${finding.text}" to more than one job: ${finding.detail}.\n`
        + 'Give each job its own label.';
    case 'term-list-format':
      return `musicindex ADR 0148 R-UICHECK-2: the term list entry ${finding.text} is not correct: ${finding.detail}.\n`
        + 'Give each entry a job, a label and a list of forbidden words, each as text.';
    case 'low-contrast':
      return `musicindex ADR 0148 R-UICHECK-1: ${where} the text of ${finding.text} has the contrast ${finding.detail} (WCAG AA).\n`
        + 'Make the text color or the background color darker or lighter, or make the text larger.';
    case 'axe':
      return `musicindex ADR 0148 R-UICHECK-3: ${where} the axe-core rule "${finding.rule}" (${finding.impact ?? 'no impact'}) finds ${finding.text}: ${finding.detail}.`
        + `${finding.report ? ' This is a report line.' : ''}\n`
        + `Correct the element. The rule page gives the procedure: ${finding.helpUrl}`;
    case 'baseline-gone':
      return `musicindex ADR 0148 R-UICHECK-4 item 7: the walk did not find the baseline entry "${finding.detail}" for ${finding.text}. This is a report line.\n`
        + 'Remove the entry from the baseline list in the commit of the fix.';
    case 'baseline-format':
      return `musicindex ADR 0148 R-UICHECK-4: the baseline entry ${finding.text} is not correct: ${finding.detail}.\n`
        + 'Give each entry a check, a rule, an element and a cause, each as text, and each key one time.';
    case 'unsized-icon':
      return `musicindex ADR 0065 R-FIT-7: at ${width} px the svg "${finding.text}" in "${finding.detail}" has no width or height.\n`
        + 'Give it a size in CSS or with the width and height attributes.';
    case 'word-break':
      return `${head} the text "${finding.text}" breaks inside a word (in "${finding.detail}").\n`
        + 'Give the text more width, make the text shorter, or let the row wrap between the controls (musicindex ADR 0080 R-FIT-1 item 2). '
        + `If the text must break inside a word, such as a URL or a GUID, give its element the attribute ${ALLOW_BREAK_ATTRIBUTE}.`;
    case 'edge-cut':
      return `${head} "${finding.text}" is too near an edge of its group (${finding.detail}).\n`
        + 'Give the row its inner space, make the content narrower, or let the row wrap (musicindex ADR 0080 R-FIT-1 item 2).';
    case 'overflow':
      if (finding.box === 'clip') {
        return `${head} a box cuts off "${finding.text}" (${finding.detail}).\n`
          + 'Use minmax(0, 1fr) or min-width: 0 to let the grid column shrink. '
          + 'You can also let the text wrap or give it an ellipsis.';
      }
      if (finding.box === 'control') {
        return `${head} the content of the control "${finding.text}" is wider than the control (${finding.detail}).\n`
          + 'Give the control more width, make the text shorter, or let the row wrap between the controls (musicindex ADR 0080 R-FIT-1 item 2).';
      }
      return `${head} ${finding.text} goes ${finding.detail} past the right edge of the window.\n`
        + 'Make the element narrower, let it wrap, or put it in a scroll area.';
    case 'overlap':
      return `${head} the controls ${finding.text} overlap (${finding.detail}).\n`
        + 'Give each control its own space: let the row wrap, make a control narrower, or move a control to a different row at this width (musicindex ADR 0080 R-FIT-1 item 2).';
    default:
      return `${head} the fit check found the fault "${finding.fault}": ${finding.text}.`;
  }
}

// The UI checks of musicindex ADR 0148 R-UICHECK-1 to R-UICHECK-3. These functions run in the
// walk script, except axeRun.

// The roles of an interactive node that must have a name (ADR 0148 R-UICHECK-1 item 1).
export const NAMED_ROLES = Object.freeze(['button', 'link', 'checkbox', 'radio', 'switch', 'textbox', 'searchbox',
  'combobox', 'slider', 'spinbutton', 'tab', 'menuitem', 'menuitemcheckbox', 'menuitemradio']);

// The roles of a control label: a button, a link, a menu item or a tab (ADR 0148 R-UICHECK-2 item 1).
export const LABEL_ROLES = Object.freeze(['button', 'link', 'tab', 'menuitem', 'menuitemcheckbox', 'menuitemradio']);

const axName = (node) => String(node?.name?.value ?? '').trim();

// Gives each interactive node of the accessibility tree with no name. `tree` is the result of
// Accessibility.getFullAXTree. A node that the tree marks as ignored, for example a node in an
// element with aria-hidden, is not a finding. The detail is the name of the nearest named
// ancestor with an ARIA role, for example a navigation landmark, or an empty text.
export function unnamedControls(tree, { roles = NAMED_ROLES } = {}) {
  const nodes = tree?.nodes ?? [];
  const byId = new Map(nodes.map((node) => [node.nodeId, node]));
  const context = (node) => {
    for (let parent = byId.get(node.parentId); parent; parent = byId.get(parent.parentId)) {
      if (!parent.ignored && parent.role?.type === 'role' && axName(parent)) return axName(parent);
    }
    return '';
  };
  return nodes
    .filter((node) => !node.ignored && roles.includes(node.role?.value) && !axName(node))
    .map((node) => ({ fault: 'unnamed-control', text: node.role.value, detail: context(node) }));
}

// Gives the names of the control labels in the accessibility tree, each name one time, in tree
// sequence. The walk gives the result to labelFindings.
export function controlNames(tree, { roles = LABEL_ROLES } = {}) {
  const names = new Set();
  for (const node of tree?.nodes ?? []) {
    if (!node.ignored && roles.includes(node.role?.value) && axName(node)) names.add(axName(node));
  }
  return [...names];
}

// The term list of ADR 0148 R-UICHECK-2 is a JSON object with one array `terms`. Each entry names
// one job, its one label and the words that the app must not use for that job:
//
//   { "terms": [
//     { "job": "Open the search of the catalog", "label": "Search", "forbidden": ["Find", "Look up"] }
//   ] }
//
// The list holds control labels only. The glossary of musicindex ADR 0087 holds the data words.
// The compare of a label, a forbidden word and a control name ignores the case and the spaces
// at the two ends.
const termKey = (text) => String(text).trim().toLowerCase();
const isText = (value) => typeof value === 'string' && value.trim() !== '';

// Gives each fault of the term list itself: an entry with an incorrect form, and a label that two
// entries give to two different jobs (ADR 0148 R-UICHECK-2 item 4, first point).
export function termListFaults(list) {
  const terms = list?.terms;
  if (!Array.isArray(terms)) {
    return [{ fault: 'term-list-format', text: 'terms', detail: 'the list has no array "terms"' }];
  }
  const found = [];
  const jobs = new Map();
  terms.forEach((entry, index) => {
    const problems = [];
    if (!isText(entry?.job)) problems.push('no job');
    if (!isText(entry?.label)) problems.push('no label');
    if (!Array.isArray(entry?.forbidden) || !entry.forbidden.every(isText)) problems.push('"forbidden" is not a list of words');
    if (problems.length) {
      found.push({ fault: 'term-list-format', text: `${index + 1}`, detail: problems.join(', ') });
      return;
    }
    const key = termKey(entry.label);
    const known = jobs.get(key);
    if (!known) jobs.set(key, [entry]);
    else if (!known.some((other) => termKey(other.job) === termKey(entry.job))) known.push(entry);
  });
  for (const entries of jobs.values()) {
    if (entries.length > 1) {
      found.push({ fault: 'label-two-jobs', text: entries[0].label, detail: entries.map((entry) => `"${entry.job}"`).join(' and ') });
    }
  }
  return found;
}

// Gives the label findings of the control names of a walk (ADR 0148 R-UICHECK-2 items 4 and 5).
// A name that is the label of an entry is correct. Else, a name that an entry forbids is a fault,
// and a name that no entry has is a report line. The walk cannot know the job of a control, so a
// word that one entry forbids and another entry gives as its label is not a fault.
export function labelFindings(list, names) {
  const terms = Array.isArray(list?.terms) ? list.terms.filter((entry) => isText(entry?.label)) : [];
  const labels = new Set(terms.map((entry) => termKey(entry.label)));
  const found = [];
  for (const name of names) {
    const key = termKey(name);
    if (labels.has(key)) continue;
    const entry = terms.find((term) => Array.isArray(term.forbidden) && term.forbidden.some((word) => termKey(word) === key));
    if (entry) found.push({ fault: 'forbidden-label', text: name, detail: entry.job, label: entry.label });
    else found.push({ fault: 'unlisted-label', text: name, detail: '', report: true });
  }
  return found;
}

// The axe impacts that are faults. The other impacts give report lines (ADR 0148 R-UICHECK-3 item 3).
export const AXE_FAULT_IMPACTS = Object.freeze(['critical', 'serious']);

// Runs axe-core in the page and gives the violations in a form that the protocol can return by
// value. The walk first injects the vendored file `fit/vendor/axe-core/axe.min.js` of
// musicindex-lib, then evaluates this helper with `awaitPromise: true`. Only a walk injects the
// file. The UI of an app never loads it (ADR 0148 R-UICHECK-3 item 2).
export async function axeRun({ context = document, options = { resultTypes: ['violations'] } } = {}) {
  const result = await globalThis.axe.run(context, options);
  return {
    version: result.testEngine?.version ?? null,
    violations: result.violations.map((rule) => ({
      id: rule.id,
      impact: rule.impact ?? null,
      help: rule.help,
      helpUrl: rule.helpUrl,
      nodes: rule.nodes.map((node) => {
        const data = node.any?.find((check) => check.id === 'color-contrast')?.data;
        const kept = { target: node.target, impact: node.impact ?? null };
        if (data) kept.contrast = { ratio: data.contrastRatio, expected: data.expectedContrastRatio };
        return kept;
      }),
    })),
  };
}

// The axe rule of the contrast check. contrastFindings reads it, and axeFindings skips it, so that
// one fault does not show two times (ADR 0148 R-UICHECK-1 item 1).
export const AXE_CONTRAST_RULE = 'color-contrast';

const axeTarget = (node) => [node.target ?? []].flat(Infinity).join(' ');

// Gives one fault for each node of the axe rule color-contrast, the WCAG AA contrast of a text.
// `results` is the result of axeRun or of axe.run. The detail gives the contrast and the contrast
// that WCAG AA needs for that text size.
export function contrastFindings(results) {
  const found = [];
  for (const rule of results?.violations ?? []) {
    if (rule.id !== AXE_CONTRAST_RULE) continue;
    for (const node of rule.nodes ?? []) {
      const data = node.contrast ?? node.any?.find((check) => check.id === AXE_CONTRAST_RULE)?.data;
      const ratio = data?.ratio ?? data?.contrastRatio;
      const expected = data?.expected ?? data?.expectedContrastRatio;
      const detail = ratio == null ? 'below the AA level' : `${Number(ratio).toFixed(2)}:1, and AA needs ${String(expected).replace(/:1$/, '')}:1`;
      found.push({ fault: 'low-contrast', text: axeTarget(node), detail });
    }
  }
  return found;
}

// Gives one finding for each node of each axe violation, except the rule color-contrast.
// `results` is the result of axeRun or of axe.run. A node with the impact critical or serious is a
// fault. Each other node is a report line (ADR 0148 R-UICHECK-3 item 3).
export function axeFindings(results) {
  const found = [];
  for (const rule of results?.violations ?? []) {
    if (rule.id === AXE_CONTRAST_RULE) continue;
    for (const node of rule.nodes ?? []) {
      const impact = node.impact ?? rule.impact ?? null;
      const finding = {
        fault: 'axe', text: axeTarget(node), detail: rule.help,
        rule: rule.id, impact, helpUrl: rule.helpUrl,
      };
      if (!AXE_FAULT_IMPACTS.includes(impact)) finding.report = true;
      found.push(finding);
    }
  }
  return found;
}

// The baseline list of ADR 0148 R-UICHECK-4 items 4 to 7. The gate is a ratchet: each app keeps a
// list of its current findings, and only a gate finding that is not in the list stops a commit.
// The list is a JSON object with one array `findings`. Each entry is the key of one finding and the
// cause, the comment of item 7:
//
//   { "findings": [
//     { "check": "axe", "rule": "aria-allowed-role", "element": "#queue li", "cause": "The list row is a button. Task 12 corrects it." }
//   ] }
//
// The key has no window width (item 4). Thus one entry covers the finding at each width of a walk.

// The checks of a gate finding (item 5). An axe finding is a gate finding only with the impact
// critical or serious, that is, when it is not a report line.
export const GATE_CHECKS = Object.freeze(['axe', 'unnamed-control', 'low-contrast']);

// Gives true when a finding stops a commit if the baseline list does not have it (item 5).
export const isGateFinding = (finding) => GATE_CHECKS.includes(finding?.fault) && !finding.report;

// Gives the key of a finding: its check, its rule and its element, with no width (item 4).
// An axe finding has the axe rule, and a low-contrast finding has the rule color-contrast. The element of
// the two is the field `element` that the walk sets from stableElements, else the selector of axe.
// An unnamed control has its role as the rule and the name of the nearest named landmark as the
// element, because the accessibility tree gives no selector. Thus two unnamed controls with one role
// in one landmark have one key. Each other finding has its text as the element, and the box of an
// overflow as the rule.
export function findingKey(finding) {
  switch (finding?.fault) {
    case 'axe':
      return { check: 'axe', rule: String(finding.rule ?? ''), element: String(finding.element ?? finding.text ?? '') };
    case 'low-contrast':
      return { check: 'low-contrast', rule: AXE_CONTRAST_RULE, element: String(finding.element ?? finding.text ?? '') };
    case 'unnamed-control':
      return { check: 'unnamed-control', rule: String(finding.text ?? ''), element: String(finding.detail ?? '') };
    default:
      return { check: String(finding?.fault ?? ''), rule: String(finding?.box ?? ''), element: String(finding?.text ?? '') };
  }
}

const keyText = (key) => JSON.stringify([key.check, key.rule, key.element]);

// Gives the entries of a first baseline list for the gate findings of a walk: one entry for each
// key, in walk sequence, each with the same cause. The session replaces the cause of each entry
// with the true cause before the commit (item 7).
export function baselineEntries(findings, cause) {
  const entries = new Map();
  for (const finding of findings ?? []) {
    if (!isGateFinding(finding)) continue;
    const key = findingKey(finding);
    if (!entries.has(keyText(key))) entries.set(keyText(key), { ...key, cause });
  }
  return { findings: [...entries.values()] };
}

// Compares the findings of a whole walk, at all widths and on all pages, with a baseline list
// (items 4 to 7). It gives:
// - each fault of the list itself: an entry with an incorrect form, with no cause or a second time
//   (fault 'baseline-format');
// - each gate finding that the list does not have, unchanged. These findings stop a commit (item 5);
// - each entry that no gate finding of the walk has, as a report line (fault 'baseline-gone'). The session
//   removes the entry in the same commit as the fix (item 7).
// The other findings are not in the result. The walk reports them as before. The walk can add the
// width and the page to each finding, and the result keeps these fields.
export function baselineFindings(findings, baseline) {
  const found = [];
  const entries = baseline?.findings;
  const known = new Map();
  if (!Array.isArray(entries)) {
    found.push({ fault: 'baseline-format', text: 'findings', detail: 'the list has no array "findings"' });
  } else {
    entries.forEach((entry, index) => {
      const problems = [];
      for (const field of ['check', 'rule', 'element']) {
        if (typeof entry?.[field] !== 'string') problems.push(`no ${field}`);
      }
      if (!isText(entry?.cause)) problems.push('no cause');
      if (!problems.length && known.has(keyText(entry))) problems.push(`the same key as entry ${known.get(keyText(entry)).index + 1}`);
      if (problems.length) {
        found.push({ fault: 'baseline-format', text: `${index + 1}`, detail: problems.join(', ') });
        return;
      }
      known.set(keyText(entry), { entry, index });
    });
  }
  const seen = new Set();
  for (const finding of findings ?? []) {
    if (!isGateFinding(finding)) continue;
    const key = keyText(findingKey(finding));
    seen.add(key);
    if (!known.has(key)) found.push(finding);
  }
  for (const [key, { entry }] of known) {
    if (seen.has(key)) continue;
    found.push({
      fault: 'baseline-gone', text: entry.element || 'the page', detail: `${entry.check}${entry.rule ? ` ${entry.rule}` : ''}`,
      check: entry.check, rule: entry.rule, report: true,
    });
  }
  return found;
}

// Compares the gate findings of several walk cases with one baseline list, for an app that runs its walk
// as separate cases, each on some of the pages and sheets (items 4 to 7). Each case sees only part of the
// list, so the 'baseline-gone' lines of one case are not true for the run. Each item of `runs` is the list
// of findings of one case, or the result of baselineEntries for one case, for example a file that the case
// wrote. The result is that of baselineFindings over the whole run: the 'baseline-format' faults, each gate
// finding with no entry, and a 'baseline-gone' report line for each entry that no case found. A gate key
// from a baselineEntries result gives one finding with the fields of the key and `fromEntries: true`.
export function mergeGateRuns(runs, baseline) {
  const findings = [];
  const entryKeys = new Set();
  for (const run of runs ?? []) {
    if (Array.isArray(run)) {
      findings.push(...run);
      continue;
    }
    for (const entry of run?.findings ?? []) {
      const key = {
        check: String(entry?.check ?? ''), rule: String(entry?.rule ?? ''), element: String(entry?.element ?? ''),
      };
      if (!GATE_CHECKS.includes(key.check) || entryKeys.has(keyText(key))) continue;
      entryKeys.add(keyText(key));
      findings.push(key.check === 'unnamed-control'
        ? { fault: key.check, text: key.rule, detail: key.element, fromEntries: true }
        : { fault: key.check, rule: key.rule, text: key.element, element: key.element, detail: '', fromEntries: true });
    }
  }
  return baselineFindings(findings, baseline);
}
