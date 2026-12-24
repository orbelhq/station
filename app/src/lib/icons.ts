// The Orbel icons: 24 px grid, 1.75 px rounded strokes. Each entry is the inside of the <svg>.
export const icons = {
  grid:
    '<rect x="3.5" y="3.5" width="7" height="7" rx="1.5"/>' +
    '<rect x="13.5" y="3.5" width="7" height="7" rx="1.5"/>' +
    '<rect x="3.5" y="13.5" width="7" height="7" rx="1.5"/>' +
    '<rect x="13.5" y="13.5" width="7" height="7" rx="1.5"/>',
  list: '<path d="M8.5 6.5h11M8.5 12h11M8.5 17.5h11M4.5 6.5h.01M4.5 12h.01M4.5 17.5h.01"/>',
  chip:
    '<rect x="6" y="6" width="12" height="12" rx="2"/>' +
    '<path d="M9 2.5v3.5M15 2.5v3.5M9 18v3.5M15 18v3.5M2.5 9h3.5M2.5 15h3.5M18 9h3.5M18 15h3.5"/>',
  gear:
    '<circle cx="12" cy="12" r="3"/>' +
    '<path d="M10.5 5.1L10.8 2.7A9.4 9.4 0 0 1 13.2 2.7L13.5 5.1' +
    'A7.1 7.1 0 0 1 15.8 6L17.7 4.5A9.4 9.4 0 0 1 19.5 6.3L18 8.2' +
    'A7.1 7.1 0 0 1 18.9 10.5L21.3 10.8A9.4 9.4 0 0 1 21.3 13.2L18.9 13.5' +
    'A7.1 7.1 0 0 1 18 15.8L19.5 17.7A9.4 9.4 0 0 1 17.7 19.5L15.8 18' +
    'A7.1 7.1 0 0 1 13.5 18.9L13.2 21.3A9.4 9.4 0 0 1 10.8 21.3L10.5 18.9' +
    'A7.1 7.1 0 0 1 8.2 18L6.3 19.5A9.4 9.4 0 0 1 4.5 17.7L6 15.8' +
    'A7.1 7.1 0 0 1 5.1 13.5L2.7 13.2A9.4 9.4 0 0 1 2.7 10.8L5.1 10.5' +
    'A7.1 7.1 0 0 1 6 8.2L4.5 6.3A9.4 9.4 0 0 1 6.3 4.5L8.2 6A7.1 7.1 0 0 1 10.5 5.1z"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  folder: '<path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>',
  play: '<path d="M8 5.5v13l10.5-6.5z"/>',
  stop: '<rect x="6.5" y="6.5" width="11" height="11" rx="2"/>',
  open: '<path d="M14 4.5h5.5V10M19.5 4.5l-8 8M18 14v4.5a1 1 0 0 1-1 1H5.5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1H10"/>',
  search: '<circle cx="11" cy="11" r="6.5"/><path d="M20 20l-4.2-4.2"/>',
  back: '<path d="M15 5l-7 7 7 7"/>',
  check: '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
  alert: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7.5v5.5M12 16.2v.3"/>',
  code: '<path d="M9 7l-5 5 5 5M15 7l5 5-5 5"/>',
  terminal: '<rect x="3" y="4.5" width="18" height="15" rx="2"/><path d="M7 9.5l3 2.5-3 2.5M12.5 15H17"/>',
  download: '<path d="M12 4v11M7 10.5l5 5 5-5M5 19.5h14"/>',
  globe:
    '<circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17"/>' +
    '<path d="M12 3.5c2.5 2.5 3.5 5.5 3.5 8.5s-1 6-3.5 8.5c-2.5-2.5-3.5-5.5-3.5-8.5s1-6 3.5-8.5z"/>',
  more: '<circle cx="5.5" cy="12" r="1.2"/><circle cx="12" cy="12" r="1.2"/><circle cx="18.5" cy="12" r="1.2"/>',
  copy:
    '<rect x="8.5" y="8.5" width="11" height="11" rx="2"/>' +
    '<path d="M15.5 8.5V6a1.5 1.5 0 0 0-1.5-1.5H6A1.5 1.5 0 0 0 4.5 6v8A1.5 1.5 0 0 0 6 15.5h2.5"/>',
  down: '<path d="M7 10l5 5 5-5"/>',
} as const;

export type IconName = keyof typeof icons;
