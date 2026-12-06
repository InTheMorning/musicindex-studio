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

export function MenuControl({ buttonLabel, accessibleName, menuLabel, items, onSelect, row = false, Icon, className = '', buttonClassName = '', chevron = true, heading = null }) {
  const [open, setOpen] = useState(false);
  const button = useRef(null);
  const wrapper = useRef(null);
  const menu = useRef(null);
  // The CSS opens the menu to one side of its button. Near the window edge,
  // the menu moves back into the window (UI finding 121).
  useLayoutEffect(() => {
    const list = menu.current;
    if (!open || !list) return;
    list.style.transform = '';
    const rect = list.getBoundingClientRect();
    const shift = menuShift(rect.left, rect.right, document.documentElement.clientWidth);
    if (shift !== 0) list.style.transform = `translateX(${shift}px)`;
  }, [open]);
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
    if (event.key === 'Escape' && open) {
      event.stopPropagation();
      setOpen(false);
      if (button.current) button.current.focus();
    }
  };
  return html`<div ref=${wrapper} class=${`${row ? 'sort row-menu-wrap' : 'sort'}${className ? ` ${className}` : ''}`} onKeyDown=${onKey}>
    <button class=${`${row ? 'button row-menu' : 'button'}${buttonClassName ? ` ${buttonClassName}` : ''}`} type="button" ref=${button} aria-haspopup="menu"
      aria-label=${accessibleName} aria-expanded=${open ? 'true' : 'false'} onClick=${() => setOpen(!open)}>
      ${row ? html`<span class="row-menu-icon"><${Icon} name="ellipsis" /></span><span class="row-menu-text">${buttonLabel} ⌄</span>` : chevron ? html`${buttonLabel} ⌄` : buttonLabel}</button>
    ${open && html`<ul ref=${menu} class="sort-menu" role="menu" aria-label=${menuLabel}>
      ${heading && html`<li class="menu-heading" role="presentation">${heading}</li>`}
      ${items.map((entry) => html`${entry.separatorBefore && html`<li class="menu-separator" role="separator"></li>`}
        <li><button class=${entry.destructive ? 'menu-destructive' : ''} type="button" role=${entry.role || 'menuitem'} disabled=${entry.disabled === true}
          aria-checked=${entry.checked === undefined ? undefined : (entry.checked ? 'true' : 'false')}
          onClick=${() => pick(entry)}>${entry.mark !== undefined && html`<span class="sort-mark" aria-hidden="true">${entry.mark}</span>`}${entry.label}</button></li>`)}
    </ul>`}
  </div>`;
}
