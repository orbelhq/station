// How times read in the window: "2 min", "Yesterday", "14:32:08".
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

// How long a server has run, from its start time in milliseconds.
export function uptime(since: number, now = Date.now()): string {
  const elapsed = Math.max(0, now - since);

  if (elapsed < MINUTE) return "Just now";
  if (elapsed < HOUR) return `${Math.floor(elapsed / MINUTE)} min`;
  if (elapsed < DAY) return `${Math.floor(elapsed / HOUR)} h`;

  return `${Math.floor(elapsed / DAY)} d`;
}

// When a stopped project last ran.
export function lastRun(at: number | undefined, now = Date.now()): string {
  if (at === undefined) return "Never started";

  const days = Math.floor((startOfDay(now) - startOfDay(at)) / DAY);

  if (days <= 0) return "Today";
  if (days === 1) return "Yesterday";
  if (days < 7) return `${days} days ago`;
  if (days < 14) return "Last week";
  if (days < 31) return `${Math.floor(days / 7)} weeks ago`;
  if (days < 62) return "Last month";

  return `${Math.floor(days / 30)} months ago`;
}

// The start time of a running server, in the details: "2 min ago".
export function ago(since: number, now = Date.now()): string {
  const text = uptime(since, now);

  return text === "Just now" ? text : `${text} ago`;
}

export function clock(at: number): string {
  return new Date(at).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit", hour12: false });
}

// A path under the home folder reads with "~".
export function home(path: string, homeFolder: string): string {
  return homeFolder !== "" && path.startsWith(homeFolder) ? `~${path.slice(homeFolder.length)}` : path;
}

// Release notes without their Markdown marks, one line for each entry.
export function plain(notes: string): string {
  return notes
    .replace(/\n {2,}(?=\S)/g, " ")
    .replace(/\n{2,}/g, "\n")
    .replace(/^#+ /gm, "")
    .replace(/^- /gm, "• ")
    .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
    .replace(/\*\*|`/g, "")
    .trim();
}

function startOfDay(at: number): number {
  const date = new Date(at);
  date.setHours(0, 0, 0, 0);

  return date.getTime();
}
