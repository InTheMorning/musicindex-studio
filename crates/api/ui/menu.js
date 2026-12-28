// A menu button and its menu (ADR 0153 and ADR 0207 items 55 to 57). They use the sort
// menu styles and Escape behavior. With `row`, the button has two forms
// (ADR 0207 item 55): the styles show the ellipsis icon in the narrow layout
// and the text in the wide layout. `Icon` is the icon component of the
// shell, so that this module does not import the shell. `className` adds a
// class to the wrapper, for example to open the menu to the left.
import { html, useState, useRef, useEffect, useLayoutEffect } from './vendor/htm-preact-standalone.module.js';

// The horizontal shift in pixels that keeps an open menu inside the window
// with `margin` on each side (UI finding 121). `left` and `right` are the
// edges of the menu before the shift. A menu that is wider than the space
// keeps its left edge at the margin.
export function menuShift(left, right, windowWidth, margin = 16) {
  if (left < margin) return margin - left;
  if (right > windowWidth - margin) return Math.max(margin - left, windowWidth - margin - right);
  return 0;
}

// Arrow keys skip items that cannot receive the focus (ADR 0337 item 8).
export function nextMenuIndex(count, focusable, current, key) {
  const indexes = focusable.filter((index) => index >= 0 && index < count);
  if (indexes.length === 0) return -1;
  const position = indexes.indexOf(current);
  if (position === -1) return key === 'ArrowUp' ? indexes.at(-1) : indexes[0];
  return indexes[(position + (key === 'ArrowUp' ? -1 : 1) + indexes.length) % indexes.length];
}

export function startMenuIndex(count, focusable, checked, key) {
  if (key === 'ArrowDown' && focusable.includes(checked) && checked >= 0 && checked < count) return checked;
  return nextMenuIndex(count, focusable, -1, key);
}

export function menuFocusable(items) {
  return items.flatMap((entry, index) => entry.disabled || entry.heading || entry.separator ? [] : [index]);
}

export function MenuControl({ buttonLabel, accessibleName, menuLabel, items, onSelect, row = false, Icon, className = '', buttonClassName = '', chevron = true, heading = null, buttonContent = null, inFlow = false, revealInScroll = false, disabled = false }) {
  const [open, setOpen] = useState(false);
  const button = useRef(null);
  const wrapper = useRef(null);
  const menu = useRef(null);
  const pendingFocus = useRef(null);
  const focusable = menuFocusable(items);
  const focusItem = (index) => menu.current?.querySelector(`[data-menu-index="${index}"]`)?.focus();
  useLayoutEffect(() => {
    if (open && pendingFocus.current !== null) {
      focusItem(pendingFocus.current);
      pendingFocus.current = null;
    }
  }, [open]);
  // The CSS opens the menu to one side of its button. Near the window edge,
  // the menu moves back into the window (UI finding 121).
  useLayoutEffect(() => {
    const list = menu.current;
    if (!open || !list || inFlow) return;
    list.style.transform = '';
    const rect = list.getBoundingClientRect();
    const shift = menuShift(rect.left, rect.right, document.documentElement.clientWidth);
    if (shift !== 0) list.style.transform = `translateX(${shift}px)`;
    if (revealInScroll) list.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }, [open, inFlow, revealInScroll]);
  useEffect(() => {
    if (!open) return;
    const closeOutside = (event) => {
      if (wrapper.current && !wrapper.current.contains(event.target)) setOpen(false);
    };
    document.addEventListener('pointerdown', closeOutside);
    return () => document.removeEventListener('pointerdown', closeOutside);
  }, [open]);
  const pick = (entry) => {
    setOpen(false);
    onSelect(entry);
    if (button.current) button.current.focus();
  };
  // Escape closes the menu and keeps the focus on its button.
  const onKey = (event) => {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault();
      event.stopPropagation();
      const current = event.target.closest('[data-menu-index]');
      const index = current && open
        ? nextMenuIndex(items.length, focusable, Number(current.dataset.menuIndex), event.key)
        : startMenuIndex(items.length, focusable, items.findIndex((entry) => entry.checked), event.key);
      if (open) focusItem(index);
      else {
        pendingFocus.current = index;
        setOpen(true);
      }
    }
    if (event.key === 'Escape' && open) {
      // In a sheet, Escape closes only the menu. Without preventDefault, the
      // dialog also gets its cancel event and closes.
      event.preventDefault();
      event.stopPropagation();
      setOpen(false);
      if (button.current) button.current.focus();
    }
  };
  return html`<div ref=${wrapper} class=${`${row ? 'sort row-menu-wrap' : 'sort'}${className ? ` ${className}` : ''}`} onKeyDown=${onKey}>
    <button class=${`${row ? 'button row-menu' : 'button'}${buttonClassName ? ` ${buttonClassName}` : ''}`} type="button" ref=${button} aria-haspopup="menu"
      disabled=${disabled} aria-label=${accessibleName} aria-expanded=${open ? 'true' : 'false'} onClick=${() => setOpen(!open)}>
      ${buttonContent ?? (row ? html`<span class="row-menu-icon"><${Icon} name="ellipsis" /></span><span class="row-menu-text">${buttonLabel} ⌄</span>` : chevron ? html`${buttonLabel} ⌄` : buttonLabel)}</button>
    ${open && html`<ul ref=${menu} class=${`sort-menu${inFlow ? ' menu-in-flow' : ''}`} role="menu" aria-label=${menuLabel}>
      ${heading && html`<li class="menu-heading" role="presentation">${heading}</li>`}
      ${items.map((entry, index) => entry.heading ? html`<li class="menu-heading" role="presentation">${entry.label}</li>`
        : entry.separator ? html`<li class="menu-separator" role="separator"></li>` : html`${entry.separatorBefore && html`<li class="menu-separator" role="separator"></li>`}
        <li role="none"><button data-menu-index=${index} class=${entry.destructive ? 'menu-destructive' : ''} type="button" role=${entry.role || 'menuitem'} disabled=${entry.disabled === true}
          aria-checked=${entry.checked === undefined ? undefined : (entry.checked ? 'true' : 'false')}
          onClick=${() => pick(entry)}>${entry.mark !== undefined && html`<span class="sort-mark" aria-hidden="true">${entry.mark}</span>`}${entry.content ?? entry.label}</button></li>`)}
    </ul>`}
  </div>`;
}
