interface Place {
  top: number;
  caret: [number, number] | null;
}

/** Where the user was in each scrolled part of the page, for as long as Arthex runs. */
const places = new Map<string, Place>();

/** Content that ends up taller once loaded, and may let the saved place be reached at last. */
const LATE_CONTENT = ['load', 'loadedmetadata'];
const MOVES = ['wheel', 'pointerdown', 'keydown'];

/**
 * Brings a scrolled element, and a text area's caret, back where the user left them, since Arthex
 * builds the page again each time the overlay opens. Only what the user does is kept: the element
 * also scrolls by itself while its content is still loading.
 */
export function keepPlace(node: HTMLElement, key: string) {
  const area = node instanceof HTMLTextAreaElement ? node : null;
  let current = key;
  let moved = false;

  function restore(): void {
    if (moved) return;
    const place = places.get(current);
    if (area && place?.caret) area.setSelectionRange(...place.caret);
    node.scrollTop = place?.top ?? 0;
  }

  function save(): void {
    if (!moved) return;
    const caret: Place['caret'] = area ? [area.selectionStart, area.selectionEnd] : null;
    places.set(current, { top: node.scrollTop, caret });
  }

  const move = () => (moved = true);

  restore();
  for (const type of LATE_CONTENT) node.addEventListener(type, restore, true);
  for (const type of MOVES) node.addEventListener(type, move);
  node.addEventListener('scroll', save);
  area?.addEventListener('selectionchange', save);

  return {
    update(next: string): void {
      current = next;
      moved = false;
      // The new content is drawn after this runs.
      requestAnimationFrame(restore);
    },
    destroy(): void {
      for (const type of LATE_CONTENT) node.removeEventListener(type, restore, true);
      for (const type of MOVES) node.removeEventListener(type, move);
      node.removeEventListener('scroll', save);
      area?.removeEventListener('selectionchange', save);
    },
  };
}
